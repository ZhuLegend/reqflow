use std::error::Error;
use std::fmt;
use std::string::FromUtf8Error;

use bytes::Bytes;

use crate::core::HttpResponse;
use crate::error::HttpFailure;

/// Error produced by built-in response helper methods.
#[derive(Debug)]
pub enum ResponseError {
    /// The underlying HTTP request failed.
    Http(HttpFailure),

    /// The response status was not successful.
    Status {
        /// Non-success HTTP status code.
        status: http::StatusCode,
        /// Response body returned with the status.
        body: Bytes,
    },

    /// The response body was not valid UTF-8.
    Utf8(FromUtf8Error),

    /// The response body could not be decoded as JSON.
    #[cfg(feature = "json")]
    Json(serde_json::Error),
}

impl From<HttpFailure> for ResponseError {
    fn from(err: HttpFailure) -> Self {
        Self::Http(err)
    }
}

impl fmt::Display for ResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(err) => write!(f, "{err}"),
            Self::Status { status, .. } => write!(f, "unexpected response status: {status}"),
            Self::Utf8(err) => write!(f, "response body is not valid UTF-8: {err}"),
            #[cfg(feature = "json")]
            Self::Json(err) => write!(f, "failed to decode response body as JSON: {err}"),
        }
    }
}

impl Error for ResponseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Http(err) => Some(err),
            Self::Status { .. } => None,
            Self::Utf8(err) => Some(err),
            #[cfg(feature = "json")]
            Self::Json(err) => Some(err),
        }
    }
}

/// Returns the response if its status is successful.
///
/// # Errors
///
/// Returns [`ResponseError::Status`] with the status and body for non-2xx
/// responses.
pub fn status_ok(resp: HttpResponse) -> Result<HttpResponse, ResponseError> {
    let (parts, body) = resp.into_parts();

    if parts.status.is_success() {
        Ok(HttpResponse::from_parts(parts, body))
    } else {
        Err(ResponseError::Status {
            status: parts.status,
            body,
        })
    }
}

/// Returns the body bytes of a successful response.
///
/// # Errors
///
/// Returns [`ResponseError::Status`] for non-2xx responses.
pub fn bytes(resp: HttpResponse) -> Result<Bytes, ResponseError> {
    status_ok(resp).map(http::Response::into_body)
}

/// Returns the body text of a successful response.
///
/// # Errors
///
/// Returns [`ResponseError::Status`] for non-2xx responses or
/// [`ResponseError::Utf8`] if the body is not valid UTF-8.
pub fn text(resp: HttpResponse) -> Result<String, ResponseError> {
    String::from_utf8(bytes(resp)?.to_vec()).map_err(ResponseError::Utf8)
}

/// Decodes the body of a successful response as JSON.
///
/// # Errors
///
/// Returns [`ResponseError::Status`] for non-2xx responses or
/// [`ResponseError::Json`] if decoding fails.
#[cfg(feature = "json")]
pub fn json<T>(resp: HttpResponse) -> Result<T, ResponseError>
where
    T: serde::de::DeserializeOwned,
{
    serde_json::from_slice(&bytes(resp)?).map_err(ResponseError::Json)
}
