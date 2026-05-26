# Development

[中文](DEVELOPMENT.zh-CN.md)

This crate uses the stable Rust toolchain for formatting, linting, tests, and
publish dry-runs during development and CI.

## Required Checks

Run:

```bash
cargo fmt --check
cargo test
cargo test --all-features
cargo clippy --all-targets -- -D warnings
cargo clippy --all-features --all-targets -- -D warnings
cargo publish --dry-run --all-features --registry crates-io
```

`cargo test` and `cargo test --all-features` also run doctests and examples.

## Lint Policy

The crate enables:

- `unsafe_code = "forbid"`
- `missing_docs = "warn"`
- `clippy::all`
- `clippy::pedantic`

Local `allow` attributes should be narrow and explain intentional API choices
when the lint conflicts with the design.

Current examples:

- `FlowState::Need(Effect)` intentionally keeps the public API direct instead
  of boxing the effect to satisfy `large_enum_variant`.
- async transport traits intentionally return `impl Future` and do not promise
  object safety.

## Dependency Policy

Core dependencies should stay small:

- `bytes`
- `http`

Concrete HTTP clients belong behind feature flags. Error derive crates such as
`thiserror` are useful for examples and downstream API crates, but reqflow's
core error types are implemented manually to avoid a proc-macro dependency in
the normal dependency graph.

## Testing Strategy

Core tests should not require network access.

Use `MockTransport` for flow and driver tests. Adapter tests should cover
conversion and validation paths that do not require external services. Networked
integration tests can be added later behind an explicit ignored test or separate
feature.

CI runs both default-feature and all-feature test/clippy jobs. Keep examples
compilable under those feature sets; examples that require optional features
must declare `required-features` in `Cargo.toml`.
