# reqflow

[English](README.md)

reqflow 允许你把 HTTP API 调用描述为可恢复的 effect flow，然后用任意同步、
异步、mock 或跨语言 HTTP client 执行同一份 flow。

reqflow 是一个 Sans-IO 风格的 effect-based HTTP flow 库：API 逻辑只描述
request/response 工作流，不直接执行 I/O；具体 I/O 由外部 driver 和 transport
解释。

## 状态

这个 crate 仍处于早期阶段。当前核心 API 有意保持较小：

- `Flow` 是可恢复状态机。
- `Effect` 当前只有 `Effect::Http`。
- `HttpRequest` 是 `http::Request<bytes::Bytes>`。
- `HttpResponse` 是 `http::Response<bytes::Bytes>`。
- request 和 response body 都是完整缓冲模型；当前不支持 streaming。

## Features

| Feature | 默认启用 | 说明 |
| --- | --- | --- |
| `json` | 否 | 启用 `FlowExt::json` response helper 及可选的 `serde` / `serde_json` 依赖。 |
| `reqwest` | 否 | 启用 `ReqwestTransport`，即 async `reqwest::Client` adapter。 |
| `ureq` | 否 | 启用 `UreqTransport`，即 blocking `ureq::Agent` adapter。 |

## 最小示例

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

request builder 会创建普通的 `HttpRequest`：

```rust
let req = reqflow::post("/users")
    .header(http::header::ACCEPT, "application/json")
    .body(bytes::Bytes::from_static(b"body"))?;
# Ok::<(), http::Error>(())
```

retry 使用 factory，因此每次 attempt 都会从新的 flow 开始：

```rust
# use reqflow::{FlowExt, HttpFailure, ResponseError, request, retry};
let flow = retry(|| request(reqflow::get("/users/123").empty().unwrap()).bytes())
    .attempts(3)
    .when(|err: &ResponseError| matches!(err, ResponseError::Http(HttpFailure::Timeout)));
# let _ = flow;
```

可以用 `run_blocking_observed` 或 `run_async_observed` 搭配 `FlowObserver`
记录 effect 级别事件，不需要绑定到特定 logging 或 tracing crate。

## 设计说明

- core flow 不会在 `Flow::resume` 内执行真实 I/O。
- driver 负责把 `Flow` 连接到 `BlockingEffectHandler` 或 `AsyncEffectHandler`。
- `BlockingTransport` 和 `AsyncTransport` 会通过 blanket implementation 自动成为 effect handler。
- async trait 当前使用 `impl Future`，面向泛型使用；目前不承诺能作为
  `dyn AsyncTransport` 或 `dyn AsyncEffectHandler` 使用。
- feature-gated adapter 位于 `adapters::reqwest` 和 `adapters::ureq`，启用后会在
  crate root re-export 为 `ReqwestTransport` 和 `UreqTransport`。

## Adapters

`ReqwestTransport` 实现 `AsyncTransport`，用于 `run_async`。
`UreqTransport` 实现 `BlockingTransport`，用于 `run_blocking`。

两个 adapter 都可以直接接受绝对 URI。相对 URI，例如 `/users/123`，需要配置
base URL：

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

HTTP status code 会作为 `HttpResponse` 返回。404 或 500 不会被视为
`HttpFailure`；API flow 应该把 status code 映射到自己的业务错误类型。
`FlowExt::bytes()`、`FlowExt::text()` 和启用 `json` feature 后的 `FlowExt::json()`
会默认要求 2xx status，非 2xx 会返回 `ResponseError::Status`。

## 更多文档

- [架构](docs/ARCHITECTURE.zh-CN.md)
- [Adapters](docs/ADAPTERS.zh-CN.md)
- [开发](docs/DEVELOPMENT.zh-CN.md)
