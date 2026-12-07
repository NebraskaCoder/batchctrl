//! End-to-end tests of the `batchctrl-controller` binary as a user runs it.

use std::process::Command;

#[test]
fn starts_and_logs_that_there_is_nothing_to_serve() {
    let output = Command::new(env!("CARGO_BIN_EXE_batchctrl-controller"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("nothing to serve yet"), "{stderr}");
}
