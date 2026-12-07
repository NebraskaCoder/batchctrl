//! The session handshake: the runner's `Hello` and the controller's
//! `Welcome`, built and validated like the other messages (see
//! [`protocol`](super)).
//!
//! Both carry short labels (a runner name, software versions) that end up in
//! logs and, later, the UI. They come from the other side, so they are
//! checked: 1 to [`MAX_LABEL_CHARS`] characters and no control characters,
//! which keeps a peer from forging log lines (with a newline) or
//! rewriting a terminal (with escape sequences).

use super::convert::ProtocolError;
use super::v1;

/// The most characters a handshake label may have.
pub const MAX_LABEL_CHARS: usize = 64;

/// Returns `value` if it is a valid label for `field`.
fn check_label(field: &'static str, value: String) -> Result<String, ProtocolError> {
    let length = value.chars().count();
    if length == 0 || length > MAX_LABEL_CHARS || value.chars().any(char::is_control) {
        return Err(ProtocolError::InvalidLabel(field));
    }
    Ok(value)
}

impl v1::Hello {
    /// A `Hello` from a runner named `runner_name` running software version
    /// `runner_version`.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] if either label is empty, too long, or
    /// contains a control character.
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
    /// [`ProtocolError::InvalidLabel`] if either label is empty, too long, or
    /// contains a control character.
    pub fn into_parts(self) -> Result<(String, String), ProtocolError> {
        let hello = self.validated()?;
        Ok((hello.runner_name, hello.runner_version))
    }

    /// `self` with both labels checked.
    fn validated(self) -> Result<Self, ProtocolError> {
        Ok(Self {
            runner_name: check_label("runner_name", self.runner_name)?,
            runner_version: check_label("runner_version", self.runner_version)?,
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
    /// `controller_version`.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] if the version is empty, too long, or
    /// contains a control character.
    pub fn new(controller_version: String) -> Result<Self, ProtocolError> {
        Ok(Self {
            controller_version: check_label("controller_version", controller_version)?,
        })
    }

    /// The validated controller version.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] if the version is empty, too long, or
    /// contains a control character.
    pub fn into_parts(self) -> Result<String, ProtocolError> {
        check_label("controller_version", self.controller_version)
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

    fn hello(name: &str) -> Result<v1::Hello, ProtocolError> {
        v1::Hello::new(name.to_owned(), "0.1.0".to_owned())
    }

    #[test]
    fn hello_round_trips() {
        let parts = hello("build-01").unwrap().into_parts().unwrap();
        assert_eq!(parts, ("build-01".to_owned(), "0.1.0".to_owned()));
    }

    #[test]
    fn welcome_round_trips() {
        let welcome = v1::Welcome::new("0.1.0".to_owned()).unwrap();
        assert_eq!(welcome.into_parts().unwrap(), "0.1.0");
    }

    #[test]
    fn labels_up_to_the_limit_are_accepted() {
        let longest = "é".repeat(MAX_LABEL_CHARS); // counted in characters, not bytes
        assert!(hello(&longest).is_ok());
        assert!(hello("a name with spaces").is_ok());
    }

    #[test]
    fn bad_labels_are_rejected() {
        let too_long = "a".repeat(MAX_LABEL_CHARS + 1);
        for bad in [
            "",
            too_long.as_str(),
            "two\nlines",
            "\u{1b}[2J",
            "tab\there",
        ] {
            assert_eq!(
                hello(bad).unwrap_err(),
                ProtocolError::InvalidLabel("runner_name"),
                "{bad:?}"
            );
        }
        let bad_version = v1::Hello::new("ok".to_owned(), String::new());
        assert_eq!(
            bad_version.unwrap_err(),
            ProtocolError::InvalidLabel("runner_version")
        );
        let bad_welcome = v1::Welcome::new("\r".to_owned());
        assert_eq!(
            bad_welcome.unwrap_err(),
            ProtocolError::InvalidLabel("controller_version")
        );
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
            controller_version: String::new(),
        };
        assert!(welcome.into_parts().is_err());
    }

    #[test]
    fn handshake_messages_wrap_into_stream_messages() {
        let hello = hello("r").unwrap();
        let message = v1::RunnerMessage::from(hello.clone());
        assert_eq!(message.message, Some(runner_message::Message::Hello(hello)));
        let welcome = v1::Welcome::new("1".to_owned()).unwrap();
        let message = v1::ControllerMessage::from(welcome.clone());
        assert_eq!(
            message.message,
            Some(controller_message::Message::Welcome(welcome))
        );
    }
}
