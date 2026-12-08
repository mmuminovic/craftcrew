//! `fake-craft`: a stand-in ArtCraft app for tests. It speaks an app's control channel the way
//! `docs/APPS.md` describes it, keeps the "document" in memory (the commands it was asked
//! to run) and never touches the real apps.
//!
//! ```text
//! fake-craft --app <name> [--control <port>] [--control-token-file <path>] [--version <v>] [FILE…]
//! fake-craft mcp --connect <port|host:port> [--app <name>] [--control-token-file <path>]
//! fake-craft mcp [--headless] [--automation-read-root <dir>] [--automation-write-root <dir>]
//! fake-craft commands [--json] [--app <name>]
//! ```
//!
//! Started as `photocraft-cli` or `lightcraft-cli` it also has their commands that work on files
//! (`convert`, `run`, `batch`, `render`): [`images`].
//!
//! - Started as `<App>.app/Contents/MacOS/<App>` (a symlink made by `make_fake_app_bundle`), it
//!   takes the app from its own name and the version from the bundle's `Info.plist`, so `ps`
//!   shows the bundle's executable like for a real app. Started as `<root>/bin/<app>` of a
//!   portable install (`make_fake_portable_install`), the version comes from
//!   `<root>/craftcrew-install.json`.
//! - The port also comes from `<APP>_CONTROL_PORT`, as in the real apps; `0` picks a free one.
//!   Readiness is the real apps' stderr line `<app>: control server listening on 127.0.0.1:<port>`.
//! - Authentication (`auth` as the first request) is on for PhotoCraft, and for any app given a
//!   token file. PhotoCraft also reads `PHOTOCRAFT_CONTROL_TOKEN_FILE`. FilmCraft with
//!   `FILMCRAFT_CONTROL_TOKEN` wants that token in every request, as 0.13+ does (without it, it
//!   takes requests as earlier versions do), and its `mcp --bridge` sends it.
//! - `FAKE_AUTH` gives the channel another app's way with tokens (for apps that have it, and for
//!   tests of a way no app has yet): `first-env:<VAR>` (`auth {token}` first, the token from `VAR`,
//!   GridCraft), `every:<field>:<VAR>` (the token from `VAR` in every request's `field`),
//!   `app-file:<field>:<path>[:keeps-id]` (the fake makes a token and writes it to `path`, `{port}`
//!   replaced, as CADCraft and WordCraft do; `keeps-id`: a refusal keeps the request's `id`).
//! - `FAKE_DIALECT=command-run`: the channel of TextureCraft and MaterialCraft (`command.run {id,
//!   params}`, `command.list`, no `engine.*` and no `app.quit`; `ui.screenshot` only answers
//!   `{width, height, png}`).
//! - `FAKE_SCREENSHOT_SIZE=<width>x<height>`: the size of `ui.screenshot` PNGs (default 8x6).
//! - `FAKE_JOB_MS=<ms>` (default 0): how long an export (FilmCraft), a render (EffectCraft) or a
//!   bounce (SoundCraft) takes; `FAKE_REPLY_DEADLINE_MS` and `FAKE_JOB_FAIL` with it (`long.rs`).
//! - `FAKE_STARTING_MS=<ms>`: for that long after its start every request is refused with
//!   "<App> is still starting; send the request again", as a slow app does while it loads.
//! - `FAKE_MCP_TOOLS=<n>`: `fake-craft mcp` offers `n` tools, like LightCraft's large server
//!   (`mcp.rs`).
//! - `FAKE_NO_DOCUMENT` (not empty): no document is open; `document.*` commands fail with
//!   "no document open", as VectorCraft's do.
//! - `FAKE_IDLE_MS` (default 30000, `0` = never) closes idle connections (LightCraft with an
//!   error line without `id`, as 0.12+ does); `FAKE_CRAFT_LOG` is a
//!   JSONL file with every request line received.
//! - `engine.commands` lists the app's fixture, or `Contents/Resources/fake-commands.json` of
//!   the bundle it was started from (`set_fake_bundle_commands`), so a test can "update" an app to
//!   a version with other commands.
//! - Isolation flags the real apps take (`--automation-read-root`, `--library`, `--no-demo`, …)
//!   are accepted and reported in `ui.inspect` → `args`.

pub mod images;
mod long;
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

use craftcrew_proto::CraftApp;
use serde_json::Value;

/// Idle connections are closed after this long unless `FAKE_IDLE_MS` says otherwise.
pub const DEFAULT_IDLE_MS: u64 = 30_000;
/// Simultaneous connections, as in every real app.
pub const MAX_CONNECTIONS: usize = 16;

const FIXTURES: [(CraftApp, &str); 17] = [
    (CraftApp::VectorCraft, include_str!("../../fixtures/craft/vectorcraft/commands.json")),
    (CraftApp::PhotoCraft, include_str!("../../fixtures/craft/photocraft/commands.json")),
    (CraftApp::LightCraft, include_str!("../../fixtures/craft/lightcraft/commands.json")),
    (CraftApp::DesignCraft, include_str!("../../fixtures/craft/designcraft/commands.json")),
    (CraftApp::EffectCraft, include_str!("../../fixtures/craft/effectcraft/commands.json")),
    (CraftApp::FilmCraft, include_str!("../../fixtures/craft/filmcraft/commands.json")),
    (CraftApp::FigCraft, include_str!("../../fixtures/craft/figcraft/commands.json")),
    (CraftApp::SoundCraft, include_str!("../../fixtures/craft/soundcraft/commands.json")),
    (CraftApp::DeckCraft, include_str!("../../fixtures/craft/deckcraft/commands.json")),
    (CraftApp::GridCraft, include_str!("../../fixtures/craft/gridcraft/commands.json")),
    (CraftApp::WordCraft, include_str!("../../fixtures/craft/wordcraft/commands.json")),
    (CraftApp::PdfCraft, include_str!("../../fixtures/craft/pdfcraft/commands.json")),
    (CraftApp::CADCraft, include_str!("../../fixtures/craft/cadcraft/commands.json")),
    (CraftApp::SolidCraft, include_str!("../../fixtures/craft/solidcraft/commands.json")),
    (CraftApp::TextureCraft, include_str!("../../fixtures/craft/texturecraft/commands.json")),
    (CraftApp::MaterialCraft, include_str!("../../fixtures/craft/materialcraft/commands.json")),
    (CraftApp::AniCraft, include_str!("../../fixtures/craft/anicraft/commands.json")),
];

/// What each real `<app>-cli` gives headless as its command list (the way in
/// `craftcrew_craft::capabilities::headless_list`), a few real entries in the real shape.
const HEADLESS_FIXTURES: [(CraftApp, &str); 17] = [
    (CraftApp::VectorCraft, include_str!("../../fixtures/craft/vectorcraft/headless-commands.json")),
    (CraftApp::PhotoCraft, include_str!("../../fixtures/craft/photocraft/headless-commands.json")),
    (CraftApp::LightCraft, include_str!("../../fixtures/craft/lightcraft/headless-commands.json")),
    (CraftApp::DesignCraft, include_str!("../../fixtures/craft/designcraft/headless-commands.json")),
    (CraftApp::EffectCraft, include_str!("../../fixtures/craft/effectcraft/headless-commands.json")),
    (CraftApp::FilmCraft, include_str!("../../fixtures/craft/filmcraft/headless-commands.json")),
    (CraftApp::FigCraft, include_str!("../../fixtures/craft/figcraft/headless-commands.json")),
    (CraftApp::SoundCraft, include_str!("../../fixtures/craft/soundcraft/headless-commands.json")),
    (CraftApp::DeckCraft, include_str!("../../fixtures/craft/deckcraft/headless-commands.json")),
    (CraftApp::GridCraft, include_str!("../../fixtures/craft/gridcraft/headless-commands.json")),
    (CraftApp::WordCraft, include_str!("../../fixtures/craft/wordcraft/headless-commands.json")),
    (CraftApp::PdfCraft, include_str!("../../fixtures/craft/pdfcraft/headless-commands.json")),
    (CraftApp::CADCraft, include_str!("../../fixtures/craft/cadcraft/headless-commands.json")),
    (CraftApp::SolidCraft, include_str!("../../fixtures/craft/solidcraft/headless-commands.json")),
    (CraftApp::TextureCraft, include_str!("../../fixtures/craft/texturecraft/headless-commands.json")),
    (CraftApp::MaterialCraft, include_str!("../../fixtures/craft/materialcraft/headless-commands.json")),
    (CraftApp::AniCraft, include_str!("../../fixtures/craft/anicraft/headless-commands.json")),
];

/// The headless command list of `app` as its CLI prints it
/// (`crates/testkit/fixtures/craft/<app>/headless-commands.json`).
pub fn fixture_headless_commands(app: CraftApp) -> &'static str {
    HEADLESS_FIXTURES.iter().find(|(a, _)| *a == app).map_or("[]", |(_, text)| text)
}

/// The file in a fake bundle's `Contents/Resources` that replaces the fixture.
pub const FAKE_COMMANDS_FILE: &str = "fake-commands.json";

/// The `engine.commands` fixture of `app` (`crates/testkit/fixtures/craft/<app>/commands.json`).
pub fn fixture_commands(app: CraftApp) -> Vec<Value> {
    FIXTURES.iter().find(|(a, _)| *a == app).and_then(|(_, text)| serde_json::from_str::<Vec<Value>>(text).ok()).unwrap_or_default()
}

/// The version on each repo's HEAD (`docs/APPS.md`), used when `--version` is not given.
pub fn default_version(app: CraftApp) -> &'static str {
    match app {
        CraftApp::VectorCraft => "0.9.0",
        CraftApp::PhotoCraft => "0.7.0",
        CraftApp::EffectCraft => "0.8.0",
        CraftApp::SoundCraft => "0.7.0",
        CraftApp::MaterialCraft => "0.2.0",
        CraftApp::AniCraft => "0.3.0",
        CraftApp::TextureCraft => "0.4.0",
        CraftApp::SolidCraft => "0.30.1",
        CraftApp::CADCraft => "0.18.0",
        CraftApp::PdfCraft => "0.19.0",
        CraftApp::WordCraft => "0.16.0",
        CraftApp::GridCraft => "0.17.0",
        CraftApp::DeckCraft => "0.16.0",
        CraftApp::LightCraft | CraftApp::DesignCraft | CraftApp::FilmCraft | CraftApp::FigCraft => "0.6.0",
    }
}

/// How one app's channel differs from the others (`docs/APPS.md` › Connection limits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub app: CraftApp,
    /// Longest request line accepted.
    pub max_line: usize,
    /// `max_line` counts the newline (PhotoCraft) or not (the others).
    pub max_line_includes_newline: bool,
    /// The first request must be `auth` even without a token file (PhotoCraft, GridCraft).
    pub token_by_default: bool,
    /// The `auth` token comes from this variable when it is set (GridCraft); the app has no
    /// token-file flag.
    pub token_env: Option<&'static str>,
    /// The app makes its own token on every start and writes it to a file (WordCraft).
    pub own_token: Option<OwnToken>,
    /// A line that is not a request gets an error but the connection stays open (PhotoCraft).
    pub bad_json_keeps_open: bool,
    /// The method `app.quit` asks about a changed document instead of quitting (VectorCraft,
    /// LightCraft, EffectCraft); the others quit at once. `engine.execute app.quit` always asks.
    pub quit_method_asks: bool,
    /// `"wait": false` on `engine.execute` / `ui.menu.invoke` runs the command as a job:
    /// `{job, pending: true}` at once, the result in `jobs.list` (PhotoCraft).
    pub jobs: bool,
    /// An idle connection is closed with an error line without `id` (LightCraft 0.12+); the
    /// others close it without a word.
    pub idle_close_says: bool,
    /// The `command.run` channel (TextureCraft, MaterialCraft; `FAKE_DIALECT=command-run` for any).
    pub command_run: bool,
}

impl Profile {
    pub fn of(app: CraftApp) -> Self {
        let photocraft = app == CraftApp::PhotoCraft;
        Self {
            app,
            max_line: if photocraft { 1 << 20 } else { 4 << 20 },
            max_line_includes_newline: photocraft,
            token_by_default: photocraft || matches!(app, CraftApp::GridCraft | CraftApp::TextureCraft | CraftApp::MaterialCraft),
            token_env: match app {
                CraftApp::GridCraft => Some("GRIDCRAFT_CONTROL_TOKEN"),
                CraftApp::TextureCraft => Some("TEXTURECRAFT_CONTROL_TOKEN"),
                CraftApp::MaterialCraft => Some("MATERIALCRAFT_CONTROL_TOKEN"),
                _ => None,
            },
            own_token: match app {
                CraftApp::WordCraft => Some(OwnToken {
                    field: "key",
                    dir_env: "WORDCRAFT_PROFILE_DIR",
                    home_dir: "Library/Application Support/WordCraft",
                    name: "control-key.local-{port}",
                    keeps_id: false,
                }),
                CraftApp::CADCraft => Some(OwnToken {
                    field: "token",
                    dir_env: "XDG_RUNTIME_DIR",
                    home_dir: ".cache",
                    name: "cadcraft-control-{port}.token",
                    keeps_id: true,
                }),
                _ => None,
            },
            bad_json_keeps_open: photocraft,
            quit_method_asks: matches!(app, CraftApp::VectorCraft | CraftApp::LightCraft | CraftApp::EffectCraft),
            jobs: photocraft,
            idle_close_says: app == CraftApp::LightCraft,
            command_run: matches!(app, CraftApp::TextureCraft | CraftApp::MaterialCraft),
        }
    }
}

/// Where an app that makes its own token writes it: `<dir_env>` when set, else
/// `$HOME/<home_dir>`, then `name` with `{port}`; it goes in every request's `field`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnToken {
    pub field: &'static str,
    pub dir_env: &'static str,
    pub home_dir: &'static str,
    pub name: &'static str,
    /// A refusal keeps the request's `id` (CADCraft).
    pub keeps_id: bool,
}

/// A way with tokens from `FAKE_AUTH` (see the module's doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeAuth {
    FirstEnv(String),
    Every { field: String, token: String },
    AppFile { field: String, path: PathBuf, keeps_id: bool },
}

/// `FAKE_AUTH`, with `env` for the variable it names.
pub fn fake_auth(spec: Option<&str>, env: &dyn Fn(&str) -> Option<String>) -> Result<Option<FakeAuth>, String> {
    let Some(spec) = spec.map(str::trim).filter(|s| !s.is_empty()) else { return Ok(None) };
    let from = |var: &str| env(var).filter(|v| !v.trim().is_empty()).ok_or_else(|| format!("FAKE_AUTH: {var} is not set"));
    let parts: Vec<&str> = spec.splitn(4, ':').collect();
    match parts.as_slice() {
        ["first-env", var] => Ok(Some(FakeAuth::FirstEnv(from(var)?))),
        ["every", field, var] => Ok(Some(FakeAuth::Every { field: (*field).to_owned(), token: from(var)? })),
        ["app-file", field, path] => Ok(Some(FakeAuth::AppFile { field: (*field).to_owned(), path: PathBuf::from(path), keeps_id: false })),
        ["app-file", field, path, "keeps-id"] => {
            Ok(Some(FakeAuth::AppFile { field: (*field).to_owned(), path: PathBuf::from(path), keeps_id: true }))
        }
        _ => Err(format!("FAKE_AUTH: cannot read {spec:?}")),
    }
}

/// FilmCraft's token, sent in every request.
pub const REQUEST_TOKEN_ENV: &str = "FILMCRAFT_CONTROL_TOKEN";

/// Where an app that wants CraftCrew's token in every request reads it (FilmCraft, SolidCraft).
pub fn request_token_env(app: CraftApp) -> Option<&'static str> {
    match app {
        CraftApp::FilmCraft => Some(REQUEST_TOKEN_ENV),
        CraftApp::SolidCraft => Some("SOLIDCRAFT_CONTROL_TOKEN"),
        _ => None,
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
    Serve {
        app: CraftApp,
        port: Option<u16>,
        token_file: Option<PathBuf>,
        version: String,
        args: Vec<String>,
    },
    PrintVersion {
        app: CraftApp,
        version: String,
    },
    Mcp {
        app: CraftApp,
        connect: String,
        token_file: Option<PathBuf>,
    },
    /// `commands [--json] [--app <name>]`, like `<app>-cli commands`: the headless list as JSON
    /// (with `--json`, or for DesignCraft, whose list is JSON anyway), else one `id  label` line each.
    Commands {
        app: CraftApp,
        json: bool,
    },
    /// `mcp` without `--connect`/`--bridge` (or with `--headless`): a session of its own, no
    /// window, like the official CLIs' headless mode.
    Headless {
        app: CraftApp,
        read_root: Option<PathBuf>,
        write_root: Option<PathBuf>,
    },
}

/// The app a bundle executable is named after (`…/VectorCraft.app/Contents/MacOS/VectorCraft`).
fn app_from_exe(exe: &Path) -> Option<CraftApp> {
    let name = exe.file_name()?.to_str()?;
    let name = name.strip_suffix(".exe").unwrap_or(name);
    // `VectorCraft` in a bundle, `vectorcraft` in a portable install.
    CraftApp::ALL.iter().copied().find(|a| a.display_name() == name || a.as_str() == name)
}

/// The bundle's own command list (`Contents/Resources/fake-commands.json`), if it has one.
fn commands_from_bundle(exe: &Path) -> Option<Vec<Value>> {
    let file = exe.parent()?.parent()?.join("Resources").join(FAKE_COMMANDS_FILE);
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

/// `CFBundleShortVersionString` from the `Info.plist` next to a bundle executable, or the
/// `version` of the `craftcrew-install.json` of a portable install (`<root>/bin/<app>`).
fn version_from_bundle(exe: &Path) -> Option<String> {
    let root = exe.parent()?.parent()?;
    if let Ok(text) = std::fs::read_to_string(root.join("craftcrew-install.json")) {
        return serde_json::from_str::<Value>(&text).ok()?.get("version")?.as_str().map(str::to_owned);
    }
    let plist = std::fs::read_to_string(root.join("Info.plist")).ok()?;
    let after = plist.split("<key>CFBundleShortVersionString</key>").nth(1)?;
    let value = after.split("<string>").nth(1)?.split("</string>").next()?;
    Some(value.trim().to_owned())
}

fn parse(args: &[String], exe: Option<&Path>, env: &dyn Fn(&str) -> Option<String>) -> Result<Command, String> {
    if args.first().map(String::as_str) == Some("mcp") {
        // As `<app>-cli` (a stand-in for an official CLI), the app is in the name.
        let cli_app = exe.and_then(|e| e.file_name()?.to_str()?.strip_suffix("-cli")?.parse::<CraftApp>().ok());
        let command = parse_mcp(args.get(1..).unwrap_or_default(), cli_app)?;
        // AniCraft from 0.3.0 does not start `mcp` without both roots (its `docs/mcp.md`); 0.2
        // has no such flags and takes any `--key value`. The version is the bundle's.
        if let Command::Headless { app: CraftApp::AniCraft, read_root, write_root } = &command {
            let version = exe.and_then(version_from_bundle).unwrap_or_else(|| default_version(CraftApp::AniCraft).to_owned());
            let old = version.starts_with("0.1.") || version.starts_with("0.2.");
            if !old && (read_root.is_none() || write_root.is_none()) {
                return Err("anicraft-cli mcp needs --automation-read-root <folder> and --automation-write-root <folder>".into());
            }
        }
        return Ok(command);
    }
    if args.first().map(String::as_str) == Some("commands") {
        let cli_app = exe.and_then(|e| e.file_name()?.to_str()?.strip_suffix("-cli")?.parse::<CraftApp>().ok());
        let mut app = cli_app.unwrap_or(CraftApp::VectorCraft);
        let mut json = false;
        let mut it = args.iter().skip(1);
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--json" => json = true,
                "--app" => app = it.next().ok_or("--app needs a value")?.parse::<CraftApp>().map_err(|e| e.to_string())?,
                other => return Err(format!("unknown option for commands: {other}")),
            }
        }
        return Ok(Command::Commands { app, json });
    }
    let mut app = None;
    let mut port = None;
    let mut token_file = None;
    let mut version = None;
    let mut print_version = false;
    let mut it = args.iter().peekable();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--app" => app = Some(value("--app")?.parse::<CraftApp>().map_err(|e| e.to_string())?),
            "--control" => port = Some(value("--control")?.parse::<u16>().map_err(|_| "--control needs a port (0–65535)".to_owned())?),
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
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            _ => {}
        }
    }
    let from_bundle = exe.and_then(app_from_exe);
    let app = app.or(from_bundle).ok_or("missing --app <name>")?;
    let version = version
        .or_else(|| if from_bundle == Some(app) { exe.and_then(version_from_bundle) } else { None })
        .unwrap_or_else(|| default_version(app).to_owned());
    if print_version {
        return Ok(Command::PrintVersion { app, version });
    }
    let upper = app.as_str().to_ascii_uppercase();
    let env_nonempty = |key: &str| env(key).filter(|v| !v.trim().is_empty());
    if port.is_none()
        && let Some(v) = env_nonempty(&format!("{upper}_CONTROL_PORT"))
    {
        port = Some(v.trim().parse::<u16>().map_err(|_| format!("{upper}_CONTROL_PORT is not a port: {v}"))?);
    }
    if token_file.is_none() && app == CraftApp::PhotoCraft {
        token_file = env_nonempty("PHOTOCRAFT_CONTROL_TOKEN_FILE").map(PathBuf::from);
    }
    Ok(Command::Serve { app, port, token_file, version, args: args.to_vec() })
}

/// `mcp --connect <port|host:port>`, like PhotoCraft, EffectCraft and FilmCraft
/// `mcp --bridge <host:port>`, or like FigCraft `mcp --attach <port|host:port>`.
fn parse_mcp(args: &[String], cli_app: Option<CraftApp>) -> Result<Command, String> {
    let mut app = cli_app.unwrap_or(CraftApp::VectorCraft);
    let mut connect = None;
    let mut token_file = None;
    let (mut headless, mut read_root, mut write_root) = (false, None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--app" => app = value("--app")?.parse::<CraftApp>().map_err(|e| e.to_string())?,
            "--connect" | "--bridge" | "--attach" => connect = Some(value(arg)?),
            "--control-token-file" => token_file = Some(PathBuf::from(value("--control-token-file")?)),
            "--headless" => headless = true,
            "--automation-read-root" => read_root = Some(PathBuf::from(value(arg)?)),
            "--automation-write-root" => write_root = Some(PathBuf::from(value(arg)?)),
            other => return Err(format!("unknown option for mcp: {other}")),
        }
    }
    if headless || connect.is_none() {
        if connect.is_some() {
            return Err("--headless and --connect/--bridge do not go together".into());
        }
        return Ok(Command::Headless { app, read_root, write_root });
    }
    let connect = connect.ok_or("mcp needs --connect <port|host:port> or --bridge <host:port>")?;
    let connect = if connect.parse::<u16>().is_ok() { format!("127.0.0.1:{connect}") } else { connect };
    Ok(Command::Mcp { app, connect, token_file })
}

/// Entry point of the `fake-craft` binary.
pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let exe = std::env::args_os().next().map(PathBuf::from);
    // As `<app>-cli`, the commands that work on files (`convert`, `run`, `batch`, `render`).
    let cli_app = exe.as_deref().and_then(|e| e.file_name()?.to_str()?.strip_suffix("-cli")?.parse::<CraftApp>().ok());
    if let Some(app) = cli_app
        && args.first().is_some_and(|first| images::is_file_command(app, first))
    {
        return match images::run(app, &args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        };
    }
    let command = match parse(&args, exe.as_deref(), &|key| std::env::var(key).ok()) {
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
        Command::Headless { app, read_root, write_root } => mcp::run_headless(app, read_root, write_root),
        Command::Commands { app, json } => {
            if json || app == CraftApp::DesignCraft {
                println!("{}", fixture_headless_commands(app).trim());
            } else {
                for c in fixture_commands(app) {
                    println!("{:<30} {}", c["id"].as_str().unwrap_or_default(), c["label"].as_str().unwrap_or_default());
                }
            }
            Ok(())
        }
        Command::Serve { app, port, token_file, version, args } => {
            let profile = Profile::of(app);
            let from_env = profile.token_env.and_then(|var| std::env::var(var).ok()).filter(|v| !v.trim().is_empty());
            let token = match (&token_file, profile.token_by_default) {
                _ if from_env.is_some() => from_env,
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
            let request_token = match request_token_env(app).and_then(|var| std::env::var(var).ok()).filter(|v| !v.is_empty()) {
                // SolidCraft takes any token of 32 characters or more.
                Some(v) if app == CraftApp::SolidCraft => Some(v),
                Some(v) => match valid_token(&v) {
                    Some(_) => Some(v),
                    None => {
                        eprintln!("The control server is disabled: {REQUEST_TOKEN_ENV} must contain 64 random hex characters");
                        return ExitCode::from(2);
                    }
                },
                None => None,
            };
            let mut request_field = "token".to_owned();
            let mut token_out = None;
            let mut refusal_keeps_id = false;
            let (mut token, mut request_token) = (token, request_token);
            match fake_auth(std::env::var("FAKE_AUTH").ok().as_deref(), &|var| std::env::var(var).ok()) {
                Ok(None) => {
                    if let Some(own) = profile.own_token {
                        let env = |var: &str| std::env::var(var).ok().filter(|v| !v.trim().is_empty());
                        let dir = env(own.dir_env).map(PathBuf::from).or_else(|| env("HOME").map(|h| PathBuf::from(h).join(own.home_dir)));
                        if let Some(dir) = dir {
                            request_field = own.field.to_owned();
                            request_token = Some(random_hex(32));
                            token_out = Some(dir.join(own.name));
                            refusal_keeps_id = own.keeps_id;
                        }
                    }
                }
                Ok(Some(FakeAuth::FirstEnv(value))) => token = Some(value),
                Ok(Some(FakeAuth::Every { field, token: value })) => {
                    request_field = field;
                    request_token = Some(value);
                }
                Ok(Some(FakeAuth::AppFile { field, path, keeps_id })) => {
                    request_field = field;
                    request_token = Some(random_hex(32));
                    token_out = Some(path);
                    refusal_keeps_id = keeps_id;
                }
                Err(e) => {
                    eprintln!("{app}: {e}");
                    return ExitCode::from(2);
                }
            }
            let idle = std::env::var("FAKE_IDLE_MS").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(DEFAULT_IDLE_MS);
            // A bundle's list only for the app it is named after (not `--app` given by hand).
            let commands = exe.as_deref().filter(|e| app_from_exe(e) == Some(app)).and_then(commands_from_bundle);
            let config = server::Config {
                commands,
                profile,
                port,
                token,
                request_token,
                request_field,
                token_out,
                refusal_keeps_id,
                command_run: profile.command_run || std::env::var("FAKE_DIALECT").is_ok_and(|v| v == "command-run"),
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
        let c = parse(&args("--app photocraft --control 7878 --control-token-file /t --version 0.7.1 --library /l --no-demo a.psd"), None, &no_env)
            .unwrap();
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
        let Command::Serve { port, version, .. } = parse(&args("--app vectorcraft"), None, &env).unwrap() else { panic!() };
        assert_eq!((port, version.as_str()), (Some(7979), "0.9.0"));
        let Command::Serve { port, .. } = parse(&args("--app vectorcraft --control 1"), None, &env).unwrap() else { panic!() };
        assert_eq!(port, Some(1), "the flag wins");
        let Command::Serve { port, token_file, .. } = parse(&args("--app photocraft"), None, &env).unwrap() else { panic!() };
        assert_eq!((port, token_file), (None, Some(PathBuf::from("/tok"))));
    }

    #[test]
    fn bare_version_prints() {
        assert_eq!(
            parse(&args("--app lightcraft --version 1.2.3 --version"), None, &no_env).unwrap(),
            Command::PrintVersion { app: CraftApp::LightCraft, version: "1.2.3".into() }
        );
    }

    #[test]
    fn mistakes_are_reported() {
        assert!(parse(&args("--control 1"), None, &no_env).unwrap_err().contains("missing --app"));
        assert!(parse(&args("--app gimp"), None, &no_env).unwrap_err().contains("allowed values: vectorcraft"));
        assert!(parse(&args("--app filmcraft --control abc"), None, &no_env).unwrap_err().contains("--control needs a port"));
        assert!(parse(&args("--app filmcraft --bogus"), None, &no_env).unwrap_err().contains("unknown option --bogus"));
        assert!(parse(&args("mcp --headless --connect 1"), None, &no_env).unwrap_err().contains("do not go together"));
        assert_eq!(
            parse(&args("mcp --headless --automation-read-root /r --automation-write-root /w"), None, &no_env).unwrap(),
            Command::Headless { app: CraftApp::VectorCraft, read_root: Some("/r".into()), write_root: Some("/w".into()) }
        );
        assert_eq!(parse(&args("mcp"), None, &no_env).unwrap(), Command::Headless { app: CraftApp::VectorCraft, read_root: None, write_root: None });
    }

    #[test]
    fn app_and_version_from_the_bundle() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("FilmCraft.app/Contents/MacOS/FilmCraft");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(
            dir.path().join("FilmCraft.app/Contents/Info.plist"),
            "<dict>\n\t<key>CFBundleShortVersionString</key>\n\t<string>0.5.9</string>\n</dict>",
        )
        .unwrap();
        let Command::Serve { app, version, .. } = parse(&args("--control 0"), Some(&exe), &no_env).unwrap() else { panic!() };
        assert_eq!((app, version.as_str()), (CraftApp::FilmCraft, "0.5.9"));
        let Command::Serve { app, version, .. } = parse(&args("--app lightcraft"), Some(&exe), &no_env).unwrap() else { panic!() };
        assert_eq!((app, version.as_str()), (CraftApp::LightCraft, "0.6.0"), "--app wins, and then the bundle says nothing");
        assert!(parse(&args(""), Some(Path::new("/usr/bin/fake-craft")), &no_env).is_err());
    }

    #[test]
    fn mcp_connect_port_means_loopback() {
        assert_eq!(
            parse(&args("mcp --connect 7980 --app lightcraft"), None, &no_env).unwrap(),
            Command::Mcp { app: CraftApp::LightCraft, connect: "127.0.0.1:7980".into(), token_file: None }
        );
    }

    #[test]
    fn profiles_follow_the_docs() {
        let pc = Profile::of(CraftApp::PhotoCraft);
        assert_eq!((pc.max_line, pc.max_line_includes_newline, pc.token_by_default, pc.bad_json_keeps_open), (1 << 20, true, true, true));
        for app in CraftApp::ALL.iter().filter(|a| **a != CraftApp::PhotoCraft) {
            let p = Profile::of(*app);
            // GridCraft and TextureCraft always want `auth` first, the token from their environment.
            let env_token = match app {
                CraftApp::GridCraft => Some("GRIDCRAFT_CONTROL_TOKEN"),
                CraftApp::TextureCraft => Some("TEXTURECRAFT_CONTROL_TOKEN"),
                CraftApp::MaterialCraft => Some("MATERIALCRAFT_CONTROL_TOKEN"),
                _ => None,
            };
            assert_eq!((p.max_line, p.token_by_default, p.bad_json_keeps_open), (4 << 20, env_token.is_some(), false), "{app}");
            assert_eq!(p.token_env, env_token, "{app}");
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
    fn fake_auth_specs() {
        let env = |k: &str| (k == "T").then(|| "abc".to_owned());
        assert_eq!(fake_auth(None, &env), Ok(None));
        assert_eq!(fake_auth(Some("first-env:T"), &env), Ok(Some(FakeAuth::FirstEnv("abc".into()))));
        assert_eq!(fake_auth(Some("every:key:T"), &env), Ok(Some(FakeAuth::Every { field: "key".into(), token: "abc".into() })));
        assert_eq!(
            fake_auth(Some("app-file:token:/t/x-{port}:keeps-id"), &env),
            Ok(Some(FakeAuth::AppFile { field: "token".into(), path: "/t/x-{port}".into(), keeps_id: true }))
        );
        assert!(fake_auth(Some("first-env:NOPE"), &env).is_err());
        assert!(fake_auth(Some("sideways"), &env).is_err());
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
