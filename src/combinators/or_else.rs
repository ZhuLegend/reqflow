use crate::core::{Flow, FlowState, Resume};

/// Flow returned by [`FlowExt::or_else`](super::FlowExt::or_else).
#[derive(Debug)]
pub struct OrElse<P, F, Q> {
    pub(super) state: OrElseState<P, F, Q>,
}

#[derive(Debug)]
pub(super) enum OrElseState<P, F, Q> {
    First { inner: P, f: Option<F> },
    Second { inner: Q },
    Done,
}

impl<P, F, Q> Flow for OrElse<P, F, Q>
where
    P: Flow,
    F: FnOnce(P::Error) -> Q,
    Q: Flow<Output = P::Output>,
{
    type Output = P::Output;
    type Error = Q::Error;

    fn resume(&mut self, mut input: Resume) -> FlowState<Self::Output, Self::Error> {
        loop {
            match &mut self.state {
                OrElseState::First { inner, f } => match inner.resume(input) {
                    FlowState::Need(effect) => return FlowState::Need(effect),
                    FlowState::Done(output) => {
                        self.state = OrElseState::Done;
                        return FlowState::Done(output);
                    }
                    FlowState::Failed(err) => {
                        let f = f.take().expect("OrElse closure already used");
                        self.state = OrElseState::Second { inner: f(err) };
                        input = Resume::Start;
                    }
                },
                OrElseState::Second { inner } => match inner.resume(input) {
                    FlowState::Need(effect) => return FlowState::Need(effect),
                    FlowState::Done(output) => return FlowState::Done(output),
                    FlowState::Failed(err) => return FlowState::Failed(err),
                },
                OrElseState::Done => {
                    panic!("OrElse resumed after completion");
                }
            }
        }
    }
}
