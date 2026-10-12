//! Short control-channel calls: does an app's channel answer, and one-off requests such as
//! `app.quit`. One connection per call: `auth` when the app wants a token, then the request
//! (`docs/APLIKACIJE.md` › Zajednički protokol). The full client comes with sending commands.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use orkestar_proto::ipc::ChannelState;
use serde_json::{Value, json};

/// How long the probe waits to connect and for each answer.
pub const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);

/// Why a call did not get a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError {
    /// Nothing answered in the protocol.
    NoAnswer,
    TokenMissing,
    TokenRejected,
    /// The app answered with an error.
    Refused(String),
}

/// Send `method` to the channel on `127.0.0.1:port` and return its result. `token`: `None` for
/// apps without one, `Some(None)` when the app wants one and Orkestar has none.
pub fn call(port: u16, token: Option<Option<&str>>, method: &str, params: Value, timeout: Duration) -> Result<Value, CallError> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let stream = TcpStream::connect_timeout(&addr, timeout).map_err(|_| CallError::NoAnswer)?;
    stream.set_read_timeout(Some(timeout)).map_err(|_| CallError::NoAnswer)?;
    stream.set_write_timeout(Some(timeout)).map_err(|_| CallError::NoAnswer)?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|_| CallError::NoAnswer)?);
    let mut out = stream;
    let mut ask = |request: Value| -> Option<Value> {
        writeln!(out, "{request}").ok()?;
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        serde_json::from_str(&line).ok()
    };
    match token {
        Some(None) => return Err(CallError::TokenMissing),
        Some(Some(token)) => match ask(json!({"id": "auth", "method": "auth", "params": {"token": token}})) {
            Some(reply) if reply.get("ok") == Some(&Value::Bool(true)) => {}
            Some(_) => return Err(CallError::TokenRejected),
            None => return Err(CallError::NoAnswer),
        },
        None => {}
    }
    let reply = ask(json!({"id": 1, "method": method, "params": params})).ok_or(CallError::NoAnswer)?;
    match reply.get("ok") {
        Some(Value::Bool(true)) => Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
        Some(Value::Bool(false)) => Err(CallError::Refused(reply.get("error").and_then(Value::as_str).unwrap_or("greška").to_owned())),
        _ => Err(CallError::NoAnswer),
    }
}

/// Whether a control channel listens on `127.0.0.1:port`: a harmless `ui.inspect`.
pub fn probe(port: u16, token: Option<Option<&str>>, timeout: Duration) -> ChannelState {
    match call(port, token, "ui.inspect", json!({}), timeout) {
        Ok(_) | Err(CallError::Refused(_)) => ChannelState::Responds,
        Err(CallError::NoAnswer) => ChannelState::NoAnswer,
        Err(CallError::TokenMissing) => ChannelState::TokenMissing,
        Err(CallError::TokenRejected) => ChannelState::TokenRejected,
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use orkestar_proto::CraftApp;
    use orkestar_testkit::spawn_fake_craft;

    use super::*;

    const T: Duration = Duration::from_secs(2);

    #[test]
    fn answering_channel() {
        let fake = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
        assert_eq!(probe(fake.port(), None, T), ChannelState::Responds);
        // The probe only reads.
        let methods: Vec<String> = fake.requests().unwrap().iter().filter_map(|r| r["method"].as_str().map(str::to_owned)).collect();
        assert_eq!(methods, ["ui.inspect"]);
        assert_eq!(call(fake.port(), None, "ui.inspect", json!({}), T).unwrap()["app"], "vectorcraft");
        assert_eq!(call(fake.port(), None, "nope", json!({}), T), Err(CallError::Refused("unknown method `nope`".into())));
    }

    #[test]
    fn photocraft_tokens() {
        let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
        let token = fake.token().unwrap();
        assert_eq!(probe(fake.port(), Some(Some(token)), T), ChannelState::Responds);
        assert_eq!(probe(fake.port(), Some(Some(&"0".repeat(64))), T), ChannelState::TokenRejected);
        assert_eq!(probe(fake.port(), Some(None), T), ChannelState::TokenMissing);
    }

    #[test]
    fn nothing_listening_or_not_a_channel() {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        assert_eq!(probe(port, None, T), ChannelState::NoAnswer);

        // Something that accepts but never speaks the protocol.
        let silent = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = silent.local_addr().unwrap().port();
        assert_eq!(probe(port, None, Duration::from_millis(200)), ChannelState::NoAnswer);
    }
}
