//! Runner sessions against a real controller server on a loopback port,
//! with a gRPC client playing the runner. Most tests run the server in
//! process; one runs the binary to check what it logs.

use batchctrl_controller::auth::TokenCheck;
use batchctrl_controller::server::{MAX_MESSAGE_BYTES, serve};
use batchctrl_controller::session::RunnerSessions;
use batchctrl_core::protocol::v1;
use batchctrl_core::protocol::v1::controller_message::Message;
use batchctrl_core::protocol::v1::runner_service_client::RunnerServiceClient;
use batchctrl_core::secret::Secret;
use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::metadata::{Ascii, MetadataValue};
use tonic::service::Interceptor;
use tonic::service::interceptor::InterceptedService;
use tonic::transport::server::TcpIncoming;
use tonic::transport::{Channel, Endpoint};
use tonic::{Code, Request, Status, Streaming};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

/// How long the test server waits for `Hello`: short, so the timeout test
/// is quick, yet ample for a client on the same machine.
const HELLO_TIMEOUT: Duration = Duration::from_millis(500);

/// Starts a controller server on a free loopback port and returns its
/// address. It runs until the test's runtime shuts down.
fn start_server() -> TestResult<SocketAddr> {
    let incoming = TcpIncoming::bind("127.0.0.1:0".parse()?)?;
    let address = incoming.local_addr()?;
    let auth = TokenCheck::new(Secret::new(TOKEN.to_owned()))?;
    let sessions = RunnerSessions::with_hello_timeout(HELLO_TIMEOUT);
    tokio::spawn(serve(incoming, auth, sessions));
    Ok(address)
}

/// Adds `authorization` set to its value, if any, to every call: the
/// runner's side of the token check.
#[derive(Clone)]
struct Authorization(Option<MetadataValue<Ascii>>);

impl Interceptor for Authorization {
    fn call(&mut self, mut request: Request<()>) -> Result<Request<()>, Status> {
        if let Some(value) = self.0.clone() {
            request.metadata_mut().insert("authorization", value);
        }
        Ok(request)
    }
}

type Client = RunnerServiceClient<InterceptedService<Channel, Authorization>>;

/// A client of the server at `address` that sends `authorization` set to
/// `header`, if any.
async fn client(address: SocketAddr, header: Option<String>) -> TestResult<Client> {
    let channel = Endpoint::from_shared(format!("http://{address}"))?
        .connect()
        .await?;
    let header = header.map(|value| value.parse()).transpose()?;
    Ok(RunnerServiceClient::with_interceptor(
        channel,
        Authorization(header),
    ))
}

/// Opens a session on a fresh server with the right token, sending
/// `first` as the runner's opening messages. Returns the sender for
/// further messages and the call's result.
async fn open_session(
    first: Vec<v1::RunnerMessage>,
) -> TestResult<(
    mpsc::Sender<v1::RunnerMessage>,
    Result<Streaming<v1::ControllerMessage>, Status>,
)> {
    open_session_at(start_server()?, Some(format!("Bearer {TOKEN}")), first).await
}

/// Opens a session on the server at `address`, sending `authorization` set
/// to `header` (if any) and `first` as the runner's opening messages.
async fn open_session_at(
    address: SocketAddr,
    header: Option<String>,
    first: Vec<v1::RunnerMessage>,
) -> TestResult<(
    mpsc::Sender<v1::RunnerMessage>,
    Result<Streaming<v1::ControllerMessage>, Status>,
)> {
    let mut client = client(address, header).await?;
    let (sender, receiver) = mpsc::channel(8);
    for message in first {
        sender.send(message).await?;
    }
    let result = client
        .session(ReceiverStream::new(receiver))
        .await
        .map(tonic::Response::into_inner);
    Ok((sender, result))
}

fn hello(name: &str) -> TestResult<v1::RunnerMessage> {
    Ok(v1::Hello::new(name.to_owned(), "0.1.0".to_owned())?.into())
}

/// A message no runner should send before any dispatch.
fn output_line() -> v1::RunnerMessage {
    v1::RunnerMessage {
        message: Some(v1::runner_message::Message::OutputLine(
            v1::OutputLine::default(),
        )),
    }
}

/// Opens a session as a runner named `name` and returns the controller's
/// version and the runner ID from its `Welcome`, plus the sender that keeps
/// the session open.
async fn register(
    address: SocketAddr,
    name: &str,
) -> TestResult<(String, String, mpsc::Sender<v1::RunnerMessage>)> {
    let header = Some(format!("Bearer {TOKEN}"));
    let (sender, result) = open_session_at(address, header, vec![hello(name)?]).await?;
    let first = result?.message().await?.and_then(|message| message.message);
    let Some(Message::Welcome(welcome)) = first else {
        return Err(format!("expected Welcome, got {first:?}").into());
    };
    let (version, id) = welcome.into_parts()?;
    Ok((version, id, sender))
}

#[tokio::test]
async fn hello_is_answered_with_welcome_and_a_runner_id() -> TestResult {
    let (version, id, _sender) = register(start_server()?, "build-01").await?;
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
    assert_eq!(uuid::Uuid::parse_str(&id)?.get_version_num(), 7);
    Ok(())
}

#[tokio::test]
async fn runners_with_the_same_name_get_different_ids() -> TestResult {
    let address = start_server()?;
    let (_, first, _first_sender) = register(address, "build-01").await?;
    let (_, second, _second_sender) = register(address, "build-01").await?;
    assert_ne!(first, second);
    Ok(())
}

#[tokio::test]
async fn the_session_ends_when_the_runner_closes_its_side() -> TestResult {
    let (sender, result) = open_session(vec![hello("build-01")?]).await?;
    let mut inbound = result?;
    inbound.message().await?; // Welcome
    drop(sender);
    assert!(inbound.message().await?.is_none());
    Ok(())
}

#[tokio::test]
async fn an_unexpected_message_ends_the_session() -> TestResult {
    let (sender, result) = open_session(vec![hello("build-01")?]).await?;
    let mut inbound = result?;
    inbound.message().await?; // Welcome
    sender.send(output_line()).await?;
    let status = inbound.message().await.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
    assert_eq!(status.message(), "unexpected message");
    Ok(())
}

#[tokio::test]
async fn a_missing_or_wrong_token_is_unauthenticated() -> TestResult {
    let address = start_server()?;
    let wrong = format!("Bearer {}", TOKEN.replace('0', "1"));
    for header in [None, Some(wrong)] {
        let mut client = client(address, header).await?;
        let (sender, receiver) = mpsc::channel(1);
        sender.send(hello("build-01")?).await?;
        let status = client
            .session(ReceiverStream::new(receiver))
            .await
            .unwrap_err();
        assert_eq!(status.code(), Code::Unauthenticated);
    }
    Ok(())
}

#[tokio::test]
async fn the_first_message_must_be_hello() -> TestResult {
    let (_sender, result) = open_session(vec![output_line()]).await?;
    let status = result.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
    assert_eq!(status.message(), "the first message must be Hello");
    Ok(())
}

#[tokio::test]
async fn an_invalid_hello_is_refused() -> TestResult {
    let bad = v1::RunnerMessage::from(v1::Hello {
        runner_name: "forged\nlog line".to_owned(),
        runner_version: "0.1.0".to_owned(),
    });
    let (_sender, result) = open_session(vec![bad]).await?;
    let status = result.unwrap_err();
    assert_eq!(status.code(), Code::InvalidArgument);
    assert!(status.message().contains("runner_name"), "{status:?}");
    Ok(())
}

#[tokio::test]
async fn a_runner_that_says_nothing_times_out() -> TestResult {
    let (_sender, result) = open_session(Vec::new()).await?;
    assert_eq!(result.unwrap_err().code(), Code::DeadlineExceeded);
    Ok(())
}

#[tokio::test]
async fn oversized_messages_are_refused() -> TestResult {
    let huge = v1::RunnerMessage::from(v1::Hello {
        runner_name: "build-01".to_owned(),
        runner_version: "x".repeat(MAX_MESSAGE_BYTES),
    });
    let (_sender, result) = open_session(vec![huge]).await?;
    let status = result.unwrap_err();
    assert_eq!(status.code(), Code::OutOfRange, "{status:?}");
    Ok(())
}

/// The binary logs rejected calls, registrations, and disconnects, which is
/// how an operator sees what runners are doing.
#[cfg(unix)]
#[tokio::test]
async fn the_binary_logs_rejections_and_registrations() -> TestResult {
    // tokio's process and I/O types: their waits yield to the runtime
    // instead of blocking the thread the test runs on.
    use std::process::Stdio;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
    use tokio::process::Command;

    let mut child = Command::new(env!("CARGO_BIN_EXE_batchctrl-controller"))
        .args(["serve", "--listen", "127.0.0.1:0"])
        .env("BATCHCTRL_RUNNER_TOKEN", TOKEN)
        .env_remove("RUST_LOG")
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stderr = BufReader::new(child.stderr.take().ok_or("no stderr")?);
    let mut line = String::new();
    while !line.contains("listening for runners") {
        line.clear();
        if stderr.read_line(&mut line).await? == 0 {
            return Err("the controller exited before listening".into());
        }
    }
    let address: SocketAddr = line
        .split_whitespace()
        .find_map(|field| field.strip_prefix("address="))
        .ok_or("no address in the log line")?
        .parse()?;

    let wrong = Some(format!("Bearer {}", TOKEN.replace('0', "1")));
    let (_sender, rejected) = open_session_at(address, wrong, vec![hello("build-01")?]).await?;
    assert_eq!(rejected.unwrap_err().code(), Code::Unauthenticated);

    let right = Some(format!("Bearer {TOKEN}"));
    let (sender, accepted) = open_session_at(address, right, vec![hello("build-01")?]).await?;
    let mut inbound = accepted?;
    inbound.message().await?; // Welcome
    drop(sender);
    // The controller logs the disconnect before it ends the stream.
    assert!(inbound.message().await?.is_none());

    let pid = child.id().ok_or("the controller already exited")?;
    Command::new("kill")
        .args(["-INT", &pid.to_string()])
        .status()
        .await?;
    // Read to the end first (stderr closes when the process exits), then
    // reap it, so a full pipe can never leave both sides waiting.
    let mut rest = String::new();
    stderr.read_to_string(&mut rest).await?;
    assert!(child.wait().await?.success());
    for expected in [
        "rejected a runner call: missing or wrong token",
        "runner registered runner=\"build-01\" runner_id=",
        "runner disconnected runner=\"build-01\" runner_id=",
    ] {
        assert!(rest.contains(expected), "missing {expected:?} in:\n{rest}");
    }
    Ok(())
}
