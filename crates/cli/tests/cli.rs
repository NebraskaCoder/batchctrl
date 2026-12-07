//! End-to-end tests of the `batchctrl` binary as a user runs it.

use std::process::Command;

#[test]
fn starts_and_says_there_are_no_commands_yet() {
    let output = Command::new(env!("CARGO_BIN_EXE_batchctrl"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("no commands yet"), "{stdout}");
}
