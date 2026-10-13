//! One JSON object per line, `\n`-terminated.

use std::io::{BufRead, Read, Write};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::IpcError;

/// Longest accepted line (screenshots travel as base64).
pub const MAX_LINE: usize = 32 << 20;

/// Write `msg` as one line and flush.
pub fn write_message<W: Write, T: Serialize>(w: &mut W, msg: &T) -> Result<(), IpcError> {
    let mut line = serde_json::to_vec(msg)?;
    line.push(b'\n');
    w.write_all(&line)?;
    w.flush()?;
    Ok(())
}

/// The next non-empty line without its newline; `None` at the end of the stream.
pub fn read_line<R: BufRead>(r: &mut R) -> Result<Option<Vec<u8>>, IpcError> {
    loop {
        let mut buf = Vec::new();
        if r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf)? == 0 {
            return Ok(None);
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
        } else if buf.len() > MAX_LINE {
            return Err(IpcError::TooLong);
        }
        if !buf.iter().all(u8::is_ascii_whitespace) {
            return Ok(Some(buf));
        }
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
}
