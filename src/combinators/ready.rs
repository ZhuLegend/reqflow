use crate::core::{Flow, FlowState, Resume};

/// Flow that immediately completes with a stored result.
#[derive(Debug)]
pub struct ReadyFlow<T, E> {
    value: Option<Result<T, E>>,
}

/// Creates a flow that immediately completes with `value`.
///
/// ```
/// use reqflow::{ready, run_blocking};
/// use reqflow::mock::MockTransport;
///
/// let flow = ready::<_, ()>(Ok("cached"));
/// let output = run_blocking(flow, &MockTransport::new(vec![]))?;
///
/// assert_eq!(output, "cached");
/// # Ok::<(), ()>(())
/// ```
pub fn ready<T, E>(value: Result<T, E>) -> ReadyFlow<T, E> {
    ReadyFlow { value: Some(value) }
}

/// Creates a flow that immediately succeeds.
///
/// ```
/// use reqflow::{done, run_blocking};
/// use reqflow::mock::MockTransport;
///
/// let output = run_blocking(done::<_, ()>(42), &MockTransport::new(vec![]))?;
///
/// assert_eq!(output, 42);
/// # Ok::<(), ()>(())
/// ```
pub fn done<T, E>(value: T) -> ReadyFlow<T, E> {
    ready(Ok(value))
}

/// Creates a flow that immediately fails.
///
/// ```
/// use reqflow::{fail, run_blocking};
/// use reqflow::mock::MockTransport;
///
/// let error = run_blocking(fail::<(), _>("denied"), &MockTransport::new(vec![])).unwrap_err();
///
/// assert_eq!(error, "denied");
/// ```
pub fn fail<T, E>(error: E) -> ReadyFlow<T, E> {
    ready(Err(error))
}

impl<T, E> Flow for ReadyFlow<T, E> {
    type Output = T;
    type Error = E;

    fn resume(&mut self, _input: Resume) -> FlowState<Self::Output, Self::Error> {
        match self
            .value
            .take()
            .expect("ReadyFlow resumed after completion")
        {
            Ok(value) => FlowState::Done(value),
            Err(error) => FlowState::Failed(error),
        }
    }
}
