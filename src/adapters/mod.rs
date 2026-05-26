//! Feature-gated transport adapters.

#[cfg(any(feature = "reqwest", feature = "ureq"))]
use crate::error::HttpFailure;

#[cfg(feature = "reqwest")]
/// Async reqwest transport adapter.
pub mod reqwest;

#[cfg(feature = "ureq")]
/// Blocking ureq transport adapter.
pub mod ureq;

#[cfg(any(feature = "reqwest", feature = "ureq"))]
fn resolve_url(uri: &http::Uri, base_url: Option<&url::Url>) -> Result<url::Url, HttpFailure> {
    if uri.scheme().is_some() && uri.authority().is_some() {
        return uri
            .to_string()
            .parse()
            .map_err(|err| HttpFailure::InvalidRequest(format!("invalid absolute URI: {err}")));
    }

    let base_url = base_url.ok_or_else(|| {
        HttpFailure::InvalidRequest(format!("relative URI requires a base URL: {uri}"))
    })?;

    base_url.join(&uri.to_string()).map_err(|err| {
        HttpFailure::InvalidRequest(format!("failed to resolve relative URI: {err}"))
    })
}
