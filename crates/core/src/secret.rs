//! A wrapper for secret values (tokens, passwords, keys) that never prints
//! them.
//!
//! Wrap a secret in [`Secret`] as soon as it enters the program and keep it
//! wrapped: its `Debug` and `Display` output is `[redacted]`, so logging or
//! formatting it by mistake leaks nothing. The value itself is reachable only
//! through [`Secret::expose`], which makes every real use easy to find in
//! review.

use std::fmt;

/// What a [`Secret`] prints instead of its value.
const REDACTED: &str = "[redacted]";

/// A secret string whose `Debug` and `Display` output is `[redacted]`.
///
/// # Examples
///
/// ```
/// use batchctrl_core::secret::Secret;
///
/// let token = Secret::new("s3cr3t".to_owned());
/// assert_eq!(format!("{token} {token:?}"), "[redacted] [redacted]");
/// assert_eq!(token.expose(), "s3cr3t");
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Wraps `value`.
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// Returns the secret value. Use it only where the value is needed (for
    /// example to compare or send it), never to log or display it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(REDACTED)
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(REDACTED)
    }
}

#[cfg(test)]
mod tests {
    use super::Secret;

    #[test]
    fn debug_and_display_are_redacted() {
        let secret = Secret::new("hunter2".to_owned());
        assert_eq!(format!("{secret}"), "[redacted]");
        assert_eq!(format!("{secret:?}"), "[redacted]");
        // Also when nested inside other types' Debug output.
        assert_eq!(format!("{:?}", Some(&secret)), "Some([redacted])");
    }

    #[test]
    fn expose_returns_the_value() {
        assert_eq!(Secret::new("hunter2".to_owned()).expose(), "hunter2");
    }
}
