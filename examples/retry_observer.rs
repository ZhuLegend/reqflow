//! Retrying a flow and observing effect-level driver events.

use reqflow::mock::MockTransport;
use reqflow::{
    Effect, EffectResult, FlowExt, FlowObserver, HttpFailure, ResponseError, request, retry,
    run_blocking_observed,
};

#[derive(Default)]
struct Counter {
    effects: usize,
    failures: usize,
}

impl FlowObserver for Counter {
    fn before_effect(&mut self, effect: &Effect) {
        match effect {
            Effect::Http(_) => self.effects += 1,
        }
    }

    fn after_effect(&mut self, result: &EffectResult) {
        match result {
            EffectResult::Http(Err(_)) => self.failures += 1,
            EffectResult::Http(Ok(_)) => {}
        }
    }
}

fn main() -> Result<(), ResponseError> {
    let transport = MockTransport::new(vec![
        Err(HttpFailure::Timeout),
        Ok(MockTransport::response(http::StatusCode::OK, "ok")),
    ]);
    let flow = retry(|| request(reqflow::get("/unstable").empty().unwrap()).text())
        .attempts(3)
        .when(|err: &ResponseError| matches!(err, ResponseError::Http(HttpFailure::Timeout)));
    let mut observer = Counter::default();

    let output = run_blocking_observed(flow, &transport, &mut observer)?;

    assert_eq!(output, "ok");
    assert_eq!(observer.effects, 2);
    assert_eq!(observer.failures, 1);
    Ok(())
}
