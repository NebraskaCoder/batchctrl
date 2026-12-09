//! The runner's side of the token check: every call to the controller
//! carries `authorization: Bearer <token>`.
//!
//! [`BearerToken`] is a tonic *interceptor*: tonic runs it on each outgoing
//! call before the call is sent. The header value is marked *sensitive*,
//! which keeps tonic and the HTTP/2 layer beneath it from printing it in
//! debug output or compressing it into a shared header table.

use batchctrl_core::secret::Secret;
use tonic::metadata::{Ascii, MetadataValue};
use tonic::service::Interceptor;
use tonic::{Request, Status};

/// Why the token can't be sent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TokenHeaderError {
    /// The token has characters an HTTP header can't carry.
    #[error("the runner token must be printable ASCII to be sent in a header")]
    NotPrintableAscii,
}

/// Adds the runner token to every call.
#[derive(Clone)]
pub struct BearerToken {
    /// The whole `authorization` value, `Bearer <token>`, marked sensitive.
    header: MetadataValue<Ascii>,
}

impl BearerToken {
    /// An interceptor that sends `token`.
    ///
    /// # Errors
    ///
    /// [`TokenHeaderError::NotPrintableAscii`] if `token` contains anything
    /// but printable ASCII.
    pub fn new(token: &Secret) -> Result<Self, TokenHeaderError> {
        let mut header: MetadataValue<Ascii> = format!("Bearer {}", token.expose())
            .parse()
            .map_err(|_| TokenHeaderError::NotPrintableAscii)?;
        header.set_sensitive(true);
        Ok(Self { header })
    }
}

impl std::fmt::Debug for BearerToken {
    /// Never prints the token.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BearerToken([redacted])")
    }
}

impl Interceptor for BearerToken {
    /// Adds the `authorization` header; never fails.
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        request
            .metadata_mut()
            .insert("authorization", self.header.clone());
        Ok(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "0123456789abcdef0123456789abcdef";

    fn bearer(token: &str) -> Result<BearerToken, TokenHeaderError> {
        BearerToken::new(&Secret::new(token.to_owned()))
    }

    #[test]
    fn calls_carry_the_token_marked_sensitive() {
        let request = bearer(TOKEN).unwrap().call(Request::new(())).unwrap();
        let header = request.metadata().get("authorization").unwrap();
        assert_eq!(header.to_str().unwrap(), format!("Bearer {TOKEN}"));
        assert!(header.is_sensitive());
    }

    #[test]
    fn tokens_a_header_cannot_carry_are_refused() {
        for bad in ["line\nbreak", "carriage\rreturn", "naïve"] {
            assert_eq!(
                bearer(bad).unwrap_err(),
                TokenHeaderError::NotPrintableAscii,
                "{bad:?}"
            );
        }
    }

    #[test]
    fn debug_output_hides_the_token() {
        let printed = format!("{:?}", bearer(TOKEN).unwrap());
        assert_eq!(printed, "BearerToken([redacted])");
    }
}
