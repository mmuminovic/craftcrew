//! The byte stream under the protocol: [`Stream`] (`Read + Write`, cloneable, `shutdown`, a write
//! timeout) and [`Listener`] (a non-blocking `accept`), on the socket file
//! `~/.craftcrew/craftcrew.sock`.
//!
//! - Unix: `std`'s `UnixStream`; the file is 0600.
//! - Windows: an AF_UNIX socket too (Windows 10 1803 and newer), through `uds_windows`, with the
//!   same API. The file sits in the user's own profile folder, whose permissions keep other users
//!   out. Named pipes were used before: in non-blocking mode a read with no data waiting came back
//!   as the end of the stream, so every connection closed at once.

use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::path::Path;
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(windows)]
use uds_windows::{UnixListener, UnixStream};

pub struct Stream(UnixStream);

impl Stream {
    pub fn connect(path: &Path) -> io::Result<Self> {
        UnixStream::connect(path).map(Self)
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        self.0.try_clone().map(Self)
    }

    /// Both directions: a reader on any clone sees the end, the peer too.
    pub fn shutdown(&self) {
        let _ = self.0.shutdown(Shutdown::Both);
    }

    pub fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.0.set_write_timeout(timeout)
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

pub struct Listener(UnixListener);

impl Listener {
    /// Listen on `path` (Unix: readable and writable only by the user, 0600), accepting without
    /// blocking. A file already there is an error.
    pub fn bind(path: &Path) -> io::Result<Self> {
        let listener = UnixListener::bind(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        }
        listener.set_nonblocking(true)?;
        Ok(Self(listener))
    }

    /// A waiting connection (a blocking stream), or `WouldBlock`.
    pub fn accept(&self) -> io::Result<Stream> {
        let (stream, _) = self.0.accept()?;
        // Accepted sockets inherit the listener's non-blocking mode (macOS, Winsock).
        stream.set_nonblocking(false)?;
        Ok(Stream(stream))
    }
}
