#![allow(missing_docs)]

use std::cell::Cell;

use bytes::Bytes;
use http::StatusCode;
use reqflow::mock::MockTransport;
use reqflow::{
    Effect, EffectResult, FlowExt, FlowObserver, HttpFailure, Retry, get, post, request, retry,
    run_blocking, run_blocking_observed,
};

fn response(status: StatusCode, body: &'static str) -> reqflow::HttpResponse {
    MockTransport::response(status, body)
}

#[test]
fn retry_rebuilds_flow_until_success() {
    let attempts = Cell::new(0);
    let transport = MockTransport::new(vec![
        Err(HttpFailure::Timeout),
        Ok(response(StatusCode::OK, "ok")),
    ]);

    let flow = Retry::new(|| {
        attempts.set(attempts.get() + 1);
        request(get("/retry").empty().unwrap()).bytes()
    })
    .attempts(3)
    .when(|err: &reqflow::ResponseError| {
        matches!(err, reqflow::ResponseError::Http(HttpFailure::Timeout))
    });

    let body = run_blocking(flow, &transport).unwrap();

    assert_eq!(body, Bytes::from_static(b"ok"));
    assert_eq!(attempts.get(), 2);
    transport.assert_request_count(2);
}

#[test]
fn retry_stops_when_predicate_rejects_error() {
    let attempts = Cell::new(0);
    let transport = MockTransport::new(vec![
        Ok(response(StatusCode::INTERNAL_SERVER_ERROR, "server error")),
        Ok(response(StatusCode::OK, "ok")),
    ]);

    let flow = retry(|| {
        attempts.set(attempts.get() + 1);
        request(get("/no-retry").empty().unwrap()).bytes()
    })
    .attempts(3)
    .when(|err: &reqflow::ResponseError| {
        matches!(err, reqflow::ResponseError::Http(HttpFailure::Timeout))
    });

    match run_blocking(flow, &transport) {
        Err(reqflow::ResponseError::Status { status, body }) => {
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(body, Bytes::from_static(b"server error"));
        }
        other => panic!("expected status error, got {other:?}"),
    }

    assert_eq!(attempts.get(), 1);
    assert_eq!(transport.remaining_responses(), 1);
}

#[test]
fn request_builder_builds_empty_and_body_requests() {
    let req = get("/users/123")
        .header(http::header::ACCEPT, "text/plain")
        .empty()
        .unwrap();

    assert_eq!(req.method(), http::Method::GET);
    assert_eq!(req.uri().path(), "/users/123");
    assert_eq!(req.headers()[http::header::ACCEPT], "text/plain");
    assert!(req.body().is_empty());

    let req = post("/users").body("Alice").unwrap();

    assert_eq!(req.method(), http::Method::POST);
    assert_eq!(req.body(), &Bytes::from_static(b"Alice"));
}

#[cfg(feature = "json")]
#[test]
fn request_builder_builds_json_requests() {
    #[derive(serde::Serialize)]
    struct Payload {
        name: &'static str,
    }

    let req = post("/users").json(&Payload { name: "Alice" }).unwrap();

    assert_eq!(req.method(), http::Method::POST);
    assert_eq!(
        req.headers()[http::header::CONTENT_TYPE],
        "application/json"
    );
    assert_eq!(req.body(), &Bytes::from_static(br#"{"name":"Alice"}"#));
}

#[derive(Default)]
struct RecordingObserver {
    events: Vec<&'static str>,
}

impl FlowObserver for RecordingObserver {
    fn before_effect(&mut self, effect: &Effect) {
        match effect {
            Effect::Http(_) => self.events.push("before:http"),
        }
    }

    fn after_effect(&mut self, result: &EffectResult) {
        match result {
            EffectResult::Http(Ok(_)) => self.events.push("after:http:ok"),
            EffectResult::Http(Err(_)) => self.events.push("after:http:err"),
        }
    }
}

#[test]
fn observed_driver_reports_effect_events() {
    let transport = MockTransport::new(vec![Ok(response(StatusCode::OK, "ok"))]);
    let mut observer = RecordingObserver::default();

    let body = run_blocking_observed(
        request(get("/observed").empty().unwrap()).bytes(),
        &transport,
        &mut observer,
    )
    .unwrap();

    assert_eq!(body, Bytes::from_static(b"ok"));
    assert_eq!(observer.events, ["before:http", "after:http:ok"]);
}
