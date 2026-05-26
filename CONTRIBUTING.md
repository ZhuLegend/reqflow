# Contributing

[中文](CONTRIBUTING.zh-CN.md)

reqflow is currently small by design. Contributions should preserve the core
separation between API flow logic and concrete I/O.

Before opening a change, run:

```bash
cargo +nightly fmt --check
cargo +nightly clippy --all-targets --all-features -- -D warnings
cargo +nightly test --all-features
```

For design background, see:

- [Architecture](docs/ARCHITECTURE.md)
- [Adapters](docs/ADAPTERS.md)
- [Development](docs/DEVELOPMENT.md)
