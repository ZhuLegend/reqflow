#![allow(missing_docs)]

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use bytes::Bytes;
use http::{Method, StatusCode};
use reqflow::mock::MockTransport;
use reqflow::{
    Effect, EffectResult, Flow, FlowExt, FlowState, HttpFailure, HttpRequest, HttpResponse, Resume,
    done, either, fail, request, request_with, run_async, run_blocking,
};

#[derive(Debug, serde::Deserialize, PartialEq, Eq)]
struct User {
    id: String,
    name: String,
}

#[derive(Debug, serde::Deserialize, PartialEq, Eq)]
struct Order {
    id: String,
}

#[derive(Debug, PartialEq, Eq)]
struct UserWithOrders {
    user: User,
    orders: Vec<Order>,
}

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("http failure: {0}")]
    Http(#[from] HttpFailure),

    #[error("bad status: {0}")]
    Status(StatusCode, Bytes),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

fn req(path: &str) -> HttpRequest {
    http::Request::builder()
        .method(Method::GET)
        .uri(path)
        .body(Bytes::new())
        .unwrap()
}

fn resp(status: StatusCode, body: &'static [u8]) -> HttpResponse {
    http::Response::builder()
        .status(status)
        .body(Bytes::from_static(body))
        .unwrap()
}

fn parse_user(resp: HttpResponse) -> Result<User, ApiError> {
    let (parts, body) = resp.into_parts();
    if !parts.status.is_success() {
        return Err(ApiError::Status(parts.status, body));
    }
    serde_json::from_slice(&body).map_err(ApiError::Json)
}

fn parse_orders(resp: HttpResponse) -> Result<Vec<Order>, ApiError> {
    let (parts, body) = resp.into_parts();
    if !parts.status.is_success() {
        return Err(ApiError::Status(parts.status, body));
    }
    serde_json::from_slice(&body).map_err(ApiError::Json)
}

fn get_user(id: &str) -> impl Flow<Output = User, Error = ApiError> {
    request(req(&format!("/users/{id}"))).try_map(parse_user)
}

fn get_user_with_orders(id: &str) -> impl Flow<Output = UserWithOrders, Error = ApiError> {
    request(req(&format!("/users/{id}")))
        .try_map(parse_user)
        .and_then(|user| {
            let user_id = user.id.clone();
            request(req(&format!("/users/{user_id}/orders"))).try_map(move |resp| {
                let orders = parse_orders(resp)?;
                Ok(UserWithOrders { user, orders })
            })
        })
}

fn block_on<F: Future>(future: F) -> F::Output {
    struct NoopWake;

    impl Wake for NoopWake {
        fn wake(self: Arc<Self>) {}
    }

    let waker = Waker::from(Arc::new(NoopWake));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

#[test]
fn request_flow_success() {
    let http_request = req("/users/123");
    let response = resp(StatusCode::OK, b"ok");
    let mut flow = request(http_request.clone());

    match flow.resume(Resume::Start) {
        FlowState::Need(Effect::Http(actual)) => assert_eq!(actual.uri(), http_request.uri()),
        other => panic!("expected Need(Http), got {other:?}"),
    }

    match flow.resume(Resume::EffectResult(EffectResult::Http(Ok(
        response.clone()
    )))) {
        FlowState::Done(actual) => {
            assert_eq!(actual.status(), response.status());
            assert_eq!(actual.body(), response.body());
        }
        other => panic!("expected Done, got {other:?}"),
    }
}

#[test]
fn request_flow_failure() {
    let mut flow = request(req("/users/123"));
    assert!(matches!(flow.resume(Resume::Start), FlowState::Need(_)));

    match flow.resume(Resume::EffectResult(EffectResult::Http(Err(
        HttpFailure::Timeout,
    )))) {
        FlowState::Failed(HttpFailure::Timeout) => {}
        other => panic!("expected timeout failure, got {other:?}"),
    }
}

#[test]
fn request_flow_rejects_invalid_resume() {
    let mut flow = request(req("/users/123"));
    assert!(matches!(flow.resume(Resume::Start), FlowState::Need(_)));

    match flow.resume(Resume::Start) {
        FlowState::Failed(HttpFailure::InvalidResume(message)) => {
            assert!(message.contains("expected HTTP effect result"));
        }
        other => panic!("expected InvalidResume, got {other:?}"),
    }
}

#[test]
fn request_flow_rejects_effect_result_before_start() {
    let mut flow = request(req("/users/123"));

    match flow.resume(Resume::EffectResult(EffectResult::Http(Ok(resp(
        StatusCode::OK,
        b"ok",
    ))))) {
        FlowState::Failed(HttpFailure::InvalidResume(message)) => {
            assert!(message.contains("expected Start"));
        }
        other => panic!("expected InvalidResume, got {other:?}"),
    }
}

#[test]
fn request_flow_rejects_resume_after_completion() {
    let mut flow = request(req("/users/123"));
    assert!(matches!(flow.resume(Resume::Start), FlowState::Need(_)));
    assert!(matches!(
        flow.resume(Resume::EffectResult(EffectResult::Http(Ok(resp(
            StatusCode::OK,
            b"ok",
        ))))),
        FlowState::Done(_)
    ));

    match flow.resume(Resume::Start) {
        FlowState::Failed(HttpFailure::InvalidResume(message)) => {
            assert!(message.contains("after completion"));
        }
        other => panic!("expected InvalidResume, got {other:?}"),
    }
}

#[test]
fn request_with_builds_request_lazily() {
    let mut flow = request_with(|| req("/lazy"));

    match flow.resume(Resume::Start) {
        FlowState::Need(Effect::Http(actual)) => assert_eq!(actual.uri().path(), "/lazy"),
        other => panic!("expected Need(Http), got {other:?}"),
    }
}

#[test]
fn try_map_success() {
    let transport = MockTransport::new(vec![Ok(resp(
        StatusCode::OK,
        br#"{"id":"123","name":"Alice"}"#,
    ))]);

    let user = run_blocking(get_user("123"), &transport).unwrap();

    assert_eq!(
        user,
        User {
            id: "123".into(),
            name: "Alice".into()
        }
    );
}

#[test]
fn try_map_parse_error() {
    let transport = MockTransport::new(vec![Ok(resp(StatusCode::OK, b"not json"))]);

    match run_blocking(get_user("123"), &transport) {
        Err(ApiError::Json(_)) => {}
        other => panic!("expected JSON error, got {other:?}"),
    }
}

#[test]
fn and_then_runs_two_requests() {
    let transport = MockTransport::new(vec![
        Ok(resp(StatusCode::OK, br#"{"id":"123","name":"Alice"}"#)),
        Ok(resp(StatusCode::OK, br#"[{"id":"order-1"}]"#)),
    ]);

    let output = run_blocking(get_user_with_orders("123"), &transport).unwrap();

    assert_eq!(output.user.name, "Alice");
    assert_eq!(
        output.orders,
        vec![Order {
            id: "order-1".into()
        }]
    );
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].uri().path(), "/users/123");
    assert_eq!(requests[1].uri().path(), "/users/123/orders");
}

#[test]
fn and_then_delegates_resume_after_completion_to_inner_flow() {
    let mut flow = done::<_, HttpFailure>(()).and_then(|()| request(req("/done")));

    match flow.resume(Resume::Start) {
        FlowState::Need(Effect::Http(actual)) => assert_eq!(actual.uri().path(), "/done"),
        other => panic!("expected Need(Http), got {other:?}"),
    }

    match flow.resume(Resume::EffectResult(EffectResult::Http(Ok(resp(
        StatusCode::OK,
        b"ok",
    ))))) {
        FlowState::Done(output) => assert_eq!(output.body(), &Bytes::from_static(b"ok")),
        other => panic!("expected Done, got {other:?}"),
    }

    match flow.resume(Resume::Start) {
        FlowState::Failed(HttpFailure::InvalidResume(message)) => {
            assert!(message.contains("after completion"));
        }
        other => panic!("expected InvalidResume, got {other:?}"),
    }
}

#[test]
fn map_err_converts_error() {
    let mut flow = fail::<(), _>("old").map_err(|err| format!("new: {err}"));

    match flow.resume(Resume::Start) {
        FlowState::Failed(error) => assert_eq!(error, "new: old"),
        other => panic!("expected mapped failure, got {other:?}"),
    }
}

#[test]
#[should_panic(expected = "OrElse resumed after completion")]
fn or_else_panics_when_resumed_after_successful_primary_flow() {
    let mut flow = request(req("/primary")).or_else(|_| request(req("/fallback")));

    match flow.resume(Resume::Start) {
        FlowState::Need(Effect::Http(actual)) => assert_eq!(actual.uri().path(), "/primary"),
        other => panic!("expected Need(Http), got {other:?}"),
    }

    match flow.resume(Resume::EffectResult(EffectResult::Http(Ok(resp(
        StatusCode::OK,
        b"ok",
    ))))) {
        FlowState::Done(output) => assert_eq!(output.body(), &Bytes::from_static(b"ok")),
        other => panic!("expected Done, got {other:?}"),
    }

    let _ = flow.resume(Resume::Start);
}

#[test]
fn or_else_delegates_resume_after_recovery_to_inner_flow() {
    let mut flow =
        fail::<HttpResponse, _>(HttpFailure::Timeout).or_else(|_| request(req("/fallback")));

    match flow.resume(Resume::Start) {
        FlowState::Need(Effect::Http(actual)) => assert_eq!(actual.uri().path(), "/fallback"),
        other => panic!("expected Need(Http), got {other:?}"),
    }

    match flow.resume(Resume::EffectResult(EffectResult::Http(Ok(resp(
        StatusCode::OK,
        b"fallback",
    ))))) {
        FlowState::Done(output) => assert_eq!(output.body(), &Bytes::from_static(b"fallback")),
        other => panic!("expected Done, got {other:?}"),
    }

    match flow.resume(Resume::Start) {
        FlowState::Failed(HttpFailure::InvalidResume(message)) => {
            assert!(message.contains("after completion"));
        }
        other => panic!("expected InvalidResume, got {other:?}"),
    }
}

#[test]
fn either_runs_left_and_right() {
    let mut left = either(true, done::<_, ()>("left"), done::<_, ()>("right"));
    let mut right = either(false, done::<_, ()>("left"), done::<_, ()>("right"));

    match left.resume(Resume::Start) {
        FlowState::Done(value) => assert_eq!(value, "left"),
        other => panic!("expected left done, got {other:?}"),
    }

    match right.resume(Resume::Start) {
        FlowState::Done(value) => assert_eq!(value, "right"),
        other => panic!("expected right done, got {other:?}"),
    }
}

#[test]
fn run_async_with_mock() {
    let transport = MockTransport::new(vec![Ok(resp(
        StatusCode::OK,
        br#"{"id":"123","name":"Alice"}"#,
    ))]);

    let user = block_on(run_async(get_user("123"), &transport)).unwrap();

    assert_eq!(user.name, "Alice");
    assert_eq!(transport.requests().len(), 1);
}

#[test]
fn driver_uses_effect_handler() {
    #[derive(Debug)]
    struct OneStepFlow {
        started: bool,
    }

    impl Flow for OneStepFlow {
        type Output = HttpResponse;
        type Error = HttpFailure;

        fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error> {
            if self.started {
                match input {
                    Resume::EffectResult(EffectResult::Http(Ok(resp))) => FlowState::Done(resp),
                    _ => FlowState::Failed(HttpFailure::InvalidResume("unexpected".into())),
                }
            } else {
                self.started = true;
                assert!(matches!(input, Resume::Start));
                FlowState::Need(Effect::Http(req("/via-handler")))
            }
        }
    }

    let transport = MockTransport::new(vec![Ok(resp(StatusCode::OK, b"handled"))]);
    let response = run_blocking(OneStepFlow { started: false }, &transport).unwrap();

    assert_eq!(response.body(), &Bytes::from_static(b"handled"));
    assert_eq!(transport.requests()[0].uri().path(), "/via-handler");
}
