//! The batchctrl controller library: everything the `batchctrl-controller`
//! binary does.
//!
//! The controller is the central service and the single source of truth: it
//! owns the state of every run, step run, and attempt (persisted in
//! Postgres), serves the operation catalog over the HTTP API and MCP, and
//! dispatches steps to the runners connected to it. See
//! `docs/architecture.md`.
//!
//! So far it accepts runner sessions ([`server::serve`]): runners connect,
//! authenticate with the shared token ([`auth`]), and register ([`session`]).
//! The binary (`src/main.rs`) only parses its command line and calls into
//! this library, so the logic here can be tested directly.

pub mod auth;
pub mod listen;
pub mod server;
pub mod session;
