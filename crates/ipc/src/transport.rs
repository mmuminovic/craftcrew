//! The byte stream under the protocol, one per platform behind the same small interface:
//! [`Stream`] (`Read + Write`, cloneable, `shutdown`, a write timeout) and [`Listener`] (a
//! non-blocking `accept`).
//!
//! - Unix: the socket file `~/.craftcrew/craftcrew.sock` (0600), `std`'s `UnixStream`.
//! - Windows: the named pipe `\\.\pipe\craftcrew-<hash of the socket path>` ([`pipe_name`]),
//!   through `interprocess`. Its pipes have no timeouts and no `shutdown`, so a stream works
//!   non-blocking underneath and waits itself: a read sees the end once [`Stream::shutdown`] was
//!   called (by this side), a write gives up after the write timeout.

use std::path::Path;

/// The name of the local socket for `socket` (the Unix socket path, `<CRAFTCREW_HOME>/craftcrew.sock`):
/// `craftcrew-<FNV-1a of the path, 16 hex digits>`. Daemons of different homes (tests) get
/// different pipes; the hash is the same in every build, so a newer client finds an older daemon.
pub fn pipe_name(socket: &Path) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in socket.as_os_str().as_encoded_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("craftcrew-{hash:016x}")
}

#[cfg(unix)]
pub(crate) use unix::{Listener, Stream};
#[cfg(windows)]
pub(crate) use windows::{Listener, Stream};

#[cfg(unix)]
mod unix {
    use std::fs::Permissions;
    use std::io::{self, Read, Write};
    use std::net::Shutdown;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::Path;
    use std::time::Duration;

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
        /// Listen on `path`, readable and writable only by the user (0600), accepting without
        /// blocking. A file already there is an error.
        pub fn bind(path: &Path) -> io::Result<Self> {
            let listener = UnixListener::bind(path)?;
            std::fs::set_permissions(path, Permissions::from_mode(0o600))?;
            listener.set_nonblocking(true)?;
            Ok(Self(listener))
        }

        /// A waiting connection (a blocking stream), or `WouldBlock`.
        pub fn accept(&self) -> io::Result<Stream> {
            let (stream, _) = self.0.accept()?;
            // Accepted sockets inherit the listener's non-blocking mode on macOS.
            stream.set_nonblocking(false)?;
            Ok(Stream(stream))
        }
    }
}

#[cfg(windows)]
mod windows {
    use std::io::{self, ErrorKind, Read, Write};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::{Duration, Instant};

    use interprocess::TryClone as _;
    use interprocess::local_socket::prelude::*;
    use interprocess::local_socket::{GenericNamespaced, ListenerNonblockingMode, ListenerOptions};

    use super::pipe_name;

    /// The longest pause between two looks at a quiet pipe.
    const MAX_WAIT: Duration = Duration::from_millis(20);

    fn name(path: &Path) -> io::Result<interprocess::local_socket::Name<'static>> {
        pipe_name(path).to_ns_name::<GenericNamespaced>().map(|n| n.into_owned())
    }

    pub struct Stream {
        pipe: interprocess::local_socket::Stream,
        /// Set by `shutdown` on any clone: reads end, writes fail.
        closed: Arc<AtomicBool>,
        write_timeout: Arc<Mutex<Option<Duration>>>,
    }

    impl Stream {
        fn wrap(pipe: interprocess::local_socket::Stream) -> io::Result<Self> {
            pipe.set_nonblocking(true)?;
            Ok(Self { pipe, closed: Arc::default(), write_timeout: Arc::default() })
        }

        pub fn connect(path: &Path) -> io::Result<Self> {
            Self::wrap(interprocess::local_socket::Stream::connect(name(path)?)?)
        }

        pub fn try_clone(&self) -> io::Result<Self> {
            Ok(Self { pipe: self.pipe.try_clone()?, closed: Arc::clone(&self.closed), write_timeout: Arc::clone(&self.write_timeout) })
        }

        /// Readers on every clone see the end at their next look (pipes have no `shutdown`).
        pub fn shutdown(&self) {
            self.closed.store(true, Ordering::SeqCst);
        }

        pub fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
            *self.write_timeout.lock().unwrap_or_else(PoisonError::into_inner) = timeout;
            Ok(())
        }

        fn is_closed(&self) -> bool {
            self.closed.load(Ordering::SeqCst)
        }
    }

    /// Sleep a little longer each time nothing came, up to [`MAX_WAIT`].
    fn wait(pause: &mut Duration) {
        std::thread::sleep(*pause);
        *pause = (*pause * 2).min(MAX_WAIT);
    }

    impl Read for Stream {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let mut pause = Duration::from_millis(1);
            loop {
                if self.is_closed() {
                    return Ok(0);
                }
                match (&self.pipe).read(buf) {
                    Err(e) if e.kind() == ErrorKind::WouldBlock => wait(&mut pause),
                    Err(e) if e.kind() == ErrorKind::BrokenPipe => return Ok(0),
                    other => return other,
                }
            }
        }
    }

    impl Write for Stream {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let deadline = self.write_timeout.lock().unwrap_or_else(PoisonError::into_inner).map(|t| Instant::now() + t);
            let mut pause = Duration::from_millis(1);
            loop {
                if self.is_closed() {
                    return Err(io::Error::new(ErrorKind::BrokenPipe, "the connection was closed"));
                }
                match (&self.pipe).write(buf) {
                    Ok(0) if !buf.is_empty() => {}
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                    other => return other,
                }
                if deadline.is_some_and(|d| Instant::now() >= d) {
                    return Err(io::Error::new(ErrorKind::TimedOut, "the other side does not read"));
                }
                wait(&mut pause);
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            (&self.pipe).flush()
        }
    }

    pub struct Listener(interprocess::local_socket::Listener);

    impl Listener {
        /// Create the pipe (only the user's processes reach it), accepting without blocking.
        pub fn bind(path: &Path) -> io::Result<Self> {
            ListenerOptions::new().name(name(path)?).nonblocking(ListenerNonblockingMode::Accept).create_sync().map(Self)
        }

        /// A waiting connection, or `WouldBlock`.
        pub fn accept(&self) -> io::Result<Stream> {
            Stream::wrap(self.0.accept()?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe_names_follow_the_home() {
        let a = pipe_name(Path::new("/Users/ana/.craftcrew/craftcrew.sock"));
        assert_eq!(a, pipe_name(Path::new("/Users/ana/.craftcrew/craftcrew.sock")), "the same home, the same pipe");
        assert_ne!(a, pipe_name(Path::new("/tmp/test-1/home/craftcrew.sock")));
        assert!(a.starts_with("craftcrew-") && a.len() == "craftcrew-".len() + 16, "{a}");
        // FNV-1a 64 of "" and "a" (published test vectors): the name never depends on the build.
        assert_eq!(pipe_name(Path::new("")), "craftcrew-cbf29ce484222325");
        assert_eq!(pipe_name(Path::new("a")), "craftcrew-af63dc4c8601ec8c");
    }
}
