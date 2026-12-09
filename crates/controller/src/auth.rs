//! Runner authentication: every call must carry the shared runner token as
//! `authorization: Bearer <token>`.
//!
//! [`TokenCheck`] is a tonic *interceptor*: tonic runs it on each incoming
//! call before the call reaches the service, and a rejected call never does.
//! The token is compared in constant time, so how long a rejection takes
//! reveals nothing about how much of a guess was right. (Only the length can
//! leak, since tokens of different lengths are rejected straight away; a
//! random token of a fixed length gives nothing away by that.)

use batchctrl_core::secret::Secret;
use subtle::ConstantTimeEq;
use tonic::metadata::MetadataMap;
use tonic::service::Interceptor;
use tonic::{Request, Status};

/// The fewest characters a runner token may have (for example the 64 hex
/// characters of `openssl rand -hex 32`).
pub const MIN_TOKEN_CHARS: usize = 32;

/// Why a token can't be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AuthError {
    /// The token is shorter than [`MIN_TOKEN_CHARS`].
    #[error(
        "the runner token must be at least {MIN_TOKEN_CHARS} characters \
         (generate one with `openssl rand -hex 32`)"
    )]
    TokenTooShort,
}

/// Accepts only calls that present the expected runner token.
#[derive(Debug, Clone)]
pub struct TokenCheck {
    /// The token runners must present.
    expected: Secret,
}

impl TokenCheck {
    /// A check that accepts `token`.
    ///
    /// # Errors
    ///
    /// [`AuthError::TokenTooShort`] if `token` has fewer than
    /// [`MIN_TOKEN_CHARS`] characters.
    pub fn new(token: Secret) -> Result<Self, AuthError> {
        if token.expose().chars().count() < MIN_TOKEN_CHARS {
            return Err(AuthError::TokenTooShort);
        }
        Ok(Self { expected: token })
    }

    /// Whether `metadata` carries `authorization: Bearer <expected token>`.
    fn is_authorized(&self, metadata: &MetadataMap) -> bool {
        let presented = metadata
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "));
        presented.is_some_and(|token| {
            token
                .as_bytes()
                .ct_eq(self.expected.expose().as_bytes())
                .into()
        })
    }
}

impl Interceptor for TokenCheck {
    /// Passes an authorized call on unchanged; rejects any other with
    /// `UNAUTHENTICATED` and a message that says nothing more.
    fn call(&mut self, request: Request<()>) -> Result<Request<()>, Status> {
        if self.is_authorized(request.metadata()) {
            Ok(request)
        } else {
            tracing::warn!(
                peer = ?request.remote_addr(),
                "rejected a runner call: missing or wrong token"
            );
            Err(Status::unauthenticated("unauthenticated"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "0123456789abcdef0123456789abcdef";

    fn check() -> TokenCheck {
        TokenCheck::new(Secret::new(TOKEN.to_owned())).unwrap()
    }

    /// A call carrying `authorization` set to `value`, if any.
    fn call(value: Option<&str>) -> Result<Request<()>, Status> {
        let mut request = Request::new(());
        if let Some(value) = value {
            request
                .metadata_mut()
                .insert("authorization", value.parse().unwrap());
        }
        check().call(request)
    }

    #[test]
    fn short_tokens_are_refused() {
        let short = Secret::new("a".repeat(MIN_TOKEN_CHARS - 1));
        assert_eq!(
            TokenCheck::new(short).unwrap_err(),
            AuthError::TokenTooShort
        );
        assert!(TokenCheck::new(Secret::new("a".repeat(MIN_TOKEN_CHARS))).is_ok());
    }

    #[test]
    fn the_right_token_passes() {
        assert!(call(Some(&format!("Bearer {TOKEN}"))).is_ok());
    }

    #[test]
    fn anything_else_is_unauthenticated() {
        let wrong = format!("Bearer {}x", &TOKEN[1..]);
        let longer = format!("Bearer {TOKEN}0");
        let no_scheme = TOKEN.to_owned();
        let basic = format!("Basic {TOKEN}");
        for value in [
            None,
            Some(wrong.as_str()),
            Some(&longer),
            Some(&no_scheme),
            Some(&basic),
        ] {
            let status = call(value).unwrap_err();
            assert_eq!(status.code(), tonic::Code::Unauthenticated, "{value:?}");
            assert_eq!(status.message(), "unauthenticated");
        }
    }

    #[test]
    fn a_non_text_header_is_unauthenticated() {
        let mut request = Request::new(());
        let binary = tonic::metadata::MetadataValue::try_from(&b"Bearer \xff"[..]).unwrap();
        request.metadata_mut().insert("authorization", binary);
        assert!(check().call(request).is_err());
    }

    #[test]
    fn debug_output_hides_the_token() {
        assert!(!format!("{:?}", check()).contains(TOKEN));
    }
}
