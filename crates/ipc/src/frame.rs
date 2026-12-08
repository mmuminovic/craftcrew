//! One JSON object per line, `\n`-terminated.

use std::io::{BufRead, Read, Write};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::IpcError;

/// Longest accepted line (screenshots travel as base64).
pub const MAX_LINE: usize = 32 << 20;

/// How much of an overlong line is kept, to find out whose it was ([`id_of`]).
const KEPT: usize = 256;

/// `msg` as one line with its newline; [`IpcError::TooLong`] when the other side would refuse it.
pub fn encode<T: Serialize>(msg: &T) -> Result<Vec<u8>, IpcError> {
    let mut line = serde_json::to_vec(msg)?;
    if line.len() > MAX_LINE {
        return Err(IpcError::TooLong);
    }
    line.push(b'\n');
    Ok(line)
}

/// Write `msg` as one line and flush. A message longer than [`MAX_LINE`] is not sent
/// ([`IpcError::TooLong`]): the reader would refuse it, and nothing of it is on the wire.
pub fn write_message<W: Write, T: Serialize>(w: &mut W, msg: &T) -> Result<(), IpcError> {
    write_line(w, &encode(msg)?)
}

/// Write a line made by [`encode`] and flush.
pub fn write_line<W: Write>(w: &mut W, line: &[u8]) -> Result<(), IpcError> {
    w.write_all(line)?;
    w.flush()?;
    Ok(())
}

/// One line of the stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// Without its newline.
    Whole(Vec<u8>),
    /// Longer than [`MAX_LINE`]: read to its end and dropped, so the next line can be read.
    /// `start` is how it began.
    TooLong { start: Vec<u8> },
}

/// The next non-empty line; `None` at the end of the stream. An overlong line is skipped to its
/// end and reported, the stream stays usable.
pub fn next_line<R: BufRead>(r: &mut R) -> Result<Option<Line>, IpcError> {
    loop {
        let mut buf = Vec::new();
        if r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf)? == 0 {
            return Ok(None);
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
        } else if buf.len() > MAX_LINE {
            buf.truncate(KEPT);
            buf.shrink_to_fit();
            skip_line(r)?;
            return Ok(Some(Line::TooLong { start: buf }));
        }
        if !buf.iter().all(u8::is_ascii_whitespace) {
            return Ok(Some(Line::Whole(buf)));
        }
    }
}

/// Read and drop everything up to and with the next newline (or the end of the stream).
fn skip_line<R: BufRead>(r: &mut R) -> std::io::Result<()> {
    loop {
        let buf = r.fill_buf()?;
        if buf.is_empty() {
            return Ok(());
        }
        match buf.iter().position(|b| *b == b'\n') {
            Some(i) => {
                r.consume(i + 1);
                return Ok(());
            }
            None => {
                let n = buf.len();
                r.consume(n);
            }
        }
    }
}

/// The `id` of a request or response, from how its line starts (`{"id":7,…`, as both are
/// written); `None` when it does not start so.
pub fn id_of(start: &[u8]) -> Option<u64> {
    let text = String::from_utf8_lossy(start);
    let rest = text.trim_start().strip_prefix('{')?.trim_start().strip_prefix("\"id\"")?.trim_start().strip_prefix(':')?.trim_start();
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The next non-empty line without its newline; `None` at the end of the stream. An overlong
/// line is [`IpcError::TooLong`] (and skipped: the next call reads the line after it).
pub fn read_line<R: BufRead>(r: &mut R) -> Result<Option<Vec<u8>>, IpcError> {
    match next_line(r)? {
        Some(Line::Whole(line)) => Ok(Some(line)),
        Some(Line::TooLong { .. }) => Err(IpcError::TooLong),
        None => Ok(None),
    }
}

/// The next message; `None` at the end of the stream.
pub fn read_message<R: BufRead, T: DeserializeOwned>(r: &mut R) -> Result<Option<T>, IpcError> {
    match read_line(r)? {
        Some(line) => Ok(Some(serde_json::from_slice(&line)?)),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use craftcrew_proto::ipc::Request;
    use serde_json::json;

    use super::*;

    #[test]
    fn round_trip() {
        let mut buf = Vec::new();
        let req = Request { id: 1, method: "status".into(), params: json!({"a": "b\nc"}) };
        write_message(&mut buf, &req).unwrap();
        write_message(&mut buf, &req).unwrap();
        assert_eq!(buf.iter().filter(|b| **b == b'\n').count(), 2, "a newline inside a string is escaped");
        let mut r = Cursor::new(buf);
        assert_eq!(read_message::<_, Request>(&mut r).unwrap(), Some(req.clone()));
        assert_eq!(read_message::<_, Request>(&mut r).unwrap(), Some(req));
        assert_eq!(read_message::<_, Request>(&mut r).unwrap(), None);
    }

    #[test]
    fn blank_lines_and_a_last_line_without_newline() {
        let mut r = Cursor::new(b"\n  \n{\"x\":1}".to_vec());
        assert_eq!(read_line(&mut r).unwrap(), Some(b"{\"x\":1}".to_vec()));
        assert_eq!(read_line(&mut r).unwrap(), None);
    }

    #[test]
    fn overlong_line_is_an_error() {
        let mut r = Cursor::new(vec![b'a'; MAX_LINE + 10]);
        assert!(matches!(read_line(&mut r), Err(IpcError::TooLong)));
    }

    #[test]
    fn the_line_after_an_overlong_one_is_read() {
        let mut bytes = br#"{"id":41,"method":"x","params":{"data":""#.to_vec();
        bytes.extend(std::iter::repeat_n(b'a', MAX_LINE + 70_000));
        bytes.extend_from_slice(b"\"}}\n{\"id\":42,\"method\":\"status\"}\n");
        let mut r = std::io::BufReader::with_capacity(8192, Cursor::new(bytes));
        let Some(Line::TooLong { start }) = next_line(&mut r).unwrap() else { panic!("not too long") };
        assert_eq!(id_of(&start), Some(41));
        assert_eq!(read_message::<_, Request>(&mut r).unwrap().unwrap().id, 42);
        assert_eq!(next_line(&mut r).unwrap(), None);
    }

    #[test]
    fn a_line_of_exactly_the_limit_passes_and_one_more_byte_does_not() {
        let mut exact = vec![b'a'; MAX_LINE];
        exact.push(b'\n');
        assert!(matches!(read_line(&mut Cursor::new(exact)), Ok(Some(line)) if line.len() == MAX_LINE));
        let mut over = vec![b'a'; MAX_LINE + 1];
        over.push(b'\n');
        assert!(matches!(read_line(&mut Cursor::new(over)), Err(IpcError::TooLong)));
    }

    #[test]
    fn the_writer_refuses_what_the_reader_would() {
        let mut out = Vec::new();
        let big = Request { id: 9, method: "x".into(), params: json!({"data": "a".repeat(MAX_LINE)}) };
        assert!(matches!(write_message(&mut out, &big), Err(IpcError::TooLong)));
        assert!(out.is_empty(), "nothing of it is sent");
    }

    #[test]
    fn ids_from_the_start_of_a_line() {
        assert_eq!(id_of(br#"{"id":7,"method":"hub.call""#), Some(7));
        assert_eq!(id_of(br#" { "id" : 1234567890123 , "result""#), Some(1_234_567_890_123));
        assert_eq!(id_of(br#"{"push":{"type":"task"}}"#), None);
        assert_eq!(id_of(br#"{"method":"x","id":3}"#), None);
        assert_eq!(id_of(b"aaaa"), None);
    }
}
