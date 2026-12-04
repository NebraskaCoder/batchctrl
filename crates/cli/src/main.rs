//! The `batchctrl` command-line client.
//!
//! The CLI is a pure client of the controller's HTTP API: every command maps to
//! one operation in the controller's operation catalog, and `--json` output makes
//! it scriptable by people and agents alike. It never reaches the database or
//! runners directly. See `docs/architecture.md`.
//!
//! For now the binary only parses its command line; commands arrive with the
//! HTTP API (roadmap Block 7).

use clap::Parser;

/// The batchctrl command-line client for the controller's API.
#[derive(Parser)]
#[command(name = "batchctrl", version)]
struct Args {}

fn main() {
    let _args = Args::parse();
    println!("batchctrl {}: no commands yet", env!("CARGO_PKG_VERSION"));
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
