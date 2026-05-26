use bytes::Bytes;

use crate::core::HttpRequest;

/// Error produced while building a request with optional helpers.
#[derive(Debug)]
pub enum RequestBuildError {
    /// Error returned by the `http` request builder.
    Http(http::Error),

    /// Error returned while encoding a JSON request body.
    #[cfg(feature = "json")]
    Json(serde_json::Error),
}

impl From<http::Error> for RequestBuildError {
    fn from(err: http::Error) -> Self {
        Self::Http(err)
    }
}

#[cfg(feature = "json")]
impl From<serde_json::Error> for RequestBuildError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

impl std::fmt::Display for RequestBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Http(err) => write!(f, "{err}"),
            #[cfg(feature = "json")]
            Self::Json(err) => write!(f, "failed to encode request body as JSON: {err}"),
        }
    }
}

impl std::error::Error for RequestBuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Http(err) => Some(err),
            #[cfg(feature = "json")]
            Self::Json(err) => Some(err),
        }
    }
}

/// Builder for complete in-memory reqflow HTTP requests.
#[derive(Debug)]
pub struct RequestBuilder {
    inner: http::request::Builder,
}

impl RequestBuilder {
    /// Creates a request builder with the given method and URI.
    pub fn new<T>(method: http::Method, uri: T) -> Self
    where
        T: TryInto<http::Uri>,
        T::Error: Into<http::Error>,
    {
        Self {
            inner: http::Request::builder().method(method).uri(uri),
        }
    }

    /// Adds a header to the request.
    #[must_use]
    pub fn header<K, V>(mut self, key: K, value: V) -> Self
    where
        K: TryInto<http::header::HeaderName>,
        K::Error: Into<http::Error>,
        V: TryInto<http::header::HeaderValue>,
        V::Error: Into<http::Error>,
    {
        self.inner = self.inner.header(key, value);
        self
    }

    /// Builds the request with an empty body.
    ///
    /// # Errors
    ///
    /// Returns the underlying [`http::Error`] when method, URI, header, or body
    /// values are invalid.
    pub fn empty(self) -> Result<HttpRequest, http::Error> {
        self.body(Bytes::new())
    }

    /// Builds the request with a complete bytes body.
    ///
    /// # Errors
    ///
    /// Returns the underlying [`http::Error`] when method, URI, header, or body
    /// values are invalid.
    pub fn body(self, body: impl Into<Bytes>) -> Result<HttpRequest, http::Error> {
        self.inner.body(body.into())
    }

    /// Builds the request with a JSON body.
    ///
    /// # Errors
    ///
    /// Returns [`RequestBuildError::Json`] if serialization fails, or
    /// [`RequestBuildError::Http`] if the request builder rejects the request.
    #[cfg(feature = "json")]
    pub fn json<T>(self, value: &T) -> Result<HttpRequest, RequestBuildError>
    where
        T: serde::Serialize,
    {
        let body = serde_json::to_vec(value)?;
        self.header(http::header::CONTENT_TYPE, "application/json")
            .body(body)
            .map_err(RequestBuildError::Http)
    }
}

/// Creates a `GET` request builder.
pub fn get<T>(uri: T) -> RequestBuilder
where
    T: TryInto<http::Uri>,
    T::Error: Into<http::Error>,
{
    RequestBuilder::new(http::Method::GET, uri)
}

/// Creates a `POST` request builder.
pub fn post<T>(uri: T) -> RequestBuilder
where
    T: TryInto<http::Uri>,
    T::Error: Into<http::Error>,
{
    RequestBuilder::new(http::Method::POST, uri)
}

/// Creates a `PUT` request builder.
pub fn put<T>(uri: T) -> RequestBuilder
where
    T: TryInto<http::Uri>,
    T::Error: Into<http::Error>,
{
    RequestBuilder::new(http::Method::PUT, uri)
}

/// Creates a `PATCH` request builder.
pub fn patch<T>(uri: T) -> RequestBuilder
where
    T: TryInto<http::Uri>,
    T::Error: Into<http::Error>,
{
    RequestBuilder::new(http::Method::PATCH, uri)
}

/// Creates a `DELETE` request builder.
pub fn delete<T>(uri: T) -> RequestBuilder
where
    T: TryInto<http::Uri>,
    T::Error: Into<http::Error>,
{
    RequestBuilder::new(http::Method::DELETE, uri)
}
