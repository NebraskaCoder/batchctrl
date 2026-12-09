//! `UnrecognizedValue`: the controller telling a runner that it did not
//! recognize a value the runner sent, so the runner can warn its operator
//! that the two likely run different versions.
//!
//! The field name is a label the runner logs, so it is checked like the
//! handshake labels: 1 to [`MAX_LABEL_CHARS`] characters and no control
//! characters.

use super::convert::ProtocolError;
use super::handshake::{MAX_LABEL_CHARS, check_label};
use super::v1;

impl v1::UnrecognizedValue {
    /// A notice that the controller did not recognize `value` in `field` of a
    /// message about attempt `attempt_id` (empty if not about an attempt).
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] if `field` is empty, longer than
    /// [`MAX_LABEL_CHARS`], or contains a control character.
    pub fn new(attempt_id: String, field: &str, value: i32) -> Result<Self, ProtocolError> {
        Ok(Self {
            attempt_id,
            field: check_label("field", field.to_owned(), MAX_LABEL_CHARS)?,
            value,
        })
    }

    /// The attempt ID, the validated field name, and the value, in that
    /// order.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::InvalidLabel`] under the same conditions as
    /// [`new`](Self::new).
    pub fn into_parts(self) -> Result<(String, String, i32), ProtocolError> {
        let field = check_label("field", self.field, MAX_LABEL_CHARS)?;
        Ok((self.attempt_id, field, self.value))
    }
}

impl From<v1::UnrecognizedValue> for v1::ControllerMessage {
    fn from(notice: v1::UnrecognizedValue) -> Self {
        Self {
            message: Some(v1::controller_message::Message::UnrecognizedValue(notice)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::STEP_ERROR_KIND_FIELD;

    #[test]
    fn round_trips() {
        let notice = v1::UnrecognizedValue::new("a".to_owned(), STEP_ERROR_KIND_FIELD, 42).unwrap();
        assert_eq!(
            notice.into_parts().unwrap(),
            ("a".to_owned(), STEP_ERROR_KIND_FIELD.to_owned(), 42)
        );
    }

    #[test]
    fn invalid_field_is_rejected_both_ways() {
        let invalid = ProtocolError::InvalidLabel {
            field: "field",
            max: MAX_LABEL_CHARS,
        };
        assert_eq!(
            v1::UnrecognizedValue::new(String::new(), "bad\nfield", 1),
            Err(invalid.clone())
        );
        let notice = v1::UnrecognizedValue {
            attempt_id: String::new(),
            field: "\u{1b}[2J".to_owned(),
            value: 1,
        };
        assert_eq!(notice.into_parts(), Err(invalid));
    }

    #[test]
    fn wraps_into_a_controller_message() {
        let notice = v1::UnrecognizedValue::new(String::new(), "f", 1).unwrap();
        let message = v1::ControllerMessage::from(notice.clone());
        assert_eq!(
            message.message,
            Some(v1::controller_message::Message::UnrecognizedValue(notice))
        );
    }
}
