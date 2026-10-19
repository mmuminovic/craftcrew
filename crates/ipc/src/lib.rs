//! `craftcrew-ipc` (L1): the local protocol between `craftcrew daemon` and its clients.
//!
//! JSON lines over a local socket (messages in [`craftcrew_proto::ipc`]): the Unix socket
//! `~/.craftcrew/craftcrew.sock`, on Windows a named pipe named after that path
//! ([`transport`]). [`frame`] reads and writes them, [`Client`] sends requests and receives
//! pushes, [`Server`] serves a [`Handler`] with one thread per connection. Depends only on
//! `craftcrew-proto` (and, on Windows, `interprocess`), so the thin UI can use it.

mod client;
pub mod frame;
mod server;
pub mod transport;

use std::path::PathBuf;

pub use client::Client;
pub use server::{Ctx, Handler, Server, ServerHandle};

/// Longest Unix socket path (macOS `sun_path` holds 104 bytes with the terminating NUL). A pipe
/// name on Windows has no such limit.
pub const MAX_SOCKET_PATH: usize = 103;

#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("connection to the daemon: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid message: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the message is longer than {} bytes", frame::MAX_LINE)]
    TooLong,
    #[error("cannot connect to {path}: {source}")]
    Connect { path: PathBuf, source: std::io::Error },
    #[error("cannot open the socket {path}: {source}")]
    Bind { path: PathBuf, source: std::io::Error },
    #[error("the socket path is too long ({len} bytes, at most {MAX_SOCKET_PATH}): {path}")]
    PathTooLong { path: PathBuf, len: usize },
    #[error("the daemon closed the connection")]
    Closed,
    #[error("the daemon did not answer within {0} s")]
    Timeout(u64),
    #[error("the daemon speaks protocol {daemon}, and this client {client}; stop it with `craftcrew daemon --stop`")]
    Protocol { daemon: u32, client: u32 },
    /// The daemon answered with an error.
    #[error("{0}")]
    Remote(String),
}

fn check_socket_path(path: &std::path::Path) -> Result<(), IpcError> {
    let len = path.as_os_str().len();
    if cfg!(unix) && len > MAX_SOCKET_PATH { Err(IpcError::PathTooLong { path: path.to_owned(), len }) } else { Ok(()) }
}
