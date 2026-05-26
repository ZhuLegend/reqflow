#![allow(missing_docs)]

use bytes::Bytes;
use http::StatusCode;
use reqflow::mock::MockTransport;
use reqflow::{FlowExt, ResponseError, request, run_blocking};

fn req(path: &str) -> reqflow::HttpRequest {
    http::Request::builder()
        .method(http::Method::GET)
        .uri(path)
        .body(Bytes::new())
        .unwrap()
}

#[test]
fn bytes_returns_successful_response_body() {
    let transport = MockTransport::new(vec![Ok(MockTransport::response(StatusCode::OK, "ok"))]);

    let body = run_blocking(request(req("/bytes")).bytes(), &transport).unwrap();

    assert_eq!(body, Bytes::from_static(b"ok"));
    transport.assert_request_count(1);
    transport.assert_no_remaining_responses();
}

#[test]
fn text_decodes_successful_response_body() {
    let transport = MockTransport::new(vec![Ok(MockTransport::response(StatusCode::OK, "hello"))]);

    let body = run_blocking(request(req("/text")).text(), &transport).unwrap();

    assert_eq!(body, "hello");
}

#[test]
fn status_ok_preserves_response_on_success() {
    let transport = MockTransport::new(vec![Ok(MockTransport::empty_response(
        StatusCode::NO_CONTENT,
    ))]);

    let response = run_blocking(request(req("/status")).status_ok(), &transport).unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[test]
fn response_helpers_reject_non_success_status() {
    let transport = MockTransport::new(vec![Ok(MockTransport::response(
        StatusCode::NOT_FOUND,
        "missing",
    ))]);

    match run_blocking(request(req("/missing")).bytes(), &transport) {
        Err(ResponseError::Status { status, body }) => {
            assert_eq!(status, StatusCode::NOT_FOUND);
            assert_eq!(body, Bytes::from_static(b"missing"));
        }
        other => panic!("expected status error, got {other:?}"),
    }
}

#[test]
fn text_rejects_invalid_utf8() {
    let transport = MockTransport::new(vec![Ok(MockTransport::response(
        StatusCode::OK,
        Bytes::from_static(&[0xff]),
    ))]);

    match run_blocking(request(req("/invalid-utf8")).text(), &transport) {
        Err(ResponseError::Utf8(_)) => {}
        other => panic!("expected UTF-8 error, got {other:?}"),
    }
}

#[cfg(feature = "json")]
#[test]
fn json_decodes_successful_response_body() {
    #[derive(Debug, serde::Deserialize, PartialEq, Eq)]
    struct User {
        id: String,
    }

    let transport = MockTransport::new(vec![Ok(MockTransport::response(
        StatusCode::OK,
        br#"{"id":"123"}"#.as_slice(),
    ))]);

    let user = run_blocking(request(req("/json")).json::<User>(), &transport).unwrap();

    assert_eq!(user, User { id: "123".into() });
}

#[cfg(feature = "json")]
#[test]
fn json_rejects_invalid_body() {
    let transport = MockTransport::new(vec![Ok(MockTransport::response(StatusCode::OK, "nope"))]);

    match run_blocking(
        request(req("/json")).json::<serde_json::Value>(),
        &transport,
    ) {
        Err(ResponseError::Json(_)) => {}
        other => panic!("expected JSON error, got {other:?}"),
    }
}

#[test]
fn mock_transport_can_take_recorded_requests() {
    let transport = MockTransport::new(vec![Ok(MockTransport::response(StatusCode::OK, "ok"))]);

    let _ = run_blocking(request(req("/recorded")).bytes(), &transport).unwrap();

    assert_eq!(transport.last_request().unwrap().uri().path(), "/recorded");
    let requests = transport.take_requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].uri().path(), "/recorded");
    transport.assert_request_count(0);
}
