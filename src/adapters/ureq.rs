use crate::adapters::resolve_url;
use crate::core::{HttpRequest, HttpResponse};
use crate::error::HttpFailure;
use crate::transport::BlockingTransport;

/// ureq-based blocking transport wrapper.
pub struct UreqTransport {
    agent: ::ureq::Agent,
    base_url: Option<::url::Url>,
}

impl UreqTransport {
    /// Creates a wrapper around a ureq agent.
    pub fn new(agent: ::ureq::Agent) -> Self {
        Self {
            agent,
            base_url: None,
        }
    }

    /// Creates a wrapper with a base URL for resolving relative request URIs.
    pub fn with_base_url(agent: ::ureq::Agent, base_url: ::url::Url) -> Self {
        Self {
            agent,
            base_url: Some(base_url),
        }
    }

    /// Returns the underlying ureq agent.
    pub fn agent(&self) -> &::ureq::Agent {
        &self.agent
    }

    /// Returns the configured base URL, if any.
    pub fn base_url(&self) -> Option<&::url::Url> {
        self.base_url.as_ref()
    }
}

impl BlockingTransport for UreqTransport {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, HttpFailure> {
        let (parts, body) = req.into_parts();
        let url = resolve_url(&parts.uri, self.base_url.as_ref())?;

        let request = ::ureq::http::Request::builder()
            .method(parts.method)
            .uri(url.as_str())
            .body(body.as_ref())
            .map(|mut request| {
                *request.headers_mut() = parts.headers;
                request
            })
            .map_err(|err| HttpFailure::InvalidRequest(err.to_string()))?;

        let mut response = ::ureq::RequestExt::with_agent(request, &self.agent)
            .configure()
            .http_status_as_error(false)
            .run()
            .map_err(map_ureq_error)?;

        let status = response.status();
        let headers = response.headers().clone();
        let body = response
            .body_mut()
            .read_to_vec()
            .map_err(map_ureq_error)?
            .into();

        let mut response = http::Response::new(body);
        *response.status_mut() = status;
        *response.headers_mut() = headers;

        Ok(response)
    }
}

fn map_ureq_error(err: ::ureq::Error) -> HttpFailure {
    match err {
        ::ureq::Error::Timeout(_) => HttpFailure::Timeout,
        ::ureq::Error::BadUri(message) => HttpFailure::InvalidRequest(message),
        ::ureq::Error::Http(err) => HttpFailure::InvalidRequest(err.to_string()),
        err => HttpFailure::transport(err),
    }
}
