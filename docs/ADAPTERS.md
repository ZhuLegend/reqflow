# Adapters

[中文](ADAPTERS.zh-CN.md)

Adapters bridge reqflow's `HttpRequest` / `HttpResponse` values to concrete HTTP
clients.

## reqwest

Enable with:

```toml
[dependencies]
reqflow = { version = "0.1", features = ["reqwest"] }
```

Use `ReqwestTransport` with `run_async`:

```rust
# #[cfg(feature = "reqwest")]
# async fn example(flow: impl reqflow::Flow<Output = (), Error = reqflow::HttpFailure>) -> Result<(), reqflow::HttpFailure> {
let transport = reqflow::ReqwestTransport::with_base_url(
    reqwest::Client::new(),
    "https://api.example.com/".parse().unwrap(),
);

reqflow::run_async(flow, &transport).await?;
# Ok(())
# }
```

`ReqwestTransport` maps reqwest timeout errors to `HttpFailure::Timeout`; other
reqwest errors are wrapped as `HttpFailure::Transport`.

## ureq

Enable with:

```toml
[dependencies]
reqflow = { version = "0.1", features = ["ureq"] }
```

Use `UreqTransport` with `run_blocking`:

```rust
# #[cfg(feature = "ureq")]
# fn example(flow: impl reqflow::Flow<Output = (), Error = reqflow::HttpFailure>) -> Result<(), reqflow::HttpFailure> {
let transport = reqflow::UreqTransport::with_base_url(
    ureq::Agent::new_with_defaults(),
    "https://api.example.com/".parse().unwrap(),
);

reqflow::run_blocking(flow, &transport)?;
# Ok(())
# }
```

`UreqTransport` disables ureq's default `http_status_as_error` behavior. This is
intentional: status codes belong to API-level error handling, not transport
failure handling.

## URI Resolution

Both adapters use the same URI rules:

- absolute URI: used directly
- relative URI with `base_url`: resolved with `url::Url::join`
- relative URI without `base_url`: `HttpFailure::InvalidRequest`

Examples:

```text
https://api.example.com/users/123  -> absolute, accepted
/users/123                         -> requires base_url
users/123                          -> resolved relative to base_url
```

Prefer a trailing slash in the base URL when using path-relative API routes:

```rust
let base_url: url::Url = "https://api.example.com/".parse().unwrap();
```

## Body Model

Adapters collect the full response body into `bytes::Bytes`.

Request bodies are also `bytes::Bytes`. Streaming upload and streaming response
bodies are intentionally out of scope for the current version.
