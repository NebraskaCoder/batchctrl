//! The batchctrl controller.
//!
//! The controller is the central service and the single source of truth: it owns
//! the state of every run, step run, and attempt (persisted in Postgres), serves
//! the operation catalog over the HTTP API and MCP, and dispatches steps to the
//! runners connected to it. See `docs/architecture.md`.
//!
//! For now the binary only parses its command line; behavior arrives with the
//! roadmap blocks that need it.

use clap::Parser;

/// The batchctrl controller: owns run state and coordinates runners.
#[derive(Parser)]
#[command(version)]
struct Args {}

fn main() -> anyhow::Result<()> {
    let _args = Args::parse();
    batchctrl_core::logging::init()?;
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "batchctrl-controller: nothing to serve yet"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Args;
    use clap::CommandFactory;

    /// Catches mistakes in the argument definitions (such as duplicate flags)
    /// in `cargo test` instead of when a user runs the binary.
    #[test]
    fn args_definition_is_valid() {
        Args::command().debug_assert();
    }
}
