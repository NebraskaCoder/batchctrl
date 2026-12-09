//! The runner's default name: the machine's hostname.
//!
//! A name is only a display label for logs and the UI; the controller
//! assigns each connection a unique ID. So two runners may share a name, but
//! the hostname makes the default a useful one.

use batchctrl_core::protocol::handshake::check_runner_name;
use std::ffi::OsString;

/// The name used when the hostname can't be used as one.
pub const FALLBACK_NAME: &str = "runner";

/// The machine's hostname if it is a valid runner name, otherwise
/// [`FALLBACK_NAME`] (with a warning logged).
#[must_use]
pub fn default_name() -> String {
    name_or_fallback(gethostname::gethostname())
}

/// `hostname` as a runner name, or [`FALLBACK_NAME`] if it can't be one.
fn name_or_fallback(hostname: OsString) -> String {
    name_from_hostname(hostname).unwrap_or_else(|| {
        tracing::warn!("the hostname is not a valid runner name; using `{FALLBACK_NAME}`");
        FALLBACK_NAME.to_owned()
    })
}

/// `hostname` as a runner name, if it is valid UTF-8 and a valid name.
fn name_from_hostname(hostname: OsString) -> Option<String> {
    check_runner_name(hostname.into_string().ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_normal_hostname_is_the_name() {
        let name = name_from_hostname(OsString::from("build-01.ci.example.com"));
        assert_eq!(name.as_deref(), Some("build-01.ci.example.com"));
    }

    #[test]
    fn unusable_hostnames_give_none() {
        assert_eq!(name_from_hostname(OsString::new()), None);
        assert_eq!(name_from_hostname(OsString::from("a\u{1b}b")), None);
        assert_eq!(name_from_hostname(OsString::from("a".repeat(256))), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_non_utf8_hostname_gives_none() {
        use std::os::unix::ffi::OsStringExt;
        assert_eq!(name_from_hostname(OsString::from_vec(vec![0xff])), None);
    }

    #[test]
    fn an_unusable_hostname_falls_back() {
        assert_eq!(name_or_fallback(OsString::new()), FALLBACK_NAME);
        assert_eq!(name_or_fallback(OsString::from("ok")), "ok");
    }

    #[test]
    fn the_default_is_always_a_valid_name() {
        assert!(check_runner_name(default_name()).is_ok());
    }
}
