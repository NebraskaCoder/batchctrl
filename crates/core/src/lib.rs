//! Shared domain and protocol types for batchctrl.
//!
//! This crate is the single home for everything more than one batchctrl
//! component needs to agree on: the domain model (job definitions, steps, runs,
//! step runs, attempts, and their states), the controller ↔ runner protocol
//! messages, controller events, and shared helpers such as the secret type that
//! redacts itself when printed.
//!
//! The `controller`, `runner`, and `cli` crates depend on it; it depends on none
//! of them. Defining these types once keeps every component in step: a change to
//! a state or message is a compile error everywhere it is not yet handled.
//!
//! Types arrive with the blocks that need them (see `docs/roadmap.md`). Domain
//! terms follow `docs/architecture.md`.

#[cfg(feature = "logging")]
pub mod logging;
#[cfg(feature = "protocol")]
pub mod protocol;
pub mod secret;
pub mod step;
pub mod token;
