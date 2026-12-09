//! End-to-end tests of `batchctrl-runner connect`: the binary against a real
//! controller, as an operator sees it (log lines, error messages, exit
//! codes).

#[path = "support/controller.rs"]
#[allow(
    dead_code,
    reason = "shared test support; each test file uses part of it"
)]
mod controller;

use controller::{RealController, TOKEN, TestResult};
use std::process::{Output, Stdio};
// tokio's process and I/O types: their waits yield to the runtime instead
// of blocking the thread the test (and the in-process controller) runs on.
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStderr, Command};

/// The runner binary with `args`, given `token` through the environment.
fn runner(args: &[&str], token: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_batchctrl-runner"));
    command
        .arg("connect")
        .args(args)
        .env_remove("BATCHCTRL_RUNNER_TOKEN")
        .env_remove("RUST_LOG")
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(token) = token {
        command.env("BATCHCTRL_RUNNER_TOKEN", token);
    }
    command
}

/// Runs `connect` with `args` and `token` to completion.
async fn run(args: &[&str], token: Option<&str>) -> TestResult<(Output, String)> {
    let output = runner(args, token).output().await?;
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    Ok((output, stderr))
}

/// Starts `connect` with `args` and reads its log until it registers.
/// Returns the runner, the rest of its log, and the registration line.
async fn start_registered(args: &[&str]) -> TestResult<(Child, BufReader<ChildStderr>, String)> {
    let mut child = runner(args, Some(TOKEN)).spawn()?;
    let mut stderr = BufReader::new(child.stderr.take().ok_or("no stderr")?);
    let mut line = String::new();
    while !line.contains("registered with controller") {
        line.clear();
        if stderr.read_line(&mut line).await? == 0 {
            return Err("the runner exited before registering".into());
        }
    }
    Ok((child, stderr, line))
}

#[tokio::test]
async fn a_wrong_token_is_a_clear_error() -> TestResult {
    let controller = RealController::start()?;
    let wrong = TOKEN.replace('0', "1");
    let (output, stderr) = run(&["--controller", &controller.url], Some(&wrong)).await?;
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("cannot register with the controller"),
        "{stderr}"
    );
    assert!(
        stderr.contains("the controller rejected the token"),
        "{stderr}"
    );
    Ok(())
}

#[tokio::test]
async fn a_network_controller_url_is_refused() -> TestResult {
    let (output, stderr) = run(&["--controller", "http://10.0.0.1:7420"], Some(TOKEN)).await?;
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("only loopback hosts"), "{stderr}");
    Ok(())
}

#[tokio::test]
async fn a_missing_token_is_a_clear_error() -> TestResult {
    let (output, stderr) = run(&["--controller", "http://127.0.0.1:7420"], None).await?;
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("no token"), "{stderr}");
    Ok(())
}

#[tokio::test]
async fn losing_the_controller_ends_the_runner_with_an_error() -> TestResult {
    let mut controller = RealController::start()?;
    let (mut child, mut stderr, registered) =
        start_registered(&["--controller", &controller.url, "--name", "build-01"]).await?;
    assert!(registered.contains("runner=\"build-01\""), "{registered}");
    assert!(registered.contains("runner_id="), "{registered}");

    controller.stop();
    // Read to the end first (stderr closes when the runner exits), then
    // reap it, so a full pipe can never leave both sides waiting.
    let mut rest = String::new();
    stderr.read_to_string(&mut rest).await?;
    assert_eq!(child.wait().await?.code(), Some(1), "{rest}");
    assert!(
        rest.contains("lost connection to the controller")
            || rest.contains("the controller ended the session"),
        "{rest}"
    );
    Ok(())
}

/// Ctrl-C (SIGINT) is how an operator stops a connected runner. Unix only:
/// there is no portable way to send it.
#[cfg(unix)]
#[tokio::test]
async fn ctrl_c_disconnects_cleanly() -> TestResult {
    let controller = RealController::start()?;
    // No --name: the runner names itself after the machine.
    let (mut child, mut stderr, registered) =
        start_registered(&["--controller", &controller.url]).await?;
    assert!(registered.contains("runner=\""), "{registered}");

    let pid = child.id().ok_or("the runner already exited")?;
    Command::new("kill")
        .args(["-INT", &pid.to_string()])
        .status()
        .await?;
    let mut rest = String::new();
    stderr.read_to_string(&mut rest).await?;
    assert!(child.wait().await?.success(), "{rest}");
    assert!(rest.contains("disconnecting"), "{rest}");
    Ok(())
}
