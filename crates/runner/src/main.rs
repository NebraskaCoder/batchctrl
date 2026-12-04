//! The batchctrl runner.
//!
//! A runner registers with a controller, receives the steps it dispatches, runs
//! each one as an external process (later also as a container), and streams the
//! step's output and exit status back. Runners talk only to the controller. See
//! `docs/architecture.md`.
//!
//! For now the binary only parses its command line; behavior arrives with the
//! roadmap blocks that need it.

use clap::Parser;

/// The batchctrl runner: executes steps dispatched by the controller.
#[derive(Parser)]
#[command(version)]
struct Args {}

fn main() {
    let _args = Args::parse();
    println!(
        "batchctrl-runner {}: nothing to run yet",
        env!("CARGO_PKG_VERSION")
    );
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
