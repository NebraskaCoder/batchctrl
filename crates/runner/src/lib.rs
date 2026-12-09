//! The batchctrl runner library: everything the `batchctrl-runner` binary does.
//!
//! A runner registers with a controller, receives the steps it dispatches, runs
//! each one as an external process (later also as a container), and streams the
//! step's output and exit status back. Runners talk only to the controller. See
//! `docs/architecture.md`.
//!
//! So far it runs one step locally ([`executor`]) and registers with a
//! controller ([`session::connect`]) at a loopback URL
//! ([`controller_url`]), authenticating with the shared token ([`auth`]).
//!
//! The binary (`src/main.rs`) only parses its command line and calls into this
//! library, so the logic here can be tested directly.

pub mod auth;
pub mod controller_url;
pub mod executor;
pub mod exit_code;
pub mod name;
pub mod output;
pub mod session;
