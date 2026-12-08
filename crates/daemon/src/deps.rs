//! The dependency registry at work: finding FFmpeg, Python, the tool pack, speech to text and the
//! caption font on this machine (`deps.list`, `deps.check`, the "Media tools" part of `doctor`), and
//! installing what is missing after the user agreed (`deps.prepare`, `deps.install`: `install`).
//! The rules are `craftcrew_core::deps`.
//!
//! For the other parts of the daemon: [`find`] gives a program's place and version, and
//! [`media_path`] the `PATH` every media process is started with. Nothing else looks for
//! `ffmpeg`, `ffprobe`, `python` or `whisper`.
//!
//! What was found is kept for the daemon's life and looked for again by `deps.check`, after an
//! install, and when something that was missing is asked for again a while later.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use craftcrew_core::db::now_ms;
use craftcrew_core::deps::{self as rules, Facts, FfmpegFacts, LinuxPackages, Places, Verdict};
use craftcrew_proto::deps::{DepId, DepState, DepStatus};
use craftcrew_proto::ipc::Os;

use crate::Daemon;

mod install;

pub use install::{install, prepare};

/// How long one question to a program (`ffmpeg -filters`, `python3 --version`) may take.
const QUESTION_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the tool pack's own `doctor` may take (`deps.check {deep: true}`).
const DOCTOR_TIMEOUT: Duration = Duration::from_secs(60);
/// A row that was not usable is looked for again when asked for after this long.
const RETRY_AFTER: Duration = Duration::from_secs(30);
/// Most programs of one name that are asked for their version.
const MAX_CANDIDATES: usize = 12;
/// Most folder entries read while looking for the caption font.
const FONT_WALK_BUDGET: usize = 20_000;

/// A program or file the registry found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub version: Option<String>,
}

/// What the daemon keeps about the dependencies.
#[derive(Default)]
pub struct State {
    cache: Mutex<Cache>,
    /// One `deps.install` at a time.
    installing: Mutex<()>,
}

#[derive(Default)]
struct Cache {
    rows: BTreeMap<DepId, Detected>,
    /// The login shell's `PATH`, asked once (`None`: not asked yet).
    shell_path: Option<Vec<PathBuf>>,
}

/// A row with what the clients do not need.
#[derive(Debug, Clone)]
struct Detected {
    status: DepStatus,
    path: Option<PathBuf>,
    /// `ffmpeg`'s row: the `ffprobe` that goes with it.
    ffprobe: Option<PathBuf>,
    at: Instant,
}

/// Exact places given by the environment or the configuration, which win over looking.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overrides {
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
    pub python: Option<PathBuf>,
    pub brew: Option<PathBuf>,
    pub whisper: Option<PathBuf>,
    pub whisper_model: Option<PathBuf>,
    pub caption_font: Option<PathBuf>,
    /// The tool pack's folder (`CRAFTCREW_FFMPEG_SKILL`, else `[media] skill_dir`).
    pub skill: Option<PathBuf>,
    pub winget: Option<PathBuf>,
    pub scoop: Option<PathBuf>,
}

/// Everything detection reads about the machine, so tests can describe one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    pub places: Places,
    pub overrides: Overrides,
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

impl Search {
    /// This machine: the environment, the configuration, and `shell_path` (the login shell's
    /// `PATH`, already asked).
    fn of_machine(d: &Daemon, shell_path: &[PathBuf]) -> Self {
        let os = rules::current_os();
        let home = std::env::home_dir();
        let brew = env_path(rules::BREW_ENV);
        let narrowed = std::env::var_os(rules::SEARCH_ENV);
        let mut brew_prefixes: Vec<PathBuf> = brew.as_deref().and_then(rules::brew_prefix).into_iter().collect();
        let mut path = Vec::new();
        match &narrowed {
            Some(dirs) => path.extend(std::env::split_paths(dirs).filter(|p| !p.as_os_str().is_empty())),
            None => {
                brew_prefixes.extend(env_path("HOMEBREW_PREFIX"));
                brew_prefixes.extend(rules::default_brew_prefixes(os));
                path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
                path.extend(shell_path.iter().cloned());
            }
        }
        let skill = env_path(rules::FFMPEG_SKILL_ENV).or_else(|| configured_skill_dir(d, home.as_deref()));
        Self {
            places: Places {
                os,
                home,
                tools: tools_dir(d),
                brew_prefixes,
                path,
                usual: narrowed.is_none(),
                local_app_data: env_path("LOCALAPPDATA"),
            },
            overrides: Overrides {
                ffmpeg: env_path(rules::FFMPEG_ENV),
                ffprobe: env_path(rules::FFPROBE_ENV),
                python: env_path(rules::PYTHON_ENV),
                brew,
                whisper: env_path(rules::WHISPER_ENV),
                whisper_model: env_path(rules::WHISPER_MODEL_ENV),
                caption_font: env_path(rules::CAPTION_FONT_ENV),
                skill,
                winget: env_path(rules::WINGET_ENV),
                scoop: env_path(rules::SCOOP_ENV),
            },
        }
    }
}

/// `[media] skill_dir`: the user's own copy of the tool pack (`~` is the home folder).
fn configured_skill_dir(d: &Daemon, home: Option<&Path>) -> Option<PathBuf> {
    let config = craftcrew_core::config::load_config(&d.paths).ok()?;
    let dir = config.media.skill_dir.trim();
    if dir.is_empty() {
        return None;
    }
    Some(home.map_or_else(|| PathBuf::from(dir), |home| craftcrew_core::paths::expand_tilde(Path::new(dir), home)))
}

/// `~/.craftcrew/tools`.
pub fn tools_dir(d: &Daemon) -> PathBuf {
    d.paths.home().join(rules::TOOLS_DIR)
}

// ---- asking programs ---------------------------------------------------------------------------

struct Answer {
    success: bool,
    stdout: String,
    stderr: String,
}

impl Answer {
    /// Where a version is printed: stdout, or stderr for the programs that write it there.
    fn text(&self) -> &str {
        if self.stdout.trim().is_empty() { &self.stderr } else { &self.stdout }
    }
}

/// Run `program args` and read what it prints; `None` when it cannot run or does not end in time.
fn ask(program: &Path, args: &[&str], envs: &[(&str, &std::ffi::OsStr)], timeout: Duration) -> Option<Answer> {
    let mut child = craftcrew_proto::process::command(program)
        .args(args)
        .envs(envs.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    // Read both while it runs: a listing is larger than a pipe holds.
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let out = read(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let err = read(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < timeout => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                // The readers are left to end on their own: a child of the program may still
                // hold the pipes.
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let (stdout, stderr) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    Some(Answer { success: status.success(), stdout, stderr })
}

fn is_program(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else { return false };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

/// Apple's `/usr/bin/python3` is a stub that opens "install the command line developer tools"
/// when they are not there: it is only asked when they are.
fn is_apple_stub(path: &Path, os: Os) -> bool {
    os == Os::MacOs
        && path.starts_with("/usr/bin")
        && !Path::new("/Library/Developer/CommandLineTools/usr/bin/python3").exists()
        && !Path::new("/Applications/Xcode.app").exists()
}

/// The programs `id` could be, in the order they are tried, each file once.
fn candidates(id: DepId, places: &Places) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    for dir in rules::program_dirs(id, places) {
        for stem in rules::program_stems(id) {
            for name in rules::program_names(stem, places.os) {
                let path = dir.join(name);
                if !is_program(&path) || is_apple_stub(&path, places.os) {
                    continue;
                }
                let real = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                if !seen.contains(&real) {
                    seen.push(real);
                    found.push(path);
                }
                if found.len() >= MAX_CANDIDATES {
                    return found;
                }
            }
        }
    }
    found
}

/// The first program named `stem` in `dirs`.
fn first_program(stem: &str, dirs: &[PathBuf], os: Os) -> Option<PathBuf> {
    dirs.iter().flat_map(|dir| rules::program_names(stem, os).into_iter().map(move |n| dir.join(n))).find(|p| is_program(p))
}

// ---- detection ---------------------------------------------------------------------------------

/// A row before it is dressed for the clients.
struct Outcome {
    verdict: Verdict,
    path: Option<PathBuf>,
    version: Option<String>,
    ffprobe: Option<PathBuf>,
}

impl Outcome {
    fn missing(problem: impl Into<String>) -> Self {
        Self { verdict: Verdict::of(DepState::Missing, problem), path: None, version: None, ffprobe: None }
    }

    fn found(path: PathBuf, version: Option<String>, verdict: Verdict) -> Self {
        Self { verdict, path: Some(path), version, ffprobe: None }
    }
}

/// An override that names something which is not there: said plainly instead of looking elsewhere.
fn bad_override(var: &str, path: &Path, what: &str) -> Outcome {
    Outcome::missing(format!("{var} names {}, which is not {what}", path.display()))
}

fn ffmpeg_facts(ffmpeg: &Path, ffprobe: bool) -> FfmpegFacts {
    let listing = |flag: &'static str| ask(ffmpeg, &["-hide_banner", flag], &[], QUESTION_TIMEOUT).filter(|a| a.success).map(|a| a.stdout);
    // The three questions at once: a full build takes a moment to start each time.
    let (version, filters, encoders) = std::thread::scope(|s| {
        let filters = s.spawn(|| listing("-filters"));
        let encoders = s.spawn(|| listing("-encoders"));
        let version = ask(ffmpeg, &["-version"], &[], QUESTION_TIMEOUT);
        (version, filters.join().ok().flatten(), encoders.join().ok().flatten())
    });
    let Some(version) = version.as_ref().and_then(|v| rules::ffmpeg_version_text(v.text())) else { return FfmpegFacts::default() };
    FfmpegFacts {
        version: Some(version.to_owned()),
        filters: filters.as_deref().and_then(rules::parse_filters),
        encoders: encoders.as_deref().and_then(rules::parse_encoders),
        ffprobe,
    }
}

fn detect_ffmpeg(search: &Search) -> Outcome {
    let os = search.places.os;
    let tried = match &search.overrides.ffmpeg {
        Some(path) if !is_program(path) => return bad_override(rules::FFMPEG_ENV, path, "a program"),
        Some(path) => vec![path.clone()],
        None => candidates(DepId::Ffmpeg, &search.places),
    };
    let mut best: Option<Outcome> = None;
    for ffmpeg in tried {
        let ffprobe = search
            .overrides
            .ffprobe
            .clone()
            .filter(|p| is_program(p))
            .or_else(|| first_program("ffprobe", &ffmpeg.parent().map(Path::to_path_buf).into_iter().collect::<Vec<_>>(), os));
        let facts = ffmpeg_facts(&ffmpeg, ffprobe.is_some());
        let verdict = rules::judge_ffmpeg(&facts);
        let better = best.as_ref().is_none_or(|b| rules::rank(verdict.state) > rules::rank(b.verdict.state));
        if better {
            let done = verdict.state == DepState::Ok;
            best = Some(Outcome { verdict, path: Some(ffmpeg), version: facts.version, ffprobe });
            if done {
                break;
            }
        }
    }
    best.unwrap_or_else(|| Outcome::missing("no ffmpeg was found in CraftCrew's tools folder, Homebrew's ffmpeg-full, PATH or the usual folders"))
}

fn detect_python(search: &Search) -> Outcome {
    let tried = match &search.overrides.python {
        Some(path) if !is_program(path) => return bad_override(rules::PYTHON_ENV, path, "a program"),
        Some(path) => vec![path.clone()],
        None => candidates(DepId::Python, &search.places),
    };
    let mut best: Option<Outcome> = None;
    for python in tried {
        let answer = ask(&python, &["--version"], &[], QUESTION_TIMEOUT);
        let text = answer.as_ref().map(Answer::text).unwrap_or_default();
        let verdict = rules::judge_python(text);
        if best.as_ref().is_none_or(|b| rules::rank(verdict.state) > rules::rank(b.verdict.state)) {
            let done = verdict.state == DepState::Ok;
            best = Some(Outcome::found(python, rules::python_version_text(text).map(str::to_owned), verdict));
            if done {
                break;
            }
        }
    }
    best.unwrap_or_else(|| Outcome::missing("no python3 was found on PATH or in the usual folders"))
}

/// `"version"` in the tool pack's `package.json`.
fn skill_version(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("package.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value.get("version")?.as_str().map(str::to_owned)
}

fn detect_skill(search: &Search) -> Outcome {
    let has_server = |dir: &Path| dir.join(rules::FFMPEG_SKILL_SERVER).is_file();
    let (dir, named) = match &search.overrides.skill {
        Some(dir) => (dir.clone(), true),
        None => (rules::pinned_skill_dir(&search.places.tools), false),
    };
    if !has_server(&dir) {
        return if named {
            Outcome::missing(format!("{} has no {}: it is not a copy of ffmpeg-skill", dir.display(), rules::FFMPEG_SKILL_SERVER))
        } else {
            Outcome::missing(format!("ffmpeg-skill {} is not in {}", rules::FFMPEG_SKILL_VERSION, search.places.tools.display()))
        };
    }
    let version = skill_version(&dir);
    let mut verdict = Verdict::ok();
    if named && version.as_deref() != Some(rules::FFMPEG_SKILL_VERSION) {
        verdict.problem = Some(format!(
            "your own copy{}; CraftCrew is tried with {}",
            version.as_deref().map(|v| format!(" is {v}")).unwrap_or_else(|| " has no version".to_owned()),
            rules::FFMPEG_SKILL_VERSION
        ));
    }
    Outcome::found(dir, version, verdict)
}

fn detect_whisper(search: &Search, deep: bool) -> Outcome {
    let found = match &search.overrides.whisper {
        Some(path) if !is_program(path) => return bad_override(rules::WHISPER_ENV, path, "a program"),
        Some(path) => Some(path.clone()),
        None => candidates(DepId::Whisper, &search.places).into_iter().next(),
    };
    let Some(path) = found else { return Outcome::missing("no whisper-cli was found on PATH or in the usual folders") };
    let mut verdict = Verdict::ok();
    if deep {
        let usable = ask(&path, &["--help"], &[], QUESTION_TIMEOUT).is_some_and(|a| format!("{}{}", a.stdout, a.stderr).contains("usage"));
        if !usable {
            verdict = Verdict::of(DepState::Unknown, "it did not answer `--help`");
        }
    }
    Outcome::found(path, None, verdict)
}

fn detect_model(search: &Search) -> Outcome {
    if let Some(path) = &search.overrides.whisper_model {
        return if path.is_file() {
            let name = path.file_name().and_then(|n| n.to_str()).and_then(rules::model_name).map(str::to_owned);
            Outcome::found(path.clone(), name, Verdict::ok())
        } else {
            bad_override(rules::WHISPER_MODEL_ENV, path, "a file")
        };
    }
    for dir in rules::model_dirs(&search.places) {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut models: Vec<(String, PathBuf)> = entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let name = e.file_name().to_str().and_then(rules::model_name).map(str::to_owned)?;
                e.path().is_file().then(|| (name, e.path()))
            })
            .collect();
        // The one CraftCrew offers first, else by name.
        models.sort_by_key(|(name, _)| (name != rules::WHISPER_MODEL_NAME, name.clone()));
        if let Some((name, path)) = models.into_iter().next() {
            return Outcome::found(path, Some(name), Verdict::ok());
        }
    }
    Outcome::missing("no whisper.cpp model (ggml-*.bin) was found: speech to text needs one")
}

/// A file named `name` under `dir`, at most `depth` folders down.
fn find_file(dir: &Path, name: &str, depth: u32, budget: &mut usize) -> Option<PathBuf> {
    let direct = dir.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    if depth == 0 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.filter_map(Result::ok) {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        if entry.file_type().is_ok_and(|t| t.is_dir())
            && let Some(found) = find_file(&entry.path(), name, depth - 1, budget)
        {
            return Some(found);
        }
    }
    None
}

fn detect_font(search: &Search) -> Outcome {
    if let Some(path) = &search.overrides.caption_font {
        return if path.is_file() {
            Outcome::found(path.clone(), None, Verdict::ok())
        } else {
            bad_override(rules::CAPTION_FONT_ENV, path, "a file")
        };
    }
    let mut budget = FONT_WALK_BUDGET;
    for dir in rules::font_dirs(&search.places) {
        if let Some(path) = find_file(&dir, rules::CAPTION_FONT_FILE, 3, &mut budget) {
            return Outcome::found(path, None, Verdict::ok());
        }
    }
    Outcome::missing(format!("{} is not installed: captions and titles are set in another face", rules::CAPTION_FONT_NAME))
}

fn detect_brew(search: &Search, deep: bool) -> Outcome {
    let found = match &search.overrides.brew {
        Some(path) if !is_program(path) => return bad_override(rules::BREW_ENV, path, "a program"),
        Some(path) => Some(path.clone()),
        None => candidates(DepId::Homebrew, &search.places).into_iter().next(),
    };
    let Some(path) = found else { return Outcome::missing("Homebrew is not installed") };
    // `brew --version` takes a moment: only when asked to look closely.
    let version = deep
        .then(|| ask(&path, &["--version"], &[], QUESTION_TIMEOUT))
        .flatten()
        .and_then(|a| a.stdout.lines().next().and_then(|l| l.strip_prefix("Homebrew ")).map(|v| v.trim().to_owned()));
    Outcome::found(path, version, Verdict::ok())
}

/// What recipes depend on: which package managers this machine has.
fn facts(search: &Search, brew: bool) -> Facts {
    let os = search.places.os;
    let dirs = rules::program_dirs(DepId::Homebrew, &search.places);
    let has = |named: &Option<PathBuf>, stem: &str| {
        named.as_deref().is_some_and(is_program) || (os == Os::Windows && first_program(stem, &dirs, os).is_some())
    };
    let linux = (os == Os::Linux)
        .then(|| {
            let system: Vec<PathBuf> =
                if search.places.usual { vec!["/usr/bin".into(), "/usr/sbin".into(), "/bin".into()] } else { search.places.path.clone() };
            LinuxPackages::PROGRAMS.iter().find(|(program, _)| first_program(program, &system, os).is_some()).map(|(_, pm)| *pm)
        })
        .flatten();
    Facts { os, brew, winget: has(&search.overrides.winget, "winget"), scoop: has(&search.overrides.scoop, "scoop"), linux }
}

/// The tool pack's own `doctor`: what it says it cannot do with this FFmpeg.
fn skill_doctor(skill: &Path, python: &Path, path: &OsString) -> Option<Verdict> {
    let script = skill.join("scripts").join("_contract.py");
    let script = script.to_str()?;
    let envs: [(&str, &std::ffi::OsStr); 2] = [("PATH", path.as_os_str()), ("PYTHONDONTWRITEBYTECODE", std::ffi::OsStr::new("1"))];
    let answer = ask(python, &["-B", script, "doctor", "--json"], &envs, DOCTOR_TIMEOUT)?;
    let report: serde_json::Value = serde_json::from_str(answer.stdout.trim()).ok()?;
    if report.get("ok")?.as_bool()? {
        return Some(Verdict::ok());
    }
    let lacking: Vec<String> = report
        .get("missing")
        .and_then(|m| m.as_array())
        .map(|m| m.iter().filter_map(|v| v.as_str().map(str::to_owned)).take(12).collect())
        .unwrap_or_default();
    let problem = format!(
        "its own check says this machine lacks: {}",
        if lacking.is_empty() { "something it does not name".to_owned() } else { lacking.join(", ") }
    );
    Some(Verdict { state: DepState::Incomplete, lacking, problem: Some(problem) })
}

/// Detect `ids` (every row of this system when empty) on the machine `search` describes.
fn detect(search: &Search, ids: &[DepId], deep: bool) -> Vec<Detected> {
    let os = search.places.os;
    let wanted: Vec<DepId> = rules::rows(os).map(|row| row.id).filter(|id| ids.is_empty() || ids.contains(id)).collect();
    // Homebrew first: the recipes of the other rows depend on it.
    let brew = detect_brew(search, deep && wanted.contains(&DepId::Homebrew));
    let facts = facts(search, brew.verdict.state == DepState::Ok);
    let mut outcomes: BTreeMap<DepId, Outcome> = BTreeMap::new();
    for id in &wanted {
        let outcome = match id {
            DepId::Ffmpeg => detect_ffmpeg(search),
            DepId::Python => detect_python(search),
            DepId::FfmpegSkill => detect_skill(search),
            DepId::Whisper => detect_whisper(search, deep),
            DepId::WhisperModel => detect_model(search),
            DepId::CaptionFont => detect_font(search),
            DepId::Homebrew => continue,
        };
        outcomes.insert(*id, outcome);
    }
    if wanted.contains(&DepId::Homebrew) {
        outcomes.insert(DepId::Homebrew, brew);
    }
    if deep
        && let Some(verdict) = deep_skill_verdict(search, &outcomes)
        && let Some(skill) = outcomes.get_mut(&DepId::FfmpegSkill)
    {
        skill.verdict = verdict;
    }
    let at = Instant::now();
    let checked_at = now_ms();
    wanted
        .into_iter()
        .filter_map(|id| {
            let row = rules::dep(id)?;
            let o = outcomes.remove(&id)?;
            let status = DepStatus {
                id,
                title: row.title.to_owned(),
                purpose: row.purpose.to_owned(),
                optional: row.optional,
                state: o.verdict.state,
                path: o.path.as_ref().map(|p| p.display().to_string()),
                version: o.version,
                lacking: o.verdict.lacking,
                problem: o.verdict.problem,
                recipe: (o.verdict.state != DepState::Ok).then(|| rules::recipe(id, &facts)).flatten().map(|r| r.describe()),
                checked_at,
                deep,
            };
            Some(Detected { status, path: o.path, ffprobe: o.ffprobe, at })
        })
        .collect()
}

/// The tool pack asked about this machine, when it, Python and FFmpeg were all just found.
fn deep_skill_verdict(search: &Search, outcomes: &BTreeMap<DepId, Outcome>) -> Option<Verdict> {
    let usable = |id: DepId| outcomes.get(&id).filter(|o| o.verdict.state == DepState::Ok).and_then(|o| o.path.clone());
    let (skill, python, ffmpeg) = (usable(DepId::FfmpegSkill)?, usable(DepId::Python)?, usable(DepId::Ffmpeg)?);
    let mut dirs: Vec<PathBuf> = ffmpeg.parent().map(Path::to_path_buf).into_iter().collect();
    dirs.extend(search.places.path.iter().cloned());
    let path = std::env::join_paths(dirs).ok()?;
    skill_doctor(&skill, &python, &path)
        .or_else(|| Some(Verdict::of(DepState::Unknown, "its own check (`_contract.py doctor --json`) did not answer")))
}

// ---- the daemon's view -------------------------------------------------------------------------

/// The user's login shell: `SHELL`, else the system's usual one.
fn login_shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| if cfg!(target_os = "macos") { "/bin/zsh".into() } else { "/bin/bash".into() })
}

/// The login shell's `PATH`: a daemon started from the Dock has only the system's. Not asked on
/// Windows (the user's `Path` is the process's) or when the search is narrowed.
fn ask_shell_path() -> Vec<PathBuf> {
    if cfg!(windows) || std::env::var_os(rules::SEARCH_ENV).is_some() {
        return Vec::new();
    }
    craftcrew_agents::install::shell_path(&login_shell()).map(|p| std::env::split_paths(&p).collect()).unwrap_or_default()
}

fn lock(d: &Daemon) -> std::sync::MutexGuard<'_, Cache> {
    d.deps.cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The rows that are programs found by looking through folders: the ones a longer `PATH` can help.
const ON_PATH: [DepId; 4] = [DepId::Ffmpeg, DepId::Python, DepId::Whisper, DepId::Homebrew];

/// Detect `ids` (all when empty) again and keep the result.
///
/// The login shell is asked for its `PATH` only when a program is not found without it (a slow
/// profile makes that question take seconds), and then once: `again` asks it anew, since the
/// user may have installed something or changed a profile since.
fn refresh(d: &Daemon, cache: &mut Cache, ids: &[DepId], deep: bool, again: bool) {
    let search = Search::of_machine(d, cache.shell_path.as_deref().unwrap_or_default());
    let mut rows = detect(&search, ids, deep);
    let lacking: Vec<DepId> = rows.iter().filter(|r| ON_PATH.contains(&r.status.id) && r.status.state != DepState::Ok).map(|r| r.status.id).collect();
    if !lacking.is_empty() && (again || cache.shell_path.is_none()) {
        let shell_path = ask_shell_path();
        let changed = cache.shell_path.as_deref() != Some(shell_path.as_slice());
        cache.shell_path = Some(shell_path);
        if changed {
            let search = Search::of_machine(d, cache.shell_path.as_deref().unwrap_or_default());
            let found = detect(&search, &lacking, deep);
            rows.retain(|r| !lacking.contains(&r.status.id));
            rows.extend(found);
        }
    }
    for row in rows {
        cache.rows.insert(row.status.id, row);
    }
}

/// The machine as detection sees it now (with the shell's `PATH` if it was asked).
fn search_now(d: &Daemon) -> Search {
    let cache = lock(d);
    Search::of_machine(d, cache.shell_path.as_deref().unwrap_or_default())
}

fn listed(cache: &Cache, ids: &[DepId]) -> Vec<DepStatus> {
    rules::rows(rules::current_os())
        .filter(|row| ids.is_empty() || ids.contains(&row.id))
        .filter_map(|row| cache.rows.get(&row.id))
        .map(|r| r.status.clone())
        .collect()
}

/// `deps.list`: every row of this system as last detected (detected now when never before).
pub fn list(d: &Daemon) -> Vec<DepStatus> {
    let mut cache = lock(d);
    if cache.rows.is_empty() {
        refresh(d, &mut cache, &[], false, false);
    }
    listed(&cache, &[])
}

/// `deps.check {ids?, deep?}`: detect again (`ids` empty: every row). `deep` also asks the tool
/// pack's own doctor, Homebrew's version and whether whisper starts.
pub fn check(d: &Daemon, ids: &[DepId], deep: bool) -> Vec<DepStatus> {
    let mut cache = lock(d);
    refresh(d, &mut cache, ids, deep, true);
    listed(&cache, ids)
}

/// The row `id` as last detected; looked for again when it was not usable a while ago, or when
/// what was found is gone.
fn current(d: &Daemon, id: DepId) -> Option<Detected> {
    let mut cache = lock(d);
    let stale = match cache.rows.get(&id) {
        None => true,
        Some(row) if matches!(row.status.state, DepState::Ok | DepState::Incomplete) => row.path.as_ref().is_some_and(|p| !p.exists()),
        Some(row) => row.at.elapsed() >= RETRY_AFTER,
    };
    if stale {
        let ids = if cache.rows.is_empty() { Vec::new() } else { vec![id] };
        refresh(d, &mut cache, &ids, false, false);
    }
    cache.rows.get(&id).cloned()
}

/// What the skills of a message need ([`craftcrew_core::skills::REQUIRES`]) that is not on this
/// computer (missing, or too old to be used): the rows, and the sentence for the user, which
/// says what the agent cannot do without them (work with the media tools, get the words of a
/// recording). A row that could not be checked is not called missing.
pub fn lacking_for(d: &Daemon, skills: &[String]) -> Option<(Vec<DepId>, String)> {
    use craftcrew_core::skills::{MEDIA_TOOLS, SPEECH};
    let needed = craftcrew_core::skills::requires(skills);
    let lacking: Vec<(DepStatus, Vec<&str>)> = needed
        .iter()
        .filter_map(|(id, by)| Some((status(d, *id)?, by.clone())))
        .filter(|(row, _)| matches!(row.state, DepState::Missing | DepState::TooOld))
        .collect();
    if lacking.is_empty() {
        return None;
    }
    let ids: Vec<DepId> = lacking.iter().map(|(row, _)| row.id).collect();
    // A kind of work is named when the skills need all of its rows and one of them is lacking.
    let hit = |rows: &[DepId]| rows.iter().all(|r| needed.iter().any(|(id, _)| id == r)) && rows.iter().any(|r| ids.contains(r));
    let (media, speech) = (hit(MEDIA_TOOLS), hit(SPEECH));
    let (what, cannot) = match (media, speech) {
        (true, true) => ("the media tools and speech to text", "cut, caption or export a video, or get the words of a recording,"),
        (false, true) => ("speech to text", "get the words of a recording with `transcribe`"),
        _ => ("the media tools", "cut, caption or export a video"),
    };
    // The skills in the order the table has them.
    let mut by: Vec<&str> = Vec::new();
    for skill in lacking.iter().flat_map(|(_, by)| by.iter().copied()) {
        if !by.contains(&skill) {
            by.push(skill);
        }
    }
    let rows: Vec<String> = lacking
        .iter()
        .map(|(row, _)| if row.state == DepState::TooOld { format!("{} is too old", row.title) } else { format!("{} is missing", row.title) })
        .collect();
    let sentence = format!(
        "{} {what}, and on this computer {}: the agent cannot {cannot} until that is installed. Install it in Settings › Media tools, or with `craftcrew deps install {}`.",
        match by.as_slice() {
            [one] => format!("the skill {one} needs"),
            many => format!("the skills {} need", many.join(", ")),
        },
        rows.join(", "),
        ids.iter().map(|id| id.as_str()).collect::<Vec<_>>().join(" ")
    );
    Some((ids, sentence))
}

/// The row `id` as the clients see it.
pub fn status(d: &Daemon, id: DepId) -> Option<DepStatus> {
    current(d, id).map(|row| row.status)
}

/// Where `id` is and its version, when it can be used: `ok`, or `incomplete` (a program that
/// runs and is new enough, without everything the media tools use; [`status`] names what).
/// `None` when it is missing, too old or could not be read.
pub fn find(d: &Daemon, id: DepId) -> Option<Found> {
    let row = current(d, id)?;
    matches!(row.status.state, DepState::Ok | DepState::Incomplete).then_some(())?;
    Some(Found { path: row.path?, version: row.status.version })
}

/// The `ffprobe` that goes with the `ffmpeg` [`find`] gives.
pub fn ffprobe(d: &Daemon) -> Option<PathBuf> {
    let row = current(d, DepId::Ffmpeg)?;
    matches!(row.status.state, DepState::Ok | DepState::Incomplete).then_some(())?;
    row.ffprobe
}

/// What `program args` prints on its standard output when it ends well within `timeout`.
pub(crate) fn output_of(program: &Path, args: &[&str], envs: &[(&str, &std::ffi::OsStr)], timeout: Duration) -> Option<String> {
    ask(program, args, envs, timeout).filter(|answer| answer.success).map(|answer| answer.stdout)
}

/// The `PATH` every media process is started with: the folders of the FFmpeg, Python and whisper
/// the registry found, then the daemon's own. The tool pack takes `ffmpeg` from `PATH` only, so
/// this is what makes it use the full build.
pub fn media_path(d: &Daemon) -> OsString {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut add = |dir: Option<PathBuf>| {
        if let Some(dir) = dir.filter(|d| !d.as_os_str().is_empty() && !dirs.contains(d)) {
            dirs.push(dir);
        }
    };
    for id in [DepId::Ffmpeg, DepId::Python, DepId::Whisper] {
        add(find(d, id).and_then(|f| f.path.parent().map(Path::to_path_buf)));
    }
    add(ffprobe(d).and_then(|p| p.parent().map(Path::to_path_buf)));
    for dir in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        add(Some(dir));
    }
    if cfg!(unix) {
        for dir in ["/usr/bin", "/bin"] {
            add(Some(dir.into()));
        }
    }
    std::env::join_paths(dirs).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use craftcrew_testkit::fake_deps::{FfmpegBuild, fake_ffmpeg, fake_program, fake_python};

    /// A machine with nothing on it but `tmp`: no real folder is searched.
    pub(crate) fn empty(tmp: &Path) -> Search {
        Search {
            places: Places {
                os: Os::MacOs,
                home: Some(tmp.join("home")),
                tools: tmp.join("tools"),
                brew_prefixes: Vec::new(),
                path: Vec::new(),
                usual: false,
                local_app_data: None,
            },
            overrides: Overrides::default(),
        }
    }

    pub(crate) fn one(search: &Search, id: DepId) -> DepStatus {
        let rows = detect(search, &[id], false);
        assert_eq!(rows.len(), 1, "{id}");
        rows.into_iter().next().unwrap().status
    }

    #[test]
    fn ffmpeg_is_judged_by_its_own_listings() {
        let tmp = tempfile::tempdir().unwrap();
        let mut search = empty(tmp.path());
        let missing = one(&search, DepId::Ffmpeg);
        assert_eq!((missing.state, missing.path), (DepState::Missing, None));
        assert_eq!(missing.recipe.unwrap().command.as_deref(), Some("brew install ffmpeg-full"));

        // Homebrew's plain formula: found, new enough, and not enough.
        let plain = fake_ffmpeg(&tmp.path().join("plain"), "9.1", FfmpegBuild::Plain).unwrap();
        search.overrides.ffmpeg = Some(plain.clone());
        let status = one(&search, DepId::Ffmpeg);
        assert_eq!((status.state, status.version.as_deref()), (DepState::Incomplete, Some("9.1")));
        assert_eq!(status.lacking, ["drawtext", "subtitles", "vidstabdetect", "vidstabtransform"]);
        assert_eq!(status.path.as_deref(), plain.to_str());
        assert!(status.problem.unwrap().contains("drawtext, subtitles, vidstabdetect"));

        let full = fake_ffmpeg(&tmp.path().join("full"), "9.1", FfmpegBuild::Full).unwrap();
        search.overrides.ffmpeg = Some(full);
        let status = one(&search, DepId::Ffmpeg);
        assert_eq!((status.state, status.lacking.len(), status.recipe, status.problem), (DepState::Ok, 0, None, None));

        let old = fake_ffmpeg(&tmp.path().join("old"), "5.1.6-0+deb12u1", FfmpegBuild::Full).unwrap();
        search.overrides.ffmpeg = Some(old);
        let status = one(&search, DepId::Ffmpeg);
        assert_eq!((status.state, status.version.as_deref()), (DepState::TooOld, Some("5.1.6-0+deb12u1")));

        // A full build without ffprobe beside it, and a program that is not FFmpeg.
        let lonely = fake_ffmpeg(&tmp.path().join("lonely"), "9.1", FfmpegBuild::Full).unwrap();
        std::fs::remove_file(lonely.with_file_name("ffprobe")).unwrap();
        search.overrides.ffmpeg = Some(lonely);
        assert_eq!(one(&search, DepId::Ffmpeg).lacking, ["ffprobe"]);
        search.overrides.ffmpeg = Some(fake_program(&tmp.path().join("other"), "ffmpeg", "echo hello").unwrap());
        assert_eq!(one(&search, DepId::Ffmpeg).state, DepState::Unknown, "found, but unreadable: not missing");
        search.overrides.ffmpeg = Some(tmp.path().join("nothing-here"));
        let status = one(&search, DepId::Ffmpeg);
        assert_eq!(status.state, DepState::Missing);
        assert!(status.problem.unwrap().starts_with("CRAFTCREW_FFMPEG names "));
    }

    #[test]
    fn the_full_build_under_a_homebrew_prefix_wins_over_the_plain_one_on_path() {
        let tmp = tempfile::tempdir().unwrap();
        let prefix = tmp.path().join("brew");
        fake_program(&prefix.join("bin"), "brew", "echo 'Homebrew 7.0.20'").unwrap();
        fake_ffmpeg(&prefix.join("bin"), "9.1", FfmpegBuild::Plain).unwrap();
        let full = fake_ffmpeg(&prefix.join("opt/ffmpeg-full/bin"), "9.1", FfmpegBuild::Full).unwrap();
        let mut search = empty(tmp.path());
        search.places.brew_prefixes = vec![prefix.clone()];
        // The plain one is on PATH; the keg-only one never is.
        search.places.path = vec![prefix.join("bin")];
        let rows = detect(&search, &[DepId::Ffmpeg], false);
        let row = rows.first().unwrap();
        assert_eq!((row.status.state, row.path.as_deref()), (DepState::Ok, Some(full.as_path())));
        assert_eq!(row.ffprobe.as_deref(), Some(full.with_file_name("ffprobe").as_path()));

        // Without the full build the plain one is what there is, and the row says what it lacks.
        std::fs::remove_dir_all(prefix.join("opt")).unwrap();
        let status = one(&search, DepId::Ffmpeg);
        assert_eq!(status.state, DepState::Incomplete);
        assert_eq!(status.recipe.unwrap().needs, [DepId::Homebrew]);
        let brew = detect(&search, &[DepId::Homebrew], true).remove(0).status;
        assert_eq!((brew.state, brew.version.as_deref()), (DepState::Ok, Some("7.0.20")));
    }

    #[test]
    fn python_takes_the_first_new_enough_one() {
        let tmp = tempfile::tempdir().unwrap();
        let mut search = empty(tmp.path());
        assert_eq!(one(&search, DepId::Python).state, DepState::Missing);
        // The system's old `python3` comes first on PATH; a newer one is further down.
        let old = fake_python(&tmp.path().join("system"), "python3", "3.9.6").unwrap();
        search.places.path = vec![tmp.path().join("system"), tmp.path().join("local")];
        let status = one(&search, DepId::Python);
        assert_eq!((status.state, status.version.as_deref(), status.path.as_deref()), (DepState::TooOld, Some("3.9.6"), old.to_str()));
        assert!(status.problem.unwrap().contains("older than 3.10"));
        let new = fake_python(&tmp.path().join("local"), "python3", "3.12.4").unwrap();
        let status = one(&search, DepId::Python);
        assert_eq!((status.state, status.version.as_deref(), status.path.as_deref()), (DepState::Ok, Some("3.12.4"), new.to_str()));
        // A named one is the only one asked.
        search.overrides.python = Some(old);
        assert_eq!(one(&search, DepId::Python).state, DepState::TooOld);
    }

    #[test]
    fn the_tool_pack_the_model_and_the_font_are_files() {
        let tmp = tempfile::tempdir().unwrap();
        let mut search = empty(tmp.path());
        for id in [DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel, DepId::CaptionFont] {
            assert_eq!(one(&search, id).state, DepState::Missing, "{id}");
        }
        assert_eq!(one(&search, DepId::FfmpegSkill).recipe.unwrap().command.as_deref(), Some(rules::FFMPEG_SKILL_URL));

        let pinned = rules::pinned_skill_dir(&search.places.tools);
        std::fs::create_dir_all(pinned.join("mcp")).unwrap();
        std::fs::write(pinned.join("mcp/server.py"), "").unwrap();
        std::fs::write(pinned.join("package.json"), r#"{"name":"ffmpeg-skill","version":"4.40.11"}"#).unwrap();
        let status = one(&search, DepId::FfmpegSkill);
        assert_eq!((status.state, status.version.as_deref(), status.problem), (DepState::Ok, Some("4.40.11"), None));

        // The user's own copy, of another version: used, and said.
        let own = tmp.path().join("own");
        std::fs::create_dir_all(own.join("mcp")).unwrap();
        std::fs::write(own.join("mcp/server.py"), "").unwrap();
        std::fs::write(own.join("package.json"), r#"{"version":"4.41.0"}"#).unwrap();
        search.overrides.skill = Some(own.clone());
        let status = one(&search, DepId::FfmpegSkill);
        assert_eq!((status.state, status.path.as_deref()), (DepState::Ok, own.to_str()));
        assert!(status.problem.unwrap().contains("is 4.41.0"));
        search.overrides.skill = Some(tmp.path().join("not-a-skill"));
        assert_eq!(one(&search, DepId::FfmpegSkill).state, DepState::Missing);

        std::fs::create_dir_all(search.places.tools.join("whisper")).unwrap();
        std::fs::write(search.places.tools.join("whisper/ggml-small.bin"), "model").unwrap();
        assert_eq!(one(&search, DepId::WhisperModel).version.as_deref(), Some("small"));
        std::fs::write(search.places.tools.join("whisper/ggml-base.bin"), "model").unwrap();
        let status = one(&search, DepId::WhisperModel);
        assert_eq!((status.state, status.version.as_deref()), (DepState::Ok, Some("base")));

        std::fs::create_dir_all(search.places.tools.join("fonts/dejavu/ttf")).unwrap();
        std::fs::write(search.places.tools.join("fonts/dejavu/ttf/DejaVuSans.ttf"), "font").unwrap();
        assert_eq!(one(&search, DepId::CaptionFont).state, DepState::Ok);

        fake_program(&tmp.path().join("bin"), "whisper-cli", "echo 'usage: whisper-cli [options] file0'").unwrap();
        search.places.path = vec![tmp.path().join("bin")];
        assert_eq!(detect(&search, &[DepId::Whisper], true).remove(0).status.state, DepState::Ok);
    }

    #[test]
    fn rows_come_in_registry_order_with_this_systems_recipes() {
        let tmp = tempfile::tempdir().unwrap();
        let mut search = empty(tmp.path());
        let ids: Vec<DepId> = detect(&search, &[], false).into_iter().map(|r| r.status.id).collect();
        assert_eq!(ids, DepId::ALL);
        search.places.os = Os::Linux;
        fake_program(&tmp.path().join("sys"), "apt-get", "true").unwrap();
        search.places.path = vec![tmp.path().join("sys")];
        let rows = detect(&search, &[], false);
        assert!(!rows.iter().any(|r| r.status.id == DepId::Homebrew), "Homebrew is a macOS row");
        let ffmpeg = rows.into_iter().find(|r| r.status.id == DepId::Ffmpeg).unwrap().status;
        assert_eq!(ffmpeg.recipe.unwrap().command.as_deref(), Some("sudo apt-get install -y ffmpeg"));
    }

    #[test]
    fn a_long_listing_is_read_whole_and_a_hung_program_is_given_up() {
        let tmp = tempfile::tempdir().unwrap();
        // More than a pipe holds (64 KiB).
        let chatty =
            fake_program(tmp.path(), "chatty", "i=0; while [ $i -lt 3000 ]; do echo 'a line of forty characters, more or less'; i=$((i+1)); done")
                .unwrap();
        let answer = ask(&chatty, &[], &[], QUESTION_TIMEOUT).unwrap();
        assert_eq!((answer.success, answer.stdout.lines().count()), (true, 3000));
        let hung = fake_program(tmp.path(), "hung", "exec sleep 30").unwrap();
        let started = Instant::now();
        assert!(ask(&hung, &[], &[], Duration::from_millis(200)).is_none());
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}
