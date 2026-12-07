//! The `batchctrl-runner` binary: parses its command line and calls into the
//! runner library (`src/lib.rs`), which documents what a runner does.
//!
//! For now it runs one step locally (`run`); registering with a controller
//! arrives in Block 4 (see `docs/roadmap.md`).

use anyhow::Context;
use batchctrl_core::step::{OutputLine, OutputStream, StepCommand};
use batchctrl_runner::executor::{Executor, ProcessExecutor};
use batchctrl_runner::exit_code::exit_code;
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

/// What the runner should do.
#[derive(Subcommand)]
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
