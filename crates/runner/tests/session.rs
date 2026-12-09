//! The runner's session with a controller: registering with the real
//! controller, and handling a fake one that misbehaves.

#[path = "support/controller.rs"]
#[allow(
    dead_code,
    reason = "shared test support; each test file uses part of it"
)]
mod controller;

use batchctrl_core::secret::Secret;
use batchctrl_runner::auth::TokenHeaderError;
use batchctrl_runner::controller_url::check_controller_url;
use batchctrl_runner::session::{Session, SessionError, connect, connect_within};
use controller::{Fake, RealController, TOKEN, TestResult, start_fake, unused_url};
use std::time::Duration;

/// Connects to `url` as `name` with `token`.
async fn connect_to(
    url: &str,
    token: &str,
    name: &str,
) -> TestResult<Result<Session, SessionError>> {
    let endpoint = check_controller_url(url)?;
    Ok(connect(endpoint, &Secret::new(token.to_owned()), name.to_owned()).await)
}

#[tokio::test]
async fn registers_and_gets_an_id() -> TestResult {
    let controller = RealController::start()?;
    let session = connect_to(&controller.url, TOKEN, "build-01").await??;
    assert_eq!(session.controller_version(), env!("CARGO_PKG_VERSION"));
    // A UUID in its usual text form; the runner treats it as opaque.
    assert_eq!(session.runner_id().len(), 36, "{}", session.runner_id());
    Ok(())
}

#[tokio::test]
async fn each_connection_gets_its_own_id() -> TestResult {
    let controller = RealController::start()?;
    let first = connect_to(&controller.url, TOKEN, "build-01").await??;
    let second = connect_to(&controller.url, TOKEN, "build-01").await??;
    assert_ne!(first.runner_id(), second.runner_id());
    Ok(())
}

#[tokio::test]
async fn a_wrong_token_is_rejected() -> TestResult {
    let controller = RealController::start()?;
    let wrong = TOKEN.replace('0', "1");
    let error = connect_to(&controller.url, &wrong, "build-01")
        .await?
        .unwrap_err();
    assert!(matches!(error, SessionError::Rejected), "{error:?}");
    Ok(())
}

#[tokio::test]
async fn a_bad_name_or_token_fails_before_connecting() -> TestResult {
    // Nothing listens at this URL, so an attempt to connect would fail
    // differently.
    let url = unused_url()?;
    let error = connect_to(&url, TOKEN, "two\nlines").await?.unwrap_err();
    assert!(matches!(error, SessionError::InvalidName(_)), "{error:?}");
    let error = connect_to(&url, "naïve token", "build-01")
        .await?
        .unwrap_err();
    assert!(
        matches!(
            error,
            SessionError::InvalidToken(TokenHeaderError::NotPrintableAscii)
        ),
        "{error:?}"
    );
    Ok(())
}

#[tokio::test]
async fn an_unreachable_controller_is_reported() -> TestResult {
    let error = connect_to(&unused_url()?, TOKEN, "build-01")
        .await?
        .unwrap_err();
    assert!(matches!(error, SessionError::Unreachable(_)), "{error:?}");
    assert_eq!(error.to_string(), "cannot reach the controller");
    Ok(())
}

#[tokio::test]
async fn the_session_ends_when_the_controller_stops() -> TestResult {
    let mut controller = RealController::start()?;
    let session = connect_to(&controller.url, TOKEN, "build-01").await??;
    controller.stop();
    let ended = session.closed().await;
    assert!(
        matches!(ended, SessionError::Lost(_) | SessionError::Ended),
        "{ended:?}"
    );
    Ok(())
}

#[tokio::test]
async fn the_first_message_must_be_a_valid_welcome() -> TestResult {
    for fake in [Fake::NotWelcome, Fake::BadWelcome] {
        let url = start_fake(fake)?;
        let error = connect_to(&url, TOKEN, "build-01").await?.unwrap_err();
        assert!(
            matches!(error, SessionError::InvalidWelcome(_)),
            "{fake:?}: {error:?}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn a_controller_that_never_answers_times_out() -> TestResult {
    let url = start_fake(Fake::Silent)?;
    let endpoint = check_controller_url(&url)?;
    let token = Secret::new(TOKEN.to_owned());
    let result = connect_within(
        endpoint,
        &token,
        "build-01".to_owned(),
        Duration::from_millis(200),
    )
    .await;
    assert!(matches!(result, Err(SessionError::NoWelcome)), "{result:?}");
    Ok(())
}

#[tokio::test]
async fn how_a_registered_session_ends_is_reported() -> TestResult {
    let url = start_fake(Fake::WelcomeThenEnd)?;
    let session = connect_to(&url, TOKEN, "build-01").await??;
    assert_eq!(session.controller_version(), "9.9.9");
    assert_eq!(session.runner_id(), "fake-runner-id");
    assert!(matches!(session.closed().await, SessionError::Ended));

    let url = start_fake(Fake::WelcomeThenDispatch)?;
    let session = connect_to(&url, TOKEN, "build-01").await??;
    assert!(matches!(session.closed().await, SessionError::Unexpected));
    Ok(())
}

#[tokio::test]
async fn a_controller_error_is_reported_escaped() -> TestResult {
    let url = start_fake(Fake::Fail)?;
    let error = connect_to(&url, TOKEN, "build-01").await?.unwrap_err();
    assert_eq!(
        error.to_string(),
        "the controller refused the session (Internal): broken\\nforged log line"
    );
    Ok(())
}
