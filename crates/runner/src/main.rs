//! The `batchctrl-runner` binary: parses its command line and calls into the
//! runner library (`src/lib.rs`), which documents what a runner does.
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
