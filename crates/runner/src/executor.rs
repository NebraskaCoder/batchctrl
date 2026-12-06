//! How a runner executes a step: the [`Executor`] trait and its backends.
//!
//! Each execution mode in `docs/architecture.md` is one backend: a local
//! process ([`ProcessExecutor`]) now, Docker and Kubernetes Jobs later. Keeping
//! OS- and backend-specific handling behind one trait lets the rest of the
//! runner treat every step the same way.

mod process;
pub mod step_env;

pub use process::ProcessExecutor;

use batchctrl_core::step::{OutputLine, OutputStream, StepCommand, StepOutcome};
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
