//! The daemon side: accept connections on the local socket and answer each request through a
//! [`Handler`], one thread per connection.

use std::collections::HashMap;
use std::io::BufReader;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use craftcrew_proto::ipc::{Push, Request, Response, SUBSCRIBE, ServerMessage};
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
    stop: bool,
}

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
        let mut ctx = Ctx { connection, protocol, stop: false };
        let response = if request.method == SUBSCRIBE {
            handle.shared.subscribers.lock().unwrap_or_else(PoisonError::into_inner).push((connection, Arc::clone(&writer)));
            Response::ok(request.id, json!({"subscribed": true}))
        } else {
            match handler.handle(&mut ctx, &request.method, request.params) {
                Ok(result) => Response::ok(request.id, result),
                Err(message) => Response::err(request.id, message),
            }
        };
        protocol = ctx.protocol;
        reply(response)?;
        if ctx.stop {
            handle.stop();
        }
    }
    Ok(())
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
                "said" => Ok(json!({"protocol": ctx.protocol})),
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
        assert_eq!(client.request("said", Value::Null).unwrap(), json!({"protocol": null}));
        let e = client.hello_as("test", PROTOCOL_VERSION + 1).unwrap_err();
        assert!(matches!(e, IpcError::Protocol { daemon, client } if daemon == PROTOCOL_VERSION && client == PROTOCOL_VERSION + 1), "{e}");
        assert_eq!(client.request("said", Value::Null).unwrap(), json!({"protocol": PROTOCOL_VERSION + 1}));
        let other = Client::connect(&path).unwrap();
        other.hello("test").unwrap();
        assert_eq!(other.request("said", Value::Null).unwrap(), json!({"protocol": PROTOCOL_VERSION}));
        handle.stop();
        thread.join().unwrap().unwrap();
    }

    /// A daemon from before the reply carried its version refuses in words; the client still
    /// reports a protocol error, because `status` says which version runs.
    #[test]
    fn a_refusal_in_words_is_a_protocol_error() {
        struct Old;
        impl Handler for Old {
            fn handle(&self, _: &mut Ctx, method: &str, _: Value) -> Result<Value, String> {
                match method {
                    "hello" => {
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
