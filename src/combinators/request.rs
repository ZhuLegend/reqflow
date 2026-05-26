use crate::core::{Effect, EffectResult, Flow, FlowState, HttpRequest, HttpResponse, Resume};
use crate::error::HttpFailure;

/// Flow that yields a single HTTP request effect.
#[derive(Debug)]
pub struct RequestFlow {
    req: Option<HttpRequest>,
    state: RequestState,
}

/// Flow that lazily builds and yields a single HTTP request effect.
#[derive(Debug)]
pub struct RequestWithFlow<F> {
    make_request: Option<F>,
    state: RequestState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestState {
    Start,
    Waiting,
    Done,
}

/// Creates a flow for a pre-built HTTP request.
///
/// ```
/// use bytes::Bytes;
/// use reqflow::{request, run_blocking};
/// use reqflow::mock::MockTransport;
///
/// let req = http::Request::builder()
///     .method(http::Method::GET)
///     .uri("/users/123")
///     .body(Bytes::new())
///     .unwrap();
///
/// let response = http::Response::builder()
///     .status(http::StatusCode::OK)
///     .body(Bytes::from_static(b"ok"))
///     .unwrap();
///
/// let output = run_blocking(request(req), &MockTransport::new(vec![Ok(response)]))?;
///
/// assert_eq!(output.body(), &Bytes::from_static(b"ok"));
/// # Ok::<(), reqflow::HttpFailure>(())
/// ```
pub fn request(req: HttpRequest) -> RequestFlow {
    RequestFlow {
        req: Some(req),
        state: RequestState::Start,
    }
}

/// Creates a flow that builds its HTTP request when first resumed.
///
/// ```
/// use bytes::Bytes;
/// use reqflow::{request_with, run_blocking};
/// use reqflow::mock::MockTransport;
///
/// let flow = request_with(|| {
///     http::Request::builder()
///         .method(http::Method::GET)
///         .uri("/dynamic")
///         .body(Bytes::new())
///         .unwrap()
/// });
///
/// let response = http::Response::builder()
///     .status(http::StatusCode::OK)
///     .body(Bytes::new())
///     .unwrap();
///
/// run_blocking(flow, &MockTransport::new(vec![Ok(response)]))?;
/// # Ok::<(), reqflow::HttpFailure>(())
/// ```
pub fn request_with<F>(f: F) -> RequestWithFlow<F>
where
    F: FnOnce() -> HttpRequest,
{
    RequestWithFlow {
        make_request: Some(f),
        state: RequestState::Start,
    }
}

impl Flow for RequestFlow {
    type Output = HttpResponse;
    type Error = HttpFailure;

    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error> {
        match self.state {
            RequestState::Start => match input {
                Resume::Start => {
                    self.state = RequestState::Waiting;
                    let req = self.req.take().expect("RequestFlow request already taken");
                    FlowState::Need(Effect::Http(req))
                }
                Resume::EffectResult(_) => FlowState::Failed(HttpFailure::InvalidResume(
                    "RequestFlow expected Start, got effect result".into(),
                )),
            },
            RequestState::Waiting => {
                self.state = RequestState::Done;
                match input {
                    Resume::EffectResult(EffectResult::Http(Ok(resp))) => FlowState::Done(resp),
                    Resume::EffectResult(EffectResult::Http(Err(err))) => FlowState::Failed(err),
                    Resume::Start => FlowState::Failed(HttpFailure::InvalidResume(
                        "RequestFlow expected HTTP effect result, got Start".into(),
                    )),
                }
            }
            RequestState::Done => FlowState::Failed(HttpFailure::InvalidResume(
                "RequestFlow resumed after completion".into(),
            )),
        }
    }
}

impl<F> Flow for RequestWithFlow<F>
where
    F: FnOnce() -> HttpRequest,
{
    type Output = HttpResponse;
    type Error = HttpFailure;

    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error> {
        match self.state {
            RequestState::Start => match input {
                Resume::Start => {
                    self.state = RequestState::Waiting;
                    let make_request = self
                        .make_request
                        .take()
                        .expect("RequestWithFlow closure already used");
                    FlowState::Need(Effect::Http(make_request()))
                }
                Resume::EffectResult(_) => FlowState::Failed(HttpFailure::InvalidResume(
                    "RequestWithFlow expected Start, got effect result".into(),
                )),
            },
            RequestState::Waiting => {
                self.state = RequestState::Done;
                match input {
                    Resume::EffectResult(EffectResult::Http(Ok(resp))) => FlowState::Done(resp),
                    Resume::EffectResult(EffectResult::Http(Err(err))) => FlowState::Failed(err),
                    Resume::Start => FlowState::Failed(HttpFailure::InvalidResume(
                        "RequestWithFlow expected HTTP effect result, got Start".into(),
                    )),
                }
            }
            RequestState::Done => FlowState::Failed(HttpFailure::InvalidResume(
                "RequestWithFlow resumed after completion".into(),
            )),
        }
    }
}
