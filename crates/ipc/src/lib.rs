//! `orkestar-ipc` (L1): the local protocol between `ork daemon` and its clients.
//!
//! JSON lines over the Unix socket `~/.orkestar/ork.sock` (messages in
//! [`orkestar_proto::ipc`]): [`frame`] reads and writes them, [`Client`] sends requests and
//! receives pushes, [`Server`] serves a [`Handler`] with one thread per connection. Depends only
//! on `orkestar-proto`, so the thin UI can use it.

mod client;
pub mod frame;
mod server;

use std::path::PathBuf;

pub use client::Client;
pub use server::{Ctx, Handler, Server, ServerHandle};

/// Longest Unix socket path (macOS `sun_path` holds 104 bytes with the terminating NUL).
pub const MAX_SOCKET_PATH: usize = 103;

#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("veza sa daemon-om: {0}")]
    Io(#[from] std::io::Error),
    #[error("neispravna poruka: {0}")]
    Json(#[from] serde_json::Error),
    #[error("poruka je duža od {} bajtova", frame::MAX_LINE)]
    TooLong,
    #[error("ne mogu da se povežem na {path}: {source}")]
    Connect { path: PathBuf, source: std::io::Error },
    #[error("ne mogu da otvorim socket {path}: {source}")]
    Bind { path: PathBuf, source: std::io::Error },
    #[error("putanja do socket-a je predugačka ({len} bajtova, najviše {MAX_SOCKET_PATH}): {path}")]
    PathTooLong { path: PathBuf, len: usize },
    #[error("daemon je zatvorio vezu")]
    Closed,
    #[error("daemon nije odgovorio za {0} s")]
    Timeout(u64),
    #[error("daemon govori protokol {daemon}, a ovaj klijent {client}; zaustavi ga sa `ork daemon --stop`")]
    Protocol { daemon: u32, client: u32 },
    /// The daemon answered with an error.
    #[error("{0}")]
    Remote(String),
}

fn check_socket_path(path: &std::path::Path) -> Result<(), IpcError> {
    let len = path.as_os_str().len();
    if len > MAX_SOCKET_PATH { Err(IpcError::PathTooLong { path: path.to_owned(), len }) } else { Ok(()) }
}
