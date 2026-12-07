//! The process backend: runs a step as a child process of the runner.

use super::step_env::inherited_env;
use super::{Executor, ExecutorError};
use crate::output::LineReader;
use batchctrl_core::step::{OutputLine, OutputStream, StepCommand, StepOutcome};
use std::process::{ExitStatus, Stdio};
use tokio::io::AsyncRead;
use tokio::process::Command;
use tokio::sync::mpsc;

/// Runs each step as a local child process (the architecture's process mode).
///
/// The program is started directly with its argument list, never through a
/// shell. It gets no stdin, so it cannot read the runner's terminal. Its
/// environment starts empty and gets only the runner's allowlisted variables
/// (see [`step_env`](super::step_env)) plus the step's own, so a step cannot
/// read the runner's credentials. If the future returned by [`Executor::run`]
/// is dropped before the step ends, the child process is killed.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessExecutor;

impl Executor for ProcessExecutor {
    async fn run(
        &self,
        command: &StepCommand,
        output: mpsc::Sender<OutputLine>,
    ) -> Result<StepOutcome, ExecutorError> {
        let mut process = Command::new(&command.program);
        process
            .args(&command.args)
            // Order matters: clear, then the allowlist, then the step's own
            // variables, which may override an inherited one.
            .env_clear()
            .envs(inherited_env(std::env::vars_os()))
            .envs(&command.env)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Some(dir) = &command.working_dir {
            process.current_dir(dir);
        }
        // Only the argument count: arguments may carry secrets.
        tracing::debug!(program = %command.program, args = command.args.len(), "starting step");
        let mut child = process.spawn().map_err(|source| ExecutorError::Spawn {
            program: command.program.clone(),
            source,
        })?;

        // Both streams and the exit are awaited together: reading must keep up
        // with the child, or it blocks once a pipe's buffer is full.
        let (stdout, stderr, status) = tokio::join!(
            forward(child.stdout.take(), OutputStream::Stdout, output.clone()),
            forward(child.stderr.take(), OutputStream::Stderr, output),
            child.wait(),
        );
        let status = status.map_err(ExecutorError::Wait)?;
        stdout?;
        stderr?;
        let outcome = outcome(status)?;
        tracing::debug!(%outcome, "step finished");
        Ok(outcome)
    }
}

/// Sends every line read from `pipe` to `output`, tagged with `stream`. Keeps
/// reading (and discards lines) after the receiver is gone, so the child never
/// blocks on a full pipe. A missing pipe has nothing to forward.
async fn forward(
    pipe: Option<impl AsyncRead + Unpin>,
    stream: OutputStream,
    output: mpsc::Sender<OutputLine>,
) -> Result<(), ExecutorError> {
    let Some(pipe) = pipe else {
        return Ok(());
    };
    let mut lines = LineReader::new(pipe);
    let mut receiver_open = true;
    loop {
        let text = match lines.next_line().await {
            Ok(Some(text)) => text,
            Ok(None) => return Ok(()),
            Err(source) => return Err(ExecutorError::Output { stream, source }),
        };
        if receiver_open {
            receiver_open = output.send(OutputLine { stream, text }).await.is_ok();
        }
    }
}

/// Maps the operating system's exit status to a [`StepOutcome`].
fn outcome(status: ExitStatus) -> Result<StepOutcome, ExecutorError> {
    if let Some(code) = status.code() {
        return Ok(StepOutcome::Exited { code });
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return Ok(StepOutcome::Signaled { signal });
        }
    }
    Err(ExecutorError::UnknownExitStatus(status.to_string()))
}
