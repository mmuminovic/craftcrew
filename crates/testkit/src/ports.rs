//! Ports for tests, leased across processes.
//!
//! Tests configure ports for the fake apps (26 for one sandbox with every app), and several test
//! processes run at once: the binaries of one `cargo test`, and other checkouts of the repository
//! testing beside it. A port is therefore taken from a chunk of the range 20000–39999 that this
//! process holds a lock on: a file in a folder every test process of this user shares
//! (`<temp>/craftcrew-test-ports/`), locked for as long as the process lives. The system drops
//! the lock when the process ends, however it ends, so nothing is left to clean up. The range is
//! outside the one the OS hands out for port 0 (49152+ on macOS, 32768+ on Linux for most of it),
//! so listeners other tests open meanwhile do not take a leased port.

use std::fs::File;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

/// The first leased port, and how many there are.
const FIRST: u16 = 20_000;
const PORTS: u16 = 20_000;
/// Ports in one chunk: one sandbox with every app and room to move up (`unused_ports`).
const CHUNK: u16 = 40;
const CHUNKS: u16 = PORTS / CHUNK;

/// The chunks one process holds, and where it is in them.
#[derive(Debug)]
pub(crate) struct Leases {
    dir: PathBuf,
    /// The lock files, held until the process ends.
    held: Vec<(u16, File)>,
    /// The chunk single ports come from, and the next port of it.
    singles: Option<(u16, u16)>,
    /// Where the search for a free chunk goes on.
    next: u16,
    /// Without the shared folder (it cannot be made): chunks by the process id, as before.
    unlocked: bool,
}

impl Leases {
    pub(crate) fn new(dir: PathBuf) -> Self {
        let unlocked = std::fs::create_dir_all(&dir).is_err();
        // Processes start their search in different places, so they seldom ask for the same chunk.
        let next = (std::process::id() % u32::from(CHUNKS)) as u16;
        Self { dir, held: Vec::new(), singles: None, next, unlocked }
    }

    /// The chunk `index` is this process's from now on; `false` when another process holds it.
    fn take(&mut self, index: u16) -> bool {
        if self.held.iter().any(|(held, _)| *held == index) {
            return false;
        }
        if self.unlocked {
            return true;
        }
        let path = self.dir.join(format!("{index:03}.lock"));
        let Ok(file) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path) else { return false };
        if file.try_lock().is_err() {
            return false;
        }
        self.held.push((index, file));
        true
    }

    /// `count` chunks in a row that no process held; the first one's index.
    fn lease(&mut self, count: u16) -> Option<u16> {
        for _ in 0..CHUNKS {
            let first = self.next;
            self.next = (self.next + count) % CHUNKS;
            if first + count > CHUNKS {
                continue;
            }
            let before = self.held.len();
            if (first..first + count).all(|index| self.take(index)) {
                return Some(first);
            }
            // The ones of this try go back to the others.
            self.held.truncate(before);
        }
        None
    }

    /// One port no other call gets, free right now.
    pub(crate) fn port(&mut self) -> Option<u16> {
        for _ in 0..PORTS {
            let (chunk, at) = match self.singles {
                Some((chunk, at)) if at < CHUNK => (chunk, at),
                _ => (self.lease(1)?, 0),
            };
            self.singles = Some((chunk, at + 1));
            let port = FIRST + chunk * CHUNK + at;
            if is_free(port) {
                return Some(port);
            }
        }
        None
    }

    /// `n` free ports from chunks of their own, with at least `spare` ports after them that no
    /// other call gets.
    pub(crate) fn block(&mut self, n: u16, spare: u16) -> Option<Vec<u16>> {
        let count = n.saturating_add(spare).div_ceil(CHUNK).max(1);
        for _ in 0..CHUNKS {
            let first = FIRST + self.lease(count)? * CHUNK;
            let free: Vec<u16> = (first..first + count * CHUNK).filter(|p| is_free(*p)).take(usize::from(n)).collect();
            if free.len() == usize::from(n) {
                return Some(free);
            }
        }
        None
    }
}

fn is_free(port: u16) -> bool {
    std::net::TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// The folder the lock files are in: the same for every test process of this user.
fn shared_dir() -> PathBuf {
    std::env::temp_dir().join("craftcrew-test-ports")
}

fn leases<T>(with: impl FnOnce(&mut Leases) -> T) -> T {
    static LEASES: Mutex<Option<Leases>> = Mutex::new(None);
    let mut guard = LEASES.lock().unwrap_or_else(PoisonError::into_inner);
    with(guard.get_or_insert_with(|| Leases::new(shared_dir())))
}

/// A port for a test to configure: no other call in this or another test process gets it, and
/// it is free right now.
pub fn unused_port() -> u16 {
    // Every chunk held by others (hundreds of test processes at once) cannot be waited out: ask
    // the system, as a last resort.
    leases(Leases::port).unwrap_or_else(any_free_port)
}

/// `n` free ports for one test's apps, from chunks of consecutive ports that no other call gets
/// (in this or another test process), with room to spare after them. An app whose port is taken
/// moves up to the next free one (`manage::assign_port`); in its own chunk it stays among the
/// test's ports instead of landing on a port another test, running at the same time, has
/// configured.
pub fn unused_ports(n: usize) -> Vec<u16> {
    const SPARE: u16 = 10;
    let n = u16::try_from(n).unwrap_or(u16::MAX);
    leases(|l| l.block(n, SPARE)).unwrap_or_else(|| (0..n).map(|_| any_free_port()).collect())
}

/// A port the system says is free (it may hand it to somebody else later).
fn any_free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map_or(FIRST, |a| a.port())
}

/// The folder for the tests of this module: leases of their own.
#[cfg(test)]
fn test_dir() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("ports");
    (tmp, dir)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn chunk_of(port: u16) -> u16 {
        (port - FIRST) / CHUNK
    }

    /// Two `Leases` on one folder are two test processes: each has its own open lock files.
    #[test]
    fn two_processes_never_get_the_same_ports() {
        let (_tmp, dir) = test_dir();
        let (mut a, mut b) = (Leases::new(dir.clone()), Leases::new(dir.clone()));
        // The same starting point: the worst case, both ask for the same chunks.
        b.next = a.next;
        let mut seen = BTreeSet::new();
        for _ in 0..6 {
            for ports in [a.block(26, 10).unwrap(), b.block(26, 10).unwrap(), vec![a.port().unwrap()], vec![b.port().unwrap()]] {
                for port in ports {
                    assert!((FIRST..FIRST + PORTS).contains(&port), "{port}");
                    assert!(seen.insert(port), "{port} was handed out twice");
                }
            }
        }
        let (of_a, of_b): (BTreeSet<u16>, BTreeSet<u16>) = (a.held.iter().map(|(i, _)| *i).collect(), b.held.iter().map(|(i, _)| *i).collect());
        assert!(of_a.is_disjoint(&of_b), "{of_a:?} {of_b:?}");
        // Six blocks and one chunk of single ports each (more when a port in one of them was taken).
        assert!(of_a.len() >= 7 && of_b.len() >= 7, "{of_a:?} {of_b:?}");
    }

    #[test]
    fn a_block_is_consecutive_and_has_room_after_it() {
        let (_tmp, dir) = test_dir();
        let mut leases = Leases::new(dir);
        let ports = leases.block(26, 10).unwrap();
        assert_eq!(ports.len(), 26);
        assert_eq!(ports.iter().map(|p| chunk_of(*p)).collect::<BTreeSet<_>>().len(), 1, "one chunk: {ports:?}");
        // More than a chunk: chunks in a row.
        let many = leases.block(70, 10).unwrap();
        let chunks: Vec<u16> = many.iter().map(|p| chunk_of(*p)).collect::<BTreeSet<_>>().into_iter().collect();
        assert_eq!(chunks.len(), 2, "{many:?}");
        assert_eq!(chunks[1], chunks[0] + 1);
        assert!(leases.held.len() >= 3, "{}", leases.held.len());
    }

    /// The locks themselves, without looking at ports (another program may hold one of them).
    #[test]
    fn the_chunks_of_a_process_that_ended_are_free_again() {
        let (_tmp, dir) = test_dir();
        let mut first = Leases::new(dir.clone());
        first.next = 5;
        assert_eq!(first.lease(2), Some(5));
        let mut second = Leases::new(dir.clone());
        second.next = 5;
        assert_eq!(second.lease(1), Some(7), "5 and 6 are held");
        // The process ends: its files close, the locks go.
        drop(first);
        let mut third = Leases::new(dir);
        third.next = 5;
        assert_eq!(third.lease(2), Some(5));
        assert_eq!(third.lease(2), Some(9), "7 is the second one's; the search goes on after the two it tried");
    }

    #[test]
    fn single_ports_fill_a_chunk_before_the_next_one() {
        let (_tmp, dir) = test_dir();
        let mut leases = Leases::new(dir);
        let ports: Vec<u16> = (0..CHUNK + 3).map(|_| leases.port().unwrap()).collect();
        assert_eq!(ports.iter().collect::<BTreeSet<_>>().len(), ports.len());
        assert!(leases.held.len() >= 2, "{}", leases.held.len());
    }

    /// Without the shared folder the ports still come, from chunks no other call of this process gets.
    #[test]
    fn without_the_shared_folder_ports_still_come() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("a-file");
        std::fs::write(&file, "").unwrap();
        let mut leases = Leases::new(file.join("ports"));
        assert!(leases.unlocked);
        let (a, b) = (leases.block(26, 10).unwrap(), leases.block(26, 10).unwrap());
        assert!(a.iter().all(|p| !b.contains(p)));
        assert!(leases.port().is_some());
    }

    #[test]
    fn the_public_calls_hand_out_different_ports() {
        let block = unused_ports(20);
        let single = unused_port();
        assert_eq!(block.len(), 20);
        assert!(!block.contains(&single));
        assert!(shared_dir().is_dir());
    }
}
