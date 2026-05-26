use crate::core::{Flow, FlowState, Resume};

/// Flow returned by [`FlowExt::map_err`](super::FlowExt::map_err).
#[derive(Debug)]
pub struct MapErr<P, F> {
    pub(crate) inner: P,
    pub(crate) f: Option<F>,
}

impl<P, F, E2> Flow for MapErr<P, F>
where
    P: Flow,
    F: FnOnce(P::Error) -> E2,
{
    type Output = P::Output;
    type Error = E2;

    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error> {
        match self.inner.resume(input) {
            FlowState::Need(effect) => FlowState::Need(effect),
            FlowState::Done(output) => FlowState::Done(output),
            FlowState::Failed(err) => {
                let f = self.f.take().expect("MapErr closure already used");
                FlowState::Failed(f(err))
            }
        }
    }
}
