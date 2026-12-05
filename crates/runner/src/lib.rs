//! The batchctrl runner library: everything the `batchctrl-runner` binary does.
//!
//! A runner registers with a controller, receives the steps it dispatches, runs
//! each one as an external process (later also as a container), and streams the
//! step's output and exit status back. Runners talk only to the controller. See
//! `docs/architecture.md`.
//!
//! The binary (`src/main.rs`) only parses its command line and calls into this
//! library, so the logic here can be tested directly.

pub mod executor;
pub mod exit_code;
pub mod output;
