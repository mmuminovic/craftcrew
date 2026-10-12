//! The daemon side: accept connections on the Unix socket and answer each request through a
//! [`Handler`], one thread per connection.

use std::collections::HashMap;
use std::fs::Permissions;
use std::io::BufReader;
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use orkestar_proto::ipc::{Push, Request, Response, SUBSCRIBE, ServerMessage};
use serde_json::{Value, json};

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
    stop: bool,
}

impl Ctx {
    /// Stop the server once this request's response has been sent.
    pub fn stop_after_reply(&mut self) {
        self.stop = true;
    }
}

type Writer = Arc<Mutex<UnixStream>>;

#[derive(Default)]
struct Shared {
    stopping: AtomicBool,
    next_connection: AtomicU64,
    /// Every open connection, to close them all on stop.
    connections: Mutex<HashMap<u64, UnixStream>>,
    subscribers: Mutex<Vec<(u64, Writer)>>,
}

/// Pushes to subscribers and stops the server; cheap to clone and share.
#[derive(Clone)]
pub struct ServerHandle {
    shared: Arc<Shared>,
}

impl ServerHandle {
    /// Send `push` to every subscribed connection; ones that cannot take it are dropped.
    pub fn push(&self, push: &Push) {
        let message = ServerMessage::Push { push: push.clone() };
        self.shared
            .subscribers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(_, writer)| frame::write_message(&mut *writer.lock().unwrap_or_else(PoisonError::into_inner), &message).is_ok());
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
    listener: UnixListener,
    handle: ServerHandle,
}

impl Server {
    /// Listen on `path`, readable and writable only by the user (0600). A file already there is
    /// an error: removing a stale socket is the caller's decision.
    pub fn bind(path: &Path) -> Result<Self, IpcError> {
        check_socket_path(path)?;
        let bind_err = |source| IpcError::Bind { path: path.to_owned(), source };
        let listener = UnixListener::bind(path).map_err(bind_err)?;
        std::fs::set_permissions(path, Permissions::from_mode(0o600)).map_err(bind_err)?;
        listener.set_nonblocking(true).map_err(bind_err)?;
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
                Ok((stream, _)) => stream,
                Err(_) => {
                    std::thread::sleep(ACCEPT_POLL);
                    continue;
                }
            };
            // Accepted sockets inherit the listener's non-blocking mode on macOS.
            if stream.set_nonblocking(false).is_err() {
                continue;
            }
            let id = shared.next_connection.fetch_add(1, Ordering::SeqCst) + 1;
            let Ok(registered) = stream.try_clone() else { continue };
            shared.connections.lock().unwrap_or_else(PoisonError::into_inner).insert(id, registered);
            let (handler, handle) = (Arc::clone(&handler), self.handle.clone());
            threads.push(std::thread::spawn(move || {
                let _ = serve(&*handler, &handle, id, stream);
                handle.shared.connections.lock().unwrap_or_else(PoisonError::into_inner).remove(&id);
                handle.shared.subscribers.lock().unwrap_or_else(PoisonError::into_inner).retain(|(c, _)| *c != id);
            }));
            threads.retain(|t| !t.is_finished());
        }
        for stream in shared.connections.lock().unwrap_or_else(PoisonError::into_inner).values() {
            let _ = stream.shutdown(Shutdown::Both);
        }
        for t in threads {
            let _ = t.join();
        }
        Ok(())
    }
}

fn serve(handler: &dyn Handler, handle: &ServerHandle, connection: u64, stream: UnixStream) -> Result<(), IpcError> {
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
    let writer: Writer = Arc::new(Mutex::new(stream.try_clone()?));
    let mut reader = BufReader::new(stream);
    let reply =
        |response: Response| frame::write_message(&mut *writer.lock().unwrap_or_else(PoisonError::into_inner), &ServerMessage::Response(response));
    while let Some(line) = frame::read_line(&mut reader)? {
        let request: Request = match serde_json::from_slice(&line) {
            Ok(r) => r,
            Err(e) => {
                reply(Response::err(0, format!("neispravan zahtev: {e}")))?;
                continue;
            }
        };
        let mut ctx = Ctx { connection, stop: false };
        let response = if request.method == SUBSCRIBE {
            handle.shared.subscribers.lock().unwrap_or_else(PoisonError::into_inner).push((connection, Arc::clone(&writer)));
            Response::ok(request.id, json!({"subscribed": true}))
        } else {
            match handler.handle(&mut ctx, &request.method, request.params) {
                Ok(result) => Response::ok(request.id, result),
                Err(message) => Response::err(request.id, message),
            }
        };
        reply(response)?;
        if ctx.stop {
            handle.stop();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::Duration;

    use orkestar_proto::AgentEvent;
    use orkestar_proto::ipc::{HelloReply, PROTOCOL_VERSION};

    use super::*;
    use crate::Client;

    struct Echo;

    impl Handler for Echo {
        fn handle(&self, ctx: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
            match method {
                "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": std::process::id()})),
                "echo" => Ok(json!({"params": params, "connection": ctx.connection})),
                "slow" => {
                    std::thread::sleep(Duration::from_millis(200));
                    Ok(Value::Null)
                }
                "stop" => {
                    ctx.stop_after_reply();
                    Ok(json!("bye"))
                }
                other => Err(format!("nepoznata metoda „{other}“")),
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
        assert_eq!(e.to_string(), "nepoznata metoda „nope“");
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
        let push = Push::Event { task_id: "abc123".into(), event: AgentEvent::Text { text: "zdravo".into() } };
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
        assert!(line.contains("neispravan zahtev"), "{line}");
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
