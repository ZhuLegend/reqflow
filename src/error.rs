use std::error::Error;
use std::fmt;

/// Failure produced by HTTP transports or built-in HTTP flow protocol checks.
#[derive(Debug)]
pub enum HttpFailure {
    /// The request timed out.
    Timeout,

    /// The request was cancelled.
    Cancelled,

    /// The request could not be executed by the selected transport.
    InvalidRequest(String),

    /// A flow received a resume input that does not match its current state.
    InvalidResume(String),

    /// Error returned by the underlying HTTP client.
    Transport(Box<dyn Error + Send + Sync>),
}

impl HttpFailure {
    /// Wraps an underlying transport error.
    pub fn transport<E>(err: E) -> Self
    where
        E: Error + Send + Sync + 'static,
    {
        Self::Transport(Box::new(err))
    }
}

impl fmt::Display for HttpFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timeout => f.write_str("request timed out"),
            Self::Cancelled => f.write_str("request cancelled"),
            Self::InvalidRequest(message) => write!(f, "invalid request: {message}"),
            Self::InvalidResume(message) => write!(f, "invalid resume: {message}"),
            Self::Transport(err) => write!(f, "transport error: {err}"),
        }
    }
}

impl Error for HttpFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Transport(err) => Some(&**err),
            Self::Timeout | Self::Cancelled | Self::InvalidRequest(_) | Self::InvalidResume(_) => {
                None
            }
        }
    }
}
