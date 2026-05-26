use bytes::Bytes;

use crate::error::HttpFailure;

/// A resumable effect flow.
///
/// A flow starts with [`Resume::Start`]. [`FlowState::Done`] and
/// [`FlowState::Failed`] are terminal states; calling [`Flow::resume`] again
/// after either terminal state is a caller protocol error. As with polling a
/// completed future, built-in flows do not guarantee a single stable behavior
/// for post-completion resumes.
pub trait Flow {
    /// Value produced when the flow completes successfully.
    type Output;
    /// Error produced when the flow fails.
    type Error;

    /// Advances the flow with a resume input.
    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error>;
}

/// Operation requested by a flow and interpreted by an external handler.
#[derive(Debug, Clone)]
pub enum Effect {
    /// HTTP request effect.
    Http(HttpRequest),
}

/// Result produced by an external handler for a requested effect.
#[derive(Debug)]
pub enum EffectResult {
    /// HTTP request result.
    Http(Result<HttpResponse, HttpFailure>),
}

/// Input used to start or resume a flow.
#[derive(Debug)]
pub enum Resume {
    /// Starts a flow.
    Start,
    /// Supplies the result of the last requested effect.
    EffectResult(EffectResult),
}

/// State returned after advancing a flow.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum FlowState<O, E> {
    /// The flow needs an external effect to be handled.
    Need(Effect),
    /// The flow completed successfully.
    Done(O),
    /// The flow failed.
    Failed(E),
}

/// Complete in-memory HTTP request value used by reqflow.
pub type HttpRequest = http::Request<Bytes>;

/// Complete in-memory HTTP response value used by reqflow.
pub type HttpResponse = http::Response<Bytes>;
