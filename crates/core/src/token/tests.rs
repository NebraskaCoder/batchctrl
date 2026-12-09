use super::*;

/// Writes `contents` to a temporary file named for the test (unique per test
/// and process, so parallel tests don't collide) and returns its path.
fn token_file(test: &str, contents: &[u8]) -> std::io::Result<PathBuf> {
    let path = std::env::temp_dir().join(format!("batchctrl-token-{test}-{}", std::process::id()));
    std::fs::write(&path, contents)?;
    Ok(path)
}

/// The value of the token environment variable, as `main` would read it.
#[allow(clippy::unnecessary_wraps, reason = "mirrors `std::env::var_os`")]
fn env(value: &str) -> Option<OsString> {
    Some(OsString::from(value))
}

#[test]
fn reads_the_environment_value() {
    let token = load_token(None, env("from-env")).unwrap();
    assert_eq!(token.expose(), "from-env");
}

#[test]
fn reads_the_file_without_its_line_ending() {
    let path = token_file("crlf", b"from-file\r\n").unwrap();
    let token = load_token(Some(&path), None);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(token.unwrap().expose(), "from-file");
}

#[test]
fn removes_only_one_trailing_line_ending() {
    let token = load_token(None, env("a b \n\n")).unwrap();
    assert_eq!(token.expose(), "a b \n");
}

#[test]
fn rejects_both_sources() {
    let path = Path::new("unused");
    let error = load_token(Some(path), env("x")).unwrap_err();
    assert!(matches!(error, TokenError::Ambiguous));
}

#[test]
fn rejects_no_source() {
    let error = load_token(None, None).unwrap_err();
    assert!(matches!(error, TokenError::Missing));
    assert!(error.to_string().contains(RUNNER_TOKEN_ENV));
}

#[test]
fn rejects_an_empty_token() {
    let error = load_token(None, env("\n")).unwrap_err();
    assert!(matches!(error, TokenError::Empty));
}

#[test]
fn rejects_a_missing_file() {
    let path = Path::new("batchctrl-no-such-token-file");
    let error = load_token(Some(path), None).unwrap_err();
    assert!(matches!(error, TokenError::Read { .. }));
    assert!(error.to_string().contains("batchctrl-no-such-token-file"));
}

#[test]
fn accepts_a_file_at_the_size_limit_and_rejects_a_larger_one() {
    let limit = usize::try_from(MAX_TOKEN_FILE_BYTES).unwrap();
    let at_limit = token_file("limit", &vec![b'a'; limit]).unwrap();
    let over_limit = token_file("over", &vec![b'a'; limit + 1]).unwrap();
    let accepted = load_token(Some(&at_limit), None);
    let rejected = load_token(Some(&over_limit), None);
    std::fs::remove_file(&at_limit).unwrap();
    std::fs::remove_file(&over_limit).unwrap();
    assert_eq!(accepted.unwrap().expose().len(), limit);
    assert!(matches!(rejected.unwrap_err(), TokenError::TooLarge(_)));
}

#[test]
fn rejects_a_file_that_is_not_utf8() {
    let path = token_file("utf8", &[0xff, 0xfe]).unwrap();
    let error = load_token(Some(&path), None).unwrap_err();
    std::fs::remove_file(&path).unwrap();
    assert!(matches!(error, TokenError::NotUtf8));
}

#[cfg(unix)]
#[test]
fn rejects_an_environment_value_that_is_not_utf8() {
    use std::os::unix::ffi::OsStringExt;
    let value = OsString::from_vec(vec![0xff]);
    let error = load_token(None, Some(value)).unwrap_err();
    assert!(matches!(error, TokenError::NotUtf8));
}

#[test]
fn rejects_a_directory() {
    // On Unix a directory opens but fails to read; on Windows it fails to
    // open. Either way it is a read error.
    let error = load_token(Some(&std::env::temp_dir()), None).unwrap_err();
    assert!(matches!(error, TokenError::Read { .. }));
}
