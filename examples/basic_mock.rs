//! Minimal blocking flow executed with `MockTransport`.

use reqflow::mock::MockTransport;
use reqflow::{Flow, FlowExt, ResponseError, request, run_blocking};

fn health_check() -> impl Flow<Output = String, Error = ResponseError> {
    request(reqflow::get("/health").empty().unwrap()).text()
}

fn main() -> Result<(), ResponseError> {
    let response = http::Response::builder()
        .status(http::StatusCode::OK)
        .body(bytes::Bytes::from_static(b"ok"))
        .unwrap();
    let transport = MockTransport::new(vec![Ok(response)]);

    let output = run_blocking(health_check(), &transport)?;

    assert_eq!(output, "ok");
    assert_eq!(transport.requests()[0].uri().path(), "/health");
    Ok(())
}
