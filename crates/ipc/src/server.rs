//! The daemon side: accept connections on the local socket and answer each request through a
//! [`Handler`], one thread per connection.

use std::collections::HashMap;
use std::io::BufReader;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use craftcrew_proto::ipc::{HELLO, Push, Request, Response, SUBSCRIBE, ServerMessage};
use serde_json::{Value, json};

use crate::transport::{Listener, Stream};
use crate::{IpcError, check_socket_path, frame};

/// A client that does not read for this long is dropped rather than blocking the daemon.
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
/// How often the accept loop looks for new connections and for [`ServerHandle::stop`]. Polling
/// (rather than waking `accept` through the socket) also works when the socket file is gone.
const ACCEPT_POLL: Duration = Duration::from_millis(20);

/// Answers requests. Called from many connection threads at once.
pub trait Handler: Send + Sync + 'static {
    /// The result of `method`, or an error message for the client.
    fn handle(&self, ctx: &mut Ctx, method: &str, params: Value) -> Result<Value, String>;
}

/// About the request being handled.
#[derive(Debug)]
pub struct Ctx {
    /// The connection, numbered from 1.
    pub connection: u64,
    /// The protocol version this connection said in `hello`; `None` before it. The handler sets
    /// it, and every later request of the connection sees it.
    pub protocol: Option<u32>,
    /// Who the connection said it is in `hello` (`craftcrew`, `craftcrew-app`, `craftcrew-mcp`,
    /// `hub:<task>`): the first word of its `client`; `None` before it. The server sets it when
    /// the handler has accepted a `hello` that names the client, and until then passes on no
    /// method but `hello` ([`NO_HELLO`]). It is what the client says of itself, to tell who did
    /// what: the socket's permissions decide who may connect.
    pub client: Option<String>,
    /// The task whose agent started the client, as `hello` said (`Hello::task`); `None`: nobody's.
    /// Set by the server with `client`.
    pub task: Option<String>,
    stop: bool,
}

/// What a connection that has not said `hello` is answered to any other method.
pub const NO_HELLO: &str = "say `hello` first: {\"method\": \"hello\", \"params\": {\"protocol\": 1, \"client\": \"<the program's name>\"}}. The daemon answers no other method before it";

impl Ctx {
    /// Stop the server once this request's response has been sent.
    pub fn stop_after_reply(&mut self) {
        self.stop = true;
    }
}

type Writer = Arc<Mutex<Stream>>;

#[derive(Default)]
struct Shared {
    stopping: AtomicBool,
    next_connection: AtomicU64,
    /// Every open connection, to close them all on stop.
    connections: Mutex<HashMap<u64, Stream>>,
    subscribers: Mutex<Vec<(u64, Writer)>>,
}

/// Pushes to subscribers and stops the server; cheap to clone and share.
#[derive(Clone)]
pub struct ServerHandle {
    shared: Arc<Shared>,
}

impl ServerHandle {
    /// Send `push` to every subscribed connection; ones that cannot take it are dropped. A push
    /// longer than a line may be is sent to nobody (and logged), the subscribers stay.
    pub fn push(&self, push: &Push) {
        let line = match frame::encode(&ServerMessage::Push { push: Box::new(push.clone()) }) {
            Ok(line) => line,
            Err(e) => {
                log::warn!("a push was not sent: {e}");
                return;
            }
        };
        self.shared
            .subscribers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(_, writer)| frame::write_line(&mut *writer.lock().unwrap_or_else(PoisonError::into_inner), &line).is_ok());
    }

    /// Stop accepting, close every connection and let [`Server::run`] return.
    pub fn stop(&self) {
        self.shared.stopping.store(true, Ordering::SeqCst);
    }

    pub fn is_stopping(&self) -> bool {
        self.shared.stopping.load(Ordering::SeqCst)
    }

    /// Open connections.
    pub fn connections(&self) -> usize {
        self.shared.connections.lock().unwrap_or_else(PoisonError::into_inner).len()
    }

    /// Connections that receive pushes.
    pub fn subscribers(&self) -> usize {
        self.shared.subscribers.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}

pub struct Server {
    listener: Listener,
    handle: ServerHandle,
}

impl Server {
    /// Listen on `path`, readable and writable only by the user (0600; on Windows the AF_UNIX
    /// socket file under the user's profile). A file already there is an error: removing a stale
    /// socket is the caller's decision.
    pub fn bind(path: &Path) -> Result<Self, IpcError> {
        check_socket_path(path)?;
        let listener = Listener::bind(path).map_err(|source| IpcError::Bind { path: path.to_owned(), source })?;
        Ok(Self { listener, handle: ServerHandle { shared: Arc::new(Shared::default()) } })
    }

    pub fn handle(&self) -> ServerHandle {
        self.handle.clone()
    }

    /// Serve until [`ServerHandle::stop`]; then close every connection and return.
    pub fn run<H: Handler>(self, handler: H) -> Result<(), IpcError> {
        let handler = Arc::new(handler);
        let shared = &self.handle.shared;
        let mut threads: Vec<JoinHandle<()>> = Vec::new();
        while !shared.stopping.load(Ordering::SeqCst) {
            let stream = match self.listener.accept() {
                Ok(stream) => stream,
                Err(_) => {
                    std::thread::sleep(ACCEPT_POLL);
                    continue;
                }
            };
            let id = shared.next_connection.fetch_add(1, Ordering::SeqCst) + 1;
            let Ok(registered) = stream.try_clone() else { continue };
            shared.connections.lock().unwrap_or_else(PoisonError::into_inner).insert(id, registered);
            let (handler, handle) = (Arc::clone(&handler), self.handle.clone());
            threads.push(std::thread::spawn(move || {
                if let Err(e) = serve(&*handler, &handle, id, stream) {
                    log::debug!("connection {id} ended: {e}");
                }
                handle.shared.connections.lock().unwrap_or_else(PoisonError::into_inner).remove(&id);
                handle.shared.subscribers.lock().unwrap_or_else(PoisonError::into_inner).retain(|(c, _)| *c != id);
            }));
            threads.retain(|t| !t.is_finished());
        }
        for stream in shared.connections.lock().unwrap_or_else(PoisonError::into_inner).values() {
            stream.shutdown();
        }
        for t in threads {
            let _ = t.join();
        }
        Ok(())
    }
}

fn serve(handler: &dyn Handler, handle: &ServerHandle, connection: u64, stream: Stream) -> Result<(), IpcError> {
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
    let writer: Writer = Arc::new(Mutex::new(stream.try_clone()?));
    let mut reader = BufReader::new(stream);
    let limit = frame::MAX_LINE >> 20;
    let reply = |response: Response| {
        let id = response.id;
        let line = match frame::encode(&ServerMessage::Response(response)) {
            Ok(line) => line,
            // The client waits for this id: it gets an error it can read instead of nothing.
            Err(IpcError::TooLong) => {
                log::warn!("connection {connection}: the answer to request {id} is longer than {limit} MiB and was not sent");
                let short = Response::err(
                    id,
                    format!("the answer is longer than {limit} MiB; ask for less at once (a smaller page, fewer or smaller files)"),
                );
                frame::encode(&ServerMessage::Response(short))?
            }
            Err(e) => return Err(e),
        };
        frame::write_line(&mut *writer.lock().unwrap_or_else(PoisonError::into_inner), &line)
    };
    // What the connection said in `hello`, kept between its requests.
    let mut protocol = None;
    let mut client: Option<String> = None;
    let mut task: Option<String> = None;
    while let Some(line) = frame::next_line(&mut reader)? {
        let line = match line {
            frame::Line::Whole(line) => line,
            frame::Line::TooLong { start } => {
                let id = frame::id_of(&start).unwrap_or(0);
                log::warn!("connection {connection}: a request longer than {limit} MiB was refused (id {id})");
                reply(Response::err(id, format!("the request is longer than {limit} MiB, the most one line may hold; send less at once")))?;
                continue;
            }
        };
        let request: Request = match serde_json::from_slice(&line) {
            Ok(r) => r,
            Err(e) => {
                reply(Response::err(frame::id_of(&line).unwrap_or(0), format!("invalid request: {e}")))?;
                continue;
            }
        };
        let mut ctx = Ctx { connection, protocol, client: client.take(), task: task.take(), stop: false };
        let response = if ctx.client.is_none() && request.method != HELLO {
            // Nobody acts on the daemon without a name: what it decides is recorded with one.
            log::warn!("connection {connection}: `{}` before `hello` was refused", request.method);
            Response::err(request.id, NO_HELLO.to_owned())
        } else if request.method == SUBSCRIBE {
            handle.shared.subscribers.lock().unwrap_or_else(PoisonError::into_inner).push((connection, Arc::clone(&writer)));
            Response::ok(request.id, json!({"subscribed": true}))
        } else {
            // Who a `hello` says it is, kept when the handler accepts it.
            let said = (request.method == HELLO).then(|| (said_in(&request.params, "client", true), said_in(&request.params, "task", false)));
            match handler.handle(&mut ctx, &request.method, request.params) {
                Ok(result) => {
                    if let Some((name, of_task)) = said {
                        ctx.client = name.or(ctx.client.take());
                        ctx.task = of_task;
                    }
                    Response::ok(request.id, result)
                }
                Err(message) => Response::err(request.id, message),
            }
        };
        protocol = ctx.protocol;
        client = ctx.client.take();
        task = ctx.task.take();
        reply(response)?;
        if ctx.stop {
            handle.stop();
        }
    }
    Ok(())
}

/// The text `hello` gave under `key`: its first word (`craftcrew 0.9.0` is `craftcrew`) or all
/// of it, trimmed; `None` when it is missing or empty.
fn said_in(params: &Value, key: &str, first_word: bool) -> Option<String> {
    let text = params.get(key)?.as_str()?.trim();
    let text = if first_word { text.split_whitespace().next()? } else { text };
    (!text.is_empty()).then(|| text.to_owned())
}

// Unix sockets (permissions, raw connections); Windows pipes are only built for now.
#[cfg(unix)]
#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;
    use std::time::Duration;

    use craftcrew_proto::AgentEvent;
    use craftcrew_proto::ipc::{HelloReply, PROTOCOL_VERSION};

    use super::*;
    use crate::Client;

    struct Echo;

    impl Handler for Echo {
        fn handle(&self, ctx: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
            match method {
                "hello" => {
                    ctx.protocol = params.get("protocol").and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok());
                    Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": std::process::id()}))
                }
                "said" => Ok(json!({"protocol": ctx.protocol, "client": ctx.client, "task": ctx.task})),
                "big" => Ok(json!({"data": "a".repeat(frame::MAX_LINE)})),
                "echo" => Ok(json!({"params": params, "connection": ctx.connection})),
                "slow" => {
                    std::thread::sleep(Duration::from_millis(200));
                    Ok(Value::Null)
                }
                "stop" => {
                    ctx.stop_after_reply();
                    Ok(json!("bye"))
                }
                other => Err(format!("unknown method \"{other}\"")),
            }
        }
    }

    /// `hello` as a client that writes its own lines says it.
    const RAW_HELLO: &[u8] = b"{\"id\":1,\"method\":\"hello\",\"params\":{\"protocol\":1,\"client\":\"raw 0.1\"}}\n";

    /// Before `hello` a connection is answered nothing else: no method, no pushes. After it the
    /// connection is known by the name it gave.
    #[test]
    fn nothing_but_hello_before_hello() {
        use std::io::{BufRead, Write};
        let (_dir, path, handle, thread) = start(Echo);
        let mut raw = UnixStream::connect(&path).unwrap();
        let mut lines = BufReader::new(raw.try_clone().unwrap());
        let mut ask = |line: &[u8]| {
            raw.write_all(line).unwrap();
            let mut answer = String::new();
            lines.read_line(&mut answer).unwrap();
            serde_json::from_str::<Response>(&answer).unwrap()
        };
        for (id, method) in [(3, "echo"), (4, "subscribe"), (5, "status"), (6, "stop")] {
            let refused = ask(format!("{{\"id\":{id},\"method\":\"{method}\",\"params\":{{\"a\":1}}}}\n").as_bytes());
            assert_eq!((refused.id, refused.result), (id, None), "{method}");
            assert_eq!(refused.error.unwrap().message, NO_HELLO, "{method}");
        }
        assert_eq!(handle.subscribers(), 0, "a connection nobody knows gets no pushes");
        // A `hello` that does not say who it is leaves the connection as it was, whatever the
        // handler makes of it.
        for nameless in [
            &b"{\"id\":7,\"method\":\"hello\",\"params\":{\"protocol\":1}}\n"[..],
            b"{\"id\":7,\"method\":\"hello\",\"params\":{\"client\":\"  \"}}\n",
        ] {
            assert!(ask(nameless).result.is_some());
        }
        assert_eq!(ask(b"{\"id\":8,\"method\":\"echo\"}\n").error.unwrap().message, NO_HELLO);

        assert!(ask(RAW_HELLO).result.is_some());
        assert_eq!(ask(b"{\"id\":9,\"method\":\"said\"}\n").result.unwrap(), json!({"protocol": 1, "client": "raw", "task": null}));
        assert_eq!(ask(b"{\"id\":10,\"method\":\"echo\",\"params\":{\"a\":1}}\n").result.unwrap()["params"], json!({"a": 1}));
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    /// A client that sends a request without having said `hello` is introduced by the library,
    /// with its program's name, so every program built on it is known to the daemon.
    #[test]
    fn a_client_that_did_not_introduce_itself_is_introduced() {
        let (_dir, path, handle, thread) = start(Echo);
        let client = Client::connect(&path).unwrap();
        assert_eq!(client.request("echo", json!({"a": 1})).unwrap()["params"], json!({"a": 1}));
        let said = client.request("said", Value::Null).unwrap();
        let name = said["client"].as_str().unwrap();
        assert!(name.starts_with("craftcrew_ipc"), "the test's own program: {name}");
        assert_eq!(said["protocol"], PROTOCOL_VERSION);
        // Its own `hello` later is the one that counts.
        client.hello("craftcrew-app 1.0").unwrap();
        assert_eq!(client.request("said", Value::Null).unwrap()["client"], "craftcrew-app");
        // Pushes too: `subscribe` as the first request.
        let other = Client::connect(&path).unwrap();
        let _pushes = other.subscribe().unwrap();
        assert_eq!(handle.subscribers(), 1);
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    fn start(handler: impl Handler) -> (tempfile::TempDir, PathBuf, ServerHandle, JoinHandle<Result<(), IpcError>>) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.sock");
        let server = Server::bind(&path).unwrap();
        let handle = server.handle();
        let thread = std::thread::spawn(move || server.run(handler));
        (dir, path, handle, thread)
    }

    #[test]
    fn requests_errors_and_permissions() {
        let (_dir, path, handle, thread) = start(Echo);
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let client = Client::connect(&path).unwrap();
        let hello: HelloReply = client.hello("test").unwrap();
        assert_eq!(hello.protocol, PROTOCOL_VERSION);
        assert_eq!(client.request("echo", json!({"a": 1})).unwrap()["params"], json!({"a": 1}));
        let e = client.request("nope", Value::Null).unwrap_err();
        assert_eq!(e.to_string(), "unknown method \"nope\"");
        assert_eq!(handle.connections(), 1);
        drop(client);
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    #[test]
    fn concurrent_requests_on_one_client_and_many_clients() {
        let (_dir, path, handle, thread) = start(Echo);
        let shared = Arc::new(Client::connect(&path).unwrap());
        let workers: Vec<_> = (0..3)
            .map(|t| {
                let shared = Arc::clone(&shared);
                let path = path.clone();
                std::thread::spawn(move || {
                    let own = Client::connect(&path).unwrap();
                    for i in 0..50 {
                        let v = json!({"t": t, "i": i});
                        assert_eq!(shared.request("echo", v.clone()).unwrap()["params"], v);
                        assert_eq!(own.request("echo", v.clone()).unwrap()["params"], v);
                    }
                })
            })
            .collect();
        for w in workers {
            w.join().unwrap();
        }
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    #[test]
    fn pushes_reach_subscribers_only() {
        let (_dir, path, handle, thread) = start(Echo);
        let listener = Client::connect(&path).unwrap();
        let rx = listener.subscribe().unwrap();
        let quiet = Client::connect(&path).unwrap();
        quiet.request("echo", Value::Null).unwrap();
        assert_eq!(handle.subscribers(), 1);
        let push = Push::Event { task_id: "abc123".into(), event: AgentEvent::Text { text: "hello".into() } };
        handle.push(&push);
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), push);
        // Requests still work on a subscribed connection.
        assert!(listener.request("echo", Value::Null).is_ok());
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    #[test]
    fn stop_after_reply_and_closed_connections() {
        let (_dir, path, _handle, thread) = start(Echo);
        let client = Client::connect(&path).unwrap();
        let other = Client::connect(&path).unwrap();
        assert_eq!(client.request("stop", Value::Null).unwrap(), json!("bye"));
        thread.join().unwrap().unwrap();
        assert!(matches!(other.request("echo", Value::Null), Err(IpcError::Closed) | Err(IpcError::Io(_))));
    }

    #[test]
    fn timeouts_and_bad_lines() {
        let (_dir, path, handle, thread) = start(Echo);
        let client = Client::connect(&path).unwrap().with_timeout(Duration::from_millis(50));
        assert!(matches!(client.request("slow", Value::Null), Err(IpcError::Timeout(_))));
        // The late response is ignored; the connection keeps working.
        std::thread::sleep(Duration::from_millis(300));
        let client = client.with_timeout(Duration::from_secs(5));
        assert!(client.request("echo", Value::Null).is_ok());

        let mut raw = UnixStream::connect(&path).unwrap();
        use std::io::{BufRead, Write};
        raw.write_all(b"not json\n").unwrap();
        let mut line = String::new();
        BufReader::new(raw.try_clone().unwrap()).read_line(&mut line).unwrap();
        assert!(line.contains("invalid request"), "{line}");
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    /// A line longer than the limit gets an answer (with its id when the line starts with one),
    /// and the connection goes on.
    #[test]
    fn an_overlong_request_is_answered_and_the_connection_stays() {
        use std::io::{BufRead, Write};
        let (_dir, path, handle, thread) = start(Echo);
        let mut raw = UnixStream::connect(&path).unwrap();
        let mut lines = BufReader::new(raw.try_clone().unwrap());
        raw.write_all(RAW_HELLO).unwrap();
        lines.read_line(&mut String::new()).unwrap();
        let mut big = br#"{"id":7,"method":"echo","params":{"data":""#.to_vec();
        big.extend(std::iter::repeat_n(b'a', frame::MAX_LINE + 1000));
        big.extend_from_slice(b"\"}}\n");
        raw.write_all(&big).unwrap();
        let mut line = String::new();
        lines.read_line(&mut line).unwrap();
        let answer: Response = serde_json::from_str(&line).unwrap();
        assert_eq!(answer.id, 7);
        let message = answer.error.unwrap().message;
        assert!(message.contains("longer than 32 MiB"), "{message}");

        raw.write_all(b"{\"id\":8,\"method\":\"echo\",\"params\":{\"a\":1}}\n").unwrap();
        line.clear();
        lines.read_line(&mut line).unwrap();
        let answer: Response = serde_json::from_str(&line).unwrap();
        assert_eq!((answer.id, answer.result.unwrap()["params"].clone()), (8, json!({"a": 1})));
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    /// The client does not send what the daemon would refuse, and an answer too long for a line
    /// comes back as an error for that request at once, not as a timeout.
    #[test]
    fn overlong_messages_are_errors_on_both_sides() {
        let (_dir, path, handle, thread) = start(Echo);
        let client = Client::connect(&path).unwrap().with_timeout(Duration::from_secs(20));
        let e = client.request("echo", json!({"data": "a".repeat(frame::MAX_LINE)})).unwrap_err();
        assert!(matches!(e, IpcError::TooLong), "{e}");
        let started = std::time::Instant::now();
        let e = client.request("big", Value::Null).unwrap_err();
        assert!(matches!(&e, IpcError::Remote(m) if m.contains("the answer is longer than 32 MiB")), "{e}");
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(client.request("echo", json!({"a": 1})).unwrap()["params"], json!({"a": 1}));

        // A push too long for a line reaches nobody, and the subscriber stays.
        let rx = client.subscribe().unwrap();
        handle.push(&Push::Event { task_id: "t".into(), event: AgentEvent::Text { text: "a".repeat(frame::MAX_LINE) } });
        let small = Push::Event { task_id: "t".into(), event: AgentEvent::Text { text: "small".into() } };
        handle.push(&small);
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), small);
        assert_eq!(handle.subscribers(), 1);
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    /// What `hello` said stays with the connection, and a client that speaks another version
    /// gets a protocol error from `hello`, not a timeout.
    #[test]
    fn the_protocol_a_connection_said_stays_with_it() {
        let (_dir, path, handle, thread) = start(Echo);
        let client = Client::connect(&path).unwrap();
        let e = client.hello_as("test", PROTOCOL_VERSION + 1).unwrap_err();
        assert!(matches!(e, IpcError::Protocol { daemon, client } if daemon == PROTOCOL_VERSION && client == PROTOCOL_VERSION + 1), "{e}");
        assert_eq!(client.request("said", Value::Null).unwrap(), json!({"protocol": PROTOCOL_VERSION + 1, "client": "test", "task": null}));
        let other = Client::connect(&path).unwrap();
        other.hello("other").unwrap();
        assert_eq!(other.request("said", Value::Null).unwrap(), json!({"protocol": PROTOCOL_VERSION, "client": "other", "task": null}));
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    /// A daemon from before the reply carried its version refuses in words; the client still
    /// reports a protocol error, because `status` says which version runs.
    #[test]
    fn a_refusal_in_words_is_a_protocol_error() {
        struct Old;
        impl Handler for Old {
            fn handle(&self, ctx: &mut Ctx, method: &str, _: Value) -> Result<Value, String> {
                match method {
                    "hello" => {
                        // That daemon answered `status` to anyone, without `hello`.
                        ctx.client = Some("test".into());
                        Err("client \"test\" speaks protocol 1, but the daemon speaks 7; stop the daemon with `craftcrew daemon --stop`".into())
                    }
                    "status" => Ok(json!({"pid": 1, "version": "9.9.9", "protocol": 7})),
                    other => Err(format!("unknown method \"{other}\"")),
                }
            }
        }
        let (_dir, path, handle, thread) = start(Old);
        let client = Client::connect(&path).unwrap();
        let e = client.hello("test").unwrap_err();
        assert!(matches!(e, IpcError::Protocol { daemon: 7, client } if client == PROTOCOL_VERSION), "{e}");
        assert!(e.to_string().contains("craftcrew daemon --stop"), "{e}");
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    #[test]
    fn socket_path_limits() {
        let long = PathBuf::from(format!("/tmp/{}.sock", "x".repeat(120)));
        assert!(matches!(Server::bind(&long), Err(IpcError::PathTooLong { .. })));
        assert!(matches!(Client::connect(&long), Err(IpcError::PathTooLong { .. })));
        let dir = tempfile::tempdir().unwrap();
        let taken = dir.path().join("taken");
        std::fs::write(&taken, "").unwrap();
        assert!(matches!(Server::bind(&taken), Err(IpcError::Bind { .. })));
        assert!(matches!(Client::connect(&dir.path().join("nothing")), Err(IpcError::Connect { .. })));
    }
}
