mod and_then;
mod either;
mod map;
mod map_err;
mod or_else;
mod ready;
mod request;
mod retry;
mod try_map;

pub use and_then::AndThen;
pub use either::{Either, either};
pub use map::Map;
pub use map_err::MapErr;
pub use or_else::OrElse;
pub use ready::{ReadyFlow, done, fail, ready};
pub use request::{RequestFlow, RequestWithFlow, request, request_with};
pub use retry::{Retry, RetryAll, RetryPredicate, retry};
pub use try_map::TryMap;

use crate::core::Flow;
use crate::core::HttpResponse;
use crate::response::ResponseError;
use and_then::AndThenState;
use or_else::OrElseState;

/// Flow returned by [`FlowExt::status_ok`].
pub type StatusOk<P> = TryMap<P, fn(HttpResponse) -> Result<HttpResponse, ResponseError>>;

/// Flow returned by [`FlowExt::bytes`].
pub type ResponseBytes<P> = TryMap<P, fn(HttpResponse) -> Result<bytes::Bytes, ResponseError>>;

/// Flow returned by [`FlowExt::text`].
pub type ResponseText<P> = TryMap<P, fn(HttpResponse) -> Result<String, ResponseError>>;

/// Flow returned by [`FlowExt::json`].
#[cfg(feature = "json")]
pub type ResponseJson<P, T> = TryMap<P, fn(HttpResponse) -> Result<T, ResponseError>>;

/// Extension methods for composing flows.
///
/// These methods transform or chain flows without executing I/O. Effects
/// yielded by the inner flow are passed through to the driver unchanged.
pub trait FlowExt: Flow + Sized {
    /// Maps a successful flow output.
    ///
    /// ```
    /// use reqflow::{done, run_blocking, FlowExt};
    /// use reqflow::mock::MockTransport;
    ///
    /// let flow = done::<_, ()>(20).map(|value| value + 1);
    /// let output = run_blocking(flow, &MockTransport::new(vec![]))?;
    ///
    /// assert_eq!(output, 21);
    /// # Ok::<(), ()>(())
    /// ```
    fn map<F, B>(self, f: F) -> Map<Self, F>
    where
        F: FnOnce(Self::Output) -> B,
    {
        Map {
            inner: self,
            f: Some(f),
        }
    }

    /// Maps a successful flow output with a fallible function.
    ///
    /// This is commonly used to parse an HTTP response while converting
    /// transport failures into the API error type via `From`.
    ///
    /// ```
    /// use bytes::Bytes;
    /// use reqflow::{
    ///     request, run_blocking, Flow, FlowExt, HttpFailure, HttpResponse, HttpRequest,
    /// };
    /// use reqflow::mock::MockTransport;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// enum ApiError {
    ///     #[error("http failure: {0}")]
    ///     Http(#[from] HttpFailure),
    ///
    ///     #[error("bad status: {0}")]
    ///     Status(http::StatusCode),
    /// }
    ///
    /// fn parse_status(resp: HttpResponse) -> Result<(), ApiError> {
    ///     if resp.status().is_success() {
    ///         Ok(())
    ///     } else {
    ///         Err(ApiError::Status(resp.status()))
    ///     }
    /// }
    ///
    /// fn health_check() -> impl Flow<Output = (), Error = ApiError> {
    ///     let req: HttpRequest = http::Request::builder()
    ///         .method(http::Method::GET)
    ///         .uri("/health")
    ///         .body(Bytes::new())
    ///         .unwrap();
    ///
    ///     request(req).try_map(parse_status)
    /// }
    ///
    /// let response = http::Response::builder()
    ///     .status(http::StatusCode::NO_CONTENT)
    ///     .body(Bytes::new())
    ///     .unwrap();
    ///
    /// run_blocking(health_check(), &MockTransport::new(vec![Ok(response)]))?;
    /// # Ok::<(), ApiError>(())
    /// ```
    fn try_map<F, B, E2>(self, f: F) -> TryMap<Self, F>
    where
        F: FnOnce(Self::Output) -> Result<B, E2>,
        E2: From<Self::Error>,
    {
        TryMap {
            inner: self,
            f: Some(f),
        }
    }

    /// Maps a failed flow error.
    ///
    /// ```
    /// use reqflow::{fail, run_blocking, FlowExt};
    /// use reqflow::mock::MockTransport;
    ///
    /// let flow = fail::<(), _>("raw").map_err(|err| format!("api error: {err}"));
    /// let error = run_blocking(flow, &MockTransport::new(vec![])).unwrap_err();
    ///
    /// assert_eq!(error, "api error: raw");
    /// ```
    fn map_err<F, E2>(self, f: F) -> MapErr<Self, F>
    where
        F: FnOnce(Self::Error) -> E2,
    {
        MapErr {
            inner: self,
            f: Some(f),
        }
    }

    /// Runs another flow after this flow completes successfully.
    ///
    /// The second flow starts with `Resume::Start`; any effects it yields are
    /// handled by the same driver.
    ///
    /// ```
    /// use reqflow::{done, run_blocking, FlowExt};
    /// use reqflow::mock::MockTransport;
    ///
    /// let flow = done::<_, String>("user-123".to_owned())
    ///     .and_then(|user_id| done::<_, String>(format!("{user_id}/orders")));
    ///
    /// let output = run_blocking(flow, &MockTransport::new(vec![]))?;
    ///
    /// assert_eq!(output, "user-123/orders");
    /// # Ok::<(), String>(())
    /// ```
    fn and_then<F, Q>(self, f: F) -> AndThen<Self, F, Q>
    where
        F: FnOnce(Self::Output) -> Q,
        Q: Flow,
        Q::Error: From<Self::Error>,
    {
        AndThen {
            state: AndThenState::First {
                inner: self,
                f: Some(f),
            },
        }
    }

    /// Recovers from this flow's error by switching to another flow.
    ///
    /// ```
    /// use reqflow::{fail, done, run_blocking, FlowExt};
    /// use reqflow::mock::MockTransport;
    ///
    /// let flow = fail::<&'static str, _>("missing")
    ///     .or_else(|_| done::<_, ()>("fallback"));
    ///
    /// let output = run_blocking(flow, &MockTransport::new(vec![]))?;
    ///
    /// assert_eq!(output, "fallback");
    /// # Ok::<(), ()>(())
    /// ```
    fn or_else<F, Q>(self, f: F) -> OrElse<Self, F, Q>
    where
        F: FnOnce(Self::Error) -> Q,
        Q: Flow<Output = Self::Output>,
    {
        OrElse {
            state: OrElseState::First {
                inner: self,
                f: Some(f),
            },
        }
    }

    /// Requires a successful HTTP status and returns the full response.
    ///
    /// Non-2xx responses are converted into [`ResponseError::Status`].
    fn status_ok(self) -> StatusOk<Self>
    where
        Self: Flow<Output = HttpResponse>,
        ResponseError: From<Self::Error>,
    {
        self.try_map(crate::response::status_ok)
    }

    /// Returns the body bytes of a successful HTTP response.
    ///
    /// Non-2xx responses are converted into [`ResponseError::Status`].
    fn bytes(self) -> ResponseBytes<Self>
    where
        Self: Flow<Output = HttpResponse>,
        ResponseError: From<Self::Error>,
    {
        self.try_map(crate::response::bytes)
    }

    /// Returns the UTF-8 body text of a successful HTTP response.
    ///
    /// Non-2xx responses are converted into [`ResponseError::Status`].
    fn text(self) -> ResponseText<Self>
    where
        Self: Flow<Output = HttpResponse>,
        ResponseError: From<Self::Error>,
    {
        self.try_map(crate::response::text)
    }

    /// Decodes the body of a successful HTTP response as JSON.
    ///
    /// Non-2xx responses are converted into [`ResponseError::Status`].
    #[cfg(feature = "json")]
    fn json<T>(self) -> ResponseJson<Self, T>
    where
        Self: Flow<Output = HttpResponse>,
        ResponseError: From<Self::Error>,
        T: serde::de::DeserializeOwned,
    {
        self.try_map(crate::response::json::<T>)
    }
}

impl<T> FlowExt for T where T: Flow {}
