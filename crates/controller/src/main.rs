//! The `batchctrl-controller` binary: parses its command line and calls into
//! the controller library (`src/lib.rs`), which documents what the controller
//! does.

use anyhow::Context;
use batchctrl_controller::auth::TokenCheck;
use batchctrl_controller::listen::{DEFAULT_LISTEN, check_listen_addr};
use batchctrl_controller::server::serve;
use batchctrl_controller::session::RunnerSessions;
use batchctrl_core::token::{RUNNER_TOKEN_ENV, load_token};
use clap::{Parser, Subcommand};
use std::net::SocketAddr;
use std::path::PathBuf;
use tonic::transport::server::TcpIncoming;

/// The batchctrl controller: owns run state and coordinates runners.
#[derive(Parser)]
#[command(version)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

/// What the controller should do. (The doc comments below are the `--help`
/// text, so they stay plain text rather than Markdown.)
#[derive(Subcommand)]
#[allow(clippy::doc_markdown, reason = "doc comments double as --help text")]
enum Command {
    /// Listen for runners. Runners authenticate with the shared runner token,
    /// read from --token-file or the BATCHCTRL_RUNNER_TOKEN environment
    /// variable.
    Serve {
        /// Address to listen on: a loopback IP and port (other addresses
        /// are refused until the runner link has TLS).
        #[arg(long, default_value = DEFAULT_LISTEN)]
        listen: SocketAddr,
        /// File holding the runner token (instead of the environment
        /// variable).
        #[arg(long)]
        token_file: Option<PathBuf>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    batchctrl_core::logging::init()?;
    match Args::parse().command {
        Command::Serve { listen, token_file } => {
            let listen = check_listen_addr(listen)?;
            let token = load_token(token_file.as_deref(), std::env::var_os(RUNNER_TOKEN_ENV))?;
            let auth = TokenCheck::new(token)?;
            let incoming =
                TcpIncoming::bind(listen).with_context(|| format!("cannot listen on {listen}"))?;
            let address = incoming.local_addr()?;
            tracing::info!(%address, "listening for runners");
            // Run until the server fails or Ctrl-C (SIGINT). Returning ends
            // the process, which closes every runner's connection.
            tokio::select! {
                result = serve(incoming, auth, RunnerSessions::default()) => {
                    result.context("the runner server stopped")
                }
                result = tokio::signal::ctrl_c() => {
                    result.context("cannot listen for Ctrl-C")?;
                    tracing::info!("shutting down");
                    Ok(())
                }
            }
        }
    }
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
