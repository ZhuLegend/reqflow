# Adapters

[English](ADAPTERS.md)

adapter 负责把 reqflow 的 `HttpRequest` / `HttpResponse` 和具体 HTTP client 连接起来。

## reqwest

启用方式：

```toml
[dependencies]
reqflow = { version = "0.1", features = ["reqwest"] }
```

`ReqwestTransport` 用于 `run_async`：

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

`ReqwestTransport` 会把 reqwest timeout error 映射为 `HttpFailure::Timeout`；其他
reqwest error 会包装为 `HttpFailure::Transport`。

## ureq

启用方式：

```toml
[dependencies]
reqflow = { version = "0.1", features = ["ureq"] }
```

`UreqTransport` 用于 `run_blocking`：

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

`UreqTransport` 会关闭 ureq 默认的 `http_status_as_error` 行为。这是有意设计：
status code 属于 API 层错误处理，不属于 transport failure。

## URI 解析

两个 adapter 使用相同 URI 规则：

- absolute URI：直接使用
- relative URI 且配置了 `base_url`：用 `url::Url::join` 解析
- relative URI 但没有 `base_url`：返回 `HttpFailure::InvalidRequest`

示例：

```text
https://api.example.com/users/123  -> absolute，接受
/users/123                         -> 需要 base_url
users/123                          -> 相对 base_url 解析
```

使用 path-relative API route 时，建议 base URL 以斜杠结尾：

```rust
let base_url: url::Url = "https://api.example.com/".parse().unwrap();
```

## Body 模型

adapter 会把完整 response body 收集为 `bytes::Bytes`。

request body 也是 `bytes::Bytes`。当前版本有意不支持 streaming upload 和
streaming response body。
