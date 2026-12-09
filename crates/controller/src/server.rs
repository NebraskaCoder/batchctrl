//! The gRPC server that runners connect to: the session service behind the
//! token check, with a cap on message size.

use crate::auth::TokenCheck;
use crate::session::RunnerSessions;
use batchctrl_core::protocol::v1::runner_service_server::RunnerServiceServer;
use tonic::service::interceptor::InterceptedService;
use tonic::transport::Server;
use tonic::transport::server::TcpIncoming;

pub use batchctrl_core::protocol::MAX_MESSAGE_BYTES;

/// Serves runner sessions on `incoming` until the listener fails. Every call
/// must pass `auth` before it reaches `sessions`.
///
/// # Errors
///
/// Returns tonic's transport error if the server stops with one.
pub async fn serve(
    incoming: TcpIncoming,
    auth: TokenCheck,
    sessions: RunnerSessions,
) -> Result<(), tonic::transport::Error> {
    let service = RunnerServiceServer::new(sessions)
        .max_decoding_message_size(MAX_MESSAGE_BYTES)
        .max_encoding_message_size(MAX_MESSAGE_BYTES);
    Server::builder()
        .add_service(InterceptedService::new(service, auth))
        .serve_with_incoming(incoming)
        .await
}
