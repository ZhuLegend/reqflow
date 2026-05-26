use crate::core::{Flow, FlowState, Resume};

/// Flow returned by [`FlowExt::map`](super::FlowExt::map).
#[derive(Debug)]
pub struct Map<P, F> {
    pub(crate) inner: P,
    pub(crate) f: Option<F>,
}

impl<P, F, B> Flow for Map<P, F>
where
    P: Flow,
    F: FnOnce(P::Output) -> B,
{
    type Output = B;
    type Error = P::Error;

    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error> {
        match self.inner.resume(input) {
            FlowState::Need(effect) => FlowState::Need(effect),
            FlowState::Failed(err) => FlowState::Failed(err),
            FlowState::Done(output) => {
                let f = self.f.take().expect("Map closure already used");
                FlowState::Done(f(output))
            }
        }
    }
}
