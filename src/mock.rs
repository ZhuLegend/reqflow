use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use bytes::Bytes;

use crate::core::{HttpRequest, HttpResponse};
use crate::error::HttpFailure;
use crate::transport::{AsyncTransport, BlockingTransport};

/// Queue-backed transport for deterministic tests.
#[derive(Clone, Debug)]
pub struct MockTransport {
    responses: Arc<Mutex<VecDeque<Result<HttpResponse, HttpFailure>>>>,
    requests: Arc<Mutex<Vec<HttpRequest>>>,
}

impl MockTransport {
    /// Creates a mock transport with preloaded responses.
    pub fn new(responses: Vec<Result<HttpResponse, HttpFailure>>) -> Self {
        Self {
            responses: Arc::new(Mutex::new(responses.into())),
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Creates a response with the given status and body.
    pub fn response(status: http::StatusCode, body: impl Into<Bytes>) -> HttpResponse {
        let mut response = HttpResponse::new(body.into());
        *response.status_mut() = status;
        response
    }

    /// Creates a response with the given status and an empty body.
    pub fn empty_response(status: http::StatusCode) -> HttpResponse {
        Self::response(status, Bytes::new())
    }

    /// Returns the requests recorded by this mock transport.
    pub fn requests(&self) -> Vec<HttpRequest> {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Removes and returns all requests recorded by this mock transport.
    pub fn take_requests(&self) -> Vec<HttpRequest> {
        std::mem::take(
            &mut *self
                .requests
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Returns the most recent request recorded by this mock transport.
    pub fn last_request(&self) -> Option<HttpRequest> {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .last()
            .cloned()
    }

    /// Returns the number of responses that have not yet been consumed.
    pub fn remaining_responses(&self) -> usize {
        self.responses
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Panics if the number of recorded requests differs from `expected`.
    ///
    /// # Panics
    ///
    /// Panics when the recorded request count is not `expected`.
    pub fn assert_request_count(&self, expected: usize) {
        assert_eq!(
            self.requests
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .len(),
            expected,
            "unexpected mock request count"
        );
    }

    /// Panics if any queued responses remain unused.
    ///
    /// # Panics
    ///
    /// Panics when at least one queued response remains unused.
    pub fn assert_no_remaining_responses(&self) {
        assert_eq!(
            self.remaining_responses(),
            0,
            "mock transport has unused responses"
        );
    }
}

impl BlockingTransport for MockTransport {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, HttpFailure> {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(req);

        self.responses
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .pop_front()
            .unwrap_or_else(|| {
                Err(HttpFailure::InvalidRequest(
                    "mock transport has no remaining responses".into(),
                ))
            })
    }
}

impl AsyncTransport for MockTransport {
    fn send(
        &self,
        req: HttpRequest,
    ) -> impl std::future::Future<Output = Result<HttpResponse, HttpFailure>> + Send {
        let result = <Self as BlockingTransport>::send(self, req);
        async move { result }
    }
}
