#![allow(missing_docs)]

#[cfg(any(feature = "reqwest", feature = "ureq"))]
use bytes::Bytes;
#[cfg(any(feature = "reqwest", feature = "ureq"))]
use http::Method;
#[cfg(any(feature = "reqwest", feature = "ureq"))]
use reqflow::HttpRequest;

#[cfg(any(feature = "reqwest", feature = "ureq"))]
fn relative_request() -> HttpRequest {
    http::Request::builder()
        .method(Method::GET)
        .uri("/users/123")
        .body(Bytes::new())
        .unwrap()
}

#[cfg(feature = "reqwest")]
mod reqwest_adapter {
    use std::future::Future;
    use std::pin::pin;
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};

    use reqflow::{AsyncTransport, ReqwestTransport};

    use super::relative_request;
    use reqflow::HttpFailure;

    fn block_on<F: Future>(future: F) -> F::Output {
        struct NoopWake;

        impl Wake for NoopWake {
            fn wake(self: Arc<Self>) {}
        }

        let waker = Waker::from(Arc::new(NoopWake));
        let mut cx = Context::from_waker(&waker);
        let mut future = pin!(future);

        loop {
            match future.as_mut().poll(&mut cx) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[test]
    fn relative_uri_without_base_url_is_invalid_request() {
        let transport = ReqwestTransport::new(reqwest::Client::new());

        match block_on(transport.send(relative_request())) {
            Err(HttpFailure::InvalidRequest(message)) => {
                assert!(message.contains("relative URI requires a base URL"));
            }
            other => panic!("expected InvalidRequest, got {other:?}"),
        }
    }
}

#[cfg(feature = "ureq")]
mod ureq_adapter {
    use reqflow::{BlockingTransport, UreqTransport};

    use super::relative_request;
    use reqflow::HttpFailure;

    #[test]
    fn relative_uri_without_base_url_is_invalid_request() {
        let transport = UreqTransport::new(ureq::Agent::new_with_defaults());

        match transport.send(relative_request()) {
            Err(HttpFailure::InvalidRequest(message)) => {
                assert!(message.contains("relative URI requires a base URL"));
            }
            other => panic!("expected InvalidRequest, got {other:?}"),
        }
    }
}
