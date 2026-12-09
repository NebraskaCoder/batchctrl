//! End-to-end tests of the `batchctrl-runner` binary: argument parsing,
//! printed output, and exit codes, as a user sees them.

use std::io;
use std::process::{Command, Output};

/// Runs the runner binary with `args` and waits for it.
fn runner(args: &[&str]) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_batchctrl-runner"))
        .args(args)
        .output()
}

/// `run` arguments for a step that writes to both streams, then exits 3.
fn step_args() -> Vec<&'static str> {
    if cfg!(windows) {
        vec!["run", "cmd", "/C", "echo out&echo err>&2&exit 3"]
    } else {
        vec!["run", "sh", "-c", "echo out; echo err >&2; exit 3"]
    }
}

#[test]
fn run_prints_both_streams_and_exits_with_the_step_code() {
    let output = runner(&step_args()).unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(stdout.trim_end(), "out | out");
    assert!(stderr.contains("err | err"), "{stderr}");
    assert!(stderr.contains("step exited with code 3"), "{stderr}");
    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn run_starts_in_the_given_directory() {
    // A uniquely named directory: the OS may spell its parents differently
    // (symlinks on macOS, 8.3 short names like `RUNNER~1` on Windows), but the
    // printed path ends with this name either way.
    let name = format!("batchctrl-cwd-{}", std::process::id());
    let dir = std::env::temp_dir().join(&name);
    std::fs::create_dir_all(&dir).unwrap();
    let mut args = vec!["run", "--cwd", dir.to_str().unwrap()];
    args.extend(if cfg!(windows) {
        ["cmd", "/C", "cd"]
    } else {
        ["sh", "-c", "pwd"]
    });
    let output = runner(&args).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let printed = stdout.trim_end();
    assert!(printed.starts_with("out | "), "{printed}");
    assert!(printed.ends_with(&name), "{printed}");
}

#[test]
fn run_reports_a_program_that_cannot_start() {
    let output = runner(&["run", "batchctrl-no-such-program"]).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("running `batchctrl-no-such-program` failed"),
        "{stderr}"
    );
    assert_eq!(output.status.code(), Some(1));
}
