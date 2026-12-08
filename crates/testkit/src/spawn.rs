//! Running `fake-craft` from tests: build it once per test process, start it on a free port,
//! read back every request it received.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use craftcrew_proto::CraftApp;
use serde_json::Value;

use crate::TestkitError;
use crate::fake_craft::{default_version, random_hex};

/// How long `spawn` waits for the "listening" line.
const READY_TIMEOUT: Duration = Duration::from_secs(20);

/// Path of the `fake-craft` binary, built with `escargot` the first time it is needed in this
/// test process (the same profile as the tests).
pub fn fake_craft_bin() -> Result<PathBuf, TestkitError> {
    static BIN: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BIN.get_or_init(|| {
        escargot::CargoBuild::new()
            .manifest_path(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
            .package("craftcrew-testkit")
            .bin("fake-craft")
            .current_release()
            .run()
            .map(|run| run.path().to_owned())
            .map_err(|e| e.to_string())
    })
    .clone()
    .map_err(TestkitError::Build)
}

/// Path of the `fake-ffmpeg-skill` binary (the stand-in for the media tool pack's server, for
/// `CRAFTCREW_MEDIA_SERVER`), built like [`fake_craft_bin`].
pub fn fake_ffmpeg_skill_bin() -> Result<PathBuf, TestkitError> {
    static BIN: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BIN.get_or_init(|| {
        escargot::CargoBuild::new()
            .manifest_path(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
            .package("craftcrew-testkit")
            .bin("fake-ffmpeg-skill")
            .current_release()
            .run()
            .map(|run| run.path().to_owned())
            .map_err(|e| e.to_string())
    })
    .clone()
    .map_err(TestkitError::Build)
}

/// Path of the `fake-agent` binary, built like [`fake_craft_bin`].
pub fn fake_agent_bin() -> Result<PathBuf, TestkitError> {
    static BIN: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BIN.get_or_init(|| {
        escargot::CargoBuild::new()
            .manifest_path(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
            .package("craftcrew-testkit")
            .bin("fake-agent")
            .current_release()
            .run()
            .map(|run| run.path().to_owned())
            .map_err(|e| e.to_string())
    })
    .clone()
    .map_err(TestkitError::BuildAgent)
}

/// Path of the `fake-browser` binary, built like [`fake_craft_bin`]: point `CRAFTCREW_BROWSER` at it.
pub fn fake_browser_bin() -> Result<PathBuf, TestkitError> {
    static BIN: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BIN.get_or_init(|| {
        escargot::CargoBuild::new()
            .manifest_path(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
            .package("craftcrew-testkit")
            .bin("fake-browser")
            .current_release()
            .run()
            .map(|run| run.path().to_owned())
            .map_err(|e| e.to_string())
    })
    .clone()
    .map_err(TestkitError::BuildBrowser)
}

/// A temporary folder with `claude`, `codex` and `agy`, all symlinks to `fake-agent`. Put it first
/// on `PATH` (`format!("{}:/usr/bin:/bin", dir.path().display())`) so nothing reaches the real
/// CLIs; `FAKE_AUTH` (or `FAKE_AUTH_CLAUDE` / `FAKE_AUTH_CODEX`, `FAKE_AUTH_FILE`) picks how
/// they are signed in (`FAKE_AUTH_GEMINI=none`: `agy` is not).
pub fn fake_bin_dir() -> Result<tempfile::TempDir, TestkitError> {
    let dir = tempfile::tempdir().map_err(|source| TestkitError::Io { path: std::env::temp_dir(), source })?;
    link_fake_agents(dir.path())?;
    Ok(dir)
}

/// `claude`, `codex` and `agy` in `dir` (created if needed), all symlinks to `fake-agent`.
pub fn link_fake_agents(dir: &Path) -> Result<(), TestkitError> {
    let bin = fake_agent_bin()?;
    std::fs::create_dir_all(dir).map_err(|source| TestkitError::Io { path: dir.to_owned(), source })?;
    for name in ["claude", "codex", "agy"] {
        let link = dir.join(name);
        std::os::unix::fs::symlink(&bin, &link).map_err(|source| TestkitError::Io { path: link, source })?;
    }
    Ok(())
}

/// How to start a `fake-craft`; `spawn_fake_craft(app)` uses the defaults.
#[derive(Debug, Clone)]
pub struct FakeCraftConfig {
    pub app: CraftApp,
    /// Defaults to the version on the app repo's HEAD.
    pub version: String,
    /// `FAKE_IDLE_MS`; `None` keeps the fake's default (30 s).
    pub idle_ms: Option<u64>,
    /// Require a token (default: PhotoCraft only): `auth` with one from a token file, or for
    /// FilmCraft one in every request, from `FILMCRAFT_CONTROL_TOKEN`.
    pub token: bool,
    /// More arguments for the fake (e.g. `--library`, `--automation-write-root`).
    pub args: Vec<String>,
    /// Another way with tokens (`FAKE_AUTH`); wins over `token`.
    pub auth: Option<SpawnAuth>,
    /// The `command.run` channel (`FAKE_DIALECT=command-run`).
    pub command_run: bool,
    /// More environment for the fake (`FAKE_JOB_MS`, `FAKE_REPLY_DEADLINE_MS`, …).
    pub env: Vec<(String, String)>,
}

/// A way with tokens for [`FakeCraftConfig::auth`] (the fake's `FAKE_AUTH`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpawnAuth {
    /// `auth {token}` first, the token from the env `var` (GridCraft).
    FirstEnv { var: String },
    /// The token from the env `var` in every request's `field`.
    Every { field: String, var: String },
    /// The fake makes the token and writes it to `<its folder>/app-token-{port}`; every request
    /// carries it in `field` (CADCraft, WordCraft). `keeps_id`: a refusal keeps the request's `id`.
    AppFile { field: String, keeps_id: bool },
}

impl FakeCraftConfig {
    pub fn new(app: CraftApp) -> Self {
        Self {
            app,
            version: default_version(app).to_owned(),
            idle_ms: None,
            // SolidCraft always wants one; FilmCraft only from 0.13 (`token(true)`).
            token: matches!(
                app,
                CraftApp::PhotoCraft | CraftApp::GridCraft | CraftApp::SolidCraft | CraftApp::TextureCraft | CraftApp::MaterialCraft
            ),
            args: Vec::new(),
            auth: None,
            command_run: false,
            env: Vec::new(),
        }
    }

    /// One more environment variable for the fake (`FAKE_JOB_MS=3000`).
    pub fn env(mut self, name: &str, value: &str) -> Self {
        self.env.push((name.to_owned(), value.to_owned()));
        self
    }

    pub fn version(mut self, version: &str) -> Self {
        version.clone_into(&mut self.version);
        self
    }

    pub fn idle_ms(mut self, ms: u64) -> Self {
        self.idle_ms = Some(ms);
        self
    }

    pub fn token(mut self, on: bool) -> Self {
        self.token = on;
        self
    }

    pub fn command_run(mut self, on: bool) -> Self {
        self.command_run = on;
        self
    }

    pub fn auth(mut self, auth: SpawnAuth) -> Self {
        self.auth = Some(auth);
        self
    }

    pub fn arg(mut self, arg: &str) -> Self {
        self.args.push(arg.to_owned());
        self
    }

    /// Start the fake on a free port and wait until it listens.
    pub fn spawn(&self) -> Result<FakeCraft, TestkitError> {
        let bin = fake_craft_bin()?;
        let dir =
            tempfile::Builder::new().prefix("fake-craft-").tempdir().map_err(|source| TestkitError::Io { path: std::env::temp_dir(), source })?;
        let log_path = dir.path().join("requests.jsonl");
        let mut cmd = Command::new(&bin);
        cmd.args(["--app", self.app.as_str(), "--control", "0", "--version", &self.version]);
        let mut token = None;
        cmd.env_remove("FILMCRAFT_CONTROL_TOKEN")
            .env_remove("GRIDCRAFT_CONTROL_TOKEN")
            .env_remove("SOLIDCRAFT_CONTROL_TOKEN")
            .env_remove("TEXTURECRAFT_CONTROL_TOKEN")
            .env_remove("MATERIALCRAFT_CONTROL_TOKEN")
            .env_remove("MATERIALCRAFT_CONTROL_TOKEN")
            .env_remove("FAKE_AUTH")
            .env_remove("FAKE_DIALECT")
            .env_remove("FAKE_JOB_MS")
            .env_remove("FAKE_REPLY_DEADLINE_MS")
            .env_remove("FAKE_JOB_FAIL");
        cmd.envs(self.env.iter().map(|(name, value)| (name, value)));
        if self.command_run {
            cmd.env("FAKE_DIALECT", "command-run");
        }
        let own = crate::fake_craft::Profile::of(self.app).own_token.filter(|_| self.auth.is_none());
        let app_file = match own {
            Some(o) => {
                cmd.env(o.dir_env, dir.path());
                dir.path().join(o.name)
            }
            None => dir.path().join("app-token-{port}"),
        };
        if let Some(auth) = &self.auth {
            let spec = match auth {
                SpawnAuth::FirstEnv { var } | SpawnAuth::Every { var, .. } => {
                    let value = random_hex(32);
                    cmd.env(var, &value);
                    token = Some((value, None));
                    match auth {
                        SpawnAuth::Every { field, .. } => format!("every:{field}:{var}"),
                        _ => format!("first-env:{var}"),
                    }
                }
                SpawnAuth::AppFile { field, keeps_id } => {
                    format!("app-file:{field}:{}{}", app_file.display(), if *keeps_id { ":keeps-id" } else { "" })
                }
            };
            cmd.env("FAKE_AUTH", spec);
        } else if let (true, Some(var)) = (self.token, crate::fake_craft::Profile::of(self.app).token_env) {
            let value = random_hex(32);
            cmd.env(var, &value);
            token = Some((value, None));
        } else if let (true, Some(var)) = (self.token, crate::fake_craft::request_token_env(self.app)) {
            let value = random_hex(32);
            cmd.env(var, &value);
            token = Some((value, None));
        } else if self.token {
            let value = random_hex(32);
            let file = dir.path().join("control-token");
            std::fs::write(&file, format!("{value}\n")).map_err(|source| TestkitError::Io { path: file.clone(), source })?;
            cmd.arg("--control-token-file").arg(&file);
            token = Some((value, Some(file)));
        }
        cmd.args(&self.args);
        let upper = self.app.as_str().to_ascii_uppercase();
        cmd.env("FAKE_CRAFT_LOG", &log_path)
            .env_remove(format!("{upper}_CONTROL_PORT"))
            .env_remove("PHOTOCRAFT_CONTROL_TOKEN_FILE")
            .env_remove("PHOTOCRAFT_CONTROL_TOKEN")
            .env_remove("FAKE_IDLE_MS")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        if let Some(ms) = self.idle_ms {
            cmd.env("FAKE_IDLE_MS", ms.to_string());
        }
        let mut child = cmd.spawn().map_err(TestkitError::Spawn)?;
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let port = match child.stderr.take().map(|pipe| watch_stderr(pipe, Arc::clone(&stderr))) {
            Some(ready) => ready.recv_timeout(READY_TIMEOUT).ok(),
            None => None,
        };
        let Some(port) = port else {
            let _ = child.kill();
            let _ = child.wait();
            let lines = stderr.lock().unwrap_or_else(PoisonError::into_inner).join("\n");
            return Err(TestkitError::NotReady { timeout_s: READY_TIMEOUT.as_secs(), stderr: lines });
        };
        if own.is_some() || matches!(&self.auth, Some(SpawnAuth::AppFile { .. })) {
            let file = PathBuf::from(app_file.display().to_string().replace("{port}", &port.to_string()));
            let value = std::fs::read_to_string(&file).map_err(|source| TestkitError::Io { path: file.clone(), source })?;
            token = Some((value.trim().to_owned(), Some(file)));
        }
        Ok(FakeCraft { app: self.app, version: self.version.clone(), child, port, token, log_path, stderr, dir })
    }
}

/// Start `fake-craft` for `app` with the defaults (`FakeCraftConfig::new`).
pub fn spawn_fake_craft(app: CraftApp) -> Result<FakeCraft, TestkitError> {
    FakeCraftConfig::new(app).spawn()
}

/// Keep reading stderr (so the pipe never fills), remember the lines, and report the port from
/// `<app>: control server listening on 127.0.0.1:<port>`.
fn watch_stderr(pipe: std::process::ChildStderr, lines: Arc<Mutex<Vec<String>>>) -> mpsc::Receiver<u16> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(pipe).lines() {
            let Ok(line) = line else { break };
            if let Some(port) = line.split("control server listening on 127.0.0.1:").nth(1).and_then(|p| p.trim().parse::<u16>().ok()) {
                let _ = tx.send(port);
            }
            lines.lock().unwrap_or_else(PoisonError::into_inner).push(line);
        }
    });
    rx
}

/// A running `fake-craft`; killed when dropped.
#[derive(Debug)]
pub struct FakeCraft {
    app: CraftApp,
    version: String,
    child: Child,
    port: u16,
    /// The token and, unless it is FilmCraft's env, its file.
    token: Option<(String, Option<PathBuf>)>,
    log_path: PathBuf,
    stderr: Arc<Mutex<Vec<String>>>,
    dir: tempfile::TempDir,
}

impl FakeCraft {
    pub fn app(&self) -> CraftApp {
        self.app
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// `127.0.0.1:<port>`.
    pub fn addr(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// The control token, when one is required.
    pub fn token(&self) -> Option<&str> {
        self.token.as_ref().map(|(t, _)| t.as_str())
    }

    pub fn token_file(&self) -> Option<&Path> {
        self.token.as_ref().and_then(|(_, f)| f.as_deref())
    }

    /// A temporary folder that lives as long as the fake (for files the test exports).
    pub fn dir(&self) -> &Path {
        self.dir.path()
    }

    /// The `FAKE_CRAFT_LOG` file.
    pub fn log_path(&self) -> &Path {
        &self.log_path
    }

    /// Every log entry so far: `{ts_ms, conn, request}` or `{ts_ms, conn, invalid, error}`.
    pub fn log(&self) -> Result<Vec<Value>, TestkitError> {
        let text = match std::fs::read_to_string(&self.log_path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(source) => return Err(TestkitError::Io { path: self.log_path.clone(), source }),
        };
        text.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).map_err(|source| TestkitError::Json { path: self.log_path.clone(), source }))
            .collect()
    }

    /// The requests received, in order: `{id, method, params}`.
    pub fn requests(&self) -> Result<Vec<Value>, TestkitError> {
        Ok(self.log()?.into_iter().filter_map(|mut e| e.get_mut("request").map(Value::take)).collect())
    }

    /// The commands run through `engine.execute` / `ui.menu.invoke`, in order: `(id, params)`.
    pub fn executed(&self) -> Result<Vec<(String, Value)>, TestkitError> {
        Ok(self
            .requests()?
            .into_iter()
            .filter(|r| matches!(r["method"].as_str(), Some("engine.execute" | "ui.menu.invoke" | "command")))
            .filter_map(|r| {
                let p = &r["params"];
                let id = p.get("command").or_else(|| p.get("id")).and_then(Value::as_str)?.to_owned();
                Some((id, p.get("params").cloned().unwrap_or(Value::Null)))
            })
            .collect())
    }

    /// Lines the fake wrote to stderr.
    pub fn stderr(&self) -> Vec<String> {
        self.stderr.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// `Some(status)` once the process has exited.
    pub fn try_wait(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }

    /// Wait up to `timeout` for the process to exit.
    pub fn wait_exit(&mut self, timeout: Duration) -> Option<ExitStatus> {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if let Some(status) = self.try_wait() {
                return Some(status);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }

    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for FakeCraft {
    fn drop(&mut self) {
        self.kill();
    }
}
