//! JSON response decoding with the `json` feature enabled.

use reqflow::mock::MockTransport;
use reqflow::{Flow, FlowExt, ResponseError, request, run_blocking};

#[derive(Debug, serde::Deserialize, PartialEq, Eq)]
struct User {
    id: String,
    name: String,
}

fn get_user(id: &str) -> impl Flow<Output = User, Error = ResponseError> {
    request(reqflow::get(format!("/users/{id}")).empty().unwrap()).json::<User>()
}

fn main() -> Result<(), ResponseError> {
    let response = http::Response::builder()
        .status(http::StatusCode::OK)
        .body(bytes::Bytes::from_static(br#"{"id":"123","name":"Alice"}"#))
        .unwrap();
    let transport = MockTransport::new(vec![Ok(response)]);

    let user = run_blocking(get_user("123"), &transport)?;

    assert_eq!(
        user,
        User {
            id: "123".into(),
            name: "Alice".into()
        }
    );
    Ok(())
}
