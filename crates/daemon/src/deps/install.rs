//! `deps.prepare` and `deps.install`: getting a missing dependency onto the machine, after the
//! user saw the plan and agreed. Nothing here runs before `deps.install`.
//!
//! A recipe is one of four kinds (`craftcrew_core::deps::How`):
//! - a package manager command CraftCrew runs itself (Homebrew, winget, scoop: no password);
//! - a command opened in a terminal window the user sees (anything with `sudo`, Homebrew's own
//!   installer): CraftCrew never types a password and never waits for that window;
//! - a download whose SHA-256 is checked before anything is unpacked under `~/.craftcrew/tools/`;
//! - advice only, which is never a step.
//!
//! Every step pushes where it is (`Push::Dep`), writes `~/.craftcrew/logs/deps/<id>-install.log`
//! and one audit row `dep_install`; the row is detected again when it ends.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_agents::install::{Ran, run_installer, tail};
use craftcrew_core::deps::{self as rules, Download, How, Manager, Recipe, Unpack};
use craftcrew_core::paths::Dir;
use craftcrew_core::repo::insert_audit;
use craftcrew_proto::deps::{DepId, DepInstallDone, DepInstalled, DepPlan, DepProgress};
use craftcrew_proto::ipc::Push;
use serde_json::json;

use super::{Search, is_program};
use crate::Daemon;

/// The longest one step may take ([`craftcrew_proto::deps::STEP_MINUTES`]; the clients wait by
/// the same number).
pub const STEP_TIMEOUT: Duration = craftcrew_proto::deps::STEP_LIMIT;
/// A program started with the command as its one argument instead of the system's terminal
/// (another terminal app; the tests).
pub const TERMINAL_ENV: &str = "CRAFTCREW_TERMINAL";
/// How often a running step is looked at for its current line.
const WATCH_EVERY: Duration = Duration::from_millis(250);

/// What one step came to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct StepOutcome {
    pub ran: bool,
    pub opened_terminal: bool,
    pub log: Option<PathBuf>,
    pub error: Option<String>,
}

impl StepOutcome {
    fn failed(log: Option<PathBuf>, error: String) -> Self {
        Self { ran: true, opened_terminal: false, log, error: Some(error) }
    }
}

/// Everything a step needs, so the tests can run one against stand-in programs.
pub(crate) struct Installer<'a> {
    /// `~/.craftcrew/tools`.
    pub tools: PathBuf,
    /// `~/.craftcrew/logs/deps`.
    pub logs: PathBuf,
    /// Where downloads are kept until they are checked.
    pub downloads: PathBuf,
    pub curl: PathBuf,
    pub tar: PathBuf,
    pub brew: Option<PathBuf>,
    pub winget: Option<PathBuf>,
    pub scoop: Option<PathBuf>,
    pub timeout: Duration,
    pub progress: &'a dyn Fn(DepProgress),
    pub audit: &'a dyn Fn(serde_json::Value),
    pub terminal: &'a dyn Fn(&str) -> Result<(), String>,
}

/// The last line with something on it in the last few KiB of `path`.
fn last_line(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(4096))).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    // A progress bar rewrites its line with carriage returns: the last rewrite is the line.
    let line = text.lines().rev().map(|l| l.rsplit('\r').find(|part| !part.trim().is_empty()).unwrap_or_default().trim()).find(|l| !l.is_empty())?;
    Some(line.chars().take(160).collect())
}

fn megabytes(bytes: u64) -> String {
    if bytes >= 10_000_000 { format!("{} MB", bytes / 1_000_000) } else { format!("{:.1} MB", bytes as f64 / 1_000_000.0) }
}

impl Installer<'_> {
    fn log_file(&self, id: DepId) -> PathBuf {
        self.logs.join(format!("{id}-install.log"))
    }

    fn say(&self, id: DepId, step: impl Into<String>, done: u32, total: u32) {
        (self.progress)(DepProgress { id, step: step.into(), done, total });
    }

    /// Run `program args`, its output into `log`, calling `watch` while it runs.
    fn run_watched(&self, program: &Path, args: &[String], env: &[(String, String)], log: &Path, mut watch: impl FnMut()) -> Result<Ran, String> {
        let program = program.to_str().ok_or("the program's path is not text")?;
        let timeout = self.timeout;
        std::thread::scope(|s| {
            let job = s.spawn(move || run_installer(program, args, env, log, timeout));
            while !job.is_finished() {
                watch();
                std::thread::sleep(WATCH_EVERY);
            }
            // Once more: what a quick program said last.
            watch();
            job.join().unwrap_or_else(|_| Err("the installer could not be watched".into()))
        })
    }

    fn manager(&self, manager: Manager) -> Option<PathBuf> {
        match manager {
            Manager::Brew => self.brew.clone(),
            Manager::Winget => self.winget.clone().or_else(|| Some("winget".into())),
            Manager::Scoop => self.scoop.clone().or_else(|| Some("scoop".into())),
        }
    }

    fn package(&self, id: DepId, manager: Manager, args: &[String], done: u32, total: u32) -> StepOutcome {
        let log = self.log_file(id);
        let Some(program) = self.manager(manager) else {
            return StepOutcome { ran: false, error: Some(format!("{} was not found", manager.program())), ..StepOutcome::default() };
        };
        let mut env: Vec<(String, String)> = Vec::new();
        if manager == Manager::Brew {
            // Never a question on a terminal nobody sees; its own folder first on PATH.
            env.extend([("NONINTERACTIVE".to_owned(), "1".to_owned()), ("HOMEBREW_NO_ENV_HINTS".to_owned(), "1".to_owned())]);
            let mut path: Vec<PathBuf> = program.parent().map(Path::to_path_buf).into_iter().collect();
            path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
            path.extend(["/usr/bin", "/bin", "/usr/sbin", "/sbin"].map(PathBuf::from));
            if let Ok(path) = std::env::join_paths(path) {
                env.push(("PATH".to_owned(), path.to_string_lossy().into_owned()));
            }
        }
        let mut shown = String::new();
        let ran = self.run_watched(&program, args, &env, &log, || {
            if let Some(line) = last_line(&log).filter(|l| *l != shown) {
                self.say(id, line.clone(), done, total);
                shown = line;
            }
        });
        match ran {
            Ok(ran) if ran.success => StepOutcome { ran: true, opened_terminal: false, log: Some(log), error: None },
            Ok(ran) => {
                let error = format!("`{} {}` failed (its output: {}):\n{}", manager.program(), args.join(" "), log.display(), tail(&ran.output, 8));
                StepOutcome::failed(Some(log), error)
            }
            Err(e) => StepOutcome::failed(Some(log), e),
        }
    }

    /// Fetch `download` and put it in place; nothing is unpacked unless its SHA-256 is the pinned one.
    fn download(&self, id: DepId, download: &Download, done: u32, total: u32) -> StepOutcome {
        let log = self.log_file(id);
        let fail = |error: String| StepOutcome::failed(Some(log.clone()), error);
        let name = download.url.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("download");
        let part = self.downloads.join(format!("{name}.part"));
        if let Err(e) = std::fs::create_dir_all(&self.downloads) {
            return fail(format!("{}: {e}", self.downloads.display()));
        }
        let _ = std::fs::remove_file(&part);
        // A little over the pinned size: a server that sends more is not sending this file.
        let limit = download.bytes + download.bytes / 20 + 1_000_000;
        let args: Vec<String> = [
            "-fL",
            "-sS",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "30",
            "--max-time",
            &self.timeout.as_secs().to_string(),
            "--max-filesize",
            &limit.to_string(),
            "-o",
            &part.to_string_lossy(),
            download.url,
        ]
        .map(str::to_owned)
        .to_vec();
        let mut shown = 0u64;
        let fetched = self.run_watched(&self.curl, &args, &[], &log, || {
            let have = std::fs::metadata(&part).map_or(0, |m| m.len());
            // A line per 5% or so, not per look.
            if have > shown + download.bytes / 20 {
                self.say(id, format!("Downloading {name}: {} of {}", megabytes(have), megabytes(download.bytes)), done, total);
                shown = have;
            }
        });
        match fetched {
            Ok(ran) if ran.success => {}
            Ok(ran) => {
                let _ = std::fs::remove_file(&part);
                return fail(format!("the download of {} failed (curl's output: {}):\n{}", download.url, log.display(), tail(&ran.output, 4)));
            }
            Err(e) => {
                let _ = std::fs::remove_file(&part);
                return fail(e);
            }
        }
        self.say(id, format!("Checking the SHA-256 of {name}"), done, total);
        let sum = match craftcrew_craft::install::sha256(&part) {
            Ok(sum) => sum,
            Err(e) => return fail(e.to_string()),
        };
        if sum != download.sha256 {
            let _ = std::fs::remove_file(&part);
            return fail(format!(
                "the download of {} is not the file CraftCrew expects (SHA-256 {sum}, expected {}): it was thrown away and nothing was unpacked",
                download.url, download.sha256
            ));
        }
        let dest = self.tools.join(download.dest);
        let placed = match download.unpack {
            Unpack::File => place_file(&part, &dest),
            Unpack::TarGz { strip } => {
                self.say(id, format!("Unpacking {name}"), done, total);
                self.unpack(&part, &dest, strip, &log)
            }
        };
        let _ = std::fs::remove_file(&part);
        match placed {
            Ok(()) => StepOutcome { ran: true, opened_terminal: false, log: Some(log), error: None },
            Err(e) => fail(e),
        }
    }

    /// Unpack into a folder beside `dest`, then swap it in: `dest` is whole or not there.
    fn unpack(&self, archive: &Path, dest: &Path, strip: u32, log: &Path) -> Result<(), String> {
        let staging = dest.with_extension("partial");
        let _ = std::fs::remove_dir_all(&staging);
        std::fs::create_dir_all(&staging).map_err(|e| format!("{}: {e}", staging.display()))?;
        let args: Vec<String> = ["-xzf", &archive.to_string_lossy(), "-C", &staging.to_string_lossy(), &format!("--strip-components={strip}")]
            .map(str::to_owned)
            .to_vec();
        let tar_log = log.with_extension("log.tar");
        let ran = self.run_watched(&self.tar, &args, &[], &tar_log, || {});
        let _ = std::fs::remove_file(&tar_log);
        let unpacked = match ran {
            Ok(ran) if ran.success => Ok(()),
            Ok(ran) => Err(format!("tar could not unpack {}:\n{}", archive.display(), tail(&ran.output, 4))),
            Err(e) => Err(e),
        };
        if let Err(e) = unpacked {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(e);
        }
        let _ = std::fs::remove_dir_all(dest);
        std::fs::rename(&staging, dest).map_err(|e| format!("{}: {e}", dest.display()))
    }

    /// Run `recipe` for `id`, step `done + 1` of `total`.
    pub(crate) fn run(&self, id: DepId, title: &str, recipe: &Recipe, done: u32, total: u32) -> StepOutcome {
        let command = recipe.command().unwrap_or_default();
        let outcome = match &recipe.how {
            How::Package { manager, args } => {
                self.say(id, format!("Installing {title}: {command}"), done, total);
                self.package(id, *manager, args, done, total)
            }
            How::Download(download) => {
                self.say(id, format!("Downloading {title}"), done, total);
                self.download(id, download, done, total)
            }
            How::Terminal { command } => {
                self.say(id, format!("Opening a terminal window for {title}"), done, total);
                match (self.terminal)(command) {
                    Ok(()) => StepOutcome { ran: true, opened_terminal: true, log: None, error: None },
                    Err(e) => StepOutcome::failed(None, format!("no terminal window could be opened ({e}); run it yourself: {command}")),
                }
            }
            How::Advice => StepOutcome::default(),
        };
        if outcome.ran {
            (self.audit)(json!({
                "id": id,
                "kind": recipe.kind(),
                "command": command,
                "success": outcome.error.is_none(),
                "opened_terminal": outcome.opened_terminal,
                "log": outcome.log,
            }));
        }
        let end = match (&outcome.error, outcome.opened_terminal) {
            (Some(_), _) => format!("{title} was not installed"),
            (None, true) => format!("{title}: finish in the terminal window, then check again"),
            (None, false) => format!("{title} is installed"),
        };
        self.say(id, end, done + 1, total);
        outcome
    }
}

/// Move `part` to `dest` (a file), across file systems if it must be.
fn place_file(part: &Path, dest: &Path) -> Result<(), String> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    if std::fs::rename(part, dest).is_ok() {
        return Ok(());
    }
    std::fs::copy(part, dest).map(|_| ()).map_err(|e| format!("{}: {e}", dest.display()))
}

/// The system's `tar` (`bsdtar` on macOS and Windows 10 and newer, GNU tar on Linux).
fn tar() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("tar.exe"), |root| PathBuf::from(root).join("System32").join("tar.exe"))
    } else {
        ["/usr/bin/tar", "/bin/tar"].iter().map(PathBuf::from).find(|p| p.is_file()).unwrap_or_else(|| "tar".into())
    }
}

/// Open `command` in a terminal window the user sees.
fn open_terminal(command: &str) -> Result<(), String> {
    if let Some(program) = std::env::var_os(TERMINAL_ENV).filter(|v| !v.is_empty()) {
        return craftcrew_proto::process::command(program).arg(command).spawn().map(|_| ()).map_err(|e| format!("{TERMINAL_ENV}: {e}"));
    }
    #[cfg(windows)]
    {
        Err("no terminal recipe is run on Windows".into())
    }
    #[cfg(not(windows))]
    {
        crate::agent_install::open_terminal(Path::new(""), &[], command)
    }
}

/// The plan for `ids` on this machine as it is now: every row is detected again first.
fn plan_now(d: &Daemon, ids: &[DepId]) -> (rules::Plan, Search) {
    let rows = super::check(d, &[], false);
    let search = super::search_now(d);
    let brew = rows.iter().any(|r| r.id == DepId::Homebrew && r.ok());
    (rules::plan(ids, &rows, &super::facts(&search, brew)), search)
}

/// `deps.prepare {ids}`: what `deps.install` would do. Nothing is changed and nothing is run
/// besides detection.
pub fn prepare(d: &Daemon, ids: &[DepId]) -> DepPlan {
    plan_now(d, ids).0.shown
}

/// `deps.install {ids}`: run the plan, one step after another. A step that fails does not stop
/// the ones after it; each row says how it ended.
pub fn install(d: &Daemon, ids: &[DepId]) -> Result<DepInstallDone, String> {
    let Ok(_one) = d.deps.installing.try_lock() else {
        return Err("another install for the media tools is running; wait for it to end".into());
    };
    let (plan, search) = plan_now(d, ids);
    let logs = d.paths.ensure(Dir::Logs).map_err(|e| e.to_string())?.join("deps");
    let server = d.server.clone();
    let progress = move |p: DepProgress| server.push(&Push::Dep(p));
    let audit = |details: serde_json::Value| {
        if let Err(e) = d.db.with(|c| insert_audit(c, "dep_install", None, &details)) {
            log::warn!("deps.install: the audit row was not written: {e}");
        }
    };
    let usable = |path: &Option<PathBuf>| path.clone().filter(|p| is_program(p));
    let installer = Installer {
        tools: super::tools_dir(d),
        logs,
        downloads: d.paths.dir(Dir::Cache).join("downloads").join("deps"),
        curl: crate::updates::curl(),
        tar: tar(),
        brew: super::find(d, DepId::Homebrew).map(|f| f.path),
        winget: usable(&search.overrides.winget),
        scoop: usable(&search.overrides.scoop),
        timeout: STEP_TIMEOUT,
        progress: &progress,
        audit: &audit,
        terminal: &open_terminal,
    };
    let total = u32::try_from(plan.steps.len()).unwrap_or(u32::MAX);
    let mut installed = Vec::new();
    for (done, step) in plan.steps.iter().enumerate() {
        let title = rules::dep(step.id).map_or(step.id.as_str(), |r| r.title);
        log::info!("deps.install {}: {}", step.id, step.recipe.command().unwrap_or_default());
        let mut outcome = installer.run(step.id, title, &step.recipe, u32::try_from(done).unwrap_or(u32::MAX), total);
        let Some(status) = super::check(d, &[step.id], false).into_iter().next() else { continue };
        if outcome.error.is_none() && !outcome.opened_terminal && !status.ok() {
            outcome.error = Some(format!(
                "the step finished, but {title} is still {}{}",
                status.state,
                status.problem.as_deref().map(|p| format!(": {p}")).unwrap_or_default()
            ));
        }
        if let Some(e) = &outcome.error {
            log::warn!("deps.install {}: {e}", step.id);
        }
        installed.push(DepInstalled {
            id: step.id,
            ran: outcome.ran,
            opened_terminal: outcome.opened_terminal,
            log: outcome.log.map(|l| l.display().to_string()),
            error: outcome.error,
            status,
        });
    }
    Ok(DepInstallDone { installed })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{empty, one};
    use super::*;
    use craftcrew_proto::deps::DepState;
    use craftcrew_testkit::fake_deps::{fake_brew, fake_program};
    use std::sync::Mutex;

    /// What a step said and wrote, for the assertions.
    #[derive(Default)]
    struct Seen {
        progress: Mutex<Vec<DepProgress>>,
        audit: Mutex<Vec<serde_json::Value>>,
        terminal: Mutex<Vec<String>>,
    }

    fn installer<'a>(
        tmp: &Path,
        seen: &'a Seen,
        progress: &'a dyn Fn(DepProgress),
        audit: &'a dyn Fn(serde_json::Value),
        terminal: &'a dyn Fn(&str) -> Result<(), String>,
    ) -> Installer<'a> {
        let _ = seen;
        Installer {
            tools: tmp.join("tools"),
            logs: tmp.join("logs"),
            downloads: tmp.join("downloads"),
            curl: tmp.join("curl"),
            tar: tar(),
            brew: None,
            winget: None,
            scoop: None,
            timeout: Duration::from_secs(30),
            progress,
            audit,
            terminal,
        }
    }

    /// Run `f` with an installer whose pushes, audit rows and terminal commands land in `seen`.
    fn with_installer<T>(tmp: &Path, seen: &Seen, f: impl FnOnce(&mut Installer<'_>) -> T) -> T {
        let progress = |p: DepProgress| seen.progress.lock().unwrap().push(p);
        let audit = |v: serde_json::Value| seen.audit.lock().unwrap().push(v);
        let terminal = |c: &str| -> Result<(), String> {
            seen.terminal.lock().unwrap().push(c.to_owned());
            Ok(())
        };
        let mut installer = installer(tmp, seen, &progress, &audit, &terminal);
        f(&mut installer)
    }

    /// A `curl` that writes `body` to its `-o` file and notes its arguments in `curl.log`.
    fn curl_serving(dir: &Path, body: &[u8]) -> PathBuf {
        std::fs::write(dir.join("body.bin"), body).unwrap();
        fake_program(
            dir,
            "curl",
            &format!(
                "echo \"$*\" >> '{log}'\nwhile [ $# -gt 0 ]; do if [ \"$1\" = \"-o\" ]; then shift; out=\"$1\"; fi; shift; done\ncp '{body}' \"$out\"",
                log = dir.join("curl.log").display(),
                body = dir.join("body.bin").display()
            ),
        )
        .unwrap()
    }

    fn sha256_of(dir: &Path, body: &[u8]) -> &'static str {
        let file = dir.join("sum.bin");
        std::fs::write(&file, body).unwrap();
        Box::leak(craftcrew_craft::install::sha256(&file).unwrap().into_boxed_str())
    }

    #[test]
    fn a_fake_brew_takes_ffmpeg_from_missing_to_ok() {
        let tmp = tempfile::tempdir().unwrap();
        let prefix = tmp.path().join("homebrew");
        let brew = fake_brew(&prefix).unwrap();
        let mut search = empty(tmp.path());
        search.overrides.brew = Some(brew.clone());
        search.places.brew_prefixes = vec![prefix.clone()];
        let before = one(&search, DepId::Ffmpeg);
        assert_eq!(before.state, DepState::Missing);
        let recipe = rules::recipe(DepId::Ffmpeg, &super::super::facts(&search, true)).unwrap();
        assert_eq!(std::fs::read_to_string(prefix.join("brew.log")).unwrap_or_default(), "", "nothing ran while planning");

        let seen = Seen::default();
        let outcome = with_installer(tmp.path(), &seen, |i| {
            i.brew = Some(brew.clone());
            i.run(DepId::Ffmpeg, "FFmpeg (full build)", &recipe, 0, 1)
        });
        assert_eq!((outcome.ran, outcome.opened_terminal, outcome.error.as_deref()), (true, false, None));
        let after = one(&search, DepId::Ffmpeg);
        assert_eq!((after.state, after.path.as_deref()), (DepState::Ok, prefix.join("opt/ffmpeg-full/bin/ffmpeg").to_str()));

        let progress = seen.progress.lock().unwrap();
        assert!(progress.len() >= 2, "{progress:?}");
        assert_eq!(
            progress.first().map(|p| (p.step.as_str(), p.done, p.total)),
            Some(("Installing FFmpeg (full build): brew install ffmpeg-full", 0, 1))
        );
        assert_eq!(progress.last().map(|p| (p.step.as_str(), p.done, p.total)), Some(("FFmpeg (full build) is installed", 1, 1)));
        assert!(
            progress.iter().any(|p| p.step.contains("ffmpeg-full was installed") || p.step.contains("Pouring")),
            "the installer's own lines: {progress:?}"
        );
        let audit = seen.audit.lock().unwrap();
        assert_eq!(audit.len(), 1);
        assert_eq!(
            (audit[0]["id"].as_str(), audit[0]["command"].as_str(), audit[0]["success"].as_bool()),
            (Some("ffmpeg"), Some("brew install ffmpeg-full"), Some(true))
        );
        let log = std::fs::read_to_string(tmp.path().join("logs/ffmpeg-install.log")).unwrap();
        assert!(log.contains("==> Pouring ffmpeg-full"), "{log}");
        assert_eq!(std::fs::read_to_string(prefix.join("brew.log")).unwrap(), "install ffmpeg-full\n");
    }

    #[test]
    fn a_failed_installer_changes_nothing_and_gives_its_last_lines() {
        let tmp = tempfile::tempdir().unwrap();
        let prefix = tmp.path().join("homebrew");
        let brew = fake_brew(&prefix).unwrap();
        std::fs::write(prefix.join("fail"), "").unwrap();
        let mut search = empty(tmp.path());
        search.overrides.brew = Some(brew.clone());
        search.places.brew_prefixes = vec![prefix.clone()];
        let recipe = rules::recipe(DepId::Ffmpeg, &super::super::facts(&search, true)).unwrap();
        let seen = Seen::default();
        let outcome = with_installer(tmp.path(), &seen, |i| {
            i.brew = Some(brew.clone());
            i.run(DepId::Ffmpeg, "FFmpeg (full build)", &recipe, 0, 1)
        });
        let error = outcome.error.unwrap();
        assert!(error.starts_with("`brew install ffmpeg-full` failed (its output: "), "{error}");
        assert!(error.ends_with("Error: ffmpeg-full: no bottle available!"), "the installer's last lines: {error}");
        assert_eq!(one(&search, DepId::Ffmpeg).state, DepState::Missing, "the state is as it was");
        assert_eq!(seen.audit.lock().unwrap()[0]["success"].as_bool(), Some(false));
        assert_eq!(seen.progress.lock().unwrap().last().map(|p| p.step.clone()).as_deref(), Some("FFmpeg (full build) was not installed"));

        // A package manager that is not there is said, and nothing runs.
        let outcome = with_installer(tmp.path(), &seen, |i| i.run(DepId::Ffmpeg, "FFmpeg (full build)", &recipe, 0, 1));
        assert_eq!((outcome.ran, outcome.error.as_deref()), (false, Some("brew was not found")));
        assert_eq!(seen.audit.lock().unwrap().len(), 1, "no audit row for what did not run");
    }

    fn file_recipe(download: Download) -> Recipe {
        Recipe { how: How::Download(download), summary: "a model".into(), size: None, needs_admin: false, needs: Vec::new() }
    }

    #[test]
    fn a_wrong_checksum_unpacks_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        curl_serving(tmp.path(), b"not the file that was pinned");
        let recipe = rules::recipe(DepId::FfmpegSkill, &rules::Facts::bare(craftcrew_proto::ipc::Os::MacOs)).unwrap();
        let seen = Seen::default();
        let outcome = with_installer(tmp.path(), &seen, |i| i.run(DepId::FfmpegSkill, "Media tool pack (ffmpeg-skill)", &recipe, 0, 1));
        let error = outcome.error.unwrap();
        assert!(error.contains("is not the file CraftCrew expects (SHA-256 "), "{error}");
        assert!(error.contains(&format!("expected {})", rules::FFMPEG_SKILL_SHA256)) && error.ends_with("nothing was unpacked"), "{error}");
        assert!(!tmp.path().join("tools").exists(), "nothing under the tools folder");
        assert_eq!(std::fs::read_dir(tmp.path().join("downloads")).unwrap().count(), 0, "the download was thrown away");
        assert_eq!(one(&empty(tmp.path()), DepId::FfmpegSkill).state, DepState::Missing);
        // Only https, and never more than a little over the pinned size.
        let asked = std::fs::read_to_string(tmp.path().join("curl.log")).unwrap();
        assert!(
            asked.contains("--proto =https --proto-redir =https")
                && asked.contains("--max-filesize 2338632")
                && asked.trim_end().ends_with(rules::FFMPEG_SKILL_URL),
            "{asked}"
        );
        assert_eq!(seen.audit.lock().unwrap()[0]["success"].as_bool(), Some(false));

        // A curl that fails: its last lines, nothing left behind.
        fake_program(tmp.path(), "curl", "echo 'curl: (22) The requested URL returned error: 404' >&2; exit 22").unwrap();
        let outcome = with_installer(tmp.path(), &seen, |i| i.run(DepId::FfmpegSkill, "Media tool pack (ffmpeg-skill)", &recipe, 0, 1));
        assert!(outcome.error.unwrap().ends_with("curl: (22) The requested URL returned error: 404"));
        assert!(!tmp.path().join("tools").exists());
    }

    #[test]
    fn a_checked_archive_is_unpacked_whole() {
        let tmp = tempfile::tempdir().unwrap();
        // A tarball laid out as npm's: everything under `package/`.
        let pack = tmp.path().join("pack/package");
        std::fs::create_dir_all(pack.join("mcp")).unwrap();
        std::fs::write(pack.join("mcp/server.py"), "print('hi')\n").unwrap();
        std::fs::write(pack.join("package.json"), r#"{"name":"ffmpeg-skill","version":"4.40.11"}"#).unwrap();
        let tgz = tmp.path().join("pack.tgz");
        let made = std::process::Command::new(tar())
            .args(["-czf", tgz.to_str().unwrap(), "-C", tmp.path().join("pack").to_str().unwrap(), "package"])
            .status()
            .unwrap();
        assert!(made.success());
        let body = std::fs::read(&tgz).unwrap();
        curl_serving(tmp.path(), &body);
        let download = Download {
            url: "https://example.test/ffmpeg-skill-4.40.11.tgz",
            sha256: sha256_of(tmp.path(), &body),
            bytes: body.len() as u64,
            unpack: Unpack::TarGz { strip: 1 },
            dest: "ffmpeg-skill/4.40.11",
        };
        // Something half-unpacked from an earlier try is replaced, not mixed in.
        let dest = tmp.path().join("tools/ffmpeg-skill/4.40.11");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("stale.txt"), "old").unwrap();
        let seen = Seen::default();
        let outcome =
            with_installer(tmp.path(), &seen, |i| i.run(DepId::FfmpegSkill, "Media tool pack (ffmpeg-skill)", &file_recipe(download), 0, 1));
        assert_eq!(outcome.error, None);
        assert!(dest.join("mcp/server.py").is_file() && !dest.join("stale.txt").exists());
        let status = one(&empty(tmp.path()), DepId::FfmpegSkill);
        assert_eq!((status.state, status.version.as_deref()), (DepState::Ok, Some("4.40.11")));
        let steps: Vec<String> = seen.progress.lock().unwrap().iter().map(|p| p.step.clone()).collect();
        assert!(
            steps.iter().any(|s| s == "Checking the SHA-256 of ffmpeg-skill-4.40.11.tgz")
                && steps.iter().any(|s| s == "Unpacking ffmpeg-skill-4.40.11.tgz"),
            "{steps:?}"
        );
    }

    #[test]
    fn the_speech_model_goes_from_missing_to_ok_with_a_fake_download() {
        let tmp = tempfile::tempdir().unwrap();
        let mut search = empty(tmp.path());
        fake_program(&tmp.path().join("bin"), "whisper-cli", "echo 'usage: whisper-cli [options] file0'").unwrap();
        search.places.path = vec![tmp.path().join("bin")];
        assert_eq!(one(&search, DepId::Whisper).state, DepState::Ok);
        let before = one(&search, DepId::WhisperModel);
        assert_eq!(before.state, DepState::Missing, "the program without a model cannot transcribe");
        let shown = before.recipe.unwrap();
        assert_eq!((shown.kind, shown.size.as_deref()), (craftcrew_proto::deps::RecipeKind::Download, Some("148 MB download")));

        let body = b"a model, as far as this test goes";
        curl_serving(tmp.path(), body);
        let download = Download {
            url: "https://example.test/ggml-base.bin",
            sha256: sha256_of(tmp.path(), body),
            bytes: body.len() as u64,
            unpack: Unpack::File,
            dest: rules::WHISPER_MODEL_FILE,
        };
        let seen = Seen::default();
        let outcome = with_installer(tmp.path(), &seen, |i| i.run(DepId::WhisperModel, "Speech model", &file_recipe(download), 0, 1));
        assert_eq!(outcome.error, None);
        let after = one(&search, DepId::WhisperModel);
        assert_eq!((after.state, after.version.as_deref()), (DepState::Ok, Some("base")));
        assert_eq!(after.path.as_deref(), tmp.path().join("tools/whisper/ggml-base.bin").to_str());
        assert_eq!(seen.audit.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_terminal_step_only_opens_the_window() {
        let tmp = tempfile::tempdir().unwrap();
        let recipe = rules::recipe(DepId::Homebrew, &rules::Facts::bare(craftcrew_proto::ipc::Os::MacOs)).unwrap();
        let seen = Seen::default();
        let outcome = with_installer(tmp.path(), &seen, |i| i.run(DepId::Homebrew, "Homebrew", &recipe, 0, 1));
        assert_eq!((outcome.ran, outcome.opened_terminal, outcome.error, outcome.log), (true, true, None, None));
        assert_eq!(*seen.terminal.lock().unwrap(), [rules::HOMEBREW_INSTALLER]);
        assert_eq!(seen.progress.lock().unwrap().last().unwrap().step, "Homebrew: finish in the terminal window, then check again");
        assert_eq!(seen.audit.lock().unwrap()[0]["opened_terminal"].as_bool(), Some(true));
    }

    #[test]
    fn the_current_line_of_a_log() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("log");
        assert_eq!(last_line(&log), None);
        std::fs::write(&log, "==> Fetching\n\n###  10%\r######  50%\r##########  100%\n   \n").unwrap();
        assert_eq!(last_line(&log).as_deref(), Some("##########  100%"));
        std::fs::write(&log, format!("{}\n==> Pouring ffmpeg-full\n", "x".repeat(10_000))).unwrap();
        assert_eq!(last_line(&log).as_deref(), Some("==> Pouring ffmpeg-full"));
        assert_eq!((megabytes(1_274_888), megabytes(147_951_465)), ("1.3 MB".to_owned(), "147 MB".to_owned()));
    }
}
