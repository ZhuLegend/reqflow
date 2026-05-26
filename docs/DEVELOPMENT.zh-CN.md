# 开发

[English](DEVELOPMENT.md)

本 crate 在开发和 CI 中使用 stable Rust 工具链进行格式化、lint、测试和发布 dry-run。

## 必要检查

运行：

```bash
cargo fmt --check
cargo test
cargo test --all-features
cargo clippy --all-targets -- -D warnings
cargo clippy --all-features --all-targets -- -D warnings
cargo publish --dry-run --all-features --registry crates-io
```

`cargo test` 和 `cargo test --all-features` 也会运行 doctest 和 examples。

## Lint 策略

crate 启用了：

- `unsafe_code = "forbid"`
- `missing_docs = "warn"`
- `clippy::all`
- `clippy::pedantic`

局部 `allow` 应当尽量收窄。如果 lint 和设计目标冲突，应说明这是有意的 API 选择。

当前例子：

- `FlowState::Need(Effect)` 有意保持公开 API 直接，不为了满足
  `large_enum_variant` 把 effect box 起来。
- async transport trait 有意返回 `impl Future`，当前不承诺 object safety。

## 依赖策略

core 依赖应保持小：

- `bytes`
- `http`

具体 HTTP client 应放在 feature flag 后。`thiserror` 这类 error derive crate 对示例和
下游 API crate 很有用，但 reqflow 的 core error 类型手写实现，以避免正常依赖图中引入
proc-macro 依赖。

## 测试策略

core 测试不应依赖网络访问。

flow 和 driver 测试使用 `MockTransport`。adapter 测试应优先覆盖不需要外部服务的转换和
校验路径。需要真实网络的 integration test 可以后续通过显式 ignored test 或单独 feature
加入。

CI 会同时运行 default-feature 和 all-feature 的 test/clippy job。examples 应保持在对应
feature 组合下可编译；需要 optional feature 的 example 必须在 `Cargo.toml` 中声明
`required-features`。
