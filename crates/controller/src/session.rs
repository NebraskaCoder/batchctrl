//! The controller's side of a runner's `Session` stream.
//!
//! A runner opens one long-lived, two-way stream and must send `Hello` first,
//! within [`HELLO_TIMEOUT`]. The controller validates it, assigns the runner a
//! fresh ID (a UUID v7, new on every connection and never reused), answers
//! `Welcome` with it, and keeps the stream open: it is how steps will be
//! dispatched (Block 4.5). The ID, not the runner's chosen name, identifies
//! the runner; names need not be unique.
//! For now nothing else is expected from the runner, so any further message
//! ends its session, as does the runner going away.
//!
//! Everything a runner sends is untrusted; it is validated by the `core`
//! protocol conversions before it is used or logged.

use batchctrl_core::protocol::v1;
use batchctrl_core::protocol::v1::runner_message::Message;
use batchctrl_core::protocol::v1::runner_service_server::RunnerService;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status, Streaming};
use uuid::Uuid;

/// How long a runner has to send `Hello` after opening its session.
pub const HELLO_TIMEOUT: Duration = Duration::from_secs(10);

/// Messages queued for a runner before the controller waits for it to read.
const OUTBOUND_BUFFER: usize = 16;

/// The messages the controller sends a runner, as tonic wants them: a stream
/// of messages, or a [`Status`] that ends the session with an error.
type Outbound = Result<v1::ControllerMessage, Status>;

/// The controller's `RunnerService`: accepts runner sessions.
#[derive(Debug, Clone)]
pub struct RunnerSessions {
    /// How long a runner has to send `Hello`.
    hello_timeout: Duration,
}

impl Default for RunnerSessions {
    fn default() -> Self {
        Self {
            hello_timeout: HELLO_TIMEOUT,
        }
    }
}

impl RunnerSessions {
    /// Sessions that give a runner `timeout` (instead of [`HELLO_TIMEOUT`])
    /// to send `Hello`. Tests use a short one.
    #[must_use]
    pub fn with_hello_timeout(timeout: Duration) -> Self {
        Self {
            hello_timeout: timeout,
        }
    }
}

#[tonic::async_trait]
impl RunnerService for RunnerSessions {
    type SessionStream = ReceiverStream<Outbound>;

    /// Registers the runner (`Hello` → `Welcome`), then watches its session
    /// in the background and returns the stream of messages to send it.
    async fn session(
        &self,
        request: Request<Streaming<v1::RunnerMessage>>,
    ) -> Result<Response<Self::SessionStream>, Status> {
        let peer = request.remote_addr();
        let mut inbound = request.into_inner();
        let (name, version) = receive_hello(&mut inbound, self.hello_timeout)
            .await
            .inspect_err(|status| {
                tracing::warn!(?peer, reason = status.message(), "runner handshake failed");
            })?;
        let runner_id = Uuid::now_v7().to_string();
        tracing::info!(
            runner = name,
            runner_id,
            runner_version = version,
            ?peer,
            "runner registered"
        );

        // Built directly: our own version and a UUID are trusted, valid labels.
        let welcome = v1::Welcome {
            controller_version: env!("CARGO_PKG_VERSION").to_owned(),
            runner_id: runner_id.clone(),
        };
        let (sender, receiver) = mpsc::channel(OUTBOUND_BUFFER);
        // Can't fail: the channel is new, so it has room, and its receiver
        // is alive (returned below).
        let _ = sender.try_send(Ok(welcome.into()));
        tokio::spawn(watch_session(
            inbound,
            sender,
            Runner {
                name,
                id: runner_id,
                peer,
            },
        ));
        Ok(Response::new(ReceiverStream::new(receiver)))
    }
}

/// Waits up to `timeout` for the runner's first message and returns its
/// validated name and version if it is a `Hello`.
async fn receive_hello(
    inbound: &mut Streaming<v1::RunnerMessage>,
    timeout: Duration,
) -> Result<(String, String), Status> {
    let first = tokio::time::timeout(timeout, inbound.message())
        .await
        .map_err(|_| Status::deadline_exceeded("no Hello in time"))??;
    match first.and_then(|message| message.message) {
        Some(Message::Hello(hello)) => hello
            .into_parts()
            .map_err(|error| Status::invalid_argument(error.to_string())),
        _ => Err(Status::invalid_argument("the first message must be Hello")),
    }
}

/// Who a session belongs to, for its log lines.
struct Runner {
    /// The name the runner chose.
    name: String,
    /// The ID the controller assigned it.
    id: String,
    /// Where it connected from, if known.
    peer: Option<SocketAddr>,
}

/// Holds a registered runner's session open until the runner goes away or
/// sends a message, which nothing asks it to do yet. Returning drops
/// `sender`, which ends the stream to the runner.
async fn watch_session(
    mut inbound: Streaming<v1::RunnerMessage>,
    sender: mpsc::Sender<Outbound>,
    runner: Runner,
) {
    let Runner { name, id, peer } = runner;
    match inbound.message().await {
        Ok(Some(_)) => {
            tracing::warn!(
                runner = name,
                runner_id = id,
                ?peer,
                "unexpected message from runner; ending its session"
            );
            // If the runner is already gone there is no one to tell; the
            // session ends either way.
            let _ = sender
                .send(Err(Status::invalid_argument("unexpected message")))
                .await;
        }
        // The runner closed its side (`Ok(None)`) or the connection failed.
        ended => {
            let error = ended.err().map(|status| status.message().to_owned());
            tracing::info!(
                runner = name,
                runner_id = id,
                ?peer,
                ?error,
                "runner disconnected"
            );
        }
    }
}
