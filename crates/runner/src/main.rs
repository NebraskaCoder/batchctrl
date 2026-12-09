//! The `batchctrl-runner` binary: parses its command line and calls into the
//! runner library (`src/lib.rs`), which documents what a runner does.
//!
//! It runs one step locally (`run`) or registers with a controller and stays
//! connected (`connect`).

use anyhow::Context;
use batchctrl_core::step::{OutputLine, OutputStream, StepCommand};
use batchctrl_core::token::{RUNNER_TOKEN_ENV, load_token};
use batchctrl_runner::controller_url::check_controller_url;
use batchctrl_runner::executor::{Executor, ProcessExecutor};
use batchctrl_runner::exit_code::exit_code;
use batchctrl_runner::name::default_name;
use batchctrl_runner::session::connect;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;
use tokio::sync::mpsc;

/// The batchctrl runner: executes steps dispatched by the controller.
#[derive(Parser)]
#[command(version)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

/// What the runner should do. (The doc comments below are the `--help`
/// text, so they stay plain text rather than Markdown.)
#[derive(Subcommand)]
#[allow(clippy::doc_markdown, reason = "doc comments double as --help text")]
enum Command {
    /// Run one step locally and stream its output, exiting with its exit code.
    Run {
        /// Directory to run the step in (default: the current directory).
        #[arg(long)]
        cwd: Option<PathBuf>,
        /// The program to run, looked up on PATH unless it is a path.
        program: String,
        /// Arguments for the program, passed exactly as given (no shell).
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Register with a controller and stay connected until the connection
    /// ends or Ctrl-C. Authenticates with the shared runner token, read from
    /// --token-file or the BATCHCTRL_RUNNER_TOKEN environment variable.
    Connect {
        /// The controller's URL, such as http://127.0.0.1:7420 (only
        /// loopback hosts are allowed until the runner link has TLS).
        #[arg(long)]
        controller: String,
        /// A display name for logs and the UI (default: this machine's
        /// hostname). Need not be unique: the controller assigns an ID.
        #[arg(long)]
        name: Option<String>,
        /// File holding the runner token (instead of the environment
        /// variable).
        #[arg(long)]
        token_file: Option<PathBuf>,
    },
}

/// Lines buffered between the step and the terminal before the step waits.
const OUTPUT_BUFFER_LINES: usize = 64;

#[tokio::main]
async fn main() -> anyhow::Result<ExitCode> {
    batchctrl_core::logging::init()?;
    match Args::parse().command {
        Command::Run { cwd, program, args } => {
            let mut command = StepCommand::new(program, args);
            command.working_dir = cwd;
            run(&command).await
        }
        Command::Connect {
            controller,
            name,
            token_file,
        } => {
            let endpoint = check_controller_url(&controller)?;
            let token = load_token(token_file.as_deref(), std::env::var_os(RUNNER_TOKEN_ENV))?;
            stay_connected(endpoint, &token, name.unwrap_or_else(default_name)).await
        }
    }
}

/// Registers with the controller at `endpoint` and stays connected until
/// the session ends (an error: the runner didn't ask for it) or Ctrl-C
/// (success).
async fn stay_connected(
    endpoint: tonic::transport::Endpoint,
    token: &batchctrl_core::secret::Secret,
    name: String,
) -> anyhow::Result<ExitCode> {
    let controller = endpoint.uri().to_string();
    let session = connect(endpoint, token, name.clone())
        .await
        .with_context(|| format!("cannot register with the controller at {controller}"))?;
    tracing::info!(
        runner = name,
        runner_id = session.runner_id(),
        controller_version = session.controller_version(),
        %controller,
        "registered with controller"
    );
    tokio::select! {
        ended = session.closed() => Err(ended.into()),
        result = tokio::signal::ctrl_c() => {
            result.context("cannot listen for Ctrl-C")?;
            tracing::info!("disconnecting");
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Runs `command`, printing its output live, and returns the exit code that
/// reports its outcome.
async fn run(command: &StepCommand) -> anyhow::Result<ExitCode> {
    let (sender, receiver) = mpsc::channel(OUTPUT_BUFFER_LINES);
    let (result, ()) = tokio::join!(ProcessExecutor.run(command, sender), print(receiver));
    let outcome = result.with_context(|| format!("running `{}` failed", command.program))?;
    eprintln!("step {outcome}");
    Ok(ExitCode::from(exit_code(outcome)))
}

/// Prints each line as it arrives: stdout lines to stdout, stderr lines to
/// stderr, each prefixed with its stream.
async fn print(mut receiver: mpsc::Receiver<OutputLine>) {
    while let Some(line) = receiver.recv().await {
        match line.stream {
            OutputStream::Stdout => println!("out | {}", line.text),
            OutputStream::Stderr => eprintln!("err | {}", line.text),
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
