//! Which controller URLs the runner will connect to.
//!
//! Until the runner link has TLS, the runner token and dispatched commands
//! travel in plaintext, so the runner only connects to a controller on the
//! same machine: an `http://` URL whose host is `localhost` or a loopback IP.
//! This mirrors the controller, which only listens on loopback addresses.

use std::net::IpAddr;
use std::time::Duration;
use tonic::transport::Endpoint;

/// How long the runner waits for the controller to accept its connection.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Why a controller URL was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UrlError {
    /// The text is not a URL with a scheme and a host.
    #[error("`{0}` is not a valid controller URL (expected e.g. http://127.0.0.1:7420)")]
    Invalid(String),
    /// The URL's scheme is not `http`.
    #[error("refusing `{0}`: only http:// URLs are supported until the runner link has TLS")]
    UnsupportedScheme(String),
    /// The URL's host is reachable over a network.
    #[error(
        "refusing `{0}`: only loopback hosts (localhost, 127.0.0.1, [::1]) are allowed \
         until the runner link has TLS"
    )]
    NotLoopback(String),
}

/// Returns an endpoint for `url` if the runner may connect to it: an
/// `http://` URL with a loopback host.
///
/// # Errors
///
/// [`UrlError::Invalid`] if `url` doesn't parse or lacks a scheme or host,
/// [`UrlError::UnsupportedScheme`] for any scheme but `http`, and
/// [`UrlError::NotLoopback`] for any other host.
pub fn check_controller_url(url: &str) -> Result<Endpoint, UrlError> {
    let invalid = || UrlError::Invalid(url.to_owned());
    let endpoint = Endpoint::from_shared(url.to_owned()).map_err(|_| invalid())?;
    let uri = endpoint.uri();
    let (Some(scheme), Some(host)) = (uri.scheme_str(), uri.host()) else {
        return Err(invalid());
    };
    if scheme != "http" {
        return Err(UrlError::UnsupportedScheme(url.to_owned()));
    }
    if !is_loopback_host(host) {
        return Err(UrlError::NotLoopback(url.to_owned()));
    }
    Ok(endpoint.connect_timeout(CONNECT_TIMEOUT))
}

/// Whether `host` (as it appears in a URL, IPv6 in brackets) names this
/// machine.
fn is_loopback_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    let ip = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(host);
    ip.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_urls_are_allowed() {
        for url in [
            "http://127.0.0.1:7420",
            "http://127.1.2.3:7420/",
            "http://[::1]:7420",
            "http://localhost:7420",
            "http://LOCALHOST:7420",
        ] {
            assert!(check_controller_url(url).is_ok(), "{url}");
        }
    }

    #[test]
    fn network_hosts_are_refused() {
        for url in [
            "http://0.0.0.0:7420",
            "http://[::]:7420",
            "http://192.168.1.10:7420",
            "http://controller.example.com:7420",
            "http://localhost.example.com:7420",
        ] {
            assert_eq!(
                check_controller_url(url).unwrap_err(),
                UrlError::NotLoopback(url.to_owned()),
                "{url}"
            );
        }
    }

    #[test]
    fn other_schemes_are_refused() {
        for url in ["https://127.0.0.1:7420", "ftp://127.0.0.1:7420"] {
            assert_eq!(
                check_controller_url(url).unwrap_err(),
                UrlError::UnsupportedScheme(url.to_owned()),
                "{url}"
            );
        }
    }

    #[test]
    fn junk_is_invalid() {
        for url in ["", "not a url", "127.0.0.1:7420", "/just/a/path"] {
            assert_eq!(
                check_controller_url(url).unwrap_err(),
                UrlError::Invalid(url.to_owned()),
                "{url:?}"
            );
        }
    }

    #[test]
    fn errors_explain_why() {
        let message = check_controller_url("http://10.0.0.1:7420")
            .unwrap_err()
            .to_string();
        assert!(
            message.contains("10.0.0.1") && message.contains("TLS"),
            "{message}"
        );
    }
}
