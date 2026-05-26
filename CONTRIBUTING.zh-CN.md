# 贡献指南

[English](CONTRIBUTING.md)

reqflow 当前有意保持小而清晰。贡献应当继续维护核心边界：API flow 逻辑与具体
I/O 实现解耦。

提交修改前，请运行：

```bash
cargo +nightly fmt --check
cargo +nightly clippy --all-targets --all-features -- -D warnings
cargo +nightly test --all-features
```

设计背景请参考：

- [架构](docs/ARCHITECTURE.zh-CN.md)
- [Adapters](docs/ADAPTERS.zh-CN.md)
- [开发](docs/DEVELOPMENT.zh-CN.md)
