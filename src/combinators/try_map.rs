use crate::core::{Flow, FlowState, Resume};

/// Flow returned by [`FlowExt::try_map`](super::FlowExt::try_map).
#[derive(Debug)]
pub struct TryMap<P, F> {
    pub(crate) inner: P,
    pub(crate) f: Option<F>,
}

impl<P, F, B, E2> Flow for TryMap<P, F>
where
    P: Flow,
    F: FnOnce(P::Output) -> Result<B, E2>,
    E2: From<P::Error>,
{
    type Output = B;
    type Error = E2;

    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error> {
        match self.inner.resume(input) {
            FlowState::Need(effect) => FlowState::Need(effect),
            FlowState::Failed(err) => FlowState::Failed(E2::from(err)),
            FlowState::Done(output) => {
                let f = self.f.take().expect("TryMap closure already used");
                match f(output) {
                    Ok(value) => FlowState::Done(value),
                    Err(error) => FlowState::Failed(error),
                }
            }
        }
    }
}
