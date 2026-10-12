//! Does an app's control channel answer? One short connection: `auth` when the app wants a
//! token, then `ui.inspect`, which only reads (`docs/APLIKACIJE.md` › Zajednički protokol).

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use orkestar_proto::ipc::ChannelState;
use serde_json::{Value, json};

/// How long the probe waits to connect and for each answer.
pub const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);

/// Ask whether a control channel listens on `127.0.0.1:port`. `token`: `None` for apps without
/// one, `Some(None)` when the app wants one and Orkestar has none.
pub fn probe(port: u16, token: Option<Option<&str>>, timeout: Duration) -> ChannelState {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return ChannelState::NoAnswer;
    };
    if stream.set_read_timeout(Some(timeout)).is_err() || stream.set_write_timeout(Some(timeout)).is_err() {
        return ChannelState::NoAnswer;
    }
    let Ok(read_half) = stream.try_clone() else { return ChannelState::NoAnswer };
    let mut reader = BufReader::new(read_half);
    let mut out = stream;
    let mut ask = |request: Value| -> Option<Value> {
        writeln!(out, "{request}").ok()?;
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        serde_json::from_str(&line).ok()
    };
    match token {
        Some(None) => return ChannelState::TokenMissing,
        Some(Some(token)) => match ask(json!({"id": "auth", "method": "auth", "params": {"token": token}})) {
            Some(reply) if reply.get("ok") == Some(&Value::Bool(true)) => {}
            Some(_) => return ChannelState::TokenRejected,
            None => return ChannelState::NoAnswer,
        },
        None => {}
    }
    match ask(json!({"id": 1, "method": "ui.inspect", "params": {}})) {
        Some(reply) if reply.get("ok").is_some_and(Value::is_boolean) => ChannelState::Responds,
        _ => ChannelState::NoAnswer,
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
