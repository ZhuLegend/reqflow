use std::future::Future;

use crate::core::{Effect, EffectResult, HttpRequest, HttpResponse};
use crate::error::HttpFailure;

/// Synchronous HTTP transport capability.
pub trait BlockingTransport {
    /// Sends a complete HTTP request and returns a complete HTTP response.
    ///
    /// # Errors
    ///
    /// Returns [`HttpFailure`] if the transport cannot execute the request.
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, HttpFailure>;
}

/// Asynchronous HTTP transport capability.
pub trait AsyncTransport {
    /// Sends a complete HTTP request and returns a complete HTTP response.
    fn send(
        &self,
        req: HttpRequest,
    ) -> impl Future<Output = Result<HttpResponse, HttpFailure>> + Send;
}

/// Synchronous interpreter for flow effects.
pub trait BlockingEffectHandler {
    /// Handles one effect and returns its result.
    fn handle(&self, effect: Effect) -> EffectResult;
}

/// Asynchronous interpreter for flow effects.
pub trait AsyncEffectHandler {
    /// Handles one effect and returns its result.
    fn handle(&self, effect: Effect) -> impl Future<Output = EffectResult> + Send;
}

impl<T> BlockingEffectHandler for T
where
    T: BlockingTransport,
{
    fn handle(&self, effect: Effect) -> EffectResult {
        match effect {
            Effect::Http(req) => EffectResult::Http(self.send(req)),
        }
    }
}

impl<T> AsyncEffectHandler for T
where
    T: AsyncTransport + Sync,
{
    #[allow(clippy::manual_async_fn)]
    fn handle(&self, effect: Effect) -> impl Future<Output = EffectResult> + Send {
        async move {
            match effect {
                Effect::Http(req) => EffectResult::Http(self.send(req).await),
            }
        }
    }
}
