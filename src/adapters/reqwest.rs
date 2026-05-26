use crate::adapters::resolve_url;
use crate::core::{HttpRequest, HttpResponse};
use crate::error::HttpFailure;
use crate::transport::AsyncTransport;

/// reqwest-based async transport wrapper.
pub struct ReqwestTransport {
    client: ::reqwest::Client,
    base_url: Option<::url::Url>,
}

impl ReqwestTransport {
    /// Creates a wrapper around a reqwest client.
    pub fn new(client: ::reqwest::Client) -> Self {
        Self {
            client,
            base_url: None,
        }
    }

    /// Creates a wrapper with a base URL for resolving relative request URIs.
    pub fn with_base_url(client: ::reqwest::Client, base_url: ::url::Url) -> Self {
        Self {
            client,
            base_url: Some(base_url),
        }
    }

    /// Returns the underlying reqwest client.
    pub fn client(&self) -> &::reqwest::Client {
        &self.client
    }

    /// Returns the configured base URL, if any.
    pub fn base_url(&self) -> Option<&::url::Url> {
        self.base_url.as_ref()
    }
}

impl AsyncTransport for ReqwestTransport {
    #[allow(clippy::manual_async_fn)]
    fn send(
        &self,
        req: HttpRequest,
    ) -> impl std::future::Future<Output = Result<HttpResponse, HttpFailure>> + Send {
        async move {
            let (parts, body) = req.into_parts();
            let url = resolve_url(&parts.uri, self.base_url.as_ref())?;

            let response = self
                .client
                .request(parts.method, url)
                .headers(parts.headers)
                .body(body)
                .send()
                .await
                .map_err(map_reqwest_error)?;

            let status = response.status();
            let headers = response.headers().clone();
            let body = response.bytes().await.map_err(map_reqwest_error)?;

            let mut response = http::Response::new(body);
            *response.status_mut() = status;
            *response.headers_mut() = headers;

            Ok(response)
        }
    }
}

fn map_reqwest_error(err: ::reqwest::Error) -> HttpFailure {
    if err.is_timeout() {
        HttpFailure::Timeout
    } else {
        HttpFailure::transport(err)
    }
}
