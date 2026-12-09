//! The controller ↔ runner protocol (feature `protocol`): gRPC messages and
//! service code generated from `proto/batchctrl/runner/v1/runner.proto`, and
//! conversions between them and the [`step`](crate::step) types.
//!
//! Messages from the other side are untrusted: convert them with the
//! `into_parts` methods, which validate as they convert (a missing field, an
//! unknown output stream, or an empty program is a [`ProtocolError`]), and use
//! the resulting `step` types from then on. The exception is a step error's
//! kind: an unknown one is kept as
//! [`StepErrorKind::Other`](crate::step::StepErrorKind::Other) so the error is
//! not lost, and the controller answers with `UnrecognizedValue`.

mod convert;
pub mod handshake;
mod step_finished;
mod unrecognized;

pub use convert::ProtocolError;
pub use step_finished::STEP_ERROR_KIND_FIELD;

/// The largest message either side accepts or sends, in bytes. The biggest
/// legitimate message is one output line (at most 64 KiB) or a dispatched
/// command; anything larger is refused before it is decoded.
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;

/// Version 1 of the protocol, generated at build time (see `build.rs`). The
/// docs on each item come from the comments in the `.proto` file.
#[allow(
    missing_docs,
    clippy::pedantic,
    reason = "generated code; documented by the comments in the .proto file"
)]
pub mod v1 {
    tonic::include_proto!("batchctrl.runner.v1");
}
