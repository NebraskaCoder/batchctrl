//! Loading the shared runner token, from a file or an environment variable.
//!
//! The token authenticates runners to the controller, and both read it the
//! same way. It never comes from a command-line argument, because other
//! users on the machine can read a process's arguments (for example with
//! `ps`).

use crate::secret::Secret;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The environment variable that holds the runner token when no token file is
/// given.
pub const RUNNER_TOKEN_ENV: &str = "BATCHCTRL_RUNNER_TOKEN";

/// The largest token file accepted, in bytes. A token is a short string;
/// the limit keeps a wrong path (such as `/dev/zero`) from filling memory.
pub const MAX_TOKEN_FILE_BYTES: u64 = 4096;

/// Why the token could not be loaded. No variant contains the token.
#[derive(Debug, thiserror::Error)]
pub enum TokenError {
    /// Neither a token file nor the environment variable was given.
    #[error("no token: pass --token-file or set {RUNNER_TOKEN_ENV}")]
    Missing,
    /// Both a token file and the environment variable were given.
    #[error("both --token-file and {RUNNER_TOKEN_ENV} are set; use only one")]
    Ambiguous,
    /// The token file could not be read.
    #[error("cannot read token file {}", .path.display())]
    Read {
        /// The file that could not be read.
        path: PathBuf,
        /// What went wrong.
        #[source]
        source: std::io::Error,
    },
    /// The token file is larger than [`MAX_TOKEN_FILE_BYTES`].
    #[error("token file {} is larger than {MAX_TOKEN_FILE_BYTES} bytes", .0.display())]
    TooLarge(PathBuf),
    /// The token is not valid UTF-8.
    #[error("the token is not valid UTF-8")]
    NotUtf8,
    /// The token is empty (after removing a trailing line ending).
    #[error("the token is empty")]
    Empty,
}

/// Loads the token from `file` if given, otherwise from `env_value` (the
/// value of [`RUNNER_TOKEN_ENV`], which the caller reads). A trailing line
/// ending (`\n` or `\r\n`) is removed, since editors and `echo` add one.
///
/// The caller passes the environment value in, rather than this function
/// reading it, so tests don't need to change the process environment.
/// Reading the file blocks; call this at startup, before serving anything.
///
/// # Errors
///
/// Returns a [`TokenError`] if both or neither source is given, the file
/// can't be read or is too large, or the token is not UTF-8 or is empty.
pub fn load_token(file: Option<&Path>, env_value: Option<OsString>) -> Result<Secret, TokenError> {
    let raw = match (file, env_value) {
        (Some(_), Some(_)) => return Err(TokenError::Ambiguous),
        (None, None) => return Err(TokenError::Missing),
        (Some(path), None) => read_token_file(path)?,
        (None, Some(value)) => value.into_string().map_err(|_| TokenError::NotUtf8)?,
    };
    let token = raw.strip_suffix('\n').unwrap_or(&raw);
    let token = token.strip_suffix('\r').unwrap_or(token);
    if token.is_empty() {
        return Err(TokenError::Empty);
    }
    Ok(Secret::new(token.to_owned()))
}

/// Reads at most [`MAX_TOKEN_FILE_BYTES`] of `path` as UTF-8.
fn read_token_file(path: &Path) -> Result<String, TokenError> {
    let read_error = |source| TokenError::Read {
        path: path.to_owned(),
        source,
    };
    let file = std::fs::File::open(path).map_err(read_error)?;
    let mut bytes = Vec::new();
    // Read one byte past the limit, so a file of exactly the limit is
    // accepted and anything longer is detected.
    file.take(MAX_TOKEN_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    if bytes.len() as u64 > MAX_TOKEN_FILE_BYTES {
        return Err(TokenError::TooLarge(path.to_owned()));
    }
    String::from_utf8(bytes).map_err(|_| TokenError::NotUtf8)
}

#[cfg(test)]
mod tests;
