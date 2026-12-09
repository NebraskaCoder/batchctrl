//! The runner's side of its `Session` stream with the controller.
//!
//! [`connect`] dials the controller, opens the stream, sends `Hello`, and
//! waits for `Welcome`, which carries the ID the controller assigned this
//! connection. The returned [`Session`] keeps the stream open; the controller
//! will dispatch steps over it. Until then the runner just waits
//! for the session to end ([`Session::closed`]).
//!
//! The controller is not authenticated to the runner until there is TLS (the
//! runner only connects to loopback URLs meanwhile), so what it sends is
//! validated before it is used or logged, like a runner's messages are on the
//! controller.

use crate::auth::{BearerToken, TokenHeaderError};
use batchctrl_core::protocol::v1;
use batchctrl_core::protocol::v1::controller_message::Message;
use batchctrl_core::protocol::v1::runner_service_client::RunnerServiceClient;
use batchctrl_core::protocol::{MAX_MESSAGE_BYTES, ProtocolError};
use batchctrl_core::secret::Secret;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::transport::Endpoint;
use tonic::{Code, Status, Streaming};

/// How long the runner waits for `Welcome` after sending `Hello`.
pub const WELCOME_TIMEOUT: Duration = Duration::from_secs(10);

/// Messages queued for the controller before the runner waits for it to read.
const OUTBOUND_BUFFER: usize = 16;

/// Why a session could not start, or how it ended.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    /// The runner's name or version is not a valid label.
    #[error("invalid runner name")]
    InvalidName(#[source] ProtocolError),
    /// The token can't be sent in a header.
    #[error(transparent)]
    InvalidToken(#[from] TokenHeaderError),
    /// The controller could not be reached.
    #[error("cannot reach the controller")]
    Unreachable(#[source] tonic::transport::Error),
    /// The controller refused the runner's token.
    #[error("the controller rejected the token")]
    Rejected,
    /// The controller refused the session for another reason.
    #[error("the controller refused the session ({code:?}): {message}")]
    Refused {
        /// The gRPC status code.
        code: Code,
        /// The controller's explanation, with control characters escaped.
        message: String,
    },
    /// The controller did not send `Welcome` in time ([`WELCOME_TIMEOUT`]).
    #[error("the controller did not answer in time")]
    NoWelcome,
    /// The controller's first message is not a valid `Welcome`.
    #[error("the controller sent an invalid Welcome")]
    InvalidWelcome(#[source] Option<ProtocolError>),
    /// The controller sent a message the runner doesn't expect yet.
    #[error("unexpected message from the controller")]
    Unexpected,
    /// The controller ended the session.
    #[error("the controller ended the session")]
    Ended,
    /// The connection to the controller failed.
    #[error("lost connection to the controller: {0}")]
    Lost(String),
}

impl SessionError {
    /// The error for a call the controller ended with `status`.
    fn from_status(status: &Status) -> Self {
        if status.code() == Code::Unauthenticated {
            Self::Rejected
        } else {
            Self::Refused {
                code: status.code(),
                message: escaped(status.message()),
            }
        }
    }
}

/// `text` from the other side (or about it), with control characters
/// escaped so it can't forge log lines or rewrite the terminal.
fn escaped(text: &str) -> String {
    text.escape_debug().to_string()
}

/// An open, registered session with the controller.
#[derive(Debug)]
pub struct Session {
    /// The ID the controller assigned this connection.
    runner_id: String,
    /// The controller's software version.
    controller_version: String,
    /// Messages from the controller.
    inbound: Streaming<v1::ControllerMessage>,
    /// The runner's side of the stream. Held, not used yet: dropping it
    /// would tell the controller the runner is done.
    _outbound: mpsc::Sender<v1::RunnerMessage>,
}

impl Session {
    /// The ID the controller assigned this connection.
    #[must_use]
    pub fn runner_id(&self) -> &str {
        &self.runner_id
    }

    /// The controller's software version.
    #[must_use]
    pub fn controller_version(&self) -> &str {
        &self.controller_version
    }

    /// Waits until the session ends and returns why. It never ends well:
    /// the controller doesn't end a session it wants to keep, and it sends
    /// nothing else yet.
    pub async fn closed(mut self) -> SessionError {
        match self.inbound.message().await {
            Ok(Some(_)) => SessionError::Unexpected,
            Ok(None) => SessionError::Ended,
            Err(status) => SessionError::Lost(escaped(status.message())),
        }
    }
}

/// Connects to the controller at `endpoint` as a runner named `name`,
/// authenticating with `token`, and registers (`Hello` → `Welcome`).
///
/// # Errors
///
/// [`SessionError::InvalidName`] or [`SessionError::InvalidToken`] before
/// anything is sent; [`SessionError::Unreachable`] if the controller can't
/// be reached; [`SessionError::Rejected`] for a wrong token;
/// [`SessionError::Refused`] if the controller refuses for another reason;
/// [`SessionError::NoWelcome`] or [`SessionError::InvalidWelcome`] if it
/// doesn't answer properly.
pub async fn connect(
    endpoint: Endpoint,
    token: &Secret,
    name: String,
) -> Result<Session, SessionError> {
    connect_within(endpoint, token, name, WELCOME_TIMEOUT).await
}

/// [`connect`], waiting up to `timeout` (instead of [`WELCOME_TIMEOUT`])
/// for `Welcome`. Tests use a short one.
///
/// # Errors
///
/// As for [`connect`].
pub async fn connect_within(
    endpoint: Endpoint,
    token: &Secret,
    name: String,
    timeout: Duration,
) -> Result<Session, SessionError> {
    let hello = v1::Hello::new(name, env!("CARGO_PKG_VERSION").to_owned())
        .map_err(SessionError::InvalidName)?;
    let auth = BearerToken::new(token)?;
    let channel = endpoint
        .connect()
        .await
        .map_err(SessionError::Unreachable)?;
    let mut client = RunnerServiceClient::with_interceptor(channel, auth)
        .max_decoding_message_size(MAX_MESSAGE_BYTES)
        .max_encoding_message_size(MAX_MESSAGE_BYTES);

    // Queue `Hello` before opening the call: the controller answers the call
    // only once it has read `Hello`.
    let (outbound, receiver) = mpsc::channel(OUTBOUND_BUFFER);
    // Can't fail: the channel is new, so it has room, and its receiver is
    // alive (used below).
    let _ = outbound.try_send(hello.into());
    let handshake = async {
        let mut inbound = client
            .session(ReceiverStream::new(receiver))
            .await
            .map_err(|status| SessionError::from_status(&status))?
            .into_inner();
        let first = inbound
            .message()
            .await
            .map_err(|status| SessionError::from_status(&status))?;
        let Some(Message::Welcome(welcome)) = first.and_then(|message| message.message) else {
            return Err(SessionError::InvalidWelcome(None));
        };
        let (controller_version, runner_id) = welcome
            .into_parts()
            .map_err(|error| SessionError::InvalidWelcome(Some(error)))?;
        Ok(Session {
            runner_id,
            controller_version,
            inbound,
            _outbound: outbound,
        })
    };
    tokio::time::timeout(timeout, handshake)
        .await
        .map_err(|_| SessionError::NoWelcome)?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_map_to_clear_errors() {
        let rejected = SessionError::from_status(&Status::unauthenticated("x"));
        assert!(matches!(rejected, SessionError::Rejected));
        assert_eq!(rejected.to_string(), "the controller rejected the token");

        let refused = SessionError::from_status(&Status::invalid_argument("bad\nname"));
        assert_eq!(
            refused.to_string(),
            "the controller refused the session (InvalidArgument): bad\\nname"
        );
    }
}
