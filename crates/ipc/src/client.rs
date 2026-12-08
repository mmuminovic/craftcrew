//! A connection to the daemon: synchronous requests from any thread, pushes on a channel.

use std::collections::HashMap;
use std::io::BufReader;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use craftcrew_proto::ipc::{HELLO, Hello, HelloReply, PROTOCOL_VERSION, Push, Request, Response, SUBSCRIBE, ServerMessage, task_of_env};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::transport::Stream;
use crate::{IpcError, check_socket_path, frame};

/// How long a request waits for its response by default.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Shared {
    /// Requests waiting for a response, by id. Cleared when the connection ends.
    pending: Mutex<Option<HashMap<u64, Sender<Response>>>>,
    pushes: Mutex<Option<Sender<Push>>>,
}

pub struct Client {
    stream: Stream,
    writer: Mutex<Stream>,
    shared: Arc<Shared>,
    next_id: AtomicU64,
    timeout: Duration,
    /// Whether `hello` was sent on this connection (held while the first one is answered).
    greeted: Mutex<bool>,
}

/// The name a client that did not say `hello` itself is introduced with: its program's file name
/// (`craftcrew`, a test's binary).
fn program_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_stem().map(|name| name.to_string_lossy().into_owned()))
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "client".to_owned())
}

impl Client {
    /// Connect to the daemon's socket. Requests can then be sent from several threads at once.
    pub fn connect(path: &Path) -> Result<Self, IpcError> {
        check_socket_path(path)?;
        let stream = Stream::connect(path).map_err(|source| IpcError::Connect { path: path.to_owned(), source })?;
        let shared = Arc::new(Shared { pending: Mutex::new(Some(HashMap::new())), pushes: Mutex::new(None) });
        let reader = BufReader::new(stream.try_clone()?);
        let reader_shared = Arc::clone(&shared);
        std::thread::spawn(move || read_loop(reader, &reader_shared));
        Ok(Self {
            writer: Mutex::new(stream.try_clone()?),
            stream,
            shared,
            next_id: AtomicU64::new(1),
            timeout: DEFAULT_TIMEOUT,
            greeted: Mutex::new(false),
        })
    }

    /// How long requests wait for a response.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Send a request and wait for its result. The daemon answers no method before `hello`, so
    /// a client that did not introduce itself ([`Client::hello`]) is introduced first, by its
    /// program's name; what the daemon makes of that (another protocol version) comes with the
    /// answer to the request itself.
    pub fn request(&self, method: &str, params: Value) -> Result<Value, IpcError> {
        {
            // Held until the first `hello` is answered: requests of other threads go after it.
            let mut greeted = self.greeted.lock().unwrap_or_else(PoisonError::into_inner);
            if !*greeted {
                *greeted = true;
                if method != HELLO {
                    let hello = serde_json::to_value(Hello { protocol: PROTOCOL_VERSION, client: program_name(), task: task_of_env() })?;
                    let _ = self.send(HELLO, hello);
                }
            }
        }
        self.send(method, params)
    }

    fn send(&self, method: &str, params: Value) -> Result<Value, IpcError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        match self.shared.pending.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            Some(pending) => pending.insert(id, tx),
            None => return Err(IpcError::Closed),
        };
        let request = Request { id, method: method.to_owned(), params };
        let sent = frame::write_message(&mut *self.writer.lock().unwrap_or_else(PoisonError::into_inner), &request);
        if let Err(e) = sent {
            self.forget(id);
            return Err(e);
        }
        match rx.recv_timeout(self.timeout) {
            Ok(response) => response.into_result().map_err(IpcError::Remote),
            Err(RecvTimeoutError::Timeout) => {
                self.forget(id);
                Err(IpcError::Timeout(self.timeout.as_secs()))
            }
            Err(RecvTimeoutError::Disconnected) => Err(IpcError::Closed),
        }
    }

    /// `request` with typed params and result.
    pub fn call<P: Serialize, R: DeserializeOwned>(&self, method: &str, params: &P) -> Result<R, IpcError> {
        Ok(serde_json::from_value(self.request(method, serde_json::to_value(params)?)?)?)
    }

    /// Introduce this client. [`IpcError::Protocol`] when the daemon speaks another protocol
    /// version: the connection then still answers `status` and `shutdown`, nothing else.
    pub fn hello(&self, client: &str) -> Result<HelloReply, IpcError> {
        self.hello_as(client, PROTOCOL_VERSION)
    }

    /// [`Client::hello`] saying `protocol` (tests, and tools that speak another version).
    pub fn hello_as(&self, client: &str, protocol: u32) -> Result<HelloReply, IpcError> {
        let reply: HelloReply = match self.call(HELLO, &Hello { protocol, client: client.to_owned(), task: task_of_env() }) {
            Ok(reply) => reply,
            // A daemon from before the reply carried its version refuses another one in words.
            // `status` answers every version and says which one the daemon speaks.
            Err(IpcError::Remote(message)) => {
                let theirs = self.request("status", Value::Null).ok().and_then(|s| s.get("protocol").and_then(Value::as_u64));
                return Err(match theirs.and_then(|p| u32::try_from(p).ok()) {
                    Some(daemon) if daemon != protocol => IpcError::Protocol { daemon, client: protocol },
                    _ => IpcError::Remote(message),
                });
            }
            Err(e) => return Err(e),
        };
        if reply.protocol != protocol {
            return Err(IpcError::Protocol { daemon: reply.protocol, client: protocol });
        }
        Ok(reply)
    }

    /// Whether the connection has ended (the daemon closed it or went away). A request on it
    /// fails with [`IpcError::Closed`] without being sent.
    pub fn is_closed(&self) -> bool {
        self.shared.pending.lock().unwrap_or_else(PoisonError::into_inner).is_none()
    }

    /// Receive the daemon's pushes from now on.
    pub fn subscribe(&self) -> Result<Receiver<Push>, IpcError> {
        let (tx, rx) = mpsc::channel();
        *self.shared.pushes.lock().unwrap_or_else(PoisonError::into_inner) = Some(tx);
        self.request(SUBSCRIBE, Value::Null)?;
        Ok(rx)
    }

    fn forget(&self, id: u64) {
        if let Some(pending) = self.shared.pending.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            pending.remove(&id);
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.stream.shutdown();
    }
}

/// Route each line to its waiting request or to the push channel, until the connection ends.
fn read_loop(mut reader: BufReader<Stream>, shared: &Shared) {
    let answer = |response: Response| {
        let waiting = shared.pending.lock().unwrap_or_else(PoisonError::into_inner).as_mut().and_then(|p| p.remove(&response.id));
        if let Some(tx) = waiting {
            let _ = tx.send(response);
        }
    };
    loop {
        let line = match frame::next_line(&mut reader) {
            Ok(Some(frame::Line::Whole(line))) => line,
            // The request it answered gets an error instead of waiting for its timeout.
            Ok(Some(frame::Line::TooLong { start })) => {
                if let Some(id) = frame::id_of(&start) {
                    answer(Response::err(id, format!("the daemon's answer is longer than {} MiB", frame::MAX_LINE >> 20)));
                }
                continue;
            }
            Ok(None) | Err(_) => break,
        };
        match serde_json::from_slice::<ServerMessage>(&line) {
            Ok(ServerMessage::Response(response)) => answer(response),
            Ok(ServerMessage::Push { push }) => {
                let mut pushes = shared.pushes.lock().unwrap_or_else(PoisonError::into_inner);
                if pushes.as_ref().is_some_and(|tx| tx.send(*push).is_err()) {
                    *pushes = None;
                }
            }
            // A line we do not understand (a kind of push newer than this client) is skipped; the
            // connection is still usable.
            Err(_) => {}
        }
    }
    // Dropping the senders wakes every waiting request with `Closed`.
    shared.pending.lock().unwrap_or_else(PoisonError::into_inner).take();
    shared.pushes.lock().unwrap_or_else(PoisonError::into_inner).take();
}
