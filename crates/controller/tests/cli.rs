//! End-to-end tests of the `batchctrl-controller` binary as a user runs it.

use std::io::{self, BufRead, BufReader};
use std::process::{Child, Command, Output, Stdio};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

/// The controller binary with `args`, and with the token environment
/// variable set to `token` (or unset, whatever the test's own environment).
fn controller(args: &[&str], token: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_batchctrl-controller"));
    command.args(args);
    match token {
        Some(token) => command.env("BATCHCTRL_RUNNER_TOKEN", token),
        None => command.env_remove("BATCHCTRL_RUNNER_TOKEN"),
    };
    command
}

/// Runs `serve` with `args` to completion, for the cases that fail at once.
fn serve_output(args: &[&str], token: Option<&str>) -> io::Result<Output> {
    let mut all = vec!["serve"];
    all.extend(args);
    controller(&all, token).output()
}

/// Reads `child`'s stderr until a line containing `text`, returning every
/// line read. Stops early if stderr closes (the process exited).
fn read_stderr_until(child: &mut Child, text: &str) -> io::Result<Vec<String>> {
    let stderr = child.stderr.as_mut().ok_or(io::ErrorKind::NotFound)?;
    let mut lines = Vec::new();
    for line in BufReader::new(stderr).lines() {
        let line = line?;
        let found = line.contains(text);
        lines.push(line);
        if found {
            break;
        }
    }
    Ok(lines)
}

#[cfg(unix)]
#[test]
fn serves_until_interrupted() {
    let mut child = controller(&["serve", "--listen", "127.0.0.1:0"], Some(TOKEN))
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let lines = read_stderr_until(&mut child, "listening for runners").unwrap();
    let last = lines.last().unwrap();
    assert!(last.contains("listening for runners"), "{lines:?}");
    // Port 0 asks the OS for a free port; the log shows the real one.
    assert!(
        last.contains("127.0.0.1:") && !last.contains("127.0.0.1:0 "),
        "{last}"
    );

    // Ctrl-C, as a user would press it.
    let pid = child.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-INT", &pid])
            .status()
            .unwrap()
            .success()
    );
    let lines = read_stderr_until(&mut child, "shutting down").unwrap();
    assert!(child.wait().unwrap().success());
    assert!(lines.last().unwrap().contains("shutting down"), "{lines:?}");
}

#[test]
fn reads_the_token_from_a_file() {
    let path =
        std::env::temp_dir().join(format!("batchctrl-controller-token-{}", std::process::id()));
    std::fs::write(&path, format!("{TOKEN}\n")).unwrap();
    let mut child = controller(
        &[
            "serve",
            "--listen",
            "127.0.0.1:0",
            "--token-file",
            path.to_str().unwrap(),
        ],
        None,
    )
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
    let lines = read_stderr_until(&mut child, "listening for runners");
    child.kill().unwrap();
    child.wait().unwrap();
    std::fs::remove_file(&path).unwrap();
    let lines = lines.unwrap();
    assert!(
        lines.last().unwrap().contains("listening for runners"),
        "{lines:?}"
    );
}

#[test]
fn refuses_a_non_loopback_address() {
    let output = serve_output(&["--listen", "0.0.0.0:7420"], Some(TOKEN)).unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("only loopback addresses"), "{stderr}");
}

#[test]
fn requires_a_token() {
    let output = serve_output(&["--listen", "127.0.0.1:0"], None).unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("BATCHCTRL_RUNNER_TOKEN"), "{stderr}");
}

#[test]
fn refuses_a_short_token() {
    let output = serve_output(&["--listen", "127.0.0.1:0"], Some("short")).unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("at least 32 characters"), "{stderr}");
    assert!(
        !stderr.contains("short"),
        "the token must not be printed: {stderr}"
    );
}

#[test]
fn reports_an_address_in_use() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = taken.local_addr().unwrap().to_string();
    let output = serve_output(&["--listen", &address], Some(TOKEN)).unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(&format!("cannot listen on {address}")),
        "{stderr}"
    );
}
