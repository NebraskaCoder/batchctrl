//! Integration tests for `ProcessExecutor`: real child processes, run through
//! the platform's shell (`sh` on Unix, `cmd` on Windows) so they work on every
//! OS CI covers.

use batchctrl_core::step::{OutputLine, OutputStream, StepCommand, StepOutcome};
use batchctrl_runner::executor::step_env::is_inherited;
use batchctrl_runner::executor::{Executor, ExecutorError, ProcessExecutor};
use std::ffi::OsStr;
use tokio::sync::mpsc;

/// A command running `script` in the platform's shell.
fn shell(unix: &str, windows: &str) -> StepCommand {
    if cfg!(windows) {
        StepCommand::new("cmd", vec!["/C".to_owned(), windows.to_owned()])
    } else {
        StepCommand::new("sh", vec!["-c".to_owned(), unix.to_owned()])
    }
}

/// Runs `command` with a channel that holds one line, so the step waits on a
/// slow receiver, and returns its result plus every line received.
async fn run(command: &StepCommand) -> (Result<StepOutcome, ExecutorError>, Vec<OutputLine>) {
    let (sender, mut receiver) = mpsc::channel(1);
    let collect = async {
        let mut lines = Vec::new();
        while let Some(line) = receiver.recv().await {
            lines.push(line);
        }
        lines
    };
    tokio::join!(ProcessExecutor.run(command, sender), collect)
}

/// The texts of the lines from `stream`, in order.
fn texts(lines: &[OutputLine], stream: OutputStream) -> Vec<&str> {
    lines
        .iter()
        .filter(|line| line.stream == stream)
        .map(|line| line.text.as_str())
        .collect()
}

#[tokio::test]
async fn streams_stdout_and_stderr_and_exits_zero() {
    let (result, lines) = run(&shell("echo out; echo err >&2", "echo out&echo err>&2")).await;
    assert_eq!(result.unwrap(), StepOutcome::Exited { code: 0 });
    assert_eq!(texts(&lines, OutputStream::Stdout), ["out"]);
    assert_eq!(texts(&lines, OutputStream::Stderr), ["err"]);
}

#[tokio::test]
async fn keeps_lines_of_a_stream_in_order() {
    let (result, lines) = run(&shell(
        "for i in 1 2 3 4 5; do echo $i; done",
        "for %i in (1 2 3 4 5) do @echo %i",
    ))
    .await;
    assert!(result.unwrap().succeeded());
    assert_eq!(
        texts(&lines, OutputStream::Stdout),
        ["1", "2", "3", "4", "5"]
    );
}

#[tokio::test]
async fn reports_a_non_zero_exit_code() {
    let (result, _) = run(&shell("exit 3", "exit 3")).await;
    assert_eq!(result.unwrap(), StepOutcome::Exited { code: 3 });
}

#[tokio::test]
async fn sets_the_step_environment() {
    let mut command = shell("echo $BATCHCTRL_GREETING", "echo %BATCHCTRL_GREETING%");
    command
        .env
        .insert("BATCHCTRL_GREETING".to_owned(), "hello".to_owned());
    let (result, lines) = run(&command).await;
    assert!(result.unwrap().succeeded());
    assert_eq!(texts(&lines, OutputStream::Stdout), ["hello"]);
}

#[tokio::test]
async fn runs_in_the_working_directory() {
    let dir = std::env::temp_dir();
    let mut command = shell("ls -d batchctrl-marker-*", "dir /b batchctrl-marker-*");
    let marker = dir.join(format!("batchctrl-marker-{}", std::process::id()));
    std::fs::write(&marker, b"").unwrap();
    command.working_dir = Some(dir);
    let (result, lines) = run(&command).await;
    std::fs::remove_file(&marker).unwrap();
    assert!(result.unwrap().succeeded());
    let name = marker.file_name().unwrap().to_str().unwrap();
    assert!(texts(&lines, OutputStream::Stdout).contains(&name));
}

#[tokio::test]
async fn missing_program_is_a_spawn_error() {
    let command = StepCommand::new("batchctrl-no-such-program", Vec::new());
    let (result, lines) = run(&command).await;
    assert!(
        matches!(result, Err(ExecutorError::Spawn { program, .. }) if program == "batchctrl-no-such-program")
    );
    assert_eq!(lines, Vec::new());
}

#[tokio::test]
async fn finishes_when_the_receiver_is_dropped() {
    let (sender, receiver) = mpsc::channel(1);
    drop(receiver);
    let command = shell(
        "for i in 1 2 3 4 5; do echo $i; done",
        "for %i in (1 2 3 4 5) do @echo %i",
    );
    let result = ProcessExecutor.run(&command, sender).await;
    assert!(result.unwrap().succeeded());
}

#[cfg(unix)]
#[tokio::test]
async fn reports_a_signal() {
    let (result, _) = run(&shell("kill -9 $$", "")).await;
    assert_eq!(result.unwrap(), StepOutcome::Signaled { signal: 9 });
}

#[tokio::test]
async fn step_sees_only_allowlisted_and_declared_variables() {
    // `env` runs directly on Unix: a shell would add its own `PWD`, `SHLVL`.
    let mut command = if cfg!(windows) {
        shell("", "set")
    } else {
        StepCommand::new("env", Vec::new())
    };
    command
        .env
        .insert("BATCHCTRL_GREETING".to_owned(), "hello".to_owned());
    let (result, lines) = run(&command).await;
    assert!(result.unwrap().succeeded());

    let names: Vec<&str> = texts(&lines, OutputStream::Stdout)
        .into_iter()
        .filter_map(|line| line.split_once('=').map(|(name, _)| name))
        .collect();
    assert!(names.contains(&"BATCHCTRL_GREETING"), "{names:?}");
    // Cargo sets CARGO_* variables for this test process, so a leak would show.
    // `cmd` adds `PROMPT` itself when it is missing.
    let unexpected: Vec<&str> = names
        .into_iter()
        .filter(|name| {
            !is_inherited(OsStr::new(name))
                && *name != "BATCHCTRL_GREETING"
                && !(cfg!(windows) && name.eq_ignore_ascii_case("PROMPT"))
        })
        .collect();
    assert_eq!(unexpected, Vec::<&str>::new());
}
