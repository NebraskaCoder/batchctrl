//! Tests for [`LineReader`](super::LineReader).

use super::LineReader;
use tokio::io::{AsyncWriteExt, duplex};

/// Feeds `input` through an in-memory pipe that holds at most 3 bytes at a
/// time, so the reader sees it in tiny chunks, and collects every line read
/// with a cap of `max_len` bytes.
async fn lines(input: &[u8], max_len: usize) -> Vec<String> {
    let (reader, mut writer) = duplex(3);
    let write = async move {
        writer.write_all(input).await?;
        // Dropping the writer ends the stream, so the reader sees end of input.
        drop(writer);
        Ok::<(), std::io::Error>(())
    };
    let read = async {
        let mut reader = LineReader::with_max_len(reader, max_len);
        let mut lines = Vec::new();
        while let Some(line) = reader.next_line().await? {
            lines.push(line);
        }
        Ok::<_, std::io::Error>(lines)
    };
    let (written, read) = tokio::join!(write, read);
    written.unwrap();
    read.unwrap()
}

#[tokio::test]
async fn splits_on_newlines() {
    assert_eq!(
        lines(b"one\ntwo\nthree\n", 100).await,
        ["one", "two", "three"]
    );
}

#[tokio::test]
async fn keeps_a_final_line_without_newline() {
    assert_eq!(lines(b"one\ntwo", 100).await, ["one", "two"]);
}

#[tokio::test]
async fn keeps_empty_lines() {
    assert_eq!(lines(b"\n\nx\n", 100).await, ["", "", "x"]);
}

#[tokio::test]
async fn empty_input_has_no_lines() {
    assert_eq!(lines(b"", 100).await, Vec::<String>::new());
}

#[tokio::test]
async fn drops_carriage_return_before_newline() {
    assert_eq!(lines(b"one\r\ntwo\r\n", 100).await, ["one", "two"]);
}

#[tokio::test]
async fn keeps_carriage_return_elsewhere() {
    assert_eq!(lines(b"a\rb\n", 100).await, ["a\rb"]);
}

#[tokio::test]
async fn replaces_invalid_utf8() {
    assert_eq!(lines(b"ok \xff\n", 100).await, ["ok \u{fffd}"]);
}

#[tokio::test]
async fn splits_long_lines_at_the_cap() {
    assert_eq!(
        lines(b"abcdefghij\nk\n", 4).await,
        ["abcd", "efgh", "ij", "k"]
    );
}

#[tokio::test]
async fn line_exactly_at_the_cap_has_no_empty_line_after() {
    assert_eq!(lines(b"abcd\nefgh\n", 4).await, ["abcd", "efgh"]);
}

#[tokio::test]
async fn line_at_the_cap_drops_its_crlf() {
    assert_eq!(lines(b"abc\r\nx\n", 4).await, ["abc", "x"]);
}

#[tokio::test]
async fn zero_cap_still_makes_progress() {
    assert_eq!(lines(b"ab\n", 0).await, ["a", "b"]);
}
