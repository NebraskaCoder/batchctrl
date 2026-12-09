//! A step as a runner executes it: the command to start, the output it
//! produces, and how it ended.
//!
//! These types are shared because the controller and the runner both handle
//! them: the controller dispatches a [`StepCommand`], and the runner
//! streams back [`OutputLine`]s and a final [`StepOutcome`], or a
//! [`StepError`] if it could not run the step to an outcome.

mod error;

pub use error::{MAX_DETAIL_BYTES, StepError, StepErrorKind};

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

/// The process a step runs: a program and its arguments, never a shell string.
///
/// Arguments are passed to the program as a list, exactly as given, so nothing
/// in them is interpreted as shell syntax. A step that wants a shell names it as
/// the program (for example `sh` with `["-c", "..."]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepCommand {
    /// The program to start: a path, or a name looked up on `PATH`.
    pub program: String,
    /// Arguments passed to the program, in order.
    pub args: Vec<String>,
    /// Directory the program starts in; `None` keeps the runner's own.
    pub working_dir: Option<PathBuf>,
    /// Environment variables set for the step, on top of the few it inherits
    /// from the runner (a variable here overrides an inherited one of the same
    /// name). Steps never see the runner's whole environment.
    pub env: BTreeMap<String, String>,
}

impl StepCommand {
    /// A command running `program` with `args`, in the runner's working
    /// directory, with no extra environment variables.
    #[must_use]
    pub fn new(program: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            program: program.into(),
            args,
            working_dir: None,
            env: BTreeMap::new(),
        }
    }
}

/// Which of a step's output streams a line came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutputStream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

impl fmt::Display for OutputStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
        })
    }
}

/// One line of a step's output, without its line ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputLine {
    /// The stream the line was written to.
    pub stream: OutputStream,
    /// The line's text. Bytes that were not valid UTF-8 are replaced with
    /// `U+FFFD`, and a very long line arrives split into several.
    pub text: String,
}

/// How a step's process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    /// The process exited on its own with this exit code.
    Exited {
        /// The exit code; `0` means success by convention.
        code: i32,
    },
    /// The process was killed by this signal before it could exit (Unix only).
    Signaled {
        /// The signal number, such as `9` for `SIGKILL`.
        signal: i32,
    },
}

impl StepOutcome {
    /// Whether the step succeeded: it exited with code `0`.
    #[must_use]
    pub fn succeeded(&self) -> bool {
        matches!(self, Self::Exited { code: 0 })
    }
}

impl fmt::Display for StepOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exited { code } => write!(f, "exited with code {code}"),
            Self::Signaled { signal } => write!(f, "killed by signal {signal}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{OutputStream, StepCommand, StepOutcome};

    #[test]
    fn new_command_has_no_working_dir_or_env() {
        let command = StepCommand::new("python3", vec!["count.py".to_owned()]);
        assert_eq!(command.program, "python3");
        assert_eq!(command.args, ["count.py"]);
        assert_eq!(command.working_dir, None);
        assert!(command.env.is_empty());
    }

    #[test]
    fn only_exit_code_zero_succeeds() {
        assert!(StepOutcome::Exited { code: 0 }.succeeded());
        assert!(!StepOutcome::Exited { code: 1 }.succeeded());
        assert!(!StepOutcome::Signaled { signal: 9 }.succeeded());
    }

    #[test]
    fn display_is_readable() {
        assert_eq!(OutputStream::Stdout.to_string(), "stdout");
        assert_eq!(OutputStream::Stderr.to_string(), "stderr");
        assert_eq!(
            StepOutcome::Exited { code: 3 }.to_string(),
            "exited with code 3"
        );
        assert_eq!(
            StepOutcome::Signaled { signal: 9 }.to_string(),
            "killed by signal 9"
        );
    }
}
