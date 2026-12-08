//! The control channel client: one connection to one app on `127.0.0.1`, JSON lines
//! (`docs/APPS.md` › Common protocol).
//!
//! What is safe to repeat decides everything:
//! - a request that may have reached the app is never sent again by itself: a broken
//!   connection or a missing reply is [`ControlError::MaybeApplied`] ("the operation may have
//!   been carried out — check the document");
//! - a connection that could not be made (or `auth` that failed) is
//!   [`ControlError::NotSent`]: nothing happened in the app;
//! - [`ControlClient::call_read`], for methods that only read, may try once more on a fresh
//!   connection.
//!
//! A connection the app has closed is noticed before sending and replaced, so it never turns an
//! edit into `MaybeApplied`: before each request, whatever already waits on the connection is
//! read without blocking. An end of stream, or an error line without `id` (LightCraft 0.12+ sends
//! one when it closes a connection idle for 5 minutes), means the app gave the connection up;
//! PhotoCraft (30 s) and FigCraft (60 s) close idle connections without a word, so for them the
//! connection is also replaced after `IDLE_RECONNECT`. Replies whose `id` is not the request's
//! (late answers to an earlier request) are skipped, before sending and while waiting.

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use craftcrew_proto::CraftApp;
use serde_json::{Map, Value, json};

use crate::catalog::{Dialect, TokenStyle, entry};
use crate::probe::{is_auth_failure, request_with};

/// How long a request waits for its reply: below the apps' own 60 s deadline, so this
/// client's error is the one the caller sees.
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(55);
/// How long a long job (`"wait": false`) is followed through `jobs.list`.
pub const JOB_TIMEOUT: Duration = Duration::from_secs(600);
/// The reply deadline for an app whose channel waits up to 120 s itself (a bake in TextureCraft,
/// MaterialCraft), so its own timeout answers first.
pub const LONG_REPLY_TIMEOUT: Duration = Duration::from_secs(125);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const JOB_POLL: Duration = Duration::from_millis(250);
/// Reconnect before a call once a connection has been idle this long, for apps that close idle
/// connections (PhotoCraft after 30 s).
const IDLE_RECONNECT: Duration = Duration::from_secs(25);
/// Methods that take `"wait"` where the app runs long commands as jobs.
const WAIT_METHODS: &[&str] = &["engine.execute", "ui.menu.invoke", "ui.dialog.confirm", "app.save"];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ControlError {
    /// Nothing reached the app: safe to try again.
    #[error("{}: the request was not sent ({reason})", .app.display_name())]
    NotSent { app: CraftApp, reason: String },
    /// The request may have been carried out; only the user (or a read) can tell.
    #[error("{}: {method} — the connection broke before the reply ({reason}); the operation may have been carried out — check the document", .app.display_name())]
    MaybeApplied { app: CraftApp, method: String, reason: String },
    /// The app answered with an error.
    #[error("{}: {method}: {message}", .app.display_name())]
    AppError { app: CraftApp, method: String, message: String },
    /// A long job is still running after [`JOB_TIMEOUT`].
    #[error("{}: job {job} ({method}) is still running after {secs} s; follow it with `jobs.list`", .app.display_name())]
    JobTimeout { app: CraftApp, method: String, job: u64, secs: u64 },
}

impl ControlError {
    /// A transport failure (not an answer from the app).
    pub fn is_transport(&self) -> bool {
        matches!(self, ControlError::NotSent { .. } | ControlError::MaybeApplied { .. })
    }
}

struct Conn {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    last_used: Instant,
}

/// One app's control channel. Not shared between threads: the daemon keeps one per app behind a
/// lock, so requests to one app go one at a time, as the app handles them anyway.
pub struct ControlClient {
    app: CraftApp,
    port: u16,
    /// The app's token; `None` for an app that wants one means CraftCrew has none.
    token: Option<String>,
    /// How the app takes it (the catalog's, unless a test says otherwise).
    style: Option<TokenStyle>,
    /// The method names of its channel (the catalog's, unless a test says otherwise).
    dialect: Dialect,
    conn: Option<Conn>,
    /// Connections made so far.
    connections: u64,
    next_id: u64,
    reply_timeout: Duration,
    job_timeout: Duration,
}

impl ControlClient {
    pub fn new(app: CraftApp, port: u16, token: Option<String>) -> Self {
        let (style, dialect) = (entry(app).token, entry(app).dialect);
        let reply_timeout = if dialect == Dialect::CommandRun { LONG_REPLY_TIMEOUT } else { REPLY_TIMEOUT };
        Self { app, port, token, style, dialect, conn: None, connections: 0, next_id: 1, reply_timeout, job_timeout: JOB_TIMEOUT }
    }

    /// Speak `dialect` instead of the catalog's (for tests of a dialect no app has yet).
    pub fn with_dialect(mut self, dialect: Dialect) -> Self {
        self.dialect = dialect;
        self
    }

    /// Authenticate as `style` says instead of as the catalog does (for tests of a style no app
    /// has yet).
    pub fn with_token_style(mut self, style: Option<TokenStyle>) -> Self {
        self.style = style;
        self
    }

    pub fn with_reply_timeout(mut self, timeout: Duration) -> Self {
        self.reply_timeout = timeout;
        self
    }

    pub fn with_job_timeout(mut self, timeout: Duration) -> Self {
        self.job_timeout = timeout;
        self
    }

    pub fn app(&self) -> CraftApp {
        self.app
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// How many connections (authenticated, where the app wants it) this client has made. A
    /// change across a call means the app was reached anew, maybe restarted or updated.
    pub fn connections(&self) -> u64 {
        self.connections
    }

    /// Drop the connection; the next call connects again.
    pub fn disconnect(&mut self) {
        self.conn = None;
    }

    /// Send a request that may change something. Never sent twice: after a transport failure
    /// the result is [`ControlError::MaybeApplied`] (or `NotSent` if nothing left). Where the app
    /// runs long commands as jobs, sends `"wait": false` and follows the job through `jobs.list`
    /// instead of waiting past the reply deadline.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, ControlError> {
        let mut params = params;
        let as_job = entry(self.app).jobs
            && WAIT_METHODS.contains(&method)
            && match &mut params {
                Value::Object(map) if !map.contains_key("wait") => {
                    map.insert("wait".into(), Value::Bool(false));
                    true
                }
                Value::Null => {
                    params = json!({"wait": false});
                    true
                }
                _ => false,
            };
        let reply = self.exchange(method, &params)?;
        match (as_job, reply.get("pending"), reply.get("job").and_then(Value::as_u64)) {
            (true, Some(Value::Bool(true)), Some(job)) => self.follow_job(method, job),
            _ => Ok(reply),
        }
    }

    /// Send a request that only reads: after a transport failure it is tried once more on a
    /// fresh connection.
    pub fn call_read(&mut self, method: &str, params: Value) -> Result<Value, ControlError> {
        match self.exchange(method, &params) {
            Err(e) if e.is_transport() => {
                self.conn = None;
                self.exchange(method, &params)
            }
            other => other,
        }
    }

    /// Poll `jobs.list` until `job` is done.
    fn follow_job(&mut self, method: &str, job: u64) -> Result<Value, ControlError> {
        let started = Instant::now();
        while started.elapsed() < self.job_timeout {
            let list = self.call_read("jobs.list", json!({}))?;
            let info =
                list.get("jobs").and_then(Value::as_array).and_then(|jobs| jobs.iter().find(|j| j.get("id").and_then(Value::as_u64) == Some(job)));
            let state = info.and_then(|j| j.get("state")).and_then(Value::as_str);
            let result = info.and_then(|j| j.get("result")).cloned().unwrap_or(Value::Null);
            match state {
                Some("done") => return Ok(result),
                Some("failed") => {
                    let message = result.as_str().map_or_else(|| result.to_string(), str::to_owned);
                    return Err(ControlError::AppError { app: self.app, method: method.to_owned(), message });
                }
                Some("cancelled") => {
                    return Err(ControlError::AppError { app: self.app, method: method.to_owned(), message: "the job was cancelled".into() });
                }
                _ => std::thread::sleep(JOB_POLL),
            }
        }
        Err(ControlError::JobTimeout { app: self.app, method: method.to_owned(), job, secs: self.job_timeout.as_secs() })
    }

    fn not_sent(&self, reason: impl Into<String>) -> ControlError {
        ControlError::NotSent { app: self.app, reason: reason.into() }
    }

    /// A working connection: the current one unless the app closed it (or, for apps that close
    /// idle connections, it has been idle long enough that it may); else a new, authenticated
    /// one.
    fn connection(&mut self) -> Result<&mut Conn, ControlError> {
        let closes_idle = entry(self.app).closes_idle;
        if let Some(c) = self.conn.as_mut() {
            let gone = match given_up(&mut c.reader) {
                Gone::No => closes_idle && c.last_used.elapsed() >= IDLE_RECONNECT,
                Gone::Said(error) => {
                    log::info!("{} closed the idle connection: {error}", self.app.display_name());
                    true
                }
                Gone::Closed => true,
            };
            if gone {
                self.conn = None;
            }
        }
        if self.conn.is_none() {
            let conn = self.connect()?;
            self.conn = Some(conn);
            self.connections += 1;
        }
        self.conn.as_mut().ok_or_else(|| ControlError::NotSent { app: self.app, reason: "no connection".into() })
    }

    fn connect(&self) -> Result<Conn, ControlError> {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT)
            .map_err(|e| self.not_sent(format!("no connection to 127.0.0.1:{}: {e}", self.port)))?;
        let setup = |e: std::io::Error| self.not_sent(e.to_string());
        stream.set_nodelay(true).map_err(setup)?;
        stream.set_write_timeout(Some(self.reply_timeout)).map_err(setup)?;
        stream.set_read_timeout(Some(self.reply_timeout)).map_err(setup)?;
        let mut conn = Conn { reader: BufReader::new(stream.try_clone().map_err(setup)?), writer: stream, last_used: Instant::now() };
        if self.style.is_some_and(TokenStyle::auth_first) {
            let token = self.token.as_deref().ok_or_else(|| self.not_sent("the app requires a token, and CraftCrew has none"))?;
            let line = format!("{}\n", json!({"id": "auth", "method": "auth", "params": {"token": token}}));
            conn.writer.write_all(line.as_bytes()).map_err(|e| self.not_sent(format!("auth: {e}")))?;
            match read_reply(&mut conn.reader, &json!("auth")) {
                Ok(Reply::Ok(_)) => {}
                Ok(Reply::Err(message) | Reply::Refused(message)) => return Err(self.not_sent(format!("token refused: {message}"))),
                Err(e) => return Err(self.not_sent(format!("auth: {e}"))),
            }
        }
        Ok(conn)
    }

    /// One request, one reply. When the app's answer is that it already closed a reused
    /// connection for being idle (its error line arrived just after our request went out), the
    /// request was never read, so it goes once more on a new connection.
    fn exchange(&mut self, method: &str, params: &Value) -> Result<Value, ControlError> {
        let reused = self.conn.is_some();
        match self.exchange_once(method, params) {
            Err(ControlError::NotSent { reason, .. }) if reused && is_idle_close(&reason) => {
                log::info!("{} closed the idle connection: {reason}; sending on a new one", self.app.display_name());
                self.conn = None;
                self.exchange_once(method, params)
            }
            other => other,
        }
    }

    fn exchange_once(&mut self, method: &str, params: &Value) -> Result<Value, ControlError> {
        let (method, translated) = wire(self.dialect, method, params);
        let params = translated.as_ref().unwrap_or(params);
        let id = self.next_id;
        self.next_id += 1;
        let app = self.app;
        let field = self.style.and_then(TokenStyle::request_field);
        let every = field.is_some();
        let line = format!("{}\n", request_with(json!(id), method, params, field.zip(self.token.as_deref())));
        let conn = self.connection()?;
        conn.last_used = Instant::now();
        let sent = write_counting(&mut conn.writer, line.as_bytes());
        let outcome = match sent {
            Err((0, e)) => Err(ControlError::NotSent { app, reason: e.to_string() }),
            Err((_, e)) => Err(ControlError::MaybeApplied { app, method: method.to_owned(), reason: e.to_string() }),
            Ok(()) => match read_reply(&mut conn.reader, &json!(id)) {
                Ok(Reply::Ok(result)) => Ok(result),
                // An app that keeps our `id` on a token refusal (CADCraft) closes the connection
                // too: the request was not taken.
                Ok(Reply::Err(message)) if every && is_auth_failure(&message) => {
                    Err(ControlError::NotSent { app, reason: format!("token refused: {message}") })
                }
                Ok(Reply::Err(message)) => Err(ControlError::AppError { app, method: method.to_owned(), message }),
                // An error without our id (connection limit, line too long): the request was
                // not taken.
                Ok(Reply::Refused(message)) if every && is_auth_failure(&message) => Err(ControlError::NotSent {
                    app,
                    reason: if self.token.is_some() {
                        format!("token refused: {message}")
                    } else {
                        format!("the app requires a token, and CraftCrew has none: {message}")
                    },
                }),
                Ok(Reply::Refused(message)) => Err(ControlError::NotSent { app, reason: message }),
                // A reset, not a regular close: the app closed the connection with our request
                // still unread (an app that read the whole line closes with FIN). That is also
                // how a refusal at the connection limit can end when the request crosses it.
                Err(ReadError::Reset) => Err(ControlError::NotSent { app, reason: ReadError::Reset.to_string() }),
                Err(ReadError::Timeout) => Err(ControlError::MaybeApplied {
                    app,
                    method: method.to_owned(),
                    reason: format!("no reply for {} s", self.reply_timeout.as_secs()),
                }),
                Err(e) => Err(ControlError::MaybeApplied { app, method: method.to_owned(), reason: e.to_string() }),
            },
        };
        match &outcome {
            // A late reply may still come on this connection; it will be skipped by id. Any other
            // transport failure leaves the connection unusable.
            Err(ControlError::MaybeApplied { reason, .. }) if reason.starts_with("no reply") => {}
            Err(e) if e.is_transport() => self.conn = None,
            _ => {
                if let Some(c) = self.conn.as_mut() {
                    c.last_used = Instant::now();
                }
            }
        }
        outcome
    }
}

/// The method and params as `dialect` names them (`None`: the params as they are).
pub fn wire<'a>(dialect: Dialect, method: &'a str, params: &Value) -> (&'a str, Option<Value>) {
    match (dialect, method) {
        (Dialect::CommandRun, "engine.execute") => {
            let mut run = json!({"id": params.get("command").cloned().unwrap_or(Value::Null)});
            if let Some(p) = params.get("params") {
                run["params"] = p.clone();
            }
            ("command.run", Some(run))
        }
        (Dialect::CommandRun, "engine.commands") => ("command.list", None),
        // A menu choice is `{command}` here; PhotoCraft, TextureCraft and MaterialCraft document
        // `{id}`, the others take either: the request carries both.
        (_, "ui.menu.invoke") => match (params.get("command"), params.get("id")) {
            (Some(command @ Value::String(_)), None) => {
                let mut both = params.clone();
                both["id"] = command.clone();
                (method, Some(both))
            }
            _ => (method, None),
        },
        _ => (method, None),
    }
}

enum Gone {
    No,
    /// The app sent an error without `id` between requests: it gave the connection up.
    Said(String),
    /// End of stream, or the socket failed.
    Closed,
}

/// Whether the app has given the connection up, from what waits on it before a request: lines
/// already in the reader's buffer first, then what the socket has, read without blocking.
/// Replies to earlier requests are skipped; an incomplete line is left where it is.
fn given_up(reader: &mut BufReader<TcpStream>) -> Gone {
    if reader.get_ref().set_nonblocking(true).is_err() {
        return Gone::Closed;
    }
    let gone = drain(reader);
    if reader.get_ref().set_nonblocking(false).is_err() { Gone::Closed } else { gone }
}

fn drain(reader: &mut BufReader<TcpStream>) -> Gone {
    loop {
        let buffered = reader.buffer();
        if let Some(end) = buffered.iter().position(|b| *b == b'\n') {
            let line = buffered.get(..end).map(<[u8]>::to_vec).unwrap_or_default();
            reader.consume(end + 1);
            if let Some(error) = idless_error(&line) {
                return Gone::Said(error);
            }
            continue;
        }
        if !buffered.is_empty() {
            // The rest of the line may still come: only an end of stream behind it counts.
            let mut byte = [0u8; 1];
            return match reader.get_ref().peek(&mut byte) {
                Ok(0) => Gone::Closed,
                Ok(_) => Gone::No,
                Err(e) if e.kind() == ErrorKind::WouldBlock => Gone::No,
                Err(_) => Gone::Closed,
            };
        }
        match reader.fill_buf() {
            Ok([]) => return Gone::Closed,
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Gone::No,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Gone::Closed,
        }
    }
}

/// An app's word that it closes a connection for being idle (LightCraft: `control connection idle
/// read timed out; closing the connection`).
fn is_idle_close(message: &str) -> bool {
    let m = message.to_ascii_lowercase();
    m.contains("idle") && (m.contains("clos") || m.contains("timed out"))
}

/// The error of an `{"ok": false, "error": …}` line without `id` (or with `id: null`).
fn idless_error(line: &[u8]) -> Option<String> {
    let reply = serde_json::from_slice::<Map<String, Value>>(line).ok()?;
    let idless = matches!(reply.get("id"), None | Some(Value::Null));
    (idless && reply.get("ok").and_then(Value::as_bool) == Some(false))
        .then(|| reply.get("error").and_then(Value::as_str).unwrap_or("error").to_owned())
}

/// `write_all` that says how much went out before an error.
fn write_counting(w: &mut TcpStream, buf: &[u8]) -> Result<(), (usize, std::io::Error)> {
    let mut written = 0;
    while written < buf.len() {
        match w.write(buf.get(written..).unwrap_or_default()) {
            Ok(0) => return Err((written, std::io::Error::new(ErrorKind::WriteZero, "the connection does not take data"))),
            Ok(n) => written += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err((written, e)),
        }
    }
    w.flush().map_err(|e| (written, e))
}

enum Reply {
    Ok(Value),
    Err(String),
    /// An error not tied to the request (no `id`).
    Refused(String),
}

#[derive(Debug)]
enum ReadError {
    Timeout,
    Closed,
    Reset,
    Io(std::io::Error),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadError::Timeout => write!(f, "no reply"),
            ReadError::Closed => write!(f, "the app closed the connection"),
            ReadError::Reset => write!(f, "the app broke the connection before it read the request"),
            ReadError::Io(e) => write!(f, "{e}"),
        }
    }
}

/// Read lines until the reply with `id`; others are skipped.
fn read_reply(reader: &mut BufReader<TcpStream>, id: &Value) -> Result<Reply, ReadError> {
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => return Err(ReadError::Closed),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Err(ReadError::Timeout),
            Err(e) if e.kind() == ErrorKind::ConnectionReset => return Err(ReadError::Reset),
            Err(e) if matches!(e.kind(), ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe) => return Err(ReadError::Closed),
            Err(e) => return Err(ReadError::Io(e)),
        }
        let Ok(reply) = serde_json::from_str::<Map<String, Value>>(&line) else { continue };
        let ok = reply.get("ok").and_then(Value::as_bool);
        let error = || reply.get("error").and_then(Value::as_str).unwrap_or("error").to_owned();
        match reply.get("id") {
            Some(got) if got == id => {
                return Ok(match ok {
                    Some(true) => Reply::Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
                    _ => Reply::Err(error()),
                });
            }
            None | Some(Value::Null) if ok == Some(false) => return Ok(Reply::Refused(error())),
            _ => {}
        }
    }
}

/// Width and height from a PNG's IHDR chunk.
pub fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.get(..8)? != b"\x89PNG\r\n\x1a\n" || png.get(12..16)? != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(png.get(16..20)?.try_into().ok()?);
    let h = u32::from_be_bytes(png.get(20..24)?.try_into().ok()?);
    Some((w, h))
}

/// Standard base64 (with or without padding) to bytes; `None` for anything else.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let clean: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let data = clean.strip_suffix(b"==").or_else(|| clean.strip_suffix(b"=")).unwrap_or(&clean);
    let mut out = Vec::with_capacity(data.len() * 3 / 4);
    for chunk in data.chunks(4) {
        let mut n = 0u32;
        for (i, c) in chunk.iter().enumerate() {
            n |= value(*c)? << (18 - 6 * i);
        }
        let bytes = n.to_be_bytes();
        out.extend(bytes.get(1..chunk.len()).unwrap_or_default());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        for (raw, enc) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64_decode(enc).unwrap(), raw.as_bytes(), "{enc}");
        }
        assert_eq!(base64_decode("Zm9v\nYmFy").unwrap(), b"foobar");
        assert_eq!(base64_decode("Zm9v!"), None);
    }

    #[test]
    fn errors_say_what_happened() {
        let e = ControlError::MaybeApplied { app: CraftApp::VectorCraft, method: "engine.execute".into(), reason: "x".into() };
        assert!(e.to_string().ends_with("the operation may have been carried out — check the document"), "{e}");
        let e = ControlError::NotSent { app: CraftApp::PhotoCraft, reason: "y".into() };
        assert_eq!(e.to_string(), "PhotoCraft: the request was not sent (y)");
        assert!(e.is_transport());
        assert!(!ControlError::AppError { app: CraftApp::FilmCraft, method: "m".into(), message: "z".into() }.is_transport());
    }
}
