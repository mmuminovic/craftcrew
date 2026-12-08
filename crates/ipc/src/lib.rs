//! `craftcrew-ipc` (L1): the local protocol between `craftcrew daemon` and its clients.
//!
//! JSON lines over a local socket (messages in [`craftcrew_proto::ipc`]): the Unix socket
//! `~/.craftcrew/craftcrew.sock`, an AF_UNIX socket on Windows too ([`transport`]). [`frame`] reads and writes them, [`Client`] sends requests and receives
//! pushes, [`Server`] serves a [`Handler`] with one thread per connection. Depends only on
//! `craftcrew-proto` (and, on Windows, `uds_windows`), so the thin UI can use it.

mod client;
pub mod frame;
mod server;
pub mod transport;

use std::path::PathBuf;

pub use client::Client;
pub use server::{Ctx, Handler, Server, ServerHandle};

/// Longest socket path (macOS `sun_path` holds 104 bytes with the terminating NUL; Windows' 108).
pub const MAX_SOCKET_PATH: usize = 103;

#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("connection to the daemon: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid message: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the message is longer than {} MiB, the most one line may hold", frame::MAX_LINE >> 20)]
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
    /// The daemon is another version of CraftCrew; it still answers `status` and `shutdown`.
    #[error(
        "the running daemon speaks protocol {daemon} and this program protocol {client}: they are different versions of CraftCrew. \
         Stop the daemon with `craftcrew daemon --stop` (that works across versions) and run the command again"
    )]
    Protocol { daemon: u32, client: u32 },
    /// The daemon answered with an error.
    #[error("{0}")]
    Remote(String),
}

fn check_socket_path(path: &std::path::Path) -> Result<(), IpcError> {
    let len = path.as_os_str().len();
    if len > MAX_SOCKET_PATH { Err(IpcError::PathTooLong { path: path.to_owned(), len }) } else { Ok(()) }
}
