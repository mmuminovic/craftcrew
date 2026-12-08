//! Stand-ins for the narrator's services on `127.0.0.1`, so narration tests never call the real
//! ones: [`FakeElevenLabs`] (HTTP) and [`FakeEdge`] (a WebSocket, with its voice list on a
//! `FakeElevenLabs`).
//!
//! `FakeElevenLabs` Minimal HTTP/1.1 (one request per connection, `Content-Length` bodies),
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
//!
//! `GET /samples/…` (voice samples) needs no key and answers `fake sample`.
//! `GET …/voices/list` (Edge TTS) needs no key: with `trustedclienttoken` and `Sec-MS-GEC` in the
//! query it answers `fixtures/tts/edge/voices.json`, otherwise 403.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const VOICES_PAGE1: &str = include_str!("../fixtures/tts/elevenlabs/voices-page1.json");
const VOICES_PAGE2: &str = include_str!("../fixtures/tts/elevenlabs/voices-page2.json");
const MODELS: &str = include_str!("../fixtures/tts/elevenlabs/models.json");
const SUBSCRIPTION: &str = include_str!("../fixtures/tts/elevenlabs/subscription.json");
const WITH_TIMESTAMPS: &str = include_str!("../fixtures/tts/elevenlabs/with-timestamps.json");
const EDGE_VOICES: &str = include_str!("../fixtures/tts/edge/voices.json");
/// The MP3 bytes `FakeEdge` sends for every turn, in two messages.
pub const EDGE_HELLO_MP3: &[u8] = include_bytes!("../fixtures/tts/edge/hello.mp3");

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
    let (path, query) = request.path.split_once('?').unwrap_or((&request.path, ""));
    let overridden = overrides.iter().rev().find(|(prefix, _, _)| path.starts_with(prefix.as_str())).map(|(_, status, body)| (*status, body.clone()));
    if path.ends_with("/voices/list") {
        let has = |name: &str| query.split('&').any(|p| p.split_once('=').is_some_and(|(n, v)| n == name && !v.is_empty()));
        return match overridden {
            Some(answer) => answer,
            None if has("trustedclienttoken") && has("Sec-MS-GEC") => (200, EDGE_VOICES.to_owned()),
            None => (403, String::new()),
        };
    }
    // Voice samples (`preview_url`) are public files.
    if path.starts_with("/samples/") {
        return overridden.unwrap_or_else(|| (200, "fake sample".to_owned()));
    }
    if request.header("xi-api-key") != Some(FakeElevenLabs::KEY) {
        return (401, r#"{"detail":{"status":"invalid_api_key","message":"Invalid API key"}}"#.to_owned());
    }
    if let Some(answer) = overridden {
        return answer;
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
        403 => "Forbidden",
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

/// How [`FakeEdge`] behaves.
#[derive(Debug, Clone, Default)]
pub struct FakeEdgeOptions {
    /// Refuse the first connection with 403 (and `date`), accept the rest.
    pub refuse_first: bool,
    /// Refuse every connection with 403.
    pub refuse_always: bool,
    /// The `Date` header of a refusal (an HTTP date); `None`: no `Date`.
    pub date: Option<String>,
    /// Answer a turn with its words and `turn.end`, but no audio.
    pub no_audio: bool,
    /// Drop the first connection without an answer once it sent its text (a network failure),
    /// serve the rest.
    pub drop_first: bool,
}

/// One WebSocket connection [`FakeEdge`] got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeEdgeConnection {
    /// With the query.
    pub path: String,
    /// Names in lowercase.
    pub headers: Vec<(String, String)>,
    /// Refused with 403 at the handshake.
    pub refused: bool,
    /// The text messages the client sent (`speech.config`, `ssml`).
    pub messages: Vec<String>,
}

impl FakeEdgeConnection {
    /// The raw (still percent-encoded) value of query parameter `name`.
    pub fn query(&self, name: &str) -> Option<&str> {
        let query = self.path.split_once('?')?.1;
        query.split('&').find_map(|p| p.split_once('=').filter(|(n, _)| *n == name).map(|(_, v)| v))
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_str())
    }

    /// The SSML the client sent, after its headers.
    pub fn ssml(&self) -> Option<&str> {
        self.messages.iter().find(|m| m.contains("Path:ssml")).and_then(|m| m.split_once("\r\n\r\n")).map(|(_, body)| body)
    }
}

#[derive(Default)]
struct EdgeState {
    options: FakeEdgeOptions,
    connections: Vec<FakeEdgeConnection>,
    /// `drop_first` was done.
    dropped: bool,
}

/// A stand-in Edge TTS: plain `ws://` on `127.0.0.1`, the voice list on a [`FakeElevenLabs`].
///
/// A connection needs `TrustedClientToken` and `Sec-MS-GEC` in its query and an `Origin`
/// header (otherwise 403). For each `ssml` message it sends `turn.start`, the word boundaries of
/// "Hello" (100–500 ms) and "world" (550–1050 ms), [`EDGE_HELLO_MP3`] in two `Path:audio`
/// messages (and an empty one) and `turn.end`.
pub struct FakeEdge {
    addr: SocketAddr,
    http: FakeElevenLabs,
    state: Arc<Mutex<EdgeState>>,
    stop: Arc<AtomicBool>,
}

impl FakeEdge {
    pub fn start() -> std::io::Result<FakeEdge> {
        Self::start_with(FakeEdgeOptions::default())
    }

    pub fn start_with(options: FakeEdgeOptions) -> std::io::Result<FakeEdge> {
        let (_, http) = FakeElevenLabs::start()?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let state = Arc::new(Mutex::new(EdgeState { options, connections: Vec::new(), dropped: false }));
        let stop = Arc::new(AtomicBool::new(false));
        let (thread_state, thread_stop) = (Arc::clone(&state), Arc::clone(&stop));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                let state = Arc::clone(&thread_state);
                std::thread::spawn(move || serve_edge(stream, &state));
            }
        });
        Ok(FakeEdge { addr, http, state, stop })
    }

    /// The synthesis address (`narration.edge.url`).
    pub fn url(&self) -> String {
        format!("ws://{}/consumer/speech/synthesize/readaloud/edge/v1", self.addr)
    }

    /// The voice list address (`narration.edge.voices_url`).
    pub fn voices_url(&self) -> String {
        format!("{}/consumer/speech/synthesize/readaloud/voices/list", self.http.url())
    }

    /// The HTTP server of the voice list (its requests, [`FakeElevenLabs::respond`]).
    pub fn http(&self) -> &FakeElevenLabs {
        &self.http
    }

    /// Every WebSocket connection so far, oldest first.
    pub fn connections(&self) -> Vec<FakeEdgeConnection> {
        lock_edge(&self.state).connections.clone()
    }
}

impl Drop for FakeEdge {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
    }
}

fn lock_edge(state: &Mutex<EdgeState>) -> MutexGuard<'_, EdgeState> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

// tungstenite's handshake callback returns its `ErrorResponse` unboxed.
#[allow(clippy::result_large_err)]
fn serve_edge(stream: TcpStream, state: &Mutex<EdgeState>) {
    use tungstenite::handshake::server::{ErrorResponse, Request, Response};
    use tungstenite::http::{HeaderValue, StatusCode};

    let index = std::cell::Cell::new(None);
    let callback = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        let path = request.uri().path_and_query().map(|p| p.as_str().to_owned()).unwrap_or_default();
        let headers: Vec<(String, String)> =
            request.headers().iter().map(|(n, v)| (n.as_str().to_ascii_lowercase(), v.to_str().unwrap_or_default().to_owned())).collect();
        let mut connection = FakeEdgeConnection { path, headers, refused: false, messages: Vec::new() };
        let ok =
            connection.query("TrustedClientToken").is_some() && connection.query("Sec-MS-GEC").is_some() && connection.header("origin").is_some();
        let mut state = lock_edge(state);
        let refused_before = state.connections.iter().any(|c| c.refused);
        connection.refused = !ok || state.options.refuse_always || (state.options.refuse_first && !refused_before);
        let refusal = connection.refused.then(|| {
            let mut refusal = ErrorResponse::new(Some("Forbidden".to_owned()));
            *refusal.status_mut() = StatusCode::FORBIDDEN;
            if let Some(date) = state.options.date.as_deref().and_then(|d| HeaderValue::from_str(d).ok()) {
                refusal.headers_mut().insert("date", date);
            }
            refusal
        });
        index.set(Some(state.connections.len()));
        state.connections.push(connection);
        match refusal {
            Some(refusal) => Err(refusal),
            None => Ok(response),
        }
    };
    let Ok(mut ws) = tungstenite::accept_hdr(stream, callback) else { return };
    let Some(index) = index.get() else { return };
    let no_audio = lock_edge(state).options.no_audio;
    while let Ok(message) = ws.read() {
        let text = match message {
            tungstenite::Message::Text(text) => text.as_str().to_owned(),
            tungstenite::Message::Close(_) => break,
            _ => continue,
        };
        let is_ssml = text.contains("Path:ssml");
        let drop_it = {
            let mut state = lock_edge(state);
            if let Some(connection) = state.connections.get_mut(index) {
                connection.messages.push(text);
            }
            let drop_it = is_ssml && state.options.drop_first && !state.dropped;
            state.dropped |= drop_it;
            drop_it
        };
        if drop_it {
            // No close frame: the socket just goes away.
            return;
        }
        if is_ssml && edge_turn(&mut ws, no_audio).is_err() {
            break;
        }
    }
}

/// The answer to one `ssml` message.
fn edge_turn<S: Read + Write>(ws: &mut tungstenite::WebSocket<S>, no_audio: bool) -> tungstenite::Result<()> {
    use tungstenite::Message;
    let id = "0123456789abcdef0123456789abcdef";
    let text = |path: &str, body: &str| {
        Message::text(format!("X-RequestId:{id}\r\nContent-Type:application/json; charset=utf-8\r\nPath:{path}\r\n\r\n{body}"))
    };
    let word = |word: &str, offset: u64, duration: u64| {
        text(
            "audio.metadata",
            &format!(
                r#"{{"Metadata":[{{"Type":"WordBoundary","Data":{{"Offset":{offset},"Duration":{duration},"text":{{"Text":"{word}","Length":{},"BoundaryType":"WordBoundary"}}}}}}]}}"#,
                word.len()
            ),
        )
    };
    let audio = |data: &[u8]| {
        let headers = format!("X-RequestId:{id}\r\nContent-Type:audio/mpeg\r\nX-StreamId:1\r\nPath:audio\r\n");
        let mut message = u16::try_from(headers.len()).unwrap_or(u16::MAX).to_be_bytes().to_vec();
        message.extend_from_slice(headers.as_bytes());
        message.extend_from_slice(data);
        Message::binary(message)
    };
    let (first, second) = EDGE_HELLO_MP3.split_at(EDGE_HELLO_MP3.len() / 2);
    ws.send(text("turn.start", r#"{"context":{"serviceTag":"fake"}}"#))?;
    ws.send(word("Hello", 1_000_000, 4_000_000))?;
    if !no_audio {
        ws.send(audio(first))?;
    }
    ws.send(word("world", 5_500_000, 5_000_000))?;
    if !no_audio {
        ws.send(audio(second))?;
    }
    ws.send(audio(&[]))?;
    ws.send(text("turn.end", "{}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_are_json() {
        for text in [VOICES_PAGE1, VOICES_PAGE2, MODELS, SUBSCRIPTION, WITH_TIMESTAMPS, EDGE_VOICES] {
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

        let edge = "/consumer/speech/synthesize/readaloud/voices/list";
        assert_eq!(
            answer(&get(&format!("{edge}?trustedclienttoken=T&Sec-MS-GEC=ABC&Sec-MS-GEC-Version=1-130"), None), &[]),
            (200, EDGE_VOICES.to_owned())
        );
        assert_eq!(answer(&get(&format!("{edge}?trustedclienttoken=T"), None), &[]).0, 403);
    }
}
