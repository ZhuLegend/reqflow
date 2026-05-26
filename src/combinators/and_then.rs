use crate::core::{Flow, FlowState, Resume};

/// Flow returned by [`FlowExt::and_then`](super::FlowExt::and_then).
#[derive(Debug)]
pub struct AndThen<P, F, Q> {
    pub(super) state: AndThenState<P, F, Q>,
}

#[derive(Debug)]
pub(super) enum AndThenState<P, F, Q> {
    First { inner: P, f: Option<F> },
    Second { inner: Q },
}

impl<P, F, Q> Flow for AndThen<P, F, Q>
where
    P: Flow,
    F: FnOnce(P::Output) -> Q,
    Q: Flow,
    Q::Error: From<P::Error>,
{
    type Output = Q::Output;
    type Error = Q::Error;

    fn resume(&mut self, mut input: Resume) -> FlowState<Self::Output, Self::Error> {
        loop {
            match &mut self.state {
                AndThenState::First { inner, f } => match inner.resume(input) {
                    FlowState::Need(effect) => return FlowState::Need(effect),
                    FlowState::Failed(err) => {
                        return FlowState::Failed(Q::Error::from(err));
                    }
                    FlowState::Done(output) => {
                        let f = f.take().expect("AndThen closure already used");
                        self.state = AndThenState::Second { inner: f(output) };
                        input = Resume::Start;
                    }
                },
                AndThenState::Second { inner } => match inner.resume(input) {
                    FlowState::Need(effect) => return FlowState::Need(effect),
                    FlowState::Failed(err) => return FlowState::Failed(err),
                    FlowState::Done(output) => return FlowState::Done(output),
                },
            }
        }
    }
}
