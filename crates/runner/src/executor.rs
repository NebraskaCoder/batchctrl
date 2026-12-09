//! How a runner executes a step: the [`Executor`] trait and its backends.
//!
//! Each execution mode in `docs/architecture.md` is one backend: a local
//! process ([`ProcessExecutor`]) now, Docker and Kubernetes Jobs later. Keeping
//! OS- and backend-specific handling behind one trait lets the rest of the
//! runner treat every step the same way.

mod process;
pub mod step_env;

pub use process::ProcessExecutor;

use batchctrl_core::step::{
    OutputLine, OutputStream, StepCommand, StepError, StepErrorKind, StepOutcome,
};
use std::future::Future;
use std::io;
use tokio::sync::mpsc;

/// Runs steps. Implemented once per execution backend.
pub trait Executor {
    /// Runs `command` to completion, sending each line of its output to
    /// `output` as soon as it is read, and returns how the step ended.
    ///
    /// The channel is bounded, so a slow receiver slows the step down instead
    /// of growing memory. Lines of each stream arrive in order; ordering
    /// between stdout and stderr lines is only approximate. If the receiver is
    /// dropped, the step keeps running and its remaining output is discarded.
    ///
    /// # Errors
    ///
    /// Returns an [`ExecutorError`] if the step cannot be started, its output
    /// cannot be read, or its exit cannot be observed. A step that runs and
    /// fails is not an error: that is a [`StepOutcome`] with a non-zero code.
    fn run(
        &self,
        command: &StepCommand,
        output: mpsc::Sender<OutputLine>,
    ) -> impl Future<Output = Result<StepOutcome, ExecutorError>> + Send;
}

/// Why an [`Executor`] could not run a step to a known outcome.
#[derive(Debug, thiserror::Error)]
pub enum ExecutorError {
    /// The step's program could not be started (not found, not executable,
    /// bad working directory, ...).
    #[error("could not start `{program}`")]
    Spawn {
        /// The program that was to be started.
        program: String,
        /// The operating system's error.
        #[source]
        source: io::Error,
    },
    /// Reading one of the step's output streams failed.
    #[error("could not read the step's {stream}")]
    Output {
        /// The stream that failed.
        stream: OutputStream,
        /// The operating system's error.
        #[source]
        source: io::Error,
    },
    /// Waiting for the step's process to exit failed.
    #[error("could not wait for the step to exit")]
    Wait(#[source] io::Error),
    /// The process ended without an exit code or a signal, which the operating
    /// system should never report for a finished process.
    #[error("the step ended with an unrecognized status: {0}")]
    UnknownExitStatus(String),
}

impl ExecutorError {
    /// This error as a [`StepError`] to report to the controller: a stable
    /// kind plus the operating system's text as detail. The program name is
    /// left out, because the controller already knows what it dispatched.
    #[must_use]
    pub fn to_step_error(&self) -> StepError {
        match self {
            Self::Spawn { source, .. } => {
                StepError::new(StepErrorKind::StartFailed, source.to_string())
            }
            Self::Output { stream, source } => StepError::new(
                StepErrorKind::OutputFailed { stream: *stream },
                source.to_string(),
            ),
            Self::Wait(source) => StepError::new(StepErrorKind::WaitFailed, source.to_string()),
            Self::UnknownExitStatus(status) => {
                StepError::new(StepErrorKind::UnknownExitStatus, status.clone())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ExecutorError, OutputStream, StepErrorKind};
    use std::io;

    fn os_error() -> io::Error {
        io::Error::new(io::ErrorKind::NotFound, "not found")
    }

    #[test]
    fn maps_each_error_to_its_step_error_kind() {
        let cases = [
            (
                ExecutorError::Spawn {
                    program: "x".to_owned(),
                    source: os_error(),
                },
                StepErrorKind::StartFailed,
                "not found",
            ),
            (
                ExecutorError::Output {
                    stream: OutputStream::Stderr,
                    source: os_error(),
                },
                StepErrorKind::OutputFailed {
                    stream: OutputStream::Stderr,
                },
                "not found",
            ),
            (
                ExecutorError::Wait(os_error()),
                StepErrorKind::WaitFailed,
                "not found",
            ),
            (
                ExecutorError::UnknownExitStatus("status 7".to_owned()),
                StepErrorKind::UnknownExitStatus,
                "status 7",
            ),
        ];
        for (error, kind, detail) in cases {
            let step_error = error.to_step_error();
            assert_eq!(step_error.kind(), kind);
            assert_eq!(step_error.detail(), detail);
        }
    }
}
