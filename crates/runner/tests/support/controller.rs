//! Controllers for runner tests to connect to, on free loopback ports: the
//! real one ([`RealController`]) and a fake one ([`start_fake`]) that
//! misbehaves in the ways a broken or hostile controller might.
//!
//! Shared by the test files that include it with `#[path]`.

use batchctrl_controller::auth::TokenCheck;
use batchctrl_controller::server::serve;
use batchctrl_controller::session::RunnerSessions;
use batchctrl_core::protocol::v1;
use batchctrl_core::protocol::v1::controller_message::Message;
use batchctrl_core::protocol::v1::runner_service_server::{RunnerService, RunnerServiceServer};
use batchctrl_core::secret::Secret;
use std::error::Error;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::transport::Server;
use tonic::transport::server::TcpIncoming;
use tonic::{Request, Response, Status, Streaming};

/// What a test returns: any error fails it with its message.
pub type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// The token the test controllers accept.
pub const TOKEN: &str = "0123456789abcdef0123456789abcdef";

/// The real controller server, in a tokio runtime of its own, so a test can
/// stop it and drop every connection (tonic runs each connection as a task
/// of its own, so stopping the server task alone would leave them open).
pub struct RealController {
    /// The URL to connect to.
    pub url: String,
    /// The controller's runtime, until it is stopped.
    runtime: Option<Runtime>,
}

impl RealController {
    /// Starts a controller that accepts [`TOKEN`].
    pub fn start() -> TestResult<Self> {
        let runtime = Runtime::new()?;
        // Binding needs a runtime to register the socket with.
        let incoming = {
            let _inside = runtime.enter();
            TcpIncoming::bind("127.0.0.1:0".parse()?)?
        };
        let url = format!("http://{}", incoming.local_addr()?);
        let auth = TokenCheck::new(Secret::new(TOKEN.to_owned()))?;
        runtime.spawn(serve(incoming, auth, RunnerSessions::default()));
        Ok(Self {
            url,
            runtime: Some(runtime),
        })
    }

    /// Stops the controller, closing every connection to it.
    pub fn stop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            // Unlike dropping a runtime, allowed inside a test's own runtime.
            runtime.shutdown_background();
        }
    }
}

impl Drop for RealController {
    fn drop(&mut self) {
        self.stop();
    }
}

/// How the fake controller answers a runner's `Hello`.
#[derive(Debug, Clone, Copy)]
pub enum Fake {
    /// Sends a `DispatchStep` instead of `Welcome`.
    NotWelcome,
    /// Sends a `Welcome` with a control character in its version.
    BadWelcome,
    /// Sends `Welcome`, then a `DispatchStep`.
    WelcomeThenDispatch,
    /// Sends `Welcome`, then ends the session.
    WelcomeThenEnd,
    /// Accepts the session, then ends it with an error whose message has
    /// a newline in it.
    Fail,
    /// Accepts the session and never sends anything.
    Silent,
}

/// A valid `Welcome` from the fake controller.
pub fn fake_welcome() -> v1::ControllerMessage {
    v1::Welcome {
        controller_version: "9.9.9".to_owned(),
        runner_id: "fake-runner-id".to_owned(),
    }
    .into()
}

/// A `DispatchStep`, which no runner expects yet.
fn dispatch() -> v1::ControllerMessage {
    v1::ControllerMessage {
        message: Some(Message::DispatchStep(v1::DispatchStep::default())),
    }
}

#[tonic::async_trait]
impl RunnerService for Fake {
    type SessionStream = ReceiverStream<Result<v1::ControllerMessage, Status>>;

    async fn session(
        &self,
        request: Request<Streaming<v1::RunnerMessage>>,
    ) -> Result<Response<Self::SessionStream>, Status> {
        let mut inbound = request.into_inner();
        inbound.message().await?; // Hello
        let (sender, receiver) = mpsc::channel(4);
        let messages = match self {
            Self::NotWelcome => vec![dispatch()],
            Self::BadWelcome => vec![
                v1::Welcome {
                    controller_version: "\n".to_owned(),
                    runner_id: "x".to_owned(),
                }
                .into(),
            ],
            Self::WelcomeThenDispatch => vec![fake_welcome(), dispatch()],
            Self::WelcomeThenEnd => vec![fake_welcome()],
            Self::Fail => {
                let _ = sender.try_send(Err(Status::internal("broken\nforged log line")));
                Vec::new()
            }
            Self::Silent => Vec::new(),
        };
        for message in messages {
            // Can't fail: the channel is new and has room for all of them.
            let _ = sender.try_send(Ok(message));
        }
        if matches!(self, Self::Silent) {
            // Keep the session open until the runner goes away.
            tokio::spawn(async move {
                let _ = inbound.message().await;
                drop(sender);
            });
        }
        Ok(Response::new(ReceiverStream::new(receiver)))
    }
}

/// Starts a fake controller that behaves as `fake` (and accepts any token)
/// in the test's runtime, and returns its URL.
pub fn start_fake(fake: Fake) -> TestResult<String> {
    let incoming = TcpIncoming::bind("127.0.0.1:0".parse()?)?;
    let url = format!("http://{}", incoming.local_addr()?);
    tokio::spawn(
        Server::builder()
            .add_service(RunnerServiceServer::new(fake))
            .serve_with_incoming(incoming),
    );
    Ok(url)
}

/// A loopback URL nothing listens on: a port the OS handed out, then freed.
pub fn unused_url() -> TestResult<String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    Ok(format!("http://{}", listener.local_addr()?))
}
