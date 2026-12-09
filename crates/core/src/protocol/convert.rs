//! Conversions between the protocol's `v1` messages and the
//! [`step`](crate::step) types, validating messages from the other side.

use super::v1;
use super::v1::step_finished::Outcome;
use crate::step::{OutputLine, OutputStream, StepCommand, StepOutcome};
use std::path::PathBuf;

/// Why a protocol message could not be converted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProtocolError {
    /// A required field was not set.
    #[error("required field `{0}` is missing")]
    MissingField(&'static str),
    /// A field that must not be empty was empty.
    #[error("field `{0}` is empty")]
    EmptyField(&'static str),
    /// An output stream value this version does not know (or `UNSPECIFIED`).
    #[error("unknown output stream value {0}")]
    UnknownStream(i32),
    /// A working directory that cannot be sent: protocol strings are UTF-8.
    #[error("working directory {} is not valid UTF-8", .0.display())]
    NonUtf8WorkingDir(PathBuf),
    /// A handshake label (such as the runner name) that is empty, too long,
    /// or contains a control character.
    #[error("field `{field}` must be 1 to {max} characters with no control characters")]
    InvalidLabel {
        /// The field that holds the label.
        field: &'static str,
        /// The most characters the field may have.
        max: usize,
    },
}

impl TryFrom<&StepCommand> for v1::StepCommand {
    type Error = ProtocolError;

    fn try_from(command: &StepCommand) -> Result<Self, ProtocolError> {
        let working_dir = match &command.working_dir {
            None => None,
            Some(dir) => Some(
                dir.to_str()
                    .ok_or_else(|| ProtocolError::NonUtf8WorkingDir(dir.clone()))?
                    .to_owned(),
            ),
        };
        Ok(Self {
            program: command.program.clone(),
            args: command.args.clone(),
            working_dir,
            env: command.env.clone(),
        })
    }
}

impl TryFrom<v1::StepCommand> for StepCommand {
    type Error = ProtocolError;

    fn try_from(command: v1::StepCommand) -> Result<Self, ProtocolError> {
        if command.program.is_empty() {
            return Err(ProtocolError::EmptyField("program"));
        }
        Ok(Self {
            program: command.program,
            args: command.args,
            working_dir: command.working_dir.map(PathBuf::from),
            env: command.env,
        })
    }
}

impl From<OutputStream> for v1::OutputStream {
    fn from(stream: OutputStream) -> Self {
        match stream {
            OutputStream::Stdout => Self::Stdout,
            OutputStream::Stderr => Self::Stderr,
        }
    }
}

/// Reads an output stream from its wire value. `UNSPECIFIED` is rejected, so a
/// message that forgot the field fails instead of passing as stdout.
fn stream_from_wire(value: i32) -> Result<OutputStream, ProtocolError> {
    match v1::OutputStream::try_from(value) {
        Ok(v1::OutputStream::Stdout) => Ok(OutputStream::Stdout),
        Ok(v1::OutputStream::Stderr) => Ok(OutputStream::Stderr),
        Ok(v1::OutputStream::Unspecified) | Err(_) => Err(ProtocolError::UnknownStream(value)),
    }
}

impl v1::DispatchStep {
    /// A dispatch of `command` as attempt `attempt_id`.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::NonUtf8WorkingDir`] if the working directory cannot be
    /// sent as UTF-8.
    pub fn new(attempt_id: String, command: &StepCommand) -> Result<Self, ProtocolError> {
        Ok(Self {
            attempt_id,
            command: Some(command.try_into()?),
        })
    }

    /// The attempt ID and the validated command.
    ///
    /// # Errors
    ///
    /// A [`ProtocolError`] if the command is missing or its program is empty.
    pub fn into_parts(self) -> Result<(String, StepCommand), ProtocolError> {
        let command = self
            .command
            .ok_or(ProtocolError::MissingField("command"))?
            .try_into()?;
        Ok((self.attempt_id, command))
    }
}

impl v1::OutputLine {
    /// A message carrying `line` from attempt `attempt_id`.
    #[must_use]
    pub fn new(attempt_id: String, line: OutputLine) -> Self {
        Self {
            attempt_id,
            stream: v1::OutputStream::from(line.stream).into(),
            text: line.text,
        }
    }

    /// The attempt ID and the validated line.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::UnknownStream`] if the stream is unset or unknown.
    pub fn into_parts(self) -> Result<(String, OutputLine), ProtocolError> {
        let stream = stream_from_wire(self.stream)?;
        Ok((
            self.attempt_id,
            OutputLine {
                stream,
                text: self.text,
            },
        ))
    }
}

impl v1::StepFinished {
    /// A message reporting how attempt `attempt_id` ended: its outcome, or the
    /// runner's error text if it could not run the step to an outcome.
    #[must_use]
    pub fn new(attempt_id: String, result: Result<StepOutcome, String>) -> Self {
        let outcome = match result {
            Ok(StepOutcome::Exited { code }) => Outcome::ExitCode(code),
            Ok(StepOutcome::Signaled { signal }) => Outcome::Signal(signal),
            Err(error) => Outcome::Error(error),
        };
        Self {
            attempt_id,
            outcome: Some(outcome),
        }
    }

    /// The attempt ID and how it ended (`Err` holds the runner's error text).
    ///
    /// # Errors
    ///
    /// [`ProtocolError::MissingField`] if the outcome is not set.
    pub fn into_parts(self) -> Result<(String, Result<StepOutcome, String>), ProtocolError> {
        let result = match self.outcome.ok_or(ProtocolError::MissingField("outcome"))? {
            Outcome::ExitCode(code) => Ok(StepOutcome::Exited { code }),
            Outcome::Signal(signal) => Ok(StepOutcome::Signaled { signal }),
            Outcome::Error(error) => Err(error),
        };
        Ok((self.attempt_id, result))
    }
}

#[cfg(test)]
mod tests;
