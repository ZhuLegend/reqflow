# reqflow

[中文](README.zh-CN.md)

reqflow lets you describe HTTP API calls as resumable effect flows, then execute
the same flow with any blocking, async, mock, or foreign HTTP client.

reqflow is a Sans-IO style, effect-based HTTP flow library: API logic
describes request/response workflows without performing I/O directly, while
drivers and transports perform the actual I/O.

## Status

This crate is early-stage. The core API is intentionally small:

- `Flow` is a resumable state machine.
- `Effect` currently contains only `Effect::Http`.
- `HttpRequest` is `http::Request<bytes::Bytes>`.
- `HttpResponse` is `http::Response<bytes::Bytes>`.
- Request and response bodies are fully buffered; streaming is not supported.

## Features

| Feature | Default | Description |
| --- | --- | --- |
| `json` | no | Enables the `FlowExt::json` response helper and optional `serde` / `serde_json` dependencies. |
| `reqwest` | no | Enables `ReqwestTransport`, an async `reqwest::Client` adapter. |
| `ureq` | no | Enables `UreqTransport`, a blocking `ureq::Agent` adapter. |

## Minimal Example

```rust
use reqflow::{request, run_blocking, Flow, FlowExt, HttpRequest, ResponseError};

#[derive(Debug, serde::Deserialize)]
struct User {
    id: String,
    name: String,
}

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("response error: {0}")]
    Response(#[from] ResponseError),
}

fn build_get_user_request(id: &str) -> HttpRequest {
    reqflow::get(format!("/users/{id}")).empty().unwrap()
}

fn get_user(id: String) -> impl Flow<Output = User, Error = ApiError> {
    request(build_get_user_request(&id))
        .json::<User>()
        .map_err(ApiError::from)
}

let response = http::Response::builder()
    .status(http::StatusCode::OK)
    .body(bytes::Bytes::from_static(br#"{"id":"123","name":"Alice"}"#))
    .unwrap();

let transport = reqflow::mock::MockTransport::new(vec![Ok(response)]);
let user = run_blocking(get_user("123".into()), &transport)?;

assert_eq!(user.name, "Alice");
assert_eq!(transport.requests()[0].uri().path(), "/users/123");
# Ok::<(), ApiError>(())
```

## Helpers

Request builders create ordinary `HttpRequest` values:

```rust
let req = reqflow::post("/users")
    .header(http::header::ACCEPT, "application/json")
    .body(bytes::Bytes::from_static(b"body"))?;
# Ok::<(), http::Error>(())
```

Retry uses a factory so each attempt starts from a fresh flow:

```rust
# use reqflow::{FlowExt, HttpFailure, ResponseError, request, retry};
let flow = retry(|| request(reqflow::get("/users/123").empty().unwrap()).bytes())
    .attempts(3)
    .when(|err: &ResponseError| matches!(err, ResponseError::Http(HttpFailure::Timeout)));
# let _ = flow;
```

Use `run_blocking_observed` or `run_async_observed` with `FlowObserver` to
record effect-level events without depending on a logging or tracing crate.

## Design Notes

- Core flows do not execute real I/O inside `Flow::resume`.
- Drivers connect `Flow` to `BlockingEffectHandler` or `AsyncEffectHandler`.
- `BlockingTransport` and `AsyncTransport` automatically become effect handlers
  through blanket implementations.
- The async traits use `impl Future` and are intended for generic use. They are
  not currently guaranteed to be object-safe as `dyn AsyncTransport` or
  `dyn AsyncEffectHandler`.
- Feature-gated adapters live under `adapters::reqwest` and `adapters::ureq`,
  with root re-exports as `ReqwestTransport` and `UreqTransport` when enabled.

## Adapters

`ReqwestTransport` implements `AsyncTransport` and is intended for `run_async`.
`UreqTransport` implements `BlockingTransport` and is intended for
`run_blocking`.

Both adapters accept absolute request URIs directly. Relative URIs such as
`/users/123` require a configured base URL:

```rust
# #[cfg(feature = "reqwest")]
# {
let transport = reqflow::ReqwestTransport::with_base_url(
    reqwest::Client::new(),
    "https://api.example.com/".parse().unwrap(),
);
# let _ = transport;
# }
```

HTTP status codes are returned as `HttpResponse` values. A 404 or 500 response
is not treated as `HttpFailure`; API flows should map status codes to their own
business error type.
`FlowExt::bytes()`, `FlowExt::text()`, and `FlowExt::json()` with the `json`
feature require a 2xx status by default. Non-2xx responses become
`ResponseError::Status`.

## More Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Adapters](docs/ADAPTERS.md)
- [Development](docs/DEVELOPMENT.md)
