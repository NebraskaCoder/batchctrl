//! Reading a step's output pipe as lines, with a cap on line length.
//!
//! A step's stdout or stderr is an untrusted byte stream: it may never print a
//! newline, may not be UTF-8, and may end mid-line. [`LineReader`] turns it into
//! text lines without ever buffering more than [`MAX_LINE_BYTES`] of a line.

use tokio::io::{self, AsyncBufReadExt, AsyncRead, BufReader};

/// The longest line, in bytes, that [`LineReader`] returns in one piece.
/// Longer lines are split, so a step printing endlessly without a newline
/// cannot grow the runner's memory.
pub const MAX_LINE_BYTES: usize = 64 * 1024;

/// Reads lines from a byte stream such as a child process's stdout.
///
/// Each line is returned without its `\n` (or `\r\n`). Bytes that are not
/// valid UTF-8 become `U+FFFD`. A final line without a newline is still
/// returned. A line longer than the cap is returned as several lines; a split
/// can fall inside a multi-byte character, which then shows as `U+FFFD`.
pub struct LineReader<R> {
    reader: BufReader<R>,
    max_len: usize,
    line: Vec<u8>,
}

impl<R: AsyncRead + Unpin> LineReader<R> {
    /// A reader returning lines of at most [`MAX_LINE_BYTES`] bytes.
    pub fn new(reader: R) -> Self {
        Self::with_max_len(reader, MAX_LINE_BYTES)
    }

    /// A reader returning lines of at most `max_len` bytes (at least 1).
    pub fn with_max_len(reader: R, max_len: usize) -> Self {
        Self {
            reader: BufReader::new(reader),
            max_len: max_len.max(1),
            line: Vec::new(),
        }
    }

    /// The next line, or `None` once the stream has ended.
    ///
    /// # Errors
    ///
    /// Returns the error from the underlying stream if reading fails.
    pub async fn next_line(&mut self) -> io::Result<Option<String>> {
        self.line.clear();
        loop {
            let available = self.reader.fill_buf().await?;
            if available.is_empty() {
                // End of stream: a final line without a newline still counts.
                return Ok((!self.line.is_empty()).then(|| self.take_line(false)));
            }
            // Never look past the bytes the current line still has room for.
            let room = self.max_len - self.line.len();
            let window = &available[..available.len().min(room)];
            if let Some(newline) = window.iter().position(|&byte| byte == b'\n') {
                self.line.extend_from_slice(&window[..newline]);
                self.reader.consume(newline + 1);
                return Ok(Some(self.take_line(true)));
            }
            let taken = window.len();
            self.line.extend_from_slice(window);
            self.reader.consume(taken);
            if self.line.len() >= self.max_len {
                // Full. If the newline comes right after, it belongs to this
                // line; consuming it avoids returning an empty line next.
                let ends_here = self.reader.fill_buf().await?.first() == Some(&b'\n');
                if ends_here {
                    self.reader.consume(1);
                }
                return Ok(Some(self.take_line(ends_here)));
            }
        }
    }

    /// The buffered line as text; drops a `\r` before a newline that ended it.
    fn take_line(&mut self, ended_by_newline: bool) -> String {
        if ended_by_newline && self.line.last() == Some(&b'\r') {
            self.line.pop();
        }
        String::from_utf8_lossy(&self.line).into_owned()
    }
}

#[cfg(test)]
mod tests;
