//! `craftcrew-testkit`: test helpers that never spend a subscription or touch real apps.
//!
//! Home for `fake-agent` (a stand-in `claude` / `codex` CLI), `fake-craft` (a stand-in
//! ArtCraft app with a control channel) and shared fixtures. Other crates use it only as a
//! dev-dependency, with `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` pointed at temporary folders.
//!
//! - [`spawn_fake_craft`] starts a fake app on a free port and records every request.
//! - [`make_fake_app_bundle`] makes a `<App>.app` whose executable is `fake-craft`.
//! - [`fake_bin_dir`] makes a folder with `claude` and `codex` that are `fake-agent`, for `PATH`.
//! - [`fake_browser_bin`] is `fake-browser`, a stand-in headless Chromium for `CRAFTCREW_BROWSER`.
//! - [`limit_fixtures_dir`] holds agent outputs with and without a usage limit
//!   (`fixtures/limits/`, expected results in `cases.json`).
//! - [`fixture_commands`] is an app's `engine.commands` (`fixtures/craft/<app>/commands.json`).
//! - [`media`] has small real media files (`fixtures/media/`: PNG, JPEG, WebP, WAV, MP4);
//!   [`fake_ffmpeg`] and [`fake_ffprobe`] are stand-ins that record their arguments and answer with
//!   those files, and `FAKE_WRITE_FILES` makes a fake agent "generate" them into its task folder.
//! - [`FakeElevenLabs`] is a stand-in ElevenLabs API on `127.0.0.1` (`fixtures/tts/elevenlabs/`),
//!   [`FakeEdge`] a stand-in Edge TTS WebSocket (`fixtures/tts/edge/`).

mod bundle;
pub mod fake_agent;
pub mod fake_agent_run;
pub mod fake_browser;
pub mod fake_craft;
pub mod fake_deps;
pub mod fake_ffmpeg_skill;
pub mod fake_image;
pub mod fake_media;
pub mod fake_tts;
pub mod media;
pub mod png;
mod releases;
mod spawn;

use std::path::PathBuf;

pub use bundle::{
    fake_afconvert, fake_afplay, fake_cargo, fake_curl, fake_ffmpeg, fake_ffprobe, fake_launchctl, fake_osascript, make_fake_app_bundle,
    make_fake_git_repo, make_fake_portable_install, set_fake_bundle_commands,
};
pub use fake_craft::{fixture_commands, fixture_headless_commands};
// The probe stand-ins of `media.info` keep their module path: `bundle` has stand-ins of the same names.
pub use fake_media::{probe_sound, probe_video_with_sound, set_fake_probe};
pub use fake_tts::{EDGE_HELLO_MP3, FakeEdge, FakeEdgeConnection, FakeEdgeOptions, FakeElevenLabs, FakeRequest};
/// macOS on Apple silicon: tests that build `.app` bundles look for them as on a Mac, also when
/// they run on Linux.
pub const MAC_PLATFORM: craftcrew_proto::ipc::Platform =
    craftcrew_proto::ipc::Platform { os: craftcrew_proto::ipc::Os::MacOs, arch: craftcrew_proto::ipc::Arch::Aarch64 };

/// Linux on x86_64: tests of the portable installs, also on a Mac.
pub const LINUX_PLATFORM: craftcrew_proto::ipc::Platform =
    craftcrew_proto::ipc::Platform { os: craftcrew_proto::ipc::Os::Linux, arch: craftcrew_proto::ipc::Arch::X86_64 };

pub use releases::{
    make_fake_portable_release, make_fake_release, make_fake_release_with_broken_cli, release_at, release_fixture, write_releases, write_sums,
};
pub use spawn::{
    FakeCraft, FakeCraftConfig, SpawnAuth, fake_agent_bin, fake_bin_dir, fake_browser_bin, fake_craft_bin, fake_ffmpeg_skill_bin, link_fake_agents,
    spawn_fake_craft,
};

/// `fixtures/<agent>/<name>.jsonl`: what `claude -p --output-format stream-json` / `codex exec
/// --json` print (`success`, `mcp-tools`, `max-turns` / `error`, `limit`), for `FAKE_FIXTURE`.
pub fn agent_fixture(agent: craftcrew_proto::AgentKind, name: &str) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures")).join(agent.as_str()).join(format!("{name}.jsonl"))
}

/// What `claude -p --output-format stream-json` prints for a run that used up its turns (`max`)
/// in the conversation `session`: it starts, says `said`, and ends with `error_max_turns`, as
/// `fixtures/claude/max-turns.jsonl` does. For a run of `FAKE_FIXTURE_DIR` (write it as
/// `NN.jsonl`), where each run needs a session and an answer of its own.
pub fn claude_out_of_turns(session: &str, said: &str, max: u32) -> String {
    use serde_json::json;
    let usage = json!({"input_tokens": 12, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 31_000, "output_tokens": 180, "service_tier": "standard"});
    let lines = [
        json!({"type": "system", "subtype": "init", "cwd": "/tmp", "session_id": session, "tools": ["Read"], "mcp_servers": [], "model": "claude-opus-5-5",
            "permissionMode": "default", "apiKeySource": "none", "claude_code_version": "2.1.296", "output_style": "default", "uuid": "0e1f2a3b-4c5d-4e6f-8a9b-0c1d2e3f4a5b"}),
        json!({"type": "assistant", "message": {"model": "claude-opus-5-5", "id": "msg_01Turns", "type": "message", "role": "assistant",
            "content": [{"type": "text", "text": said}], "stop_reason": null, "stop_sequence": null, "usage": usage},
            "parent_tool_use_id": null, "session_id": session, "uuid": "00000000-0000-4000-8000-000000000001"}),
        json!({"type": "result", "subtype": "error_max_turns", "is_error": true, "duration_ms": 1591, "duration_api_ms": 1530, "num_turns": max,
            "stop_reason": null, "session_id": session, "total_cost_usd": 0, "usage": usage, "errors": [format!("Reached maximum number of turns ({max})")]}),
    ];
    lines.iter().map(serde_json::Value::to_string).collect::<Vec<_>>().join("\n") + "\n"
}

/// `fixtures/real/<agent>.jsonl`: what the real CLI printed (`cargo xtask record-fixtures`).
pub fn real_agent_fixture(agent: craftcrew_proto::AgentKind) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/real")).join(format!("{}.jsonl", agent.as_str()))
}

/// `fixtures/limits/`: what `claude` / `codex` print when a usage limit is reached (and ordinary
/// errors that are not one), with the expected `detect_limit` results in `cases.json`.
pub fn limit_fixtures_dir() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/limits"))
}

/// Whether this process was started with SIGINT ignored, as every `cmd &` of a non-interactive
/// shell and everything under `nohup` is. Its children inherit that, so an agent stopped with
/// SIGINT goes on until SIGTERM; a test about stopping asks here which of the two it must see.
/// Found by a probe: an `sh` that sends itself SIGINT lives on only when the signal is ignored.
pub fn sigint_ignored() -> bool {
    if cfg!(not(unix)) {
        return false;
    }
    std::process::Command::new("/bin/sh")
        .args(["-c", "kill -INT $$; echo ignored"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .is_ok_and(|out| out.stdout.starts_with(b"ignored"))
}

/// Ports for tests come from one counter, so no two calls in a test process get the same one.
static NEXT_PORT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

/// The `n`-th port of this process's range: 20000–39999, outside the range the OS hands out for
/// port 0 (49152+ on macOS), so listeners other tests open meanwhile cannot take it.
fn port_at(n: u16) -> u16 {
    let base = (std::process::id() % 200) as u16 * 100;
    20_000 + (base + n % 20_000) % 20_000
}

fn is_free(port: u16) -> bool {
    std::net::TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// A port for a test to configure: unique within this test process and free right now.
pub fn unused_port() -> u16 {
    loop {
        let port = port_at(NEXT_PORT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        if is_free(port) {
            return port;
        }
    }
}

/// `n` free ports for one test's apps, from a block of consecutive ports that no other call gets,
/// with room to spare after them. An app whose port is taken moves up to the next free one
/// (`manage::assign_port`); in a block it stays among the test's own ports instead of landing on
/// a port another test, running at the same time, has configured.
pub fn unused_ports(n: usize) -> Vec<u16> {
    const SPARE: u16 = 10;
    let len = u16::try_from(n).unwrap_or(u16::MAX).saturating_add(SPARE);
    loop {
        let first = NEXT_PORT.fetch_add(len, std::sync::atomic::Ordering::Relaxed);
        let free: Vec<u16> = (first..first.wrapping_add(len)).map(port_at).filter(|p| is_free(*p)).take(n).collect();
        if free.len() == n {
            return free;
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TestkitError {
    #[error("cannot build fake-craft: {0}")]
    Build(String),
    #[error("cannot build fake-agent: {0}")]
    BuildAgent(String),
    #[error("cannot build fake-browser: {0}")]
    BuildBrowser(String),
    #[error("cannot start fake-craft: {0}")]
    Spawn(std::io::Error),
    #[error("fake-craft did not report its port within {timeout_s} s; stderr:\n{stderr}")]
    NotReady { timeout_s: u64, stderr: String },
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("invalid JSON in {path}: {source}")]
    Json { path: PathBuf, source: serde_json::Error },
}
