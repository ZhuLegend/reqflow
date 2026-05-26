# 架构

[English](ARCHITECTURE.md)

reqflow 是面向 HTTP API 调用的 Sans-IO 风格工作流层。

core crate 不发送网络请求。flow 只描述自己下一步需要的 effect，driver 再请外部
handler 执行这个 effect。

```text
Flow::resume(Resume)
  -> FlowState::Need(Effect)
  -> driver 调用 EffectHandler
  -> Resume::EffectResult(...)
  -> Flow::resume(...)
```

## 核心类型

`Flow` 是可恢复状态机：

```rust
pub trait Flow {
    type Output;
    type Error;

    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error>;
}
```

第一次 resume 输入是 `Resume::Start`。当 flow 返回
`FlowState::Need(effect)` 时，driver 解释这个 effect，然后用
`Resume::EffectResult(result)` 恢复 flow。

当前 effect 模型只有一种 effect：

```rust
Effect::Http(HttpRequest)
```

其中：

```rust
pub type HttpRequest = http::Request<bytes::Bytes>;
pub type HttpResponse = http::Response<bytes::Bytes>;
```

直接使用 `http` crate 类型，可以让 reqflow 和 Rust HTTP 生态保持一致，也避免维护
另一套 request/response 模型。

## 错误分层

`HttpFailure` 表示 transport 错误和内置 flow 协议错误：

- timeout
- cancellation
- invalid request
- invalid resume input
- 底层 transport error

HTTP status code 不是 `HttpFailure`。transport 应该对 4xx 和 5xx 返回
`HttpResponse`，由 API flow 自己判断这个 status 是否可接受。

API 特有错误应当定义在 API crate 中。典型 API error 会包装 `HttpFailure`，并增加
parse/status/protocol 等错误变体。

## Driver 和 Handler

driver 把 flow 连接到 effect handler：

- `run_blocking(flow, handler)`
- `run_async(flow, handler).await`
- `run_blocking_observed(flow, handler, observer)`
- `run_async_observed(flow, handler, observer).await`

driver 不直接依赖 HTTP transport，而是依赖：

- `BlockingEffectHandler`
- `AsyncEffectHandler`

每个 `BlockingTransport` 都会自动成为 `BlockingEffectHandler`。
每个 `AsyncTransport + Sync` 都会自动成为 `AsyncEffectHandler`。

这让当前 HTTP-only 版本保持简单，同时为未来加入非 HTTP effect 留出路径。

observed driver 会在处理 effect 前后调用 `FlowObserver::before_effect` 和
`FlowObserver::after_effect`。observer 只观察 effect 层，因此不需要给 flow
output 或 error 增加 `Debug` 等约束，也可以由调用方接到 logging、tracing、
metrics 或测试断言。

## Retry

`Retry` 通过 factory 为每次 attempt 创建新的 flow。它不要求 `Flow: Clone`，
因为 flow 是状态机，clone 一个已经部分 resume 的 flow 并不能可靠表达“从头开始”。

```rust
Retry::new(|| request(build_request()).bytes())
    .attempts(3)
    .when(should_retry);
```

`attempts` 表示最大执行次数，不是额外 retry 次数。backoff 暂时不内置到 core
retry 中，因为当前 effect 模型只有 HTTP；调用方可以在 factory 或外层 runtime
里处理等待策略。

## Resume 协议

内置 request flow 会严格校验 resume 输入：

- start 状态期望 `Resume::Start`
- waiting 状态期望 `Resume::EffectResult(EffectResult::Http(...))`
- completed 状态返回 `HttpFailure::InvalidResume`

本 crate 提供的 driver 会遵守这个协议。严格校验可以帮助发现错误的自定义 driver、
replay engine 或跨语言 binding。

`FlowState::Done` 和 `FlowState::Failed` 都是终态。flow 完成后再次调用
`Flow::resume` 属于调用方协议错误，语义类似已完成的 `Future` 再次 `poll`：
内置 flow 不承诺统一稳定的完成后行为，可能返回协议错误，也可能 panic。`run_blocking`
和 `run_async` 不会在终态后再次 resume。

## 非目标

当前版本不支持：

- streaming response body
- streaming request body
- 并发 `NeedMany`
- 创建 runtime
- core 依赖 tokio
- proc macro
- Python binding

这些能力后续可以在不改变 flow/effect/driver 基本模型的前提下继续加入。
