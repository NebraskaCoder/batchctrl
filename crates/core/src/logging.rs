//! Logging setup shared by the batchctrl binaries (feature `logging`).
//!
//! Libraries emit events with the `tracing` macros (`info!`, `debug!`, ...);
//! those cost almost nothing until a binary installs a subscriber with
//! [`init`]. Events go to stderr so stdout stays free for a command's own
//! output (such as a step's lines). Never put secrets in an event's fields.

use std::io::IsTerminal;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::util::{SubscriberInitExt, TryInitError};

/// Installs the process-wide log subscriber: events at `info` and above by
/// default, or as the `RUST_LOG` environment variable says (for example
/// `RUST_LOG=debug` or `RUST_LOG=batchctrl_runner=debug`). Invalid `RUST_LOG`
/// directives are reported on stderr and ignored. Colors are used only when
/// stderr is a terminal.
///
/// # Errors
///
/// Returns an error if a subscriber is already installed (call this once, at
/// the start of `main`).
pub fn init() -> Result<(), TryInitError> {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .finish()
        .try_init()
}

#[cfg(test)]
mod tests {
    use super::init;

    /// The only test in this crate that installs a subscriber: the subscriber
    /// is global to the test process, so a second test would race this one.
    #[test]
    fn installs_once_then_reports_an_error() {
        assert!(init().is_ok());
        assert!(init().is_err());
    }
}
