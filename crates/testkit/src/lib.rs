//! `orkestar-testkit`: test helpers that never spend a subscription or touch real apps.
//!
//! Home for `fake-agent` (a stand-in `claude` / `codex` CLI), `fake-craft` (a stand-in
//! ArtCraft app with a control channel) and shared fixtures. Other crates use it only as a
//! dev-dependency, with `ORKESTAR_HOME` and `ORKESTAR_WORKSPACE` pointed at temporary folders.
//!
//! - [`spawn_fake_craft`] starts a fake app on a free port and records every request.
//! - [`make_fake_app_bundle`] makes a `<App>.app` whose executable is `fake-craft`.
//! - [`fixture_commands`] is an app's `engine.commands` (`fixtures/craft/<app>/commands.json`).

mod bundle;
pub mod fake_craft;
pub mod png;
mod spawn;

use std::path::PathBuf;

pub use bundle::{fake_launchctl, fake_osascript, make_fake_app_bundle};
pub use fake_craft::fixture_commands;
pub use spawn::{FakeCraft, FakeCraftConfig, fake_craft_bin, spawn_fake_craft};

/// A port for a test to configure: unique within this test process, free right now, and
/// outside the range the OS hands out for port 0 (49152+ on macOS), so listeners other tests
/// open meanwhile cannot take it.
pub fn unused_port() -> u16 {
    use std::sync::atomic::{AtomicU16, Ordering};
    static NEXT: AtomicU16 = AtomicU16::new(0);
    let base = 20_000 + (std::process::id() % 200) as u16 * 100;
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let port = 20_000 + (base - 20_000 + n) % 20_000;
        if std::net::TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TestkitError {
    #[error("ne mogu da napravim fake-craft: {0}")]
    Build(String),
    #[error("ne mogu da pokrenem fake-craft: {0}")]
    Spawn(std::io::Error),
    #[error("fake-craft nije javio port za {timeout_s} s; stderr:\n{stderr}")]
    NotReady { timeout_s: u64, stderr: String },
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("neispravan JSON u {path}: {source}")]
    Json { path: PathBuf, source: serde_json::Error },
}
