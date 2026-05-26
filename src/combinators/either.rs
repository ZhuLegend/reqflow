use crate::core::{Flow, FlowState, Resume};

/// Flow that delegates to one of two flow branches.
#[derive(Debug)]
pub enum Either<L, R> {
    /// Left branch.
    Left(L),
    /// Right branch.
    Right(R),
}

impl<L, R> Flow for Either<L, R>
where
    L: Flow,
    R: Flow<Output = L::Output, Error = L::Error>,
{
    type Output = L::Output;
    type Error = L::Error;

    fn resume(&mut self, input: Resume) -> FlowState<Self::Output, Self::Error> {
        match self {
            Either::Left(left) => left.resume(input),
            Either::Right(right) => right.resume(input),
        }
    }
}

/// Selects either the left or right flow branch.
///
/// ```
/// use reqflow::{done, either, run_blocking};
/// use reqflow::mock::MockTransport;
///
/// let flow = either(false, done::<_, ()>("remote"), done::<_, ()>("cached"));
/// let output = run_blocking(flow, &MockTransport::new(vec![]))?;
///
/// assert_eq!(output, "cached");
/// # Ok::<(), ()>(())
/// ```
pub fn either<L, R>(cond: bool, left: L, right: R) -> Either<L, R> {
    if cond {
        Either::Left(left)
    } else {
        Either::Right(right)
    }
}
