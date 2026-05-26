use crate::core::{Effect, EffectResult, Flow, FlowState, Resume};
use crate::transport::{AsyncEffectHandler, BlockingEffectHandler};

/// Observer for effects handled by a flow driver.
pub trait FlowObserver {
    /// Called before an effect is passed to the handler.
    fn before_effect(&mut self, _effect: &Effect) {}

    /// Called after an effect result is returned by the handler.
    fn after_effect(&mut self, _result: &EffectResult) {}
}

/// Observer that ignores all driver events.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopObserver;

impl FlowObserver for NoopObserver {}

/// Runs a flow to completion with a blocking effect handler.
///
/// # Errors
///
/// Returns the flow's error if the flow reaches [`FlowState::Failed`].
pub fn run_blocking<F, H>(flow: F, handler: &H) -> Result<F::Output, F::Error>
where
    F: Flow,
    H: BlockingEffectHandler,
{
    run_blocking_observed(flow, handler, &mut NoopObserver)
}

/// Runs a flow to completion with a blocking effect handler and observer.
///
/// # Errors
///
/// Returns the flow's error if the flow reaches [`FlowState::Failed`].
pub fn run_blocking_observed<F, H, O>(
    mut flow: F,
    handler: &H,
    observer: &mut O,
) -> Result<F::Output, F::Error>
where
    F: Flow,
    H: BlockingEffectHandler,
    O: FlowObserver,
{
    let mut input = Resume::Start;

    loop {
        match flow.resume(input) {
            FlowState::Need(effect) => {
                observer.before_effect(&effect);
                let result = handler.handle(effect);
                observer.after_effect(&result);
                input = Resume::EffectResult(result);
            }
            FlowState::Done(output) => return Ok(output),
            FlowState::Failed(error) => return Err(error),
        }
    }
}

/// Runs a flow to completion with an async effect handler.
///
/// # Errors
///
/// Returns the flow's error if the flow reaches [`FlowState::Failed`].
pub async fn run_async<F, H>(flow: F, handler: &H) -> Result<F::Output, F::Error>
where
    F: Flow,
    H: AsyncEffectHandler,
{
    run_async_observed(flow, handler, &mut NoopObserver).await
}

/// Runs a flow to completion with an async effect handler and observer.
///
/// # Errors
///
/// Returns the flow's error if the flow reaches [`FlowState::Failed`].
pub async fn run_async_observed<F, H, O>(
    mut flow: F,
    handler: &H,
    observer: &mut O,
) -> Result<F::Output, F::Error>
where
    F: Flow,
    H: AsyncEffectHandler,
    O: FlowObserver,
{
    let mut input = Resume::Start;

    loop {
        match flow.resume(input) {
            FlowState::Need(effect) => {
                observer.before_effect(&effect);
                let result = handler.handle(effect).await;
                observer.after_effect(&result);
                input = Resume::EffectResult(result);
            }
            FlowState::Done(output) => return Ok(output),
            FlowState::Failed(error) => return Err(error),
        }
    }
}
