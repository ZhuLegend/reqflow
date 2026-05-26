use crate::core::{Flow, FlowState, Resume};

/// Retry predicate used by [`Retry`] when no custom predicate is configured.
#[derive(Debug, Clone, Copy, Default)]
pub struct RetryAll;

/// Predicate that decides whether a failed attempt should be retried.
pub trait RetryPredicate<E> {
    /// Returns `true` when `error` should be retried.
    fn should_retry(&mut self, error: &E) -> bool;
}

impl<E> RetryPredicate<E> for RetryAll {
    fn should_retry(&mut self, _error: &E) -> bool {
        true
    }
}

impl<E, F> RetryPredicate<E> for F
where
    F: FnMut(&E) -> bool,
{
    fn should_retry(&mut self, error: &E) -> bool {
        self(error)
    }
}

/// Flow that retries a newly-created inner flow after selected failures.
pub struct Retry<F, P, S = RetryAll> {
    make_flow: F,
    state: RetryState<P>,
    max_attempts: usize,
    attempts_started: usize,
    predicate: S,
}

enum RetryState<P> {
    NotStarted,
    Running(P),
    Done,
}

impl<F, P> Retry<F, P>
where
    F: FnMut() -> P,
    P: Flow,
{
    /// Creates a retry flow builder.
    pub fn new(make_flow: F) -> Self {
        Self {
            make_flow,
            state: RetryState::NotStarted,
            max_attempts: 2,
            attempts_started: 0,
            predicate: RetryAll,
        }
    }
}

impl<F, P, S> Retry<F, P, S> {
    /// Sets the maximum number of attempts.
    ///
    /// `attempts` is total executions, not additional retries. Values less
    /// than one are treated as one attempt.
    #[must_use]
    pub fn attempts(mut self, attempts: usize) -> Self {
        self.max_attempts = attempts.max(1);
        self
    }

    /// Sets the predicate that decides which errors should be retried.
    #[must_use]
    pub fn when<N>(self, predicate: N) -> Retry<F, P, N> {
        Retry {
            make_flow: self.make_flow,
            state: self.state,
            max_attempts: self.max_attempts,
            attempts_started: self.attempts_started,
            predicate,
        }
    }
}

/// Creates a retry flow builder.
pub fn retry<F, P>(make_flow: F) -> Retry<F, P>
where
    F: FnMut() -> P,
    P: Flow,
{
    Retry::new(make_flow)
}

impl<F, P, S> Flow for Retry<F, P, S>
where
    F: FnMut() -> P,
    P: Flow,
    S: RetryPredicate<P::Error>,
{
    type Output = P::Output;
    type Error = P::Error;

    fn resume(&mut self, mut input: Resume) -> FlowState<Self::Output, Self::Error> {
        loop {
            match &mut self.state {
                RetryState::NotStarted => {
                    self.state = RetryState::Running((self.make_flow)());
                    self.attempts_started = 1;
                }
                RetryState::Running(flow) => match flow.resume(input) {
                    FlowState::Need(effect) => return FlowState::Need(effect),
                    FlowState::Done(output) => {
                        self.state = RetryState::Done;
                        return FlowState::Done(output);
                    }
                    FlowState::Failed(error) => {
                        if self.attempts_started < self.max_attempts
                            && self.predicate.should_retry(&error)
                        {
                            self.state = RetryState::Running((self.make_flow)());
                            self.attempts_started += 1;
                            input = Resume::Start;
                            continue;
                        }

                        self.state = RetryState::Done;
                        return FlowState::Failed(error);
                    }
                },
                RetryState::Done => {
                    panic!("Retry resumed after completion");
                }
            }
        }
    }
}
