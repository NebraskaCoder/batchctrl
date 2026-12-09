//! Conversions for `StepFinished`, the runner's report of how a step ended,
//! and the structured [`StepError`] it carries when there is no outcome.
//!
//! An error kind the controller does not recognize (from a newer runner, or
//! left `UNSPECIFIED`) is not rejected: it becomes [`StepErrorKind::Other`],
//! keeping its detail, so the report is never lost.

use super::convert::{ProtocolError, stream_from_wire};
use super::v1;
use super::v1::step_finished::Outcome;
use crate::step::{StepError, StepErrorKind, StepOutcome};

/// The field name an `UnrecognizedValue` gives for an unrecognized
/// [`StepErrorKind`].
pub const STEP_ERROR_KIND_FIELD: &str = "StepFinished.error.kind";

impl From<&StepError> for v1::StepError {
    fn from(error: &StepError) -> Self {
        let (kind, stream) = match error.kind() {
            StepErrorKind::StartFailed => (v1::StepErrorKind::StartFailed.into(), None),
            StepErrorKind::OutputFailed { stream } => (
                v1::StepErrorKind::OutputFailed.into(),
                Some(v1::OutputStream::from(stream).into()),
            ),
            StepErrorKind::WaitFailed => (v1::StepErrorKind::WaitFailed.into(), None),
            StepErrorKind::UnknownExitStatus => (v1::StepErrorKind::UnknownExitStatus.into(), None),
            StepErrorKind::Other { value } => (value, None),
        };
        Self {
            kind,
            detail: error.detail().to_owned(),
            stream,
        }
    }
}

impl TryFrom<v1::StepError> for StepError {
    type Error = ProtocolError;

    fn try_from(error: v1::StepError) -> Result<Self, ProtocolError> {
        let kind = match v1::StepErrorKind::try_from(error.kind) {
            Ok(v1::StepErrorKind::StartFailed) => StepErrorKind::StartFailed,
            Ok(v1::StepErrorKind::OutputFailed) => StepErrorKind::OutputFailed {
                stream: stream_from_wire(
                    error.stream.ok_or(ProtocolError::MissingField("stream"))?,
                )?,
            },
            Ok(v1::StepErrorKind::WaitFailed) => StepErrorKind::WaitFailed,
            Ok(v1::StepErrorKind::UnknownExitStatus) => StepErrorKind::UnknownExitStatus,
            Ok(v1::StepErrorKind::Unspecified) | Err(_) => {
                StepErrorKind::Other { value: error.kind }
            }
        };
        // `StepError::new` caps the detail, which came from the other side.
        Ok(Self::new(kind, error.detail))
    }
}

impl v1::StepFinished {
    /// A message reporting how attempt `attempt_id` ended: its outcome, or
    /// why the runner could not run it to one.
    #[must_use]
    pub fn new(attempt_id: String, result: &Result<StepOutcome, StepError>) -> Self {
        let outcome = match result {
            Ok(StepOutcome::Exited { code }) => Outcome::ExitCode(*code),
            Ok(StepOutcome::Signaled { signal }) => Outcome::Signal(*signal),
            Err(error) => Outcome::Error(error.into()),
        };
        Self {
            attempt_id,
            outcome: Some(outcome),
        }
    }

    /// The attempt ID and how it ended. An error kind this version does not
    /// recognize comes back as [`StepErrorKind::Other`].
    ///
    /// # Errors
    ///
    /// [`ProtocolError::MissingField`] if the outcome is not set, or an output
    /// failure names no stream; [`ProtocolError::UnknownStream`] if it names
    /// an unknown one.
    pub fn into_parts(self) -> Result<(String, Result<StepOutcome, StepError>), ProtocolError> {
        let result = match self.outcome.ok_or(ProtocolError::MissingField("outcome"))? {
            Outcome::ExitCode(code) => Ok(StepOutcome::Exited { code }),
            Outcome::Signal(signal) => Ok(StepOutcome::Signaled { signal }),
            Outcome::Error(error) => Err(error.try_into()?),
        };
        Ok((self.attempt_id, result))
    }
}

impl From<v1::StepFinished> for v1::RunnerMessage {
    fn from(finished: v1::StepFinished) -> Self {
        Self {
            message: Some(v1::runner_message::Message::StepFinished(finished)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::step::{MAX_DETAIL_BYTES, OutputStream};

    fn round_trip(result: &Result<StepOutcome, StepError>) -> Result<StepOutcome, StepError> {
        let (attempt_id, result) = v1::StepFinished::new("a".to_owned(), result)
            .into_parts()
            .unwrap();
        assert_eq!(attempt_id, "a");
        result
    }

    fn wire_error(kind: i32, stream: Option<i32>) -> v1::StepFinished {
        v1::StepFinished {
            attempt_id: "a".to_owned(),
            outcome: Some(Outcome::Error(v1::StepError {
                kind,
                detail: "boom".to_owned(),
                stream,
            })),
        }
    }

    #[test]
    fn every_outcome_round_trips() {
        for result in [
            Ok(StepOutcome::Exited { code: 3 }),
            Ok(StepOutcome::Signaled { signal: 9 }),
        ] {
            assert_eq!(round_trip(&result), result);
        }
    }

    #[test]
    fn every_error_kind_round_trips() {
        let kinds = [
            StepErrorKind::StartFailed,
            StepErrorKind::OutputFailed {
                stream: OutputStream::Stdout,
            },
            StepErrorKind::OutputFailed {
                stream: OutputStream::Stderr,
            },
            StepErrorKind::WaitFailed,
            StepErrorKind::UnknownExitStatus,
            StepErrorKind::Other { value: 42 },
        ];
        for kind in kinds {
            let result = Err(StepError::new(kind, "boom"));
            assert_eq!(round_trip(&result), result);
        }
    }

    #[test]
    fn stream_is_sent_only_for_output_failures() {
        let error = v1::StepError::from(&StepError::new(StepErrorKind::WaitFailed, ""));
        assert_eq!(error.stream, None);
    }

    #[test]
    fn unknown_kind_becomes_other() {
        let (_, result) = wire_error(42, None).into_parts().unwrap();
        let error = result.unwrap_err();
        assert_eq!(error.kind(), StepErrorKind::Other { value: 42 });
        assert_eq!(error.detail(), "boom");
    }

    #[test]
    fn unspecified_kind_becomes_other() {
        let (_, result) = wire_error(0, None).into_parts().unwrap();
        assert_eq!(
            result.unwrap_err().kind(),
            StepErrorKind::Other { value: 0 }
        );
    }

    #[test]
    fn output_failure_without_stream_is_rejected() {
        let message = wire_error(v1::StepErrorKind::OutputFailed.into(), None);
        assert_eq!(
            message.into_parts(),
            Err(ProtocolError::MissingField("stream"))
        );
    }

    #[test]
    fn output_failure_with_unknown_stream_is_rejected() {
        let message = wire_error(v1::StepErrorKind::OutputFailed.into(), Some(7));
        assert_eq!(message.into_parts(), Err(ProtocolError::UnknownStream(7)));
    }

    #[test]
    fn long_detail_from_the_wire_is_cut() {
        let mut message = wire_error(v1::StepErrorKind::WaitFailed.into(), None);
        if let Some(Outcome::Error(error)) = &mut message.outcome {
            error.detail = "x".repeat(MAX_DETAIL_BYTES * 2);
        }
        let (_, result) = message.into_parts().unwrap();
        assert_eq!(result.unwrap_err().detail().len(), MAX_DETAIL_BYTES);
    }

    #[test]
    fn missing_outcome_is_rejected() {
        let message = v1::StepFinished {
            attempt_id: "a".to_owned(),
            outcome: None,
        };
        assert_eq!(
            message.into_parts(),
            Err(ProtocolError::MissingField("outcome"))
        );
    }

    #[test]
    fn wraps_into_a_runner_message() {
        let finished = v1::StepFinished::new("a".to_owned(), &Ok(StepOutcome::Exited { code: 0 }));
        let message = v1::RunnerMessage::from(finished.clone());
        assert_eq!(
            message.message,
            Some(v1::runner_message::Message::StepFinished(finished))
        );
    }
}
