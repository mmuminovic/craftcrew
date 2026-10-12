//! `fake-craft`: a stand-in ArtCraft app for tests. It speaks an app's control channel the way
//! `docs/APLIKACIJE.md` describes it, keeps the "document" in memory (the commands it was asked
//! to run) and never touches the real apps.
//!
//! ```text
//! fake-craft --app <ime> [--control <port>] [--control-token-file <putanja>] [--version <v>] [FAJL…]
//! fake-craft mcp --connect <port|host:port> [--app <ime>] [--control-token-file <putanja>]
//! ```
//!
//! - The port also comes from `<APP>_CONTROL_PORT`, as in the real apps; `0` picks a free one.
//!   Readiness is the real apps' stderr line `<app>: control server listening on 127.0.0.1:<port>`.
//! - Authentication (`auth` as the first request) is on for PhotoCraft, and for any app given a
//!   token file. PhotoCraft also reads `PHOTOCRAFT_CONTROL_TOKEN_FILE`.
//! - `FAKE_IDLE_MS` (default 30000, `0` = never) closes idle connections; `FAKE_CRAFT_LOG` is a
//!   JSONL file with every request line received.
//! - Isolation flags the real apps take (`--automation-read-root`, `--library`, `--no-demo`, …)
//!   are accepted and reported in `ui.inspect` → `args`.

mod mcp;
mod server;

use std::fs::OpenOptions;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use orkestar_proto::CraftApp;
use serde_json::Value;

/// Idle connections are closed after this long unless `FAKE_IDLE_MS` says otherwise.
pub const DEFAULT_IDLE_MS: u64 = 30_000;
/// Simultaneous connections, as in every real app.
pub const MAX_CONNECTIONS: usize = 16;

const FIXTURES: [(CraftApp, &str); 6] = [
    (CraftApp::VectorCraft, include_str!("../../fixtures/craft/vectorcraft/commands.json")),
    (CraftApp::PhotoCraft, include_str!("../../fixtures/craft/photocraft/commands.json")),
    (CraftApp::LightCraft, include_str!("../../fixtures/craft/lightcraft/commands.json")),
    (CraftApp::DesignCraft, include_str!("../../fixtures/craft/designcraft/commands.json")),
    (CraftApp::EffectCraft, include_str!("../../fixtures/craft/effectcraft/commands.json")),
    (CraftApp::FilmCraft, include_str!("../../fixtures/craft/filmcraft/commands.json")),
];

/// The `engine.commands` fixture of `app` (`crates/testkit/fixtures/craft/<app>/commands.json`).
pub fn fixture_commands(app: CraftApp) -> Vec<Value> {
    FIXTURES.iter().find(|(a, _)| *a == app).and_then(|(_, text)| serde_json::from_str::<Vec<Value>>(text).ok()).unwrap_or_default()
}

/// The version on each repo's HEAD (`docs/APLIKACIJE.md`), used when `--version` is not given.
pub fn default_version(app: CraftApp) -> &'static str {
    match app {
        CraftApp::VectorCraft => "0.9.0",
        CraftApp::PhotoCraft => "0.7.0",
        CraftApp::EffectCraft => "0.8.0",
        CraftApp::LightCraft | CraftApp::DesignCraft | CraftApp::FilmCraft => "0.6.0",
    }
}

/// How one app's channel differs from the others (`docs/APLIKACIJE.md` › Ograničenja veze).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub app: CraftApp,
    /// Longest request line accepted.
    pub max_line: usize,
    /// `max_line` counts the newline (PhotoCraft) or not (the others).
    pub max_line_includes_newline: bool,
    /// The first request must be `auth` even without a token file (PhotoCraft).
    pub token_by_default: bool,
    /// A line that is not a request gets an error but the connection stays open (PhotoCraft).
    pub bad_json_keeps_open: bool,
}

impl Profile {
    pub fn of(app: CraftApp) -> Self {
        let photocraft = app == CraftApp::PhotoCraft;
        Self {
            app,
            max_line: if photocraft { 1 << 20 } else { 4 << 20 },
            max_line_includes_newline: photocraft,
            token_by_default: photocraft,
            bad_json_keeps_open: photocraft,
        }
    }
}

/// `n` random bytes as lowercase hex (control tokens are 32 bytes = 64 hex digits).
pub fn random_hex(n: usize) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut out = String::with_capacity(n * 2);
    while out.len() < n * 2 {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
        h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out.truncate(n * 2);
    out
}

/// A 64-digit hex control token (any case; stored lowercase).
fn valid_token(token: &str) -> Option<String> {
    (token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit())).then(|| token.to_ascii_lowercase())
}

/// Read the token file, or create it (0600) with a new token, as PhotoCraft does.
fn load_or_create_token(app: CraftApp, path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            valid_token(text.trim()).ok_or_else(|| "cannot configure control authentication: the token file holds no 64-digit hex token".into())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let token = random_hex(32);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("cannot configure control authentication: {e}"))?;
            }
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)
                .map_err(|e| format!("cannot configure control authentication: {e}"))?;
            writeln!(file, "{token}").map_err(|e| format!("cannot configure control authentication: {e}"))?;
            eprintln!("{app}: control token file: {}", path.display());
            Ok(token)
        }
        Err(e) => Err(format!("cannot configure control authentication: {e}")),
    }
}

/// Value flags the real apps take for isolation and confinement; accepted and reported.
const VALUE_FLAGS: &[&str] = &["--automation-read-root", "--automation-write-root", "--library", "--data-dir"];
/// Switches the real apps take; accepted and reported.
const SWITCHES: &[&str] = &["--no-demo", "--empty", "--no-recover", "--memory", "--demo", "--sample"];

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Serve { app: CraftApp, port: Option<u16>, token_file: Option<PathBuf>, version: String, args: Vec<String> },
    PrintVersion { app: CraftApp, version: String },
    Mcp { app: CraftApp, connect: String, token_file: Option<PathBuf> },
}

fn parse(args: &[String], env: &dyn Fn(&str) -> Option<String>) -> Result<Command, String> {
    if args.first().map(String::as_str) == Some("mcp") {
        return parse_mcp(args.get(1..).unwrap_or_default());
    }
    let mut app = None;
    let mut port = None;
    let mut token_file = None;
    let mut version = None;
    let mut print_version = false;
    let mut it = args.iter().peekable();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} traži vrednost"));
        match arg.as_str() {
            "--app" => app = Some(value("--app")?.parse::<CraftApp>().map_err(|e| e.to_string())?),
            "--control" => port = Some(value("--control")?.parse::<u16>().map_err(|_| "--control traži port (0–65535)".to_owned())?),
            "--control-token-file" => token_file = Some(PathBuf::from(value("--control-token-file")?)),
            // `--version V` sets the version; a bare `--version` prints it, like the real apps.
            "--version" => match it.next_if(|v| !v.starts_with("--")) {
                Some(v) => version = Some(v.clone()),
                None => print_version = true,
            },
            flag if VALUE_FLAGS.contains(&flag) => {
                value(flag)?;
            }
            flag if SWITCHES.contains(&flag) => {}
            flag if flag.starts_with("--") => return Err(format!("nepoznata opcija {flag}")),
            _ => {}
        }
    }
    let app = app.ok_or("nedostaje --app <ime>")?;
    let version = version.unwrap_or_else(|| default_version(app).to_owned());
    if print_version {
        return Ok(Command::PrintVersion { app, version });
    }
    let upper = app.as_str().to_ascii_uppercase();
    let env_nonempty = |key: &str| env(key).filter(|v| !v.trim().is_empty());
    if port.is_none()
        && let Some(v) = env_nonempty(&format!("{upper}_CONTROL_PORT"))
    {
        port = Some(v.trim().parse::<u16>().map_err(|_| format!("{upper}_CONTROL_PORT nije port: {v}"))?);
    }
    if token_file.is_none() && app == CraftApp::PhotoCraft {
        token_file = env_nonempty("PHOTOCRAFT_CONTROL_TOKEN_FILE").map(PathBuf::from);
    }
    Ok(Command::Serve { app, port, token_file, version, args: args.to_vec() })
}

fn parse_mcp(args: &[String]) -> Result<Command, String> {
    let mut app = CraftApp::VectorCraft;
    let mut connect = None;
    let mut token_file = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} traži vrednost"));
        match arg.as_str() {
            "--app" => app = value("--app")?.parse::<CraftApp>().map_err(|e| e.to_string())?,
            "--connect" => connect = Some(value("--connect")?),
            "--control-token-file" => token_file = Some(PathBuf::from(value("--control-token-file")?)),
            other => return Err(format!("nepoznata opcija za mcp: {other}")),
        }
    }
    let connect = connect.ok_or("mcp traži --connect <port|host:port>")?;
    let connect = if connect.parse::<u16>().is_ok() { format!("127.0.0.1:{connect}") } else { connect };
    Ok(Command::Mcp { app, connect, token_file })
}

/// Entry point of the `fake-craft` binary.
pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse(&args, &|key| std::env::var(key).ok()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("fake-craft: {e}");
            return ExitCode::from(2);
        }
    };
    let result = match command {
        Command::PrintVersion { app, version } => {
            println!("{app} {version}");
            Ok(())
        }
        Command::Mcp { app, connect, token_file } => mcp::run(app, &connect, token_file.as_deref()),
        Command::Serve { app, port, token_file, version, args } => {
            let profile = Profile::of(app);
            let token = match (&token_file, profile.token_by_default) {
                (Some(path), _) => match load_or_create_token(app, path) {
                    Ok(t) => Some(t),
                    Err(e) => {
                        eprintln!("{app}: {e}");
                        return ExitCode::from(2);
                    }
                },
                (None, true) => {
                    let token = random_hex(32);
                    eprintln!("{app}: control token: {token}");
                    Some(token)
                }
                (None, false) => None,
            };
            let idle = std::env::var("FAKE_IDLE_MS").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(DEFAULT_IDLE_MS);
            let config = server::Config {
                profile,
                port,
                token,
                version,
                idle: (idle > 0).then(|| Duration::from_millis(idle)),
                log: std::env::var_os("FAKE_CRAFT_LOG").filter(|v| !v.is_empty()).map(PathBuf::from),
                args,
            };
            server::run(config)
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fake-craft: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_owned).collect()
    }

    fn no_env(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn parses_serve_flags() {
        let c =
            parse(&args("--app photocraft --control 7878 --control-token-file /t --version 0.7.1 --library /l --no-demo a.psd"), &no_env).unwrap();
        let Command::Serve { app, port, token_file, version, .. } = c else { panic!("{c:?}") };
        assert_eq!((app, port, token_file, version.as_str()), (CraftApp::PhotoCraft, Some(7878), Some(PathBuf::from("/t")), "0.7.1"));
    }

    #[test]
    fn port_and_token_file_from_env() {
        let env = |k: &str| match k {
            "VECTORCRAFT_CONTROL_PORT" => Some("7979".to_owned()),
            "PHOTOCRAFT_CONTROL_PORT" => Some(" ".to_owned()),
            "PHOTOCRAFT_CONTROL_TOKEN_FILE" => Some("/tok".to_owned()),
            _ => None,
        };
        let Command::Serve { port, version, .. } = parse(&args("--app vectorcraft"), &env).unwrap() else { panic!() };
        assert_eq!((port, version.as_str()), (Some(7979), "0.9.0"));
        let Command::Serve { port, .. } = parse(&args("--app vectorcraft --control 1"), &env).unwrap() else { panic!() };
        assert_eq!(port, Some(1), "the flag wins");
        let Command::Serve { port, token_file, .. } = parse(&args("--app photocraft"), &env).unwrap() else { panic!() };
        assert_eq!((port, token_file), (None, Some(PathBuf::from("/tok"))));
    }

    #[test]
    fn bare_version_prints() {
        assert_eq!(
            parse(&args("--app lightcraft --version 1.2.3 --version"), &no_env).unwrap(),
            Command::PrintVersion { app: CraftApp::LightCraft, version: "1.2.3".into() }
        );
    }

    #[test]
    fn mistakes_are_reported_in_serbian() {
        assert!(parse(&args("--control 1"), &no_env).unwrap_err().contains("nedostaje --app"));
        assert!(parse(&args("--app gimp"), &no_env).unwrap_err().contains("dozvoljene vrednosti: vectorcraft"));
        assert!(parse(&args("--app filmcraft --control abc"), &no_env).unwrap_err().contains("--control traži port"));
        assert!(parse(&args("--app filmcraft --bogus"), &no_env).unwrap_err().contains("nepoznata opcija --bogus"));
        assert!(parse(&args("mcp"), &no_env).unwrap_err().contains("--connect"));
    }

    #[test]
    fn mcp_connect_port_means_loopback() {
        assert_eq!(
            parse(&args("mcp --connect 7980 --app lightcraft"), &no_env).unwrap(),
            Command::Mcp { app: CraftApp::LightCraft, connect: "127.0.0.1:7980".into(), token_file: None }
        );
    }

    #[test]
    fn profiles_follow_the_docs() {
        let pc = Profile::of(CraftApp::PhotoCraft);
        assert_eq!((pc.max_line, pc.max_line_includes_newline, pc.token_by_default, pc.bad_json_keeps_open), (1 << 20, true, true, true));
        for app in CraftApp::ALL.iter().filter(|a| **a != CraftApp::PhotoCraft) {
            let p = Profile::of(*app);
            assert_eq!((p.max_line, p.token_by_default, p.bad_json_keeps_open), (4 << 20, false, false), "{app}");
        }
    }

    #[test]
    fn every_app_has_a_fixture_with_open_and_export() {
        for app in CraftApp::ALL {
            let cmds = fixture_commands(*app);
            assert!(cmds.len() >= 10, "{app}: {}", cmds.len());
            let ids: Vec<&str> = cmds.iter().filter_map(|c| c["id"].as_str()).collect();
            assert!(ids.iter().any(|id| id.contains("open") || id.contains("import")), "{app}: {ids:?}");
            assert!(ids.iter().any(|id| id.contains("export") || id.contains("save") || id.contains("render")), "{app}: {ids:?}");
            for c in &cmds {
                for key in ["id", "label", "menu", "shortcut", "params", "enabled"] {
                    assert!(c.get(key).is_some(), "{app}: {c} lacks {key}");
                }
            }
        }
    }

    #[test]
    fn tokens() {
        let t = random_hex(32);
        assert_eq!(t.len(), 64);
        assert_eq!(valid_token(&t.to_ascii_uppercase()), Some(t.clone()));
        assert_eq!(valid_token("abc"), None);
        assert_ne!(random_hex(32), t);
    }
}
