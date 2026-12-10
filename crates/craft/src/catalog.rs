//! Every app CraftCrew drives, from `docs/APPS.md` (sources there: each app's
//! `packaging/macos/Info.plist.in`, `apps/<app>/src/main.rs` and `docs/control-protocol.md`).

use craftcrew_proto::CraftApp;

/// How `<app>-cli mcp` reaches a running app (`docs/APPS.md` › Summary table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpMode {
    /// `--connect <addr>` (VectorCraft, LightCraft, DesignCraft, SoundCraft).
    Connect,
    /// `--bridge <addr>` (PhotoCraft, EffectCraft, FilmCraft).
    Bridge,
    /// `--attach <addr>` (FigCraft).
    Attach,
}

/// How the address after `--connect` / `--bridge` / `--attach` is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpAddr {
    /// `127.0.0.1:<port>`: every app so far takes it, and some want nothing else.
    HostPort,
    /// The port alone: an app whose flag refuses a host.
    Port,
}

impl McpAddr {
    /// The address of the channel on `port`.
    pub fn of(self, port: u16) -> String {
        match self {
            McpAddr::HostPort => format!("127.0.0.1:{port}"),
            McpAddr::Port => port.to_string(),
        }
    }
}

/// The method names of an app's channel (`docs/APPS.md` › Common protocol).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// `engine.execute {command, params}` and `engine.commands {filter?}` (the first eight apps).
    Engine,
    /// `command.run {id, params}` and `command.list {filter?}`; no `app.*` methods, and
    /// `ui.screenshot` only answers `{width, height, png}` (TextureCraft, MaterialCraft). The rest
    /// of CraftCrew still says `engine.*`: the control client turns it into these.
    CommandRun,
}

/// How CraftCrew asks a running app to quit so the user can still save
/// (`docs/APPS.md` › Risky actions). Without a channel it is always [`Quit::Os`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quit {
    /// The channel method `app.quit`, which asks about unsaved changes.
    Method,
    /// `engine.execute {"command": <id>}`: the menu command asks; the method would not
    /// (FilmCraft: `app.quit`).
    Command(&'static str),
    /// `ui.menu.invoke {"id": <id>}`: the menu item asks; the app has no quit method.
    Menu(&'static str),
    /// The method `app.quit` does not ask (or refuses while something is unsaved): use it only
    /// when no document is changed (`ui.inspect` → `documents[].dirty`), else quit through macOS
    /// (DesignCraft).
    MethodIfClean,
    /// Through macOS (`osascript … quit`), whose quit asks; the method `app.quit` would drop
    /// unsaved work (PhotoCraft, FigCraft).
    Os,
}

/// How an app's channel takes its token (`docs/APPS.md` › Common protocol).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenStyle {
    /// CraftCrew's token file, given with `--control-token-file <path>`; `auth {token}` is the
    /// first request on every connection (PhotoCraft).
    AuthFirst,
    /// CraftCrew's token itself in the env `token_env`, for the app and for its `<app>-cli`;
    /// `auth {token}` is the first request on every connection. The app has no token-file flag.
    AuthFirstEnv,
    /// As [`TokenStyle::AuthFirstEnv`], for an app whose earlier versions had no token
    /// (VectorCraft before 0.25): `auth {token}` goes first when CraftCrew has a token, and a
    /// version that answers it has no method `auth` is used without; with no token the requests
    /// go without it.
    AuthFirstEnvOptional,
    /// CraftCrew's token itself in the env `token_env`, for the app and for its `<app>-cli`; every
    /// request carries it as a top-level `token`. A wrong or missing one gets an error line
    /// without `id` and the connection closes (FilmCraft 0.13.0+; earlier ones ignore it).
    EveryRequest,
    /// The app makes its own token on every start and writes it to a file CraftCrew reads
    /// ([`AppToken`]); every request carries it as a top-level field.
    AppFile(AppToken),
}

impl TokenStyle {
    /// `auth {token}` comes first on every connection.
    pub const fn auth_first(self) -> bool {
        matches!(self, TokenStyle::AuthFirst | TokenStyle::AuthFirstEnv)
    }

    /// The top-level field of every request that carries the token, when the app wants one there.
    pub const fn request_field(self) -> Option<&'static str> {
        match self {
            TokenStyle::EveryRequest => Some("token"),
            TokenStyle::AppFile(t) => Some(t.field),
            TokenStyle::AuthFirst | TokenStyle::AuthFirstEnv | TokenStyle::AuthFirstEnvOptional => None,
        }
    }

    /// CraftCrew makes the token (in its own token file) and gives it to the app; else the app
    /// makes it and CraftCrew only reads it.
    pub const fn craftcrew_makes(self) -> bool {
        !matches!(self, TokenStyle::AppFile(_))
    }

    /// The app (and its CLI) take CraftCrew's token itself from the env `token_env`.
    pub const fn from_env(self) -> bool {
        matches!(self, TokenStyle::AuthFirstEnv | TokenStyle::AuthFirstEnvOptional | TokenStyle::EveryRequest)
    }
}

/// Where an app writes the token it makes: the first folder of `dirs` that can be named, then
/// `name` with `{port}` replaced by the channel's port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppToken {
    /// The request field it goes in (`token`, `key`).
    pub field: &'static str,
    pub dirs: &'static [TokenDir],
    pub name: &'static str,
}

/// A folder an app's own token file may be in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenDir {
    /// The value of an environment variable, when it is set and not empty.
    Env(&'static str),
    /// A path under the user's home.
    Home(&'static str),
}

impl AppToken {
    /// The file for the channel on `port`, with `env` the environment the app was started with.
    pub fn path(&self, port: u16, env: &dyn Fn(&str) -> Option<String>) -> Option<std::path::PathBuf> {
        let dir = self.dirs.iter().find_map(|d| match d {
            TokenDir::Env(var) => env(var).filter(|v| !v.trim().is_empty()).map(std::path::PathBuf::from),
            TokenDir::Home(rel) => env("HOME").filter(|v| !v.trim().is_empty()).map(|h| std::path::Path::new(&h).join(rel)),
        })?;
        Some(dir.join(self.name.replace("{port}", &port.to_string())))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogEntry {
    pub app: CraftApp,
    /// The GitHub account of its repository and releases (`github.com/<owner>/<app>`): `storytold`
    /// for the official apps, the community app's own account otherwise.
    pub owner: &'static str,
    /// `VectorCraft.app`.
    pub bundle: &'static str,
    /// `CFBundleIdentifier`.
    pub bundle_id: &'static str,
    /// `CFBundleExecutable`, in `Contents/MacOS/`.
    pub executable: &'static str,
    /// The official command line tool, shipped as a separate zip.
    pub cli: &'static str,
    /// `cli` is also in the app's bundle (`Contents/MacOS/<cli>`), the same version as the app
    /// (SolidCraft).
    pub cli_in_bundle: bool,
    /// Turns the control channel on, like `--control <port>`; `None`: only the flag does (the app
    /// cannot be given its channel from the Dock).
    pub port_env: Option<&'static str>,
    /// The port CraftCrew uses unless `apps.<app>.control_port` says otherwise. None of the
    /// apps has a built-in default; these are the ports their documentation uses, except
    /// DesignCraft, whose documented 7979 is VectorCraft's too.
    pub default_port: u16,
    /// The port the app's own documentation uses.
    pub documented_port: u16,
    /// The channel wants a token, and how.
    pub token: Option<TokenStyle>,
    /// Env for the token file, when there is one.
    pub token_file_env: Option<&'static str>,
    /// Env for the token itself, when there is one.
    pub token_env: Option<&'static str>,
    /// The channel itself honours `--automation-read-root` / `--automation-write-root`.
    pub automation_roots: bool,
    /// Env for these roots on the desktop app (read, write).
    pub automation_root_env: Option<(&'static str, &'static str)>,
    /// Env for an isolated settings / recovery folder.
    pub profile_env: &'static str,
    pub mcp: McpMode,
    /// The method names of its channel.
    pub dialect: Dialect,
    /// How the channel's address is written after the `mcp` flag.
    pub mcp_addr: McpAddr,
    /// Extra environment for the app when CraftCrew starts it (no update check, …).
    pub launch_env: &'static [(&'static str, &'static str)],
    pub quit: Quit,
    /// Long commands accept `"wait": false` and are followed through `jobs.list` (PhotoCraft:
    /// `engine.execute`, `ui.menu.invoke`, `ui.dialog.confirm`, `app.save`).
    pub jobs: bool,
    /// `ui.screenshot` takes `"focus": false`, so the window is not brought to the front
    /// (VectorCraft, PhotoCraft, DesignCraft; it defaults to `true`).
    pub screenshot_focus: bool,
    /// The app closes an idle connection (PhotoCraft after 30 s, FigCraft after 60 s); the others
    /// keep it open.
    pub closes_idle: bool,
}

/// How a command that may run for minutes (an export, a render, a bounce) is followed to its end
/// instead of being waited for on one reply: every channel answers `timeout` after 60 to 120 s
/// while the work goes on (`docs/APPS.md` › Connection limits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Follow {
    /// The command takes `"wait"` among its own parameters; with `false` it answers `{job, …}` at
    /// once, and the command `jobs.list` shows the job until it ends (FilmCraft).
    Jobs,
    /// `"wait": false` starts the render queue and answers at once; the command
    /// `renderQueue.list` shows its items until none renders (EffectCraft).
    RenderQueue,
    /// The command answers only when it is done and the app has no job to ask about: the reply
    /// is waited for up to the app's own deadline, and when that answers `timeout` first, the
    /// file the command writes is followed (SoundCraft's bounces).
    Reply,
}

/// The long commands of each app, by id.
const LONG_COMMANDS: &[(CraftApp, &str, Follow)] = &[
    (CraftApp::FilmCraft, "file.exportMedia", Follow::Jobs),
    (CraftApp::FilmCraft, "export.queue.add", Follow::Jobs),
    (CraftApp::FilmCraft, "export.quick", Follow::Jobs),
    (CraftApp::FilmCraft, "media.createProxies", Follow::Jobs),
    (CraftApp::FilmCraft, "clip.sceneEditDetection", Follow::Jobs),
    (CraftApp::FilmCraft, "tts.render", Follow::Jobs),
    (CraftApp::EffectCraft, "renderQueue.render", Follow::RenderQueue),
    (CraftApp::SoundCraft, "file.bounce_mix", Follow::Reply),
    (CraftApp::SoundCraft, "file.bounce_stems", Follow::Reply),
    (CraftApp::SoundCraft, "track.bounce", Follow::Reply),
];

/// How `command` of `app` is followed, when it is one of its long commands.
pub fn follow(app: CraftApp, command: &str) -> Option<Follow> {
    LONG_COMMANDS.iter().find(|(a, id, _)| *a == app && *id == command).map(|(_, _, follow)| *follow)
}

/// How `app`'s long work is asked about once it runs (`app_wait`): its jobs, its render queue, or
/// nothing but the file it writes. PhotoCraft has the method `jobs.list` ([`CatalogEntry::jobs`]).
pub fn follows(app: CraftApp) -> Option<Follow> {
    LONG_COMMANDS.iter().find(|(a, ..)| *a == app).map(|(_, _, follow)| *follow)
}

/// The apps whose long commands are followed for as long as the settings say (`hub.job_minutes`,
/// an hour by default): the ones that export video and audio.
pub fn long_jobs(app: CraftApp) -> bool {
    follows(app).is_some()
}

/// The GitHub account of every official ArtCraft app.
pub const OFFICIAL: &str = "storytold";

pub const CATALOG: [CatalogEntry; 17] = [
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::VectorCraft,
        bundle: "VectorCraft.app",
        bundle_id: "ai.storyteller.vectorcraft",
        executable: "VectorCraft",
        cli: "vectorcraft-cli",
        cli_in_bundle: false,
        port_env: Some("VECTORCRAFT_CONTROL_PORT"),
        default_port: 7979,
        documented_port: 7979,
        // 0.25 wants `auth {token}` first ("authentication required" otherwise), and so does
        // `vectorcraft-cli mcp --connect`. The token goes only in the environment: 0.24 and
        // earlier stop at a `--control-token-file` they do not know. The token-file variable
        // stays unset: the app refuses a token and a token file together.
        token: Some(TokenStyle::AuthFirstEnvOptional),
        token_file_env: None,
        token_env: Some("VECTORCRAFT_CONTROL_TOKEN"),
        automation_roots: true,
        automation_root_env: Some(("VECTORCRAFT_AUTOMATION_READ_ROOT", "VECTORCRAFT_AUTOMATION_WRITE_ROOT")),
        profile_env: "VECTORCRAFT_CONFIG_DIR",
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        quit: Quit::Method,
        jobs: false,
        screenshot_focus: true,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::PhotoCraft,
        bundle: "PhotoCraft.app",
        bundle_id: "ai.storyteller.photocraft",
        executable: "PhotoCraft",
        cli: "photocraft-cli",
        cli_in_bundle: false,
        port_env: Some("PHOTOCRAFT_CONTROL_PORT"),
        default_port: 7878,
        documented_port: 7878,
        token: Some(TokenStyle::AuthFirst),
        token_file_env: Some("PHOTOCRAFT_CONTROL_TOKEN_FILE"),
        token_env: Some("PHOTOCRAFT_CONTROL_TOKEN"),
        automation_roots: true,
        automation_root_env: Some(("PHOTOCRAFT_AUTOMATION_READ_ROOT", "PHOTOCRAFT_AUTOMATION_WRITE_ROOT")),
        profile_env: "PHOTOCRAFT_CONFIG_DIR",
        mcp: McpMode::Bridge,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        quit: Quit::Os,
        jobs: true,
        screenshot_focus: true,
        closes_idle: true,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::LightCraft,
        bundle: "LightCraft.app",
        bundle_id: "ai.storyteller.lightcraft",
        executable: "LightCraft",
        cli: "lightcraft-cli",
        cli_in_bundle: false,
        port_env: Some("LIGHTCRAFT_CONTROL_PORT"),
        default_port: 7980,
        documented_port: 7980,
        token: None,
        token_file_env: None,
        token_env: None,
        automation_roots: false,
        automation_root_env: None,
        profile_env: "LIGHTCRAFT_CONFIG_DIR",
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        quit: Quit::Method,
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::DesignCraft,
        bundle: "DesignCraft.app",
        bundle_id: "ai.storyteller.designcraft",
        executable: "DesignCraft",
        cli: "designcraft-cli",
        cli_in_bundle: false,
        port_env: Some("DESIGNCRAFT_CONTROL_PORT"),
        default_port: 7981,
        documented_port: 7979,
        token: None,
        token_file_env: None,
        token_env: None,
        automation_roots: false,
        automation_root_env: None,
        profile_env: "DESIGNCRAFT_CONFIG_DIR",
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        quit: Quit::MethodIfClean,
        jobs: false,
        screenshot_focus: true,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::EffectCraft,
        bundle: "EffectCraft.app",
        bundle_id: "ai.storyteller.effectcraft",
        executable: "EffectCraft",
        cli: "effectcraft-cli",
        cli_in_bundle: false,
        port_env: Some("EFFECTCRAFT_CONTROL_PORT"),
        default_port: 9877,
        documented_port: 9877,
        token: None,
        token_file_env: None,
        token_env: None,
        // Only `effectcraft-cli mcp` confines files; the channel does not.
        automation_roots: false,
        automation_root_env: None,
        profile_env: "EFFECTCRAFT_CONFIG_DIR",
        mcp: McpMode::Bridge,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        quit: Quit::Method,
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::FilmCraft,
        bundle: "FilmCraft.app",
        bundle_id: "ai.storyteller.filmcraft",
        executable: "FilmCraft",
        cli: "filmcraft-cli",
        cli_in_bundle: false,
        port_env: Some("FILMCRAFT_CONTROL_PORT"),
        default_port: 9876,
        documented_port: 9876,
        // Since 0.13.0 the listener stays closed without it.
        token: Some(TokenStyle::EveryRequest),
        token_file_env: None,
        token_env: Some("FILMCRAFT_CONTROL_TOKEN"),
        automation_roots: false,
        automation_root_env: None,
        // `--data-dir` leaves the speech models out; the env covers everything.
        profile_env: "FILMCRAFT_DATA_DIR",
        mcp: McpMode::Bridge,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        quit: Quit::Command("app.quit"),
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::FigCraft,
        bundle: "FigCraft.app",
        bundle_id: "ai.storyteller.figcraft",
        executable: "FigCraft",
        cli: "figcraft-cli",
        cli_in_bundle: false,
        port_env: Some("FIGCRAFT_CONTROL_PORT"),
        // Its documentation uses 7979, VectorCraft's port.
        default_port: 7982,
        documented_port: 7979,
        token: None,
        token_file_env: None,
        token_env: None,
        // 0.7.0+ confines its window and channel with the root flags (0.6 ignores them); flags
        // only, no env (`docs/APPS.md` › FigCraft › Since 0.6.0).
        automation_roots: true,
        automation_root_env: None,
        // FigCraft has no env for its settings folder (Application Support/FigCraft, under
        // `HOME`); named like the others' for the record, nothing sets it.
        profile_env: "FIGCRAFT_CONFIG_DIR",
        mcp: McpMode::Attach,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // `app.quit` closes every window without asking about unsaved changes.
        quit: Quit::Os,
        jobs: false,
        screenshot_focus: false,
        // After 60 s without a request.
        closes_idle: true,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::SoundCraft,
        bundle: "SoundCraft.app",
        bundle_id: "ai.storyteller.soundcraft",
        executable: "SoundCraft",
        cli: "soundcraft-cli",
        cli_in_bundle: false,
        port_env: Some("SOUNDCRAFT_CONTROL_PORT"),
        default_port: 7801,
        documented_port: 7801,
        token: None,
        token_file_env: None,
        token_env: None,
        // Only the headless `soundcraft-cli mcp` confines files; the app's channel does not.
        automation_roots: false,
        automation_root_env: None,
        profile_env: "SOUNDCRAFT_CONFIG_DIR",
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // The channel's `app.quit` does not ask and drops an unsaved session (checked for
        // 0.12.1); macOS quits through the window, which asks.
        quit: Quit::Os,
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::DeckCraft,
        bundle: "DeckCraft.app",
        bundle_id: "ai.storyteller.deckcraft",
        executable: "DeckCraft",
        cli: "deckcraft-cli",
        cli_in_bundle: false,
        port_env: Some("DECKCRAFT_CONTROL_PORT"),
        // The documentation uses 7979 (VectorCraft's) and the README 7990 (CraftCrew's own).
        default_port: 7984,
        documented_port: 7979,
        token: None,
        token_file_env: None,
        token_env: None,
        // Only the headless `deckcraft-cli mcp` takes roots; the window's channel has none.
        automation_roots: false,
        automation_root_env: None,
        // No variable of its own (settings in `Application Support/DeckCraft`): `HOME` holds it.
        profile_env: "DECKCRAFT_CONFIG_DIR",
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // The method `app.quit` drops unsaved changes without asking; macOS's quit asks.
        quit: Quit::Os,
        jobs: false,
        screenshot_focus: false,
        // Idle connections are closed after 10 minutes.
        closes_idle: true,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::GridCraft,
        bundle: "GridCraft.app",
        bundle_id: "ai.storyteller.gridcraft",
        executable: "GridCraft",
        cli: "gridcraft-cli",
        cli_in_bundle: false,
        port_env: Some("GRIDCRAFT_CONTROL_PORT"),
        // The documentation uses 7979, VectorCraft's.
        default_port: 7985,
        documented_port: 7979,
        // `auth {token}` first, the token only from its environment: a `--control-token-file` would
        // be opened as a workbook.
        token: Some(TokenStyle::AuthFirstEnv),
        token_file_env: None,
        token_env: Some("GRIDCRAFT_CONTROL_TOKEN"),
        automation_roots: false,
        automation_root_env: None,
        // No variable of its own (settings in `Application Support/GridCraft`): `HOME` holds it.
        profile_env: "GRIDCRAFT_CONFIG_DIR",
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // The method `app.quit` drops unsaved work; macOS's quit asks.
        quit: Quit::MethodIfClean,
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::WordCraft,
        bundle: "WordCraft.app",
        bundle_id: "ai.storyteller.wordcraft",
        executable: "WordCraft",
        cli: "wordcraft-cli",
        cli_in_bundle: false,
        port_env: Some("WORDCRAFT_CONTROL_PORT"),
        // The documentation uses 7981, DesignCraft's here.
        default_port: 7986,
        documented_port: 7981,
        // The app makes a new key on every start, writes it to its profile folder, and wants it as a
        // top-level `key` in every request; `wordcraft-cli mcp --connect` reads the same file.
        token: Some(TokenStyle::AppFile(AppToken {
            field: "key",
            dirs: &[TokenDir::Env("WORDCRAFT_PROFILE_DIR"), TokenDir::Home("Library/Application Support/WordCraft")],
            name: "control-key.local-{port}",
        })),
        token_file_env: None,
        token_env: None,
        // Only the headless `wordcraft-cli mcp` takes roots.
        automation_roots: false,
        automation_root_env: None,
        profile_env: "WORDCRAFT_PROFILE_DIR",
        mcp: McpMode::Connect,
        // `--connect` wants the host too.
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // The method `app.quit` refuses while a document is unsaved (`force` drops it): quit through
        // macOS then, which asks.
        quit: Quit::MethodIfClean,
        jobs: false,
        screenshot_focus: false,
        // A connection with no authorised request within 30 s is closed.
        closes_idle: true,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::PdfCraft,
        bundle: "PdfCraft.app",
        bundle_id: "ai.storyteller.pdfcraft",
        executable: "PdfCraft",
        cli: "pdfcraft-cli",
        cli_in_bundle: false,
        // Agents use it only headless (`CraftApp::works_headless`): its window's channel (`--control
        // <file>`, JSON-RPC, only `ui.*`) is never started by CraftCrew, so the fields of the channel
        // below are not used. The port only has to be unique.
        port_env: None,
        default_port: 7991,
        documented_port: 7991,
        token: None,
        token_file_env: None,
        token_env: None,
        automation_roots: false,
        automation_root_env: None,
        // No variable of its own: `HOME` holds settings, recovery and logs.
        profile_env: "PDFCRAFT_CONFIG_DIR",
        // `pdfcraft-cli mcp` cannot reach the window at all; headless only.
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // Opened by the user: quit through macOS, which asks (`ui.quit` asks too).
        quit: Quit::Os,
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::CADCraft,
        bundle: "CADCraft.app",
        bundle_id: "ai.storyteller.cadcraft",
        executable: "CADCraft",
        cli: "cadcraft-cli",
        cli_in_bundle: false,
        port_env: Some("CADCRAFT_CONTROL_PORT"),
        // The documentation uses 7979, VectorCraft's.
        default_port: 7983,
        documented_port: 7979,
        // The app makes its own token on every start and writes it to `$XDG_RUNTIME_DIR` (else
        // `~/.cache`); every request carries it as `token`. A refusal keeps the request's `id`.
        token: Some(TokenStyle::AppFile(AppToken {
            field: "token",
            dirs: &[TokenDir::Env("XDG_RUNTIME_DIR"), TokenDir::Home(".cache")],
            name: "cadcraft-control-{port}.token",
        })),
        token_file_env: None,
        token_env: None,
        // No roots anywhere (not even headless): CraftCrew's policy checks the paths.
        automation_roots: false,
        automation_root_env: None,
        profile_env: "CADCRAFT_CONFIG_DIR",
        mcp: McpMode::Connect,
        // `--connect` wants `HOST:PORT`; a bare port is a usage error.
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // The method `app.quit` drops unsaved work; the menu command `ui.quit` asks.
        quit: Quit::Command("ui.quit"),
        jobs: false,
        screenshot_focus: false,
        // Idle connections are closed after 10 minutes.
        closes_idle: true,
    },
    CatalogEntry {
        // A community app (Tangency Labs), in ArtCraft Launcher's suite.
        owner: "tangency-labs",
        app: CraftApp::SolidCraft,
        bundle: "SolidCraft.app",
        bundle_id: "io.tangencylabs.solidcraft",
        executable: "SolidCraft",
        cli: "solidcraft-cli",
        cli_in_bundle: true,
        port_env: Some("SOLIDCRAFT_CONTROL_PORT"),
        // Without a port it listens on 27878–27893 by itself; the documentation's 7878 is PhotoCraft's.
        default_port: 7989,
        documented_port: 7878,
        // Always required: CraftCrew's token in the environment, a top-level `token` in every request.
        token: Some(TokenStyle::EveryRequest),
        token_file_env: None,
        token_env: Some("SOLIDCRAFT_CONTROL_TOKEN"),
        // No launch roots: a request may carry `allow_paths`, the headless `mcp` takes `--allow-path`.
        automation_roots: false,
        automation_root_env: None,
        profile_env: "SOLIDCRAFT_SETTINGS_DIR",
        mcp: McpMode::Connect,
        // `--connect` wants `HOST:PORT`.
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        // No update check of its own, and its update window points to CraftCrew.
        launch_env: &[("SOLIDCRAFT_UPDATE_CHECK", "0"), ("SOLIDCRAFT_MANAGED_BY", "CraftCrew")],
        // The method `app.quit` asks about unsaved designs (`force` would not).
        quit: Quit::Method,
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::TextureCraft,
        bundle: "TextureCraft.app",
        bundle_id: "ai.storyteller.texturecraft",
        executable: "TextureCraft",
        cli: "texturecraft-cli",
        cli_in_bundle: false,
        // Only the flag `--control <port>`: it cannot get a channel from the Dock.
        port_env: None,
        // The documentation uses 7878, PhotoCraft's.
        default_port: 7987,
        documented_port: 7878,
        // `auth {token}` first (within 10 s), the token from its environment.
        token: Some(TokenStyle::AuthFirstEnv),
        token_file_env: None,
        token_env: Some("TEXTURECRAFT_CONTROL_TOKEN"),
        // Only the headless `texturecraft-cli mcp` takes roots.
        automation_roots: false,
        automation_root_env: None,
        // No variable of its own (`TEXTURECRAFT_NO_PREFS`; data in `~/Documents/TextureCraft`): `HOME`.
        profile_env: "TEXTURECRAFT_CONFIG_DIR",
        mcp: McpMode::Bridge,
        // `--bridge <port>`.
        mcp_addr: McpAddr::Port,
        dialect: Dialect::CommandRun,
        launch_env: &[],
        // No quit method; the menu item asks about unsaved work.
        quit: Quit::Menu("ui.quit"),
        jobs: false,
        screenshot_focus: false,
        // Idle connections are closed after 10 minutes (10 s before `auth`).
        closes_idle: true,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::MaterialCraft,
        bundle: "MaterialCraft.app",
        bundle_id: "ai.storyteller.materialcraft",
        executable: "MaterialCraft",
        cli: "materialcraft-cli",
        cli_in_bundle: false,
        // Only the flag `--control <port>` (two arguments; `--control=PORT` is refused).
        port_env: None,
        // The README uses 7878, PhotoCraft's.
        default_port: 7988,
        documented_port: 7878,
        // `auth {token}` first, the token from its environment.
        token: Some(TokenStyle::AuthFirstEnv),
        token_file_env: None,
        token_env: Some("MATERIALCRAFT_CONTROL_TOKEN"),
        // Only the headless `materialcraft-cli mcp` takes roots.
        automation_roots: false,
        automation_root_env: None,
        // No variable of its own (`MATERIALCRAFT_NO_PREFS`; autosave in `~/Documents/MaterialCraft`): `HOME`.
        profile_env: "MATERIALCRAFT_CONFIG_DIR",
        mcp: McpMode::Bridge,
        // `--bridge` takes the port alone: `127.0.0.1:<port>` fails.
        mcp_addr: McpAddr::Port,
        dialect: Dialect::CommandRun,
        launch_env: &[],
        // No quit method; the menu item asks about unsaved work.
        quit: Quit::Menu("ui.quit"),
        jobs: false,
        screenshot_focus: false,
        // Idle connections are closed after 600 s (10 s before `auth`).
        closes_idle: true,
    },
    CatalogEntry {
        owner: OFFICIAL,
        app: CraftApp::AniCraft,
        bundle: "AniCraft.app",
        bundle_id: "ai.storyteller.anicraft",
        executable: "AniCraft",
        cli: "anicraft-cli",
        // `AniCraft.app/Contents/MacOS/anicraft-cli`: always the app's version.
        cli_in_bundle: true,
        // Its window has no control channel at all: agents use it only headless
        // (`CraftApp::works_headless`), through `anicraft-cli mcp`, and CraftCrew never starts
        // the window. The fields of the channel below are not used; the port only has to be unique.
        port_env: None,
        default_port: 7992,
        documented_port: 7992,
        token: None,
        token_file_env: None,
        token_env: None,
        automation_roots: false,
        automation_root_env: None,
        // No variable of its own: `HOME` holds preferences, plug-ins and recovery.
        profile_env: "ANICRAFT_CONFIG_DIR",
        // `anicraft-cli mcp` cannot reach the window; headless only.
        mcp: McpMode::Connect,
        mcp_addr: McpAddr::HostPort,
        dialect: Dialect::Engine,
        launch_env: &[],
        // Opened by the user: quit through macOS, which asks about unsaved work.
        quit: Quit::Os,
        jobs: false,
        screenshot_focus: false,
        closes_idle: false,
    },
];

/// Bundle ids an older install of `app` may still have: the same program under an earlier name.
pub fn former_bundle_ids(app: CraftApp) -> &'static [&'static str] {
    match app {
        // The ids SolidCraft had before Tangency Labs took it over (`docs/APPS.md` › SolidCraft).
        CraftApp::SolidCraft => &["ai.storyteller.solidcraft", "ai.storyteller.solvecraft"],
        _ => &[],
    }
}

/// The catalog entry of `app`.
pub fn entry(app: CraftApp) -> &'static CatalogEntry {
    // Every app has an entry (test `every_app_once`); the fallback is never taken.
    CATALOG.iter().find(|e| e.app == app).unwrap_or(&CATALOG[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_once_in_order() {
        let apps: Vec<CraftApp> = CATALOG.iter().map(|e| e.app).collect();
        assert_eq!(apps, CraftApp::ALL);
        for app in CraftApp::ALL {
            assert_eq!(entry(*app).app, *app);
        }
    }

    #[test]
    fn names_follow_the_pattern() {
        for e in &CATALOG {
            let name = e.app.display_name();
            let id = e.app.as_str();
            assert_eq!(e.bundle, format!("{name}.app"));
            assert_eq!(e.executable, name);
            if e.owner == OFFICIAL {
                assert_eq!(e.bundle_id, format!("ai.storyteller.{id}"));
            } else {
                // A community app has its own bundle id (SolidCraft: `io.tangencylabs.solidcraft`).
                assert!(e.bundle_id.contains('.') && e.bundle_id.ends_with(id), "{}", e.bundle_id);
            }
            assert_eq!(e.cli, format!("{id}-cli"));
            if let Some(env) = e.port_env {
                assert_eq!(env, format!("{}_CONTROL_PORT", id.to_ascii_uppercase()));
            }
        }
    }

    #[test]
    fn default_ports_are_unique() {
        let mut ports: Vec<u16> = CATALOG.iter().map(|e| e.default_port).collect();
        ports.sort_unstable();
        ports.dedup();
        assert_eq!(ports.len(), CATALOG.len());
        assert_eq!(entry(CraftApp::DesignCraft).documented_port, entry(CraftApp::VectorCraft).default_port);
    }

    #[test]
    fn quitting_never_drops_unsaved_work_silently() {
        use CraftApp::*;
        let quits: Vec<(CraftApp, Quit)> = CATALOG.iter().map(|e| (e.app, e.quit)).collect();
        let expected = [
            (VectorCraft, Quit::Method),
            (PhotoCraft, Quit::Os),
            (LightCraft, Quit::Method),
            (DesignCraft, Quit::MethodIfClean),
            (EffectCraft, Quit::Method),
            (FilmCraft, Quit::Command("app.quit")),
            (FigCraft, Quit::Os),
            (SoundCraft, Quit::Os),
            (DeckCraft, Quit::Os),
            (GridCraft, Quit::MethodIfClean),
            (WordCraft, Quit::MethodIfClean),
            (PdfCraft, Quit::Os),
            (CADCraft, Quit::Command("ui.quit")),
            (SolidCraft, Quit::Method),
            (TextureCraft, Quit::Menu("ui.quit")),
            (MaterialCraft, Quit::Menu("ui.quit")),
            (AniCraft, Quit::Os),
        ];
        assert_eq!(quits, expected);
    }

    #[test]
    fn long_commands_per_app() {
        assert_eq!(follow(CraftApp::FilmCraft, "file.exportMedia"), Some(Follow::Jobs));
        assert_eq!(follow(CraftApp::FilmCraft, "tts.render"), Some(Follow::Jobs));
        assert_eq!(follow(CraftApp::FilmCraft, "file.save"), None);
        assert_eq!(follow(CraftApp::EffectCraft, "renderQueue.render"), Some(Follow::RenderQueue));
        assert_eq!(follow(CraftApp::EffectCraft, "file.exportMedia"), None, "another app's command");
        assert_eq!(follow(CraftApp::SoundCraft, "file.bounce_mix"), Some(Follow::Reply));
        let apps: Vec<CraftApp> = CraftApp::ALL.iter().copied().filter(|a| long_jobs(*a)).collect();
        assert_eq!(apps, [CraftApp::EffectCraft, CraftApp::FilmCraft, CraftApp::SoundCraft]);
        assert_eq!(follows(CraftApp::PhotoCraft), None, "its jobs are a method of the channel");
    }

    #[test]
    fn jobs_and_screenshot_focus() {
        let jobs: Vec<CraftApp> = CATALOG.iter().filter(|e| e.jobs).map(|e| e.app).collect();
        assert_eq!(jobs, [CraftApp::PhotoCraft]);
        let focus: Vec<CraftApp> = CATALOG.iter().filter(|e| e.screenshot_focus).map(|e| e.app).collect();
        assert_eq!(focus, [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::DesignCraft]);
    }

    #[test]
    fn an_apps_own_token_file() {
        const DIRS: &[TokenDir] = &[TokenDir::Env("XDG_RUNTIME_DIR"), TokenDir::Home(".cache")];
        let t = AppToken { field: "token", dirs: DIRS, name: "x-control-{port}.token" };
        let env = |vars: &'static [(&'static str, &'static str)]| move |k: &str| vars.iter().find(|(n, _)| *n == k).map(|(_, v)| (*v).to_owned());
        assert_eq!(t.path(7983, &env(&[("HOME", "/h")])), Some("/h/.cache/x-control-7983.token".into()));
        assert_eq!(t.path(7983, &env(&[("HOME", "/h"), ("XDG_RUNTIME_DIR", "/run/u")])), Some("/run/u/x-control-7983.token".into()));
        assert_eq!(t.path(7983, &env(&[("HOME", "/h"), ("XDG_RUNTIME_DIR", " ")])), Some("/h/.cache/x-control-7983.token".into()), "empty is unset");
        assert_eq!(t.path(1, &env(&[])), None);
        let style = TokenStyle::AppFile(AppToken { field: "key", ..t });
        assert_eq!((style.request_field(), style.auth_first(), style.craftcrew_makes(), style.from_env()), (Some("key"), false, false, false));
        assert_eq!(TokenStyle::AuthFirstEnv.request_field(), None);
        assert!(TokenStyle::AuthFirstEnv.auth_first() && TokenStyle::AuthFirstEnv.from_env() && TokenStyle::AuthFirstEnv.craftcrew_makes());
        let optional = TokenStyle::AuthFirstEnvOptional;
        assert!(!optional.auth_first() && optional.from_env() && optional.craftcrew_makes() && optional.request_field().is_none());
        assert_eq!(TokenStyle::EveryRequest.request_field(), Some("token"));
        assert_eq!((McpAddr::HostPort.of(7), McpAddr::Port.of(7)), ("127.0.0.1:7".to_owned(), "7".to_owned()));
    }

    #[test]
    fn the_apps_that_want_a_token() {
        let with_token: Vec<(CraftApp, TokenStyle)> = CATALOG.iter().filter_map(|e| e.token.map(|t| (e.app, t))).collect();
        let simple: Vec<(CraftApp, TokenStyle)> = with_token.iter().copied().filter(|(_, t)| t.craftcrew_makes()).collect();
        assert_eq!(
            simple,
            [
                (CraftApp::VectorCraft, TokenStyle::AuthFirstEnvOptional),
                (CraftApp::PhotoCraft, TokenStyle::AuthFirst),
                (CraftApp::FilmCraft, TokenStyle::EveryRequest),
                (CraftApp::GridCraft, TokenStyle::AuthFirstEnv),
                (CraftApp::SolidCraft, TokenStyle::EveryRequest),
                (CraftApp::TextureCraft, TokenStyle::AuthFirstEnv),
                (CraftApp::MaterialCraft, TokenStyle::AuthFirstEnv),
            ]
        );
        // The apps that make their own token, and the request field it goes in.
        let own: Vec<(CraftApp, Option<&str>)> =
            with_token.iter().filter(|(_, t)| !t.craftcrew_makes()).map(|(a, t)| (*a, t.request_field())).collect();
        assert_eq!(own, [(CraftApp::WordCraft, Some("key")), (CraftApp::CADCraft, Some("token"))]);
        let roots: Vec<CraftApp> = CATALOG.iter().filter(|e| e.automation_roots).map(|e| e.app).collect();
        assert_eq!(roots, [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::FigCraft]);
    }
}
