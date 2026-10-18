//! `FakeElevenLabs`: a stand-in for the ElevenLabs API on `127.0.0.1`, so narration tests never
//! call the real service. Minimal HTTP/1.1 (one request per connection, `Content-Length` bodies),
//! answering from `fixtures/tts/elevenlabs/*.json`.
//!
//! | Request | Answer |
//! |---|---|
//! | `GET /v2/voices` | `voices-page1.json`; with `next_page_token=page%202%2Fnext`: `voices-page2.json` |
//! | `GET /v1/models` | `models.json` |
//! | `GET /v1/user/subscription` | `subscription.json` |
//! | `POST /v1/text-to-speech/<voice>/with-timestamps` | `with-timestamps.json` |
//!
//! A request without `xi-api-key: <FakeElevenLabs::KEY>` gets 401 `invalid_api_key`; an unknown
//! path 404. [`FakeElevenLabs::respond`] replaces the answer for a path (errors, quotas). Every
//! request is recorded ([`FakeElevenLabs::requests`]).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const VOICES_PAGE1: &str = include_str!("../fixtures/tts/elevenlabs/voices-page1.json");
const VOICES_PAGE2: &str = include_str!("../fixtures/tts/elevenlabs/voices-page2.json");
const MODELS: &str = include_str!("../fixtures/tts/elevenlabs/models.json");
const SUBSCRIPTION: &str = include_str!("../fixtures/tts/elevenlabs/subscription.json");
const WITH_TIMESTAMPS: &str = include_str!("../fixtures/tts/elevenlabs/with-timestamps.json");

/// The `next_page_token` of `voices-page1.json`, as it arrives in the query.
const PAGE2_QUERY: &str = "next_page_token=page%202%2Fnext";

/// One request the fake server got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeRequest {
    pub method: String,
    /// With the query: `/v2/voices?page_size=100`.
    pub path: String,
    /// Names in lowercase.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl FakeRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_str())
    }

    /// The body as JSON (`Null` when it is not).
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or_default()
    }
}

#[derive(Default)]
struct State {
    requests: Vec<FakeRequest>,
    /// `(path prefix, status, body)`, checked before the fixtures.
    overrides: Vec<(String, u16, String)>,
}

/// The running fake server; it stops when dropped.
pub struct FakeElevenLabs {
    addr: SocketAddr,
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
}

impl FakeElevenLabs {
    /// The only key the fake server accepts.
    pub const KEY: &str = "sk_fake0elevenlabs0key0for0tests0a1b2";

    /// Start on a free port of `127.0.0.1`.
    pub fn start() -> std::io::Result<(SocketAddr, FakeElevenLabs)> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let state = Arc::new(Mutex::new(State::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let (thread_state, thread_stop) = (Arc::clone(&state), Arc::clone(&stop));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                let state = Arc::clone(&thread_state);
                std::thread::spawn(move || {
                    let _ = serve(stream, &state);
                });
            }
        });
        Ok((addr, FakeElevenLabs { addr, state, stop }))
    }

    /// `http://127.0.0.1:<port>`, the client's `base_url`.
    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// Answer requests whose path (without the query) starts with `path_prefix` with `status`
    /// and `body` from now on.
    pub fn respond(&self, path_prefix: &str, status: u16, body: &str) {
        lock(&self.state).overrides.push((path_prefix.to_owned(), status, body.to_owned()));
    }

    /// Every request so far, oldest first.
    pub fn requests(&self) -> Vec<FakeRequest> {
        lock(&self.state).requests.clone()
    }
}

impl Drop for FakeElevenLabs {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wake the accept loop so it sees `stop`.
        let _ = TcpStream::connect(self.addr);
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn serve(stream: TcpStream, state: &Mutex<State>) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (Some(method), Some(path)) = (parts.next(), parts.next()) else { return Ok(()) };
    let (method, path) = (method.to_owned(), path.to_owned());
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
        }
    }
    let length = headers.iter().find(|(n, _)| n == "content-length").and_then(|(_, v)| v.parse::<usize>().ok()).unwrap_or(0);
    // curl waits a second for this before sending a larger body by itself.
    if headers.iter().any(|(n, v)| n == "expect" && v.eq_ignore_ascii_case("100-continue")) {
        let mut writer = &stream;
        writer.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let request = FakeRequest { method, path, headers, body };
    let (status, answer) = answer(&request, &lock(state).overrides);
    lock(state).requests.push(request);
    respond(stream, status, &answer)
}

fn answer(request: &FakeRequest, overrides: &[(String, u16, String)]) -> (u16, String) {
    if request.header("xi-api-key") != Some(FakeElevenLabs::KEY) {
        return (401, r#"{"detail":{"status":"invalid_api_key","message":"Invalid API key"}}"#.to_owned());
    }
    let (path, query) = request.path.split_once('?').unwrap_or((&request.path, ""));
    if let Some((_, status, body)) = overrides.iter().rev().find(|(prefix, _, _)| path.starts_with(prefix.as_str())) {
        return (*status, body.clone());
    }
    let fixture = match (request.method.as_str(), path) {
        ("GET", "/v2/voices") if query.split('&').any(|p| p == PAGE2_QUERY) => VOICES_PAGE2,
        ("GET", "/v2/voices") => VOICES_PAGE1,
        ("GET", "/v1/models") => MODELS,
        ("GET", "/v1/user/subscription") => SUBSCRIPTION,
        ("POST", p) if p.starts_with("/v1/text-to-speech/") && p.ends_with("/with-timestamps") => WITH_TIMESTAMPS,
        _ => return (404, r#"{"detail":{"status":"not_found","message":"Not found"}}"#.to_owned()),
    };
    (200, fixture.to_owned())
}

fn respond(mut stream: TcpStream, status: u16, body: &str) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        401 => "Unauthorized",
        402 => "Payment Required",
        404 => "Not Found",
        422 => "Unprocessable Entity",
        429 => "Too Many Requests",
        _ => "Error",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_are_json() {
        for text in [VOICES_PAGE1, VOICES_PAGE2, MODELS, SUBSCRIPTION, WITH_TIMESTAMPS] {
            serde_json::from_str::<serde_json::Value>(text).unwrap();
        }
    }

    #[test]
    fn answers_by_path_and_key() {
        let get = |path: &str, key: Option<&str>| FakeRequest {
            method: "GET".into(),
            path: path.into(),
            headers: key.map(|k| vec![("xi-api-key".to_owned(), k.to_owned())]).unwrap_or_default(),
            body: vec![],
        };
        let key = Some(FakeElevenLabs::KEY);
        assert_eq!(answer(&get("/v1/models", None), &[]).0, 401);
        assert_eq!(answer(&get("/v1/models", Some("sk_wrong")), &[]).0, 401);
        assert_eq!(answer(&get("/v1/models", key), &[]), (200, MODELS.to_owned()));
        assert_eq!(answer(&get("/v2/voices?page_size=100", key), &[]).1, VOICES_PAGE1);
        assert_eq!(answer(&get(&format!("/v2/voices?page_size=100&{PAGE2_QUERY}"), key), &[]).1, VOICES_PAGE2);
        assert_eq!(answer(&get("/v9/nothing", key), &[]).0, 404);
        let overrides = [("/v1/models".to_owned(), 429, "{}".to_owned())];
        assert_eq!(answer(&get("/v1/models", key), &overrides), (429, "{}".to_owned()));
    }
}
