//! Runtime-free, effect-based HTTP request flows.
//!
//! reqflow lets API libraries describe request/response workflows as resumable
//! flows. The flow itself does not perform I/O. Instead, it yields effects, and
//! a driver interprets those effects with a concrete blocking, async, mock, or
//! foreign HTTP client.
//!
//! This is useful when you want the request workflow for an API client to be
//! deterministic, testable, and independent from a particular HTTP runtime.
//!
//! # Quick start
//!
//! ```
//! use reqflow::{Flow, FlowExt, ResponseError, request, run_blocking};
//! use reqflow::mock::MockTransport;
//!
//! fn health() -> impl Flow<Output = String, Error = ResponseError> {
//!     request(reqflow::get("/health").empty().unwrap()).text()
//! }
//!
//! let response = http::Response::builder()
//!     .status(http::StatusCode::OK)
//!     .body(bytes::Bytes::from_static(b"ok"))
//!     .unwrap();
//! let transport = MockTransport::new(vec![Ok(response)]);
//!
//! let output = run_blocking(health(), &transport)?;
//!
//! assert_eq!(output, "ok");
//! assert_eq!(transport.requests()[0].uri().path(), "/health");
//! # Ok::<(), ResponseError>(())
//! ```
//!
//! # JSON responses
//!
//! Enable the `json` feature to decode successful responses into serde types
//! with [`FlowExt::json`].
//!
//! ```toml
//! [dependencies]
//! reqflow = { version = "0.1", features = ["json"] }
//! ```
//!
//! # Retry
//!
//! [`Retry`] uses a factory closure so every attempt starts from a fresh flow.
//! It does not require [`Flow`] to implement [`Clone`].
//!
//! ```
//! use reqflow::{FlowExt, HttpFailure, ResponseError, request, retry};
//!
//! let flow = retry(|| request(reqflow::get("/users/123").empty().unwrap()).bytes())
//!     .attempts(3)
//!     .when(|err: &ResponseError| matches!(err, ResponseError::Http(HttpFailure::Timeout)));
//! # let _ = flow;
//! ```
//!
//! # Observability
//!
//! [`run_blocking_observed`] and [`run_async_observed`] report effect-level
//! events to a [`FlowObserver`]. The observer API has no dependency on logging
//! or tracing crates.

/// Feature-gated adapters for concrete HTTP clients.
pub mod adapters;
/// Flow constructors and combinators.
pub mod combinators;
/// Core flow, effect, and HTTP value types.
pub mod core;
/// Blocking and async flow drivers.
pub mod driver;
/// Error types used by built-in HTTP flows and transports.
pub mod error;
/// Mock transport for tests.
pub mod mock;
/// Helpers for building complete HTTP requests.
pub mod request_builder;
/// Helpers for interpreting complete HTTP responses.
pub mod response;
/// Transport and effect handler traits.
pub mod transport;

#[cfg(feature = "json")]
pub use crate::combinators::ResponseJson;
pub use crate::combinators::{
    AndThen, Either, FlowExt, Map, MapErr, OrElse, ReadyFlow, RequestFlow, RequestWithFlow,
    ResponseBytes, ResponseText, Retry, RetryAll, RetryPredicate, StatusOk, TryMap, done, either,
    fail, ready, request, request_with, retry,
};
pub use crate::core::{Effect, EffectResult, Flow, FlowState, HttpRequest, HttpResponse, Resume};
pub use crate::driver::{
    FlowObserver, NoopObserver, run_async, run_async_observed, run_blocking, run_blocking_observed,
};
pub use crate::error::HttpFailure;
pub use crate::request_builder::{
    RequestBuildError, RequestBuilder, delete, get, patch, post, put,
};
pub use crate::response::ResponseError;
pub use crate::transport::{
    AsyncEffectHandler, AsyncTransport, BlockingEffectHandler, BlockingTransport,
};

#[cfg(feature = "reqwest")]
pub use crate::adapters::reqwest::ReqwestTransport;

#[cfg(feature = "ureq")]
pub use crate::adapters::ureq::UreqTransport;
