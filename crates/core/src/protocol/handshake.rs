//! The session handshake: the runner's `Hello` and the controller's
//! `Welcome`, built and validated like the other messages (see
//! [`protocol`](super)).
//!
//! Both carry short labels (a runner name, software versions, the runner's
//! ID) that end up in logs and, later, the UI. They come from the other side,
//! so they are checked: not empty, not too long, and no control characters,
//! which keeps a peer from forging log lines (with a newline) or rewriting a
//! terminal (with escape sequences). Names get [`MAX_NAME_CHARS`], enough for
//! any fully qualified hostname; other labels get [`MAX_LABEL_CHARS`].

use super::convert::ProtocolError;
use super::v1;

/// The most characters a runner name may have: room for any fully qualified
/// hostname (DNS allows at most 253).
pub const MAX_NAME_CHARS: usize = 255;

/// The most characters any other handshake label (a version, an ID) may have.
pub const MAX_LABEL_CHARS: usize = 64;

/// Returns `value` if it is a valid label for `field`: 1 to `max` characters
/// and no control characters.
pub(super) fn check_label(
    field: &'static str,
    value: String,
    max: usize,
) -> Result<String, ProtocolError> {
    let length = value.chars().count();
    if length == 0 || length > max || value.chars().any(char::is_control) {
        return Err(ProtocolError::InvalidLabel { field, max });
    }
    Ok(value)
}

/// Returns `name` if it is a valid runner name: 1 to [`MAX_NAME_CHARS`]
/// characters and no control characters. The same rule `Hello` applies, for
/// a runner checking a name before it uses one.
///
/// # Errors
///
/// [`ProtocolError::InvalidLabel`] if the name is empty, too long, or
/// contains a control character.
pub fn check_runner_name(name: String) -> Result<String, ProtocolError> {
    check_label("runner_name", name, MAX_NAME_CHARS)
}

impl v1::Hello {
    /// A `Hello` from a runner named `runner_name` running software version
    /// `runner_version`.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] if the name is empty, longer than
    /// [`MAX_NAME_CHARS`], or contains a control character, or the version
    /// is empty, longer than [`MAX_LABEL_CHARS`], or contains one.
    pub fn new(runner_name: String, runner_version: String) -> Result<Self, ProtocolError> {
        Self {
            runner_name,
            runner_version,
        }
        .validated()
    }

    /// The validated runner name and version, in that order.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] under the same conditions as
    /// [`new`](Self::new).
    pub fn into_parts(self) -> Result<(String, String), ProtocolError> {
        let hello = self.validated()?;
        Ok((hello.runner_name, hello.runner_version))
    }

    /// `self` with both labels checked.
    fn validated(self) -> Result<Self, ProtocolError> {
        Ok(Self {
            runner_name: check_runner_name(self.runner_name)?,
            runner_version: check_label("runner_version", self.runner_version, MAX_LABEL_CHARS)?,
        })
    }
}

impl From<v1::Hello> for v1::RunnerMessage {
    fn from(hello: v1::Hello) -> Self {
        Self {
            message: Some(v1::runner_message::Message::Hello(hello)),
        }
    }
}

impl v1::Welcome {
    /// A `Welcome` from a controller running software version
    /// `controller_version`, telling the runner its ID, `runner_id`.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] if either label is empty, longer than
    /// [`MAX_LABEL_CHARS`], or contains a control character.
    pub fn new(controller_version: String, runner_id: String) -> Result<Self, ProtocolError> {
        Self {
            controller_version,
            runner_id,
        }
        .validated()
    }

    /// The validated controller version and runner ID, in that order.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] under the same conditions as
    /// [`new`](Self::new).
    pub fn into_parts(self) -> Result<(String, String), ProtocolError> {
        let welcome = self.validated()?;
        Ok((welcome.controller_version, welcome.runner_id))
    }

    /// `self` with both labels checked.
    fn validated(self) -> Result<Self, ProtocolError> {
        Ok(Self {
            controller_version: check_label(
                "controller_version",
                self.controller_version,
                MAX_LABEL_CHARS,
            )?,
            runner_id: check_label("runner_id", self.runner_id, MAX_LABEL_CHARS)?,
        })
    }
}

impl From<v1::Welcome> for v1::ControllerMessage {
    fn from(welcome: v1::Welcome) -> Self {
        Self {
            message: Some(v1::controller_message::Message::Welcome(welcome)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::v1::{controller_message, runner_message};

    const ID: &str = "0193e1b2-7c4d-7a00-8000-000000000001";

    fn hello(name: &str) -> Result<v1::Hello, ProtocolError> {
        v1::Hello::new(name.to_owned(), "0.1.0".to_owned())
    }

    fn welcome(version: &str, id: &str) -> Result<v1::Welcome, ProtocolError> {
        v1::Welcome::new(version.to_owned(), id.to_owned())
    }

    fn invalid(field: &'static str, max: usize) -> ProtocolError {
        ProtocolError::InvalidLabel { field, max }
    }

    #[test]
    fn hello_round_trips() {
        let parts = hello("build-01").unwrap().into_parts().unwrap();
        assert_eq!(parts, ("build-01".to_owned(), "0.1.0".to_owned()));
    }

    #[test]
    fn welcome_round_trips() {
        let parts = welcome("0.1.0", ID).unwrap().into_parts().unwrap();
        assert_eq!(parts, ("0.1.0".to_owned(), ID.to_owned()));
    }

    #[test]
    fn labels_up_to_their_limit_are_accepted() {
        // Counted in characters, not bytes.
        assert!(hello(&"é".repeat(MAX_NAME_CHARS)).is_ok());
        assert!(hello("a name with spaces").is_ok());
        assert!(hello("build-01.ci.example.com").is_ok());
        assert!(welcome(&"é".repeat(MAX_LABEL_CHARS), &"é".repeat(MAX_LABEL_CHARS)).is_ok());
    }

    #[test]
    fn bad_names_are_rejected() {
        let too_long = "a".repeat(MAX_NAME_CHARS + 1);
        for bad in [
            "",
            too_long.as_str(),
            "two\nlines",
            "\u{1b}[2J",
            "tab\there",
        ] {
            assert_eq!(
                hello(bad).unwrap_err(),
                invalid("runner_name", MAX_NAME_CHARS),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn names_can_be_checked_on_their_own() {
        assert_eq!(
            check_runner_name("build-01".to_owned()).unwrap(),
            "build-01"
        );
        assert!(check_runner_name("a\nb".to_owned()).is_err());
    }

    #[test]
    fn other_bad_labels_are_rejected() {
        let too_long = "a".repeat(MAX_LABEL_CHARS + 1);
        assert_eq!(
            v1::Hello::new("ok".to_owned(), too_long.clone()).unwrap_err(),
            invalid("runner_version", MAX_LABEL_CHARS)
        );
        assert_eq!(
            welcome("\r", ID).unwrap_err(),
            invalid("controller_version", MAX_LABEL_CHARS)
        );
        for bad in ["", too_long.as_str(), "id\n"] {
            assert_eq!(
                welcome("0.1.0", bad).unwrap_err(),
                invalid("runner_id", MAX_LABEL_CHARS),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn received_messages_are_validated_too() {
        // Messages built by a peer skip `new`; `into_parts` still checks them.
        let hello = v1::Hello {
            runner_name: "evil\n".to_owned(),
            runner_version: "1".to_owned(),
        };
        assert!(hello.into_parts().is_err());
        let welcome = v1::Welcome {
            controller_version: "0.1.0".to_owned(),
            runner_id: String::new(),
        };
        assert!(welcome.into_parts().is_err());
    }

    #[test]
    fn handshake_messages_wrap_into_stream_messages() {
        let hello = hello("r").unwrap();
        let message = v1::RunnerMessage::from(hello.clone());
        assert_eq!(message.message, Some(runner_message::Message::Hello(hello)));
        let welcome = welcome("1", ID).unwrap();
        let message = v1::ControllerMessage::from(welcome.clone());
        assert_eq!(
            message.message,
            Some(controller_message::Message::Welcome(welcome))
        );
    }
}
