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
    /// `auth {token}` first ([`TokenStyle::AuthFirst`], [`TokenStyle::AuthFirstEnv`]).
    First(Option<&'a str>),
    /// `auth {token}` first when there is a token, for an app whose earlier versions had none
    /// ([`TokenStyle::AuthFirstEnvOptional`]): a version without the method `auth` is used
    /// without it, and with no token the request goes without it.
    FirstIfAny(Option<&'a str>),
    /// The token in every request, as the top-level `field` ([`TokenStyle::EveryRequest`]:
    /// `token`; [`TokenStyle::AppFile`]); without one the request goes without it, as an app
    /// version from before the token wants.
    Every { token: Option<&'a str>, field: &'static str },
}

impl<'a> Auth<'a> {
    /// `app`'s way, with CraftCrew's token for it.
    pub fn of(app: CraftApp, token: Option<&'a str>) -> Self {
        Self::with_style(entry(app).token, token)
    }

    /// The way of a token `style`.
    pub fn with_style(style: Option<TokenStyle>, token: Option<&'a str>) -> Self {
        match style {
            None => Auth::None,
            Some(TokenStyle::AuthFirstEnvOptional) => Auth::FirstIfAny(token),
            Some(s) if s.auth_first() => Auth::First(token),
            Some(s) => Auth::Every { token, field: s.request_field().unwrap_or("token") },
        }
    }
}

/// A request line's JSON, with a top-level `token` when given.
pub fn request(id: Value, method: &str, params: &Value, token: Option<&str>) -> Value {
    request_with(id, method, params, token.map(|t| ("token", t)))
}

/// A request line's JSON, with the token in a top-level `field` when given.
pub fn request_with(id: Value, method: &str, params: &Value, token: Option<(&str, &str)>) -> Value {
    let mut line = json!({"id": id, "method": method, "params": params});
    if let (Some((field, token)), Some(obj)) = (token, line.as_object_mut()) {
        obj.insert(field.to_owned(), Value::String(token.to_owned()));
    }
    line
}

/// The error line of an app that wants the token in every request, for a missing or wrong one
/// (FilmCraft: `control authentication failed; closing the connection`; others say
/// `unauthorized: …` or `authentication required`).
pub fn is_auth_failure(error: &str) -> bool {
    let e = error.to_ascii_lowercase();
    e.contains("authentication failed") || e.starts_with("unauthorized") || e.contains("authentication required")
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
        Auth::FirstIfAny(None) => None,
        Auth::FirstIfAny(Some(token)) => match ask(json!({"id": "auth", "method": "auth", "params": {"token": token}})) {
            Some(reply) if reply.get("ok") == Some(&Value::Bool(true)) => None,
            Some(reply) if reply.get("error").and_then(Value::as_str).is_some_and(no_auth_method) => None,
            Some(_) => return Err(CallError::TokenRejected),
            None => return Err(CallError::NoAnswer),
        },
        Auth::Every { token, field } => token.map(|t| (field, t)),
    };
    let reply = ask(request_with(json!(1), method, &params, in_request)).ok_or(CallError::NoAnswer)?;
    match reply.get("ok") {
        Some(Value::Bool(true)) => Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
        Some(Value::Bool(false)) => {
            let error = reply.get("error").and_then(Value::as_str).unwrap_or("error");
            match auth {
                // Some apps keep our `id` on the refusal (CADCraft), most drop it.
                Auth::Every { token, .. } | Auth::FirstIfAny(token) if is_auth_failure(error) => {
                    Err(if token.is_some() { CallError::TokenRejected } else { CallError::TokenMissing })
                }
                _ => Err(CallError::Refused(error.to_owned())),
            }
        }
        _ => Err(CallError::NoAnswer),
    }
}

/// Whether a control channel listens on `127.0.0.1:port`: a harmless `ui.inspect`. An app that
/// is still starting has a channel ([`readiness`] tells it apart).
pub fn probe(port: u16, auth: Auth<'_>, timeout: Duration) -> ChannelState {
    match readiness(port, auth, timeout) {
        Readiness::Ready | Readiness::Starting => ChannelState::Responds,
        Readiness::Not(state) => state,
    }
}

/// The answer to `auth` of an app version that has no such method (VectorCraft before 0.25:
/// "unknown method `auth`"): it takes requests without a token.
pub fn no_auth_method(error: &str) -> bool {
    let e = error.to_ascii_lowercase();
    !is_auth_failure(&e)
        && (e.contains("unknown method") || e.contains("method not found") || e.contains("no such method") || e.contains("unknown command"))
}

/// The error of an app whose channel listens before the app is ready: "FilmCraft is still
/// starting; send the request again". The request was not run.
pub fn is_starting(error: &str) -> bool {
    let e = error.to_ascii_lowercase();
    e.contains("still starting") || (e.contains("starting") && e.contains("send the request again"))
}

/// How far an app's channel is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// It answers requests.
    Ready,
    /// It listens, and refuses every request until the app has started.
    Starting,
    /// It does not answer, or not to us.
    Not(ChannelState),
}

/// How far the channel on `127.0.0.1:port` is: a harmless `ui.inspect`.
pub fn readiness(port: u16, auth: Auth<'_>, timeout: Duration) -> Readiness {
    match call(port, auth, "ui.inspect", json!({}), timeout) {
        Err(CallError::Refused(error)) if is_starting(&error) => Readiness::Starting,
        Ok(_) | Err(CallError::Refused(_)) => Readiness::Ready,
        Err(CallError::NoAnswer) => Readiness::Not(ChannelState::NoAnswer),
        Err(CallError::TokenMissing) => Readiness::Not(ChannelState::TokenMissing),
        Err(CallError::TokenRejected) => Readiness::Not(ChannelState::TokenRejected),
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
    fn vectorcraft_tokens_when_there_is_one() {
        let fake = craftcrew_testkit::FakeCraftConfig::new(CraftApp::VectorCraft)
            .auth(craftcrew_testkit::SpawnAuth::FirstEnv { var: "VECTORCRAFT_CONTROL_TOKEN".into() })
            .spawn()
            .unwrap();
        let token = fake.token().unwrap();
        assert_eq!(probe(fake.port(), Auth::of(CraftApp::VectorCraft, Some(token)), T), ChannelState::Responds);
        assert_eq!(probe(fake.port(), Auth::FirstIfAny(Some(&"0".repeat(64))), T), ChannelState::TokenRejected);
        // 0.25 says "authentication required" to a request without the token.
        assert_eq!(probe(fake.port(), Auth::FirstIfAny(None), T), ChannelState::TokenMissing);
        // A version from before the token takes the requests with or without it.
        let old = spawn_fake_craft(CraftApp::VectorCraft).unwrap();
        assert_eq!(probe(old.port(), Auth::FirstIfAny(None), T), ChannelState::Responds);
        assert_eq!(probe(old.port(), Auth::FirstIfAny(Some(token)), T), ChannelState::Responds);
    }

    #[test]
    fn a_version_without_auth_says_so() {
        assert!(no_auth_method("unknown method `auth`"));
        assert!(no_auth_method("method not found: auth"));
        assert!(!no_auth_method("authentication required"));
        assert!(!no_auth_method("invalid token"));
    }

    #[test]
    fn filmcraft_tokens_in_every_request() {
        let fake = craftcrew_testkit::FakeCraftConfig::new(CraftApp::FilmCraft).token(true).spawn().unwrap();
        let token = fake.token().unwrap();
        assert_eq!(probe(fake.port(), Auth::Every { token: Some(token), field: "token" }, T), ChannelState::Responds);
        assert_eq!(probe(fake.port(), Auth::Every { token: Some(&"0".repeat(64)), field: "token" }, T), ChannelState::TokenRejected);
        assert_eq!(probe(fake.port(), Auth::Every { token: None, field: "token" }, T), ChannelState::TokenMissing);
        let sent = fake.requests().unwrap();
        assert_eq!(sent.first().and_then(|r| r["token"].as_str()), Some(token), "the token goes in the request itself");
        // A FilmCraft from before the token takes the request as it is.
        let old = craftcrew_testkit::FakeCraftConfig::new(CraftApp::FilmCraft).spawn().unwrap();
        assert_eq!(probe(old.port(), Auth::Every { token: None, field: "token" }, T), ChannelState::Responds);
    }

    /// A channel that listens while the app still starts is there, and not ready.
    #[test]
    fn a_starting_app_is_not_ready() {
        let fake = craftcrew_testkit::FakeCraftConfig::new(CraftApp::FilmCraft).env("FAKE_STARTING_MS", "600").spawn().unwrap();
        assert_eq!(readiness(fake.port(), Auth::None, T), Readiness::Starting);
        assert_eq!(probe(fake.port(), Auth::None, T), ChannelState::Responds);
        assert_eq!(
            call(fake.port(), Auth::None, "ui.inspect", json!({}), T),
            Err(CallError::Refused("FilmCraft is still starting; send the request again".into()))
        );
        std::thread::sleep(Duration::from_millis(700));
        assert_eq!(readiness(fake.port(), Auth::None, T), Readiness::Ready);
        assert!(is_starting("VectorCraft is still starting; send the request again") && is_starting("Starting up: send the request again"));
        assert!(!is_starting("unknown command `starting.block`") && !is_starting("timeout"));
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
