//! Short control-channel calls: does an app's channel answer, and one-off requests such as
//! `app.quit`. One connection per call: `auth` first when the app wants it, then the request,
//! with the token in it for apps that want it in every request (`docs/APPS.md` › Common
//! protocol). The full client comes with sending commands.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::ChannelState;
use serde_json::{Value, json};

use crate::catalog::{TokenStyle, entry};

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

/// How a call authenticates. The token is `None` when CraftCrew has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth<'a> {
    /// The app takes no token.
    None,
    /// `auth {token}` first ([`TokenStyle::AuthFirst`]).
    First(Option<&'a str>),
    /// The token in every request ([`TokenStyle::EveryRequest`]); without one the request goes
    /// without it, as an app version from before the token wants.
    Every(Option<&'a str>),
}

impl<'a> Auth<'a> {
    /// `app`'s way, with CraftCrew's token for it.
    pub fn of(app: CraftApp, token: Option<&'a str>) -> Self {
        match entry(app).token {
            None => Auth::None,
            Some(TokenStyle::AuthFirst) => Auth::First(token),
            Some(TokenStyle::EveryRequest) => Auth::Every(token),
        }
    }
}

/// A request line's JSON, with a top-level `token` when given.
pub fn request(id: Value, method: &str, params: &Value, token: Option<&str>) -> Value {
    match token {
        Some(token) => json!({"id": id, "token": token, "method": method, "params": params}),
        None => json!({"id": id, "method": method, "params": params}),
    }
}

/// The error line of an app that wants the token in every request, for a missing or wrong one
/// (FilmCraft: `control authentication failed; closing the connection`).
pub fn is_auth_failure(error: &str) -> bool {
    error.contains("authentication failed")
}

/// Send `method` to the channel on `127.0.0.1:port` and return its result.
pub fn call(port: u16, auth: Auth<'_>, method: &str, params: Value, timeout: Duration) -> Result<Value, CallError> {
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
    let in_request = match auth {
        Auth::None => None,
        Auth::First(None) => return Err(CallError::TokenMissing),
        Auth::First(Some(token)) => match ask(json!({"id": "auth", "method": "auth", "params": {"token": token}})) {
            Some(reply) if reply.get("ok") == Some(&Value::Bool(true)) => None,
            Some(_) => return Err(CallError::TokenRejected),
            None => return Err(CallError::NoAnswer),
        },
        Auth::Every(token) => token,
    };
    let reply = ask(request(json!(1), method, &params, in_request)).ok_or(CallError::NoAnswer)?;
    match reply.get("ok") {
        Some(Value::Bool(true)) => Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
        Some(Value::Bool(false)) => {
            let error = reply.get("error").and_then(Value::as_str).unwrap_or("error");
            match auth {
                Auth::Every(token) if is_auth_failure(error) && reply.get("id").is_none_or(Value::is_null) => {
                    Err(if token.is_some() { CallError::TokenRejected } else { CallError::TokenMissing })
                }
                _ => Err(CallError::Refused(error.to_owned())),
            }
        }
        _ => Err(CallError::NoAnswer),
    }
}

/// Whether a control channel listens on `127.0.0.1:port`: a harmless `ui.inspect`.
pub fn probe(port: u16, auth: Auth<'_>, timeout: Duration) -> ChannelState {
    match call(port, auth, "ui.inspect", json!({}), timeout) {
        Ok(_) | Err(CallError::Refused(_)) => ChannelState::Responds,
        Err(CallError::NoAnswer) => ChannelState::NoAnswer,
        Err(CallError::TokenMissing) => ChannelState::TokenMissing,
        Err(CallError::TokenRejected) => ChannelState::TokenRejected,
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use craftcrew_proto::CraftApp;
    use craftcrew_testkit::spawn_fake_craft;

    use super::*;

    const T: Duration = Duration::from_secs(2);

    #[test]
    fn answering_channel() {
        let fake = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
        assert_eq!(probe(fake.port(), Auth::None, T), ChannelState::Responds);
        // The probe only reads.
        let methods: Vec<String> = fake.requests().unwrap().iter().filter_map(|r| r["method"].as_str().map(str::to_owned)).collect();
        assert_eq!(methods, ["ui.inspect"]);
        assert_eq!(call(fake.port(), Auth::None, "ui.inspect", json!({}), T).unwrap()["app"], "vectorcraft");
        assert_eq!(call(fake.port(), Auth::None, "nope", json!({}), T), Err(CallError::Refused("unknown method `nope`".into())));
    }

    #[test]
    fn photocraft_tokens() {
        let fake = spawn_fake_craft(CraftApp::PhotoCraft).unwrap();
        let token = fake.token().unwrap();
        assert_eq!(probe(fake.port(), Auth::First(Some(token)), T), ChannelState::Responds);
        assert_eq!(probe(fake.port(), Auth::First(Some(&"0".repeat(64))), T), ChannelState::TokenRejected);
        assert_eq!(probe(fake.port(), Auth::First(None), T), ChannelState::TokenMissing);
    }

    #[test]
    fn filmcraft_tokens_in_every_request() {
        let fake = craftcrew_testkit::FakeCraftConfig::new(CraftApp::FilmCraft).token(true).spawn().unwrap();
        let token = fake.token().unwrap();
        assert_eq!(probe(fake.port(), Auth::Every(Some(token)), T), ChannelState::Responds);
        assert_eq!(probe(fake.port(), Auth::Every(Some(&"0".repeat(64))), T), ChannelState::TokenRejected);
        assert_eq!(probe(fake.port(), Auth::Every(None), T), ChannelState::TokenMissing);
        let sent = fake.requests().unwrap();
        assert_eq!(sent.first().and_then(|r| r["token"].as_str()), Some(token), "the token goes in the request itself");
        // A FilmCraft from before the token takes the request as it is.
        let old = craftcrew_testkit::FakeCraftConfig::new(CraftApp::FilmCraft).spawn().unwrap();
        assert_eq!(probe(old.port(), Auth::Every(None), T), ChannelState::Responds);
    }

    #[test]
    fn nothing_listening_or_not_a_channel() {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        assert_eq!(probe(port, Auth::None, T), ChannelState::NoAnswer);

        // Something that accepts but never speaks the protocol.
        let silent = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = silent.local_addr().unwrap().port();
        assert_eq!(probe(port, Auth::None, Duration::from_millis(200)), ChannelState::NoAnswer);
    }
}
