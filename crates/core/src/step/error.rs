//! Why a runner could not run a step to a known outcome: [`StepError`].
//!
//! A step error is not a failed step. A step that runs and exits non-zero has
//! an outcome ([`StepOutcome`](super::StepOutcome)); a step error means there
//! is no outcome to report, because the step never started or the runner lost
//! track of it.
//!
//! The error is split in two so clients can show it in any language: a stable
//! [`StepErrorKind`] that a client phrases itself, and a `detail` string (the
//! operating system's text) that is shown as is and never parsed.

use super::OutputStream;
use std::fmt;

/// The most bytes a [`StepError`]'s detail keeps. Longer details are cut, on a
/// character boundary, and end with `…`.
pub const MAX_DETAIL_BYTES: usize = 4096;

/// What kind of failure a [`StepError`] reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepErrorKind {
    /// The step's program could not be started (not found, not executable,
    /// bad working directory, ...).
    StartFailed,
    /// One of the step's output streams could not be read.
    OutputFailed {
        /// The stream that failed.
        stream: OutputStream,
    },
    /// Waiting for the step's process to exit failed.
    WaitFailed,
    /// The process ended with a status that is neither an exit code nor a
    /// signal.
    UnknownExitStatus,
    /// A kind this version does not recognize, kept so the error is not lost.
    /// Usually means the runner runs a newer version than the controller.
    Other {
        /// The kind's value as it was sent on the wire.
        value: i32,
    },
}

impl fmt::Display for StepErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StartFailed => f.write_str("could not start the step"),
            Self::OutputFailed { stream } => write!(f, "could not read the step's {stream}"),
            Self::WaitFailed => f.write_str("could not wait for the step to exit"),
            Self::UnknownExitStatus => f.write_str("the step ended with an unrecognized status"),
            Self::Other { value } => write!(f, "unrecognized step error (kind {value})"),
        }
    }
}

/// Why a runner could not run a step to a known outcome.
///
/// Its [`Display`](fmt::Display) form is English, for logs and terminals; a
/// user interface phrases [`kind`](Self::kind) itself and shows
/// [`detail`](Self::detail) as is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepError {
    kind: StepErrorKind,
    detail: String,
}

impl StepError {
    /// An error of `kind` with diagnostic `detail`, cut to at most
    /// [`MAX_DETAIL_BYTES`].
    #[must_use]
    pub fn new(kind: StepErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: truncate_detail(detail.into()),
        }
    }

    /// What kind of failure this is.
    #[must_use]
    pub fn kind(&self) -> StepErrorKind {
        self.kind
    }

    /// Diagnostic detail, usually the operating system's error text: shown as
    /// is, never translated or parsed. Untrusted when it came from a runner.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.detail.is_empty() {
            write!(f, "{}", self.kind)
        } else {
            write!(f, "{}: {}", self.kind, self.detail)
        }
    }
}

/// `detail` cut to at most [`MAX_DETAIL_BYTES`] bytes, on a character
/// boundary, ending with `…` if anything was cut.
fn truncate_detail(mut detail: String) -> String {
    const ELLIPSIS: char = '…';
    if detail.len() <= MAX_DETAIL_BYTES {
        return detail;
    }
    let mut end = MAX_DETAIL_BYTES - ELLIPSIS.len_utf8();
    while !detail.is_char_boundary(end) {
        end -= 1;
    }
    detail.truncate(end);
    detail.push(ELLIPSIS);
    detail
}

#[cfg(test)]
mod tests {
    use super::{MAX_DETAIL_BYTES, StepError, StepErrorKind};
    use crate::step::OutputStream;

    #[test]
    fn short_detail_is_kept_whole() {
        let error = StepError::new(StepErrorKind::StartFailed, "not found");
        assert_eq!(error.kind(), StepErrorKind::StartFailed);
        assert_eq!(error.detail(), "not found");
    }

    #[test]
    fn detail_at_the_limit_is_kept_whole() {
        let detail = "x".repeat(MAX_DETAIL_BYTES);
        let error = StepError::new(StepErrorKind::WaitFailed, detail.clone());
        assert_eq!(error.detail(), detail);
    }

    #[test]
    fn long_detail_is_cut_with_an_ellipsis() {
        let error = StepError::new(StepErrorKind::WaitFailed, "x".repeat(10_000));
        assert_eq!(error.detail().len(), MAX_DETAIL_BYTES);
        assert!(error.detail().ends_with('…'));
    }

    #[test]
    fn long_detail_is_cut_on_a_character_boundary() {
        // "é" is two bytes, so the cut point falls inside a character.
        let error = StepError::new(StepErrorKind::WaitFailed, "é".repeat(5_000));
        assert!(error.detail().len() <= MAX_DETAIL_BYTES);
        assert!(
            error
                .detail()
                .trim_end_matches('…')
                .chars()
                .all(|c| c == 'é')
        );
    }

    #[test]
    fn display_is_readable() {
        let cases = [
            (StepErrorKind::StartFailed, "could not start the step: boom"),
            (
                StepErrorKind::OutputFailed {
                    stream: OutputStream::Stderr,
                },
                "could not read the step's stderr: boom",
            ),
            (
                StepErrorKind::WaitFailed,
                "could not wait for the step to exit: boom",
            ),
            (
                StepErrorKind::UnknownExitStatus,
                "the step ended with an unrecognized status: boom",
            ),
            (
                StepErrorKind::Other { value: 9 },
                "unrecognized step error (kind 9): boom",
            ),
        ];
        for (kind, expected) in cases {
            assert_eq!(StepError::new(kind, "boom").to_string(), expected);
        }
    }

    #[test]
    fn display_without_detail_shows_only_the_kind() {
        assert_eq!(
            StepError::new(StepErrorKind::WaitFailed, "").to_string(),
            "could not wait for the step to exit"
        );
    }
}
