//! The dependency registry: the programs and files the media tools need, what counts as having
//! them, where they are looked for and how each would be installed per system. The rules are
//! here (no I/O); the daemon detects and installs (`craftcrew_daemon::deps`).
//!
//! - "Is FFmpeg installed" is a capability check, not a file check: Homebrew's plain `ffmpeg` has
//!   no `drawtext`, `subtitles` or `vidstab*`, so captions, titles and stabilizing would fail. A
//!   build is `incomplete` until every required filter and encoder is in its own listings.
//! - A daemon started from the Dock has almost no `PATH` and `ffmpeg-full` is keg-only (never on
//!   `PATH`), so programs are looked for in named folders ([`program_dirs`]), not only on `PATH`.
//! - A listing that could not be read is `unknown`, never `missing`.
//! - Media programs are found only through this registry; no other code looks for `ffmpeg`,
//!   `ffprobe`, `python` or `whisper` on its own.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use craftcrew_proto::deps::{DepId, DepPlan, DepRecipe, DepState, DepStatus, RecipeKind};
use craftcrew_proto::ipc::Os;

/// An exact `ffmpeg` to use instead of looking for one.
pub const FFMPEG_ENV: &str = "CRAFTCREW_FFMPEG";
/// An exact `ffprobe` (else the one beside `ffmpeg`).
pub const FFPROBE_ENV: &str = "CRAFTCREW_FFPROBE";
/// An exact Python.
pub const PYTHON_ENV: &str = "CRAFTCREW_PYTHON";
/// An exact `brew`; its prefix is also where `opt/ffmpeg-full` is looked for.
pub const BREW_ENV: &str = "CRAFTCREW_BREW";
/// An exact `whisper-cli`.
pub const WHISPER_ENV: &str = "CRAFTCREW_WHISPER";
/// An exact whisper.cpp model file.
pub const WHISPER_MODEL_ENV: &str = "CRAFTCREW_WHISPER_MODEL";
/// An exact `DejaVuSans.ttf`.
pub const CAPTION_FONT_ENV: &str = "CRAFTCREW_CAPTION_FONT";
/// A folder holding the tool pack, instead of the pinned copy under `~/.craftcrew/tools`.
pub const FFMPEG_SKILL_ENV: &str = "CRAFTCREW_FFMPEG_SKILL";
/// Folders (separated as `PATH` is) searched instead of `PATH`, the login shell's `PATH` and the
/// usual install folders; empty: none. For locked-down machines and for tests, which must not
/// find the programs really installed.
pub const SEARCH_ENV: &str = "CRAFTCREW_DEPS_SEARCH";
/// `winget` / `scoop` to use (Windows).
pub const WINGET_ENV: &str = "CRAFTCREW_WINGET";
pub const SCOOP_ENV: &str = "CRAFTCREW_SCOOP";

/// The oldest FFmpeg the tool pack accepts (`MIN_FFMPEG` in its contract).
pub const MIN_FFMPEG: (u32, u32) = (6, 1);
/// The oldest Python the tool pack runs on (`MIN_PYTHON` in its contract).
pub const MIN_PYTHON: (u32, u32) = (3, 10);

/// Filters every build must have: without one of them a tool of the pack fails.
pub const REQUIRED_FILTERS: &[&str] = &[
    "drawtext",
    "subtitles",
    "vidstabdetect",
    "vidstabtransform",
    "loudnorm",
    "xfade",
    "acrossfade",
    "amix",
    "overlay",
    "scdet",
    "silencedetect",
    "cropdetect",
    "tile",
    "tpad",
    "boxblur",
    "hqdn3d",
    "yadif",
    "reverse",
    "rotate",
    "showwaves",
    "v360",
    "xstack",
];
/// Encoders every build must have.
pub const REQUIRED_ENCODERS: &[&str] = &["libx264", "aac"];
/// Wanted, not required: a tool works without them, with fewer choices.
pub const WANTED_FILTERS: &[&str] = &["zscale", "ass"];
pub const WANTED_ENCODERS: &[&str] = &["libx265", "libsvtav1", "libvpx-vp9", "libmp3lame", "libopus"];

/// The pinned tool pack: `ffmpeg-skill` by kajisho5 (MIT), as published on the npm registry.
pub const FFMPEG_SKILL_VERSION: &str = "4.40.11";
pub const FFMPEG_SKILL_URL: &str = "https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz";
pub const FFMPEG_SKILL_SHA256: &str = "1c4d1d6813150b7ec678a292afab2ce3dd1378a755fe41451259ee4041cb5e30";
pub const FFMPEG_SKILL_BYTES: u64 = 1_274_888;
/// The tool pack's MCP server, relative to its folder.
pub const FFMPEG_SKILL_SERVER: &str = "mcp/server.py";

/// The face the tool pack sets captions and titles in unless told otherwise.
pub const CAPTION_FONT_NAME: &str = "DejaVu Sans";
pub const CAPTION_FONT_FILE: &str = "DejaVuSans.ttf";

/// `~/.craftcrew/tools`: what CraftCrew downloads for the media tools.
pub const TOOLS_DIR: &str = "tools";

/// A row of the registry: what does not depend on the machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dep {
    pub id: DepId,
    pub title: &'static str,
    /// What it is needed for.
    pub purpose: &'static str,
    /// The media tools work without it.
    pub optional: bool,
    /// How it is detected, for people (`docs/ARCHITECTURE.md`).
    pub detection: &'static str,
    /// The systems the row is listed on.
    pub os: &'static [Os],
}

const EVERYWHERE: &[Os] = &[Os::MacOs, Os::Linux, Os::Windows];

/// The registry. It is made to grow: a new row is one entry here, a recipe in [`recipe`] and a
/// detection in the daemon.
pub const REGISTRY: &[Dep] = &[
    Dep {
        id: DepId::Ffmpeg,
        title: "FFmpeg (full build)",
        purpose: "every media tool: cutting, joining, captions, titles, audio, exports",
        optional: false,
        detection: "ffmpeg and ffprobe, version 6.1 or newer, with the filters and encoders the tools use (read from `-filters` and `-encoders`)",
        os: EVERYWHERE,
    },
    Dep {
        id: DepId::Python,
        title: "Python",
        purpose: "running the media tool pack",
        optional: false,
        detection: "python3, version 3.10 or newer",
        os: EVERYWHERE,
    },
    Dep {
        id: DepId::FfmpegSkill,
        title: "Media tool pack (ffmpeg-skill)",
        purpose: "the media tools themselves (41 tools)",
        optional: false,
        detection: "the pinned copy under ~/.craftcrew/tools/ffmpeg-skill, or the folder `[media] skill_dir` names",
        os: EVERYWHERE,
    },
    Dep {
        id: DepId::Whisper,
        title: "Speech to text (whisper.cpp)",
        purpose: "captions from speech and cutting filler words",
        optional: true,
        detection: "whisper-cli (or whisper-cpp)",
        os: EVERYWHERE,
    },
    Dep {
        id: DepId::WhisperModel,
        title: "Speech model",
        purpose: "captions from speech and cutting filler words",
        optional: true,
        detection: "a ggml-*.bin model file under ~/.craftcrew/tools/whisper or ~/.cache/whisper.cpp",
        os: EVERYWHERE,
    },
    Dep {
        id: DepId::CaptionFont,
        title: "Caption font (DejaVu Sans)",
        purpose: "captions and titles in the default face",
        optional: true,
        detection: "DejaVuSans.ttf in a fonts folder",
        // On Windows the tool pack reads the Fonts folder and falls back to Arial.
        os: &[Os::MacOs, Os::Linux],
    },
    Dep {
        id: DepId::Homebrew,
        title: "Homebrew",
        purpose: "installing the rows above",
        optional: true,
        detection: "brew in /opt/homebrew/bin or /usr/local/bin",
        os: &[Os::MacOs],
    },
];

/// The row `id`.
pub fn dep(id: DepId) -> Option<&'static Dep> {
    REGISTRY.iter().find(|d| d.id == id)
}

/// The rows listed on `os`, in order.
pub fn rows(os: Os) -> impl Iterator<Item = &'static Dep> {
    REGISTRY.iter().filter(move |d| d.os.contains(&os))
}

/// This system; an unknown one is treated as Linux (the same folders and no package manager).
pub fn current_os() -> Os {
    match std::env::consts::OS {
        "macos" => Os::MacOs,
        "windows" => Os::Windows,
        _ => Os::Linux,
    }
}

// ---- recipes -----------------------------------------------------------------------------------

/// A package manager whose commands CraftCrew runs itself: none of them asks for a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manager {
    Brew,
    Winget,
    Scoop,
}

impl Manager {
    pub const fn program(self) -> &'static str {
        match self {
            Manager::Brew => "brew",
            Manager::Winget => "winget",
            Manager::Scoop => "scoop",
        }
    }
}

/// A Linux system package manager: its commands need `sudo`, so they go to a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxPackages {
    Apt,
    Dnf,
    Pacman,
}

impl LinuxPackages {
    /// The programs that tell which one a system has, in the order they are asked.
    pub const PROGRAMS: &[(&str, LinuxPackages)] = &[("apt-get", LinuxPackages::Apt), ("dnf", LinuxPackages::Dnf), ("pacman", LinuxPackages::Pacman)];

    fn install(self, packages: &str) -> String {
        match self {
            LinuxPackages::Apt => format!("sudo apt-get install -y {packages}"),
            LinuxPackages::Dnf => format!("sudo dnf install -y {packages}"),
            LinuxPackages::Pacman => format!("sudo pacman -S --needed {packages}"),
        }
    }
}

/// What a recipe depends on about the machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts {
    pub os: Os,
    pub brew: bool,
    pub winget: bool,
    pub scoop: bool,
    pub linux: Option<LinuxPackages>,
}

impl Facts {
    /// A machine with none of the package managers.
    pub const fn bare(os: Os) -> Self {
        Self { os, brew: false, winget: false, scoop: false, linux: None }
    }
}

/// How a downloaded file is put in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unpack {
    /// A `.tgz` whose first `strip` path parts are dropped.
    TarGz { strip: u32 },
    /// The file itself.
    File,
}

/// A file fetched with its SHA-256 checked before anything is unpacked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Download {
    pub url: &'static str,
    /// Lowercase hex.
    pub sha256: &'static str,
    pub bytes: u64,
    pub unpack: Unpack,
    /// Where it goes, relative to `~/.craftcrew/tools`: a folder for an archive, a file otherwise.
    pub dest: &'static str,
}

/// What gets a dependency onto the machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// `<manager> <args>`, run by CraftCrew.
    Package {
        manager: Manager,
        args: Vec<String>,
    },
    /// A shell command opened in a terminal window the user sees.
    Terminal {
        command: String,
    },
    Download(Download),
    /// Nothing CraftCrew runs.
    Advice,
}

/// One recipe: [`How`] with what the user is told before agreeing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub how: How,
    pub summary: String,
    pub size: Option<&'static str>,
    pub needs_admin: bool,
    /// Rows that must be `ok` first.
    pub needs: Vec<DepId>,
}

impl Recipe {
    fn package(manager: Manager, args: &[&str], summary: &str, size: &'static str) -> Self {
        Self {
            how: How::Package { manager, args: args.iter().map(|a| (*a).to_owned()).collect() },
            summary: summary.to_owned(),
            size: Some(size),
            needs_admin: false,
            needs: if manager == Manager::Brew { vec![DepId::Homebrew] } else { Vec::new() },
        }
    }

    fn terminal(command: String, summary: &str, size: &'static str) -> Self {
        Self { how: How::Terminal { command }, summary: summary.to_owned(), size: Some(size), needs_admin: true, needs: Vec::new() }
    }

    fn advice(summary: &str) -> Self {
        Self { how: How::Advice, summary: summary.to_owned(), size: None, needs_admin: false, needs: Vec::new() }
    }

    pub const fn kind(&self) -> RecipeKind {
        match self.how {
            How::Package { .. } => RecipeKind::PackageManager,
            How::Terminal { .. } => RecipeKind::Terminal,
            How::Download(_) => RecipeKind::Download,
            How::Advice => RecipeKind::Advice,
        }
    }

    /// The command or address, as it is shown and logged.
    pub fn command(&self) -> Option<String> {
        match &self.how {
            How::Package { manager, args } => Some(format!("{} {}", manager.program(), args.join(" "))),
            How::Terminal { command } => Some(command.clone()),
            How::Download(d) => Some(d.url.to_owned()),
            How::Advice => None,
        }
    }

    /// As the clients see it.
    pub fn describe(&self) -> DepRecipe {
        DepRecipe {
            kind: self.kind(),
            command: self.command(),
            summary: self.summary.clone(),
            size: self.size.map(str::to_owned),
            needs_admin: self.needs_admin,
            needs: self.needs.clone(),
        }
    }
}

/// Homebrew's own installer, as its site gives it.
pub const HOMEBREW_INSTALLER: &str = r#"/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)""#;

const WINGET_AGREE: [&str; 2] = ["--accept-source-agreements", "--accept-package-agreements"];

/// How `id` would be installed on a machine with `facts`; `None`: the row is not listed there.
///
/// macOS goes through Homebrew (a recipe names it in `needs` whether or not it is there: the plan
/// says when it is missing). Linux packages need `sudo`, so they open a terminal. The Linux and
/// Windows recipes are written from the package names and are not yet tried on those systems.
pub fn recipe(id: DepId, facts: &Facts) -> Option<Recipe> {
    if !dep(id)?.os.contains(&facts.os) {
        return None;
    }
    let os = facts.os;
    Some(match (id, os) {
        (DepId::Ffmpeg, Os::MacOs) => Recipe::package(
            Manager::Brew,
            &["install", "ffmpeg-full"],
            "Homebrew's full FFmpeg build (the plain `ffmpeg` formula has no captions, titles or stabilizing)",
            "about 60 MB, plus up to 100 formulae it depends on (about 760 MB installed)",
        ),
        (DepId::Ffmpeg, Os::Linux) => match facts.linux {
            Some(pm) => Recipe::terminal(
                pm.install("ffmpeg"),
                "the system's FFmpeg package (it must be 6.1 or newer: Ubuntu 24.04, Debian 13, Fedora with RPM Fusion)",
                "about 100 MB with its libraries",
            ),
            None => Recipe::advice("install FFmpeg 6.1 or newer with your system's package manager, or set CRAFTCREW_FFMPEG to a full static build"),
        },
        (DepId::Ffmpeg, Os::Windows) => {
            if facts.winget {
                let mut args = vec!["install", "--id", "Gyan.FFmpeg", "-e"];
                args.extend(WINGET_AGREE);
                Recipe::package(Manager::Winget, &args, "the full FFmpeg build from gyan.dev, through winget", "about 200 MB")
            } else if facts.scoop {
                Recipe::package(Manager::Scoop, &["install", "ffmpeg"], "FFmpeg through scoop", "about 200 MB")
            } else {
                Recipe::advice(
                    "install winget (App Installer, from the Microsoft Store) or scoop, or set CRAFTCREW_FFMPEG to ffmpeg.exe of a full build",
                )
            }
        }
        (DepId::Python, Os::MacOs) => {
            Recipe::package(Manager::Brew, &["install", "python@3.13"], "Python 3.13 from Homebrew", "about 70 MB installed")
        }
        (DepId::Python, Os::Linux) => match facts.linux {
            Some(pm) => {
                Recipe::terminal(pm.install(if pm == LinuxPackages::Pacman { "python" } else { "python3" }), "the system's Python 3", "about 30 MB")
            }
            None => Recipe::advice("install Python 3.10 or newer with your system's package manager, or set CRAFTCREW_PYTHON"),
        },
        (DepId::Python, Os::Windows) => {
            if facts.winget {
                let mut args = vec!["install", "--id", "Python.Python.3.13", "-e"];
                args.extend(WINGET_AGREE);
                Recipe::package(Manager::Winget, &args, "Python 3.13 through winget", "about 85 MB installed")
            } else if facts.scoop {
                Recipe::package(Manager::Scoop, &["install", "python"], "Python through scoop", "about 85 MB installed")
            } else {
                Recipe::advice("install Python 3.10 or newer from python.org, or set CRAFTCREW_PYTHON to python.exe")
            }
        }
        (DepId::FfmpegSkill, _) => Recipe {
            how: How::Download(Download {
                url: FFMPEG_SKILL_URL,
                sha256: FFMPEG_SKILL_SHA256,
                bytes: FFMPEG_SKILL_BYTES,
                unpack: Unpack::TarGz { strip: 1 },
                dest: "ffmpeg-skill/4.40.11",
            }),
            summary: format!("ffmpeg-skill {FFMPEG_SKILL_VERSION} (MIT) from the npm registry, checked against its pinned SHA-256"),
            size: Some("1.3 MB download, 3.9 MB on disk"),
            needs_admin: false,
            needs: Vec::new(),
        },
        (DepId::Whisper, Os::MacOs) => Recipe::package(Manager::Brew, &["install", "whisper-cpp"], "whisper.cpp from Homebrew", "about 7 MB"),
        (DepId::Whisper, _) => Recipe::advice(
            "no common package: build whisper.cpp (https://github.com/ggml-org/whisper.cpp) or take its release, then set CRAFTCREW_WHISPER to whisper-cli",
        ),
        (DepId::WhisperModel, _) => whisper_model_recipe(),
        (DepId::CaptionFont, Os::MacOs) => {
            Recipe::package(Manager::Brew, &["install", "--cask", "font-dejavu"], "the DejaVu fonts from Homebrew", "about 10 MB")
        }
        (DepId::CaptionFont, _) => match facts.linux {
            Some(pm) => Recipe::terminal(
                pm.install(match pm {
                    LinuxPackages::Apt => "fonts-dejavu-core fontconfig",
                    LinuxPackages::Dnf => "dejavu-sans-fonts fontconfig",
                    LinuxPackages::Pacman => "ttf-dejavu fontconfig",
                }),
                "the system's DejaVu fonts package",
                "a few MB",
            ),
            None => Recipe::advice("install the DejaVu fonts with your system's package manager"),
        },
        (DepId::Homebrew, _) => Recipe {
            how: How::Terminal { command: HOMEBREW_INSTALLER.to_owned() },
            summary: "Homebrew's own installer, in a Terminal window: it asks for your password and may install Apple's command line tools"
                .to_owned(),
            size: Some("about 500 MB with Apple's command line tools"),
            needs_admin: true,
            needs: Vec::new(),
        },
    })
}

/// The speech model CraftCrew offers: whisper.cpp's multilingual `base`, pinned to a commit of its
/// repository. The SHA-256 and the size are the ones that repository publishes for the file (its
/// Git LFS pointer); a download that differs is thrown away.
pub const WHISPER_MODEL_NAME: &str = "base";
pub const WHISPER_MODEL_FILE: &str = "whisper/ggml-base.bin";
pub const WHISPER_MODEL_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.bin";
pub const WHISPER_MODEL_SHA256: &str = "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe";
pub const WHISPER_MODEL_BYTES: u64 = 147_951_465;

fn whisper_model_recipe() -> Recipe {
    Recipe {
        how: How::Download(Download {
            url: WHISPER_MODEL_URL,
            sha256: WHISPER_MODEL_SHA256,
            bytes: WHISPER_MODEL_BYTES,
            unpack: Unpack::File,
            dest: WHISPER_MODEL_FILE,
        }),
        summary: "whisper.cpp's multilingual base model, checked against its pinned SHA-256".to_owned(),
        size: Some("148 MB download"),
        needs_admin: false,
        needs: Vec::new(),
    }
}

// ---- the plan ----------------------------------------------------------------------------------

/// The order rows are installed in: what installs the others first, then the required rows.
pub const INSTALL_ORDER: [DepId; 7] =
    [DepId::Homebrew, DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel, DepId::CaptionFont];

/// One thing `deps.install` would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub id: DepId,
    pub recipe: Recipe,
}

/// What installing the wanted rows comes to: the steps to run and what the user is shown first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub steps: Vec<PlanStep>,
    pub shown: DepPlan,
}

fn step_text(title: &str, recipe: &Recipe) -> String {
    let size = recipe.size.map(|s| format!(" ({s})")).unwrap_or_default();
    match &recipe.how {
        How::Package { .. } => format!("Install {title}: `{}`{size}", recipe.command().unwrap_or_default()),
        How::Terminal { command } => format!("Open a terminal window for {title} with `{command}`{size}; you finish it there, then check again"),
        How::Download(d) => {
            let place = match d.unpack {
                Unpack::TarGz { .. } => format!("unpack it into ~/.craftcrew/{TOOLS_DIR}/{}", d.dest),
                Unpack::File => format!("save it as ~/.craftcrew/{TOOLS_DIR}/{}", d.dest),
            };
            format!("Download {title} from {}{size}, check its SHA-256 ({}…) and {place}", d.url, d.sha256.get(..12).unwrap_or(d.sha256))
        }
        How::Advice => String::new(),
    }
}

/// What `deps.install {ids}` would do on a machine where detection found `rows` (every row of the
/// system, just detected). Nothing is run here.
///
/// - A row that is `ok` is left alone; a row with only advice is not a step.
/// - A row that needs Homebrew is not a step while Homebrew is missing: the plan says so. It
///   never adds Homebrew's installer by itself; the user asks for `homebrew` by name, and that
///   step only opens a terminal window.
pub fn plan(wanted: &[DepId], rows: &[DepStatus], facts: &Facts) -> Plan {
    let mut plan = Plan::default();
    let row = |id: DepId| rows.iter().find(|r| r.id == id);
    let usable = |id: DepId| row(id).is_some_and(DepStatus::ok);
    for id in INSTALL_ORDER.into_iter().filter(|id| wanted.contains(id)) {
        let (Some(status), Some(recipe)) = (row(id), recipe(id, facts)) else {
            plan.shown.warnings.push(format!("`{id}` is not used on this system."));
            continue;
        };
        let title = &status.title;
        if status.ok() {
            plan.shown
                .warnings
                .push(format!("{title} is already there{}.", status.version.as_deref().map(|v| format!(" ({v})")).unwrap_or_default()));
            continue;
        }
        if recipe.how == How::Advice {
            plan.shown.warnings.push(format!("{title} cannot be installed from here: {}.", recipe.summary));
            continue;
        }
        if let Some(need) = recipe.needs.iter().copied().find(|need| !usable(*need)) {
            let need_title = dep(need).map_or(need.as_str(), |d| d.title);
            plan.shown.warnings.push(if wanted.contains(&need) {
                format!("{title} comes after {need_title}: finish its installer in the terminal window, then run this again.")
            } else {
                format!(
                    "{title} needs {need_title}, which is not installed, so nothing is installed for it. `craftcrew deps install {need}` opens {need_title}'s own installer in a terminal window."
                )
            });
            continue;
        }
        plan.shown.ids.push(id);
        plan.shown.steps.push(step_text(title, &recipe));
        plan.shown.commands.extend(recipe.command());
        plan.shown.needs_admin |= recipe.needs_admin;
        plan.shown.opens_terminal |= matches!(recipe.how, How::Terminal { .. });
        plan.steps.push(PlanStep { id, recipe });
    }
    let sizes: Vec<&str> = plan.steps.iter().filter_map(|s| s.recipe.size).collect();
    plan.shown.size = if sizes.is_empty() { "nothing to download".to_owned() } else { sizes.join(" + ") };
    plan
}

// ---- reading what the programs say -------------------------------------------------------------

/// `major.minor` at the start of `text` ("6.1.1-3ubuntu5", "n7.0", "3.15.2").
fn leading_version(text: &str) -> Option<(u32, u32)> {
    let text = text.trim_start_matches(['n', 'v']);
    let (major, rest) = text.split_once('.')?;
    let minor: String = rest.chars().take_while(char::is_ascii_digit).collect();
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// The version word of `ffmpeg -version` ("ffmpeg version 7.0.2-static https://…" gives
/// `7.0.2-static`).
pub fn ffmpeg_version_text(output: &str) -> Option<&str> {
    let mut words = output.lines().next()?.split_whitespace();
    let program = words.next()?;
    if !(program.starts_with("ffmpeg") || program.starts_with("ffprobe")) || words.next()? != "version" {
        return None;
    }
    words.next()
}

/// `major.minor` of a release build; `None` for a snapshot build (`N-112345-g…`, a date), which
/// is newer than any release it could be compared with.
pub fn ffmpeg_version(output: &str) -> Option<(u32, u32)> {
    leading_version(ffmpeg_version_text(output)?)
}

/// `major.minor` of `python --version` ("Python 3.12.4").
pub fn python_version(output: &str) -> Option<(u32, u32)> {
    leading_version(python_version_text(output)?)
}

/// The version word of `python --version`.
pub fn python_version_text(output: &str) -> Option<&str> {
    let mut words = output.split_whitespace();
    (words.next()? == "Python").then(|| words.next()).flatten()
}

/// The filter names in `ffmpeg -filters`: every line `<flags> <name> <inputs>-><outputs> …`.
/// `None`: the text is not such a listing.
pub fn parse_filters(output: &str) -> Option<BTreeSet<String>> {
    let names: BTreeSet<String> = output
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let (_flags, name, io) = (words.next()?, words.next()?, words.next()?);
            io.contains("->").then(|| name.to_owned())
        })
        .collect();
    (!names.is_empty()).then_some(names)
}

/// The encoder names in `ffmpeg -encoders`: every line `<6 flags> <name> …` after the legend.
/// `None`: the text is not such a listing.
pub fn parse_encoders(output: &str) -> Option<BTreeSet<String>> {
    let names: BTreeSet<String> = output
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let (flags, name) = (words.next()?, words.next()?);
            let listed = flags.len() == 6 && flags.starts_with(['V', 'A', 'S']) && name != "=";
            listed.then(|| name.to_owned())
        })
        .collect();
    (!names.is_empty()).then_some(names)
}

/// What an `ffmpeg` said about itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FfmpegFacts {
    /// `-version`, when it answered.
    pub version: Option<String>,
    /// `-filters` and `-encoders`, when they could be read.
    pub filters: Option<BTreeSet<String>>,
    pub encoders: Option<BTreeSet<String>>,
    /// An `ffprobe` is beside it (or named).
    pub ffprobe: bool,
}

/// A state with what is not there and a sentence for people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub state: DepState,
    pub lacking: Vec<String>,
    pub problem: Option<String>,
}

impl Verdict {
    pub const fn ok() -> Self {
        Self { state: DepState::Ok, lacking: Vec::new(), problem: None }
    }

    pub fn of(state: DepState, problem: impl Into<String>) -> Self {
        Self { state, lacking: Vec::new(), problem: Some(problem.into()) }
    }
}

fn version_at_least(version: (u32, u32), min: (u32, u32)) -> bool {
    version >= min
}

/// Whether an `ffmpeg` that answered as `facts` is one the media tools can use.
pub fn judge_ffmpeg(facts: &FfmpegFacts) -> Verdict {
    let Some(version) = &facts.version else {
        return Verdict::of(DepState::Unknown, "it did not answer `-version`");
    };
    if let Some(v) = leading_version(version)
        && !version_at_least(v, MIN_FFMPEG)
    {
        return Verdict::of(
            DepState::TooOld,
            format!("FFmpeg {version} is older than {}.{}, the oldest the media tools accept", MIN_FFMPEG.0, MIN_FFMPEG.1),
        );
    }
    let (Some(filters), Some(encoders)) = (&facts.filters, &facts.encoders) else {
        return Verdict::of(DepState::Unknown, "its `-filters` or `-encoders` listing could not be read");
    };
    let mut lacking: Vec<String> = REQUIRED_FILTERS.iter().filter(|f| !filters.contains(**f)).map(|f| (*f).to_owned()).collect();
    lacking.extend(REQUIRED_ENCODERS.iter().filter(|e| !encoders.contains(**e)).map(|e| (*e).to_owned()));
    if !facts.ffprobe {
        lacking.push("ffprobe".to_owned());
    }
    if lacking.is_empty() {
        return Verdict::ok();
    }
    let problem = format!("this build has no {}: the media tools that need them fail", lacking.join(", "));
    Verdict { state: DepState::Incomplete, lacking, problem: Some(problem) }
}

/// Whether a Python that answered `--version` with `output` runs the tool pack.
pub fn judge_python(output: &str) -> Verdict {
    match python_version(output) {
        None => Verdict::of(DepState::Unknown, "it did not answer `--version` with a Python version"),
        Some(v) if !version_at_least(v, MIN_PYTHON) => Verdict::of(
            DepState::TooOld,
            format!(
                "Python {} is older than {}.{}, the oldest the media tool pack runs on",
                python_version_text(output).unwrap_or_default(),
                MIN_PYTHON.0,
                MIN_PYTHON.1
            ),
        ),
        Some(_) => Verdict::ok(),
    }
}

/// How good a state is when several candidates are compared: the best is kept.
pub const fn rank(state: DepState) -> u8 {
    match state {
        DepState::Ok => 4,
        DepState::Incomplete => 3,
        DepState::Unknown => 2,
        DepState::TooOld => 1,
        DepState::Missing => 0,
    }
}

// ---- where programs are looked for -------------------------------------------------------------

/// The machine's folders, as the daemon read them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    pub os: Os,
    pub home: Option<PathBuf>,
    /// `~/.craftcrew/tools`.
    pub tools: PathBuf,
    /// Homebrew prefixes, the most likely first.
    pub brew_prefixes: Vec<PathBuf>,
    /// The daemon's `PATH`, then the login shell's.
    pub path: Vec<PathBuf>,
    /// Also look in the usual install folders (`false` under [`SEARCH_ENV`]).
    pub usual: bool,
    /// `%LOCALAPPDATA%` (Windows).
    pub local_app_data: Option<PathBuf>,
}

/// The Homebrew prefixes to try when none is named: Apple silicon, Intel, Linuxbrew.
pub fn default_brew_prefixes(os: Os) -> Vec<PathBuf> {
    match os {
        Os::MacOs => vec!["/opt/homebrew".into(), "/usr/local".into()],
        Os::Linux => vec!["/home/linuxbrew/.linuxbrew".into()],
        Os::Windows => Vec::new(),
    }
}

/// The prefix a `brew` at `brew` belongs to (`/opt/homebrew/bin/brew` gives `/opt/homebrew`).
pub fn brew_prefix(brew: &Path) -> Option<PathBuf> {
    let bin = brew.parent()?;
    (bin.file_name()? == "bin").then(|| bin.parent().map(Path::to_path_buf)).flatten()
}

/// The file names a program may have: `name` on Unix; with the usual extensions on Windows.
pub fn program_names(name: &str, os: Os) -> Vec<String> {
    if os == Os::Windows { vec![format!("{name}.exe"), format!("{name}.cmd"), format!("{name}.bat"), name.to_owned()] } else { vec![name.to_owned()] }
}

/// The names `id`'s program goes by, the preferred first; empty for a row that is not a program.
pub fn program_stems(id: DepId) -> &'static [&'static str] {
    match id {
        DepId::Ffmpeg => &["ffmpeg"],
        // A numbered one first: `python3` may be the system's old one while a newer sits beside it.
        DepId::Python => &["python3.14", "python3.13", "python3.12", "python3.11", "python3", "python3.10", "python"],
        DepId::Whisper => &["whisper-cli", "whisper-cpp"],
        DepId::Homebrew => &["brew"],
        DepId::FfmpegSkill | DepId::WhisperModel | DepId::CaptionFont => &[],
    }
}

fn push_unique(dirs: &mut Vec<PathBuf>, dir: PathBuf) {
    if !dir.as_os_str().is_empty() && !dirs.contains(&dir) {
        dirs.push(dir);
    }
}

/// The folders `id`'s program is looked for in, in order: CraftCrew's own tools folder, the
/// keg-only `ffmpeg-full` of every Homebrew prefix, `PATH` (the daemon's and the login shell's),
/// the prefixes' `bin` and the usual install folders. The first usable program wins.
pub fn program_dirs(id: DepId, places: &Places) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let tool = match id {
        DepId::Ffmpeg => Some("ffmpeg"),
        DepId::Python => Some("python"),
        DepId::Whisper => Some("whisper"),
        _ => None,
    };
    if let Some(tool) = tool {
        push_unique(&mut dirs, places.tools.join(tool).join("current").join("bin"));
        push_unique(&mut dirs, places.tools.join(tool).join("bin"));
    }
    if id == DepId::Ffmpeg {
        for prefix in &places.brew_prefixes {
            push_unique(&mut dirs, prefix.join("opt").join("ffmpeg-full").join("bin"));
        }
    }
    if id == DepId::Homebrew {
        for prefix in &places.brew_prefixes {
            push_unique(&mut dirs, prefix.join("bin"));
        }
    }
    for dir in &places.path {
        push_unique(&mut dirs, dir.clone());
    }
    for prefix in &places.brew_prefixes {
        push_unique(&mut dirs, prefix.join("bin"));
    }
    if !places.usual {
        return dirs;
    }
    match places.os {
        Os::Windows => {
            if let Some(local) = &places.local_app_data {
                push_unique(&mut dirs, local.join("Microsoft").join("WinGet").join("Links"));
                if id == DepId::Python {
                    for minor in (10..=14).rev() {
                        push_unique(&mut dirs, local.join("Programs").join("Python").join(format!("Python3{minor}")));
                    }
                }
            }
            if let Some(home) = &places.home {
                push_unique(&mut dirs, home.join("scoop").join("shims"));
            }
        }
        Os::MacOs | Os::Linux => {
            for dir in ["/usr/local/bin", "/usr/bin", "/bin"] {
                push_unique(&mut dirs, dir.into());
            }
            if let Some(home) = &places.home {
                push_unique(&mut dirs, home.join(".local").join("bin"));
                if id == DepId::Python {
                    push_unique(&mut dirs, home.join(".pyenv").join("shims"));
                }
            }
        }
    }
    dirs
}

/// The folders fonts are installed in.
pub fn font_dirs(places: &Places) -> Vec<PathBuf> {
    let mut dirs = vec![places.tools.join("fonts")];
    if !places.usual {
        dirs.extend(places.path.iter().cloned());
        return dirs;
    }
    match places.os {
        Os::MacOs => {
            if let Some(home) = &places.home {
                dirs.push(home.join("Library").join("Fonts"));
            }
            dirs.extend(["/Library/Fonts".into(), "/System/Library/Fonts".into(), "/System/Library/Fonts/Supplemental".into()]);
            dirs.extend(places.brew_prefixes.iter().map(|p| p.join("share").join("fonts")));
        }
        Os::Linux => {
            if let Some(home) = &places.home {
                dirs.push(home.join(".fonts"));
                dirs.push(home.join(".local").join("share").join("fonts"));
            }
            dirs.extend(["/usr/share/fonts".into(), "/usr/local/share/fonts".into()]);
        }
        Os::Windows => {}
    }
    dirs
}

/// The folders a whisper.cpp model is looked for in: CraftCrew's own first, then where the tool
/// pack itself looks.
pub fn model_dirs(places: &Places) -> Vec<PathBuf> {
    let mut dirs = vec![places.tools.join("whisper")];
    if !places.usual {
        dirs.extend(places.path.iter().cloned());
        return dirs;
    }
    if let Some(home) = &places.home {
        dirs.push(home.join(".cache").join("whisper.cpp"));
    }
    if places.os != Os::Windows {
        dirs.push("/usr/local/share/whisper".into());
    }
    dirs
}

/// The model's name in a file name `ggml-<name>.bin`.
pub fn model_name(file_name: &str) -> Option<&str> {
    file_name.strip_prefix("ggml-")?.strip_suffix(".bin").filter(|n| !n.is_empty())
}

/// Where the pinned tool pack is unpacked, under the tools folder.
pub fn pinned_skill_dir(tools: &Path) -> PathBuf {
    tools.join("ffmpeg-skill").join(FFMPEG_SKILL_VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ffmpeg -filters` of a build, with `names` after the legend.
    fn filters(names: &[&str]) -> String {
        let mut text = String::from(
            "Filters:\n  T.. = Timeline support\n  .S. = Slice threading\n  A = Audio input/output\n  V = Video input/output\n  N = Dynamic number and/or type of input/output\n  | = Source or sink filter\n  ------\n",
        );
        for name in names {
            text.push_str(&format!(" T. {name:<17} V->V       Something about {name}.\n"));
        }
        text.push_str(" .. anullsrc          |->A       Null audio source, return empty audio frames.\n");
        text
    }

    const ENCODERS: &str = "Encoders:\n V..... = Video\n A..... = Audio\n S..... = Subtitle\n .F.... = Frame-level multithreading\n ------\n V....D libx264              libx264 H.264 / AVC (codec h264)\n A....D aac                  AAC (Advanced Audio Coding)\n S..... ass                  ASS (Advanced SubStation Alpha) subtitle\n";

    fn facts(version: &str, filters_text: &str) -> FfmpegFacts {
        FfmpegFacts {
            version: ffmpeg_version_text(&format!("ffmpeg version {version} Copyright (c) 2000-2026 the FFmpeg developers\nbuilt with clang"))
                .map(str::to_owned),
            filters: parse_filters(filters_text),
            encoders: parse_encoders(ENCODERS),
            ffprobe: true,
        }
    }

    #[test]
    fn versions_are_read_from_what_the_programs_print() {
        assert_eq!(ffmpeg_version("ffmpeg version 9.1 Copyright (c) 2000-2026 the FFmpeg developers"), Some((9, 1)));
        assert_eq!(ffmpeg_version("ffmpeg version 6.1.1-3ubuntu5 Copyright"), Some((6, 1)));
        assert_eq!(ffmpeg_version("ffmpeg version n7.0.2 Copyright"), Some((7, 0)));
        assert_eq!(ffmpeg_version("ffprobe version 5.1.6-0+deb12u1 Copyright"), Some((5, 1)));
        // Snapshot builds carry no release number.
        assert_eq!(ffmpeg_version("ffmpeg version N-112345-gabcdef1234 Copyright"), None);
        assert_eq!(ffmpeg_version("ffmpeg version 2026-05-02-git-71669f2ad5-full_build-www.gyan.dev Copyright"), None);
        assert_eq!(ffmpeg_version_text("ffmpeg version N-112345-gabcdef1234 Copyright"), Some("N-112345-gabcdef1234"));
        assert_eq!(ffmpeg_version("zsh: command not found: ffmpeg"), None);
        assert_eq!(python_version("Python 3.9.6\n"), Some((3, 9)));
        assert_eq!(python_version("Python 3.15.2"), Some((3, 15)));
        assert_eq!(python_version("Python 3.14.0rc1"), Some((3, 14)));
        assert_eq!(python_version("python: not found"), None);
    }

    #[test]
    fn listings_give_names_and_not_the_legend() {
        let names = parse_filters(&filters(&["drawtext", "xfade"])).unwrap();
        assert_eq!(names.into_iter().collect::<Vec<_>>(), ["anullsrc", "drawtext", "xfade"]);
        let names = parse_encoders(ENCODERS).unwrap();
        assert_eq!(names.into_iter().collect::<Vec<_>>(), ["aac", "ass", "libx264"]);
        assert_eq!(parse_filters("Unrecognized option 'filters'.\n"), None);
        assert_eq!(parse_encoders(""), None);
    }

    #[test]
    fn a_build_is_judged_by_what_it_can_do() {
        let full = filters(REQUIRED_FILTERS);
        assert_eq!(judge_ffmpeg(&facts("9.1", &full)), Verdict::ok());
        // A snapshot build is not compared with a release number.
        assert_eq!(judge_ffmpeg(&facts("N-112345-gabcdef1234", &full)).state, DepState::Ok);

        // Homebrew's plain formula: no libass, no freetype, no vid.stab.
        let plain: Vec<&str> =
            REQUIRED_FILTERS.iter().copied().filter(|f| !["drawtext", "subtitles", "vidstabdetect", "vidstabtransform"].contains(f)).collect();
        let verdict = judge_ffmpeg(&facts("9.1", &filters(&plain)));
        assert_eq!(verdict.state, DepState::Incomplete);
        assert_eq!(verdict.lacking, ["drawtext", "subtitles", "vidstabdetect", "vidstabtransform"]);
        assert!(verdict.problem.unwrap().contains("drawtext, subtitles, vidstabdetect"));

        let old = judge_ffmpeg(&facts("5.1.6-0+deb12u1", &full));
        assert_eq!(old.state, DepState::TooOld);
        assert!(old.problem.unwrap().contains("older than 6.1"));
        assert_eq!(judge_ffmpeg(&facts("6.1", &full)).state, DepState::Ok);

        // No ffprobe beside it, and a listing that is not one.
        let lonely = FfmpegFacts { ffprobe: false, ..facts("9.1", &full) };
        assert_eq!(judge_ffmpeg(&lonely).lacking, ["ffprobe"]);
        let unreadable = FfmpegFacts { filters: None, ..facts("9.1", &full) };
        assert_eq!(judge_ffmpeg(&unreadable).state, DepState::Unknown);
        assert_eq!(judge_ffmpeg(&FfmpegFacts::default()).state, DepState::Unknown);
    }

    #[test]
    fn python_is_judged_by_its_version() {
        assert_eq!(judge_python("Python 3.9.6").state, DepState::TooOld);
        assert!(judge_python("Python 3.9.6").problem.unwrap().contains("3.9.6 is older than 3.10"));
        assert_eq!(judge_python("Python 3.10.0"), Verdict::ok());
        assert_eq!(judge_python("Python 3.15.2"), Verdict::ok());
        assert_eq!(judge_python("Python 2.7.18").state, DepState::TooOld);
        assert_eq!(judge_python("").state, DepState::Unknown);
    }

    fn places(os: Os) -> Places {
        Places {
            os,
            home: Some("/home/u".into()),
            tools: "/home/u/.craftcrew/tools".into(),
            brew_prefixes: default_brew_prefixes(os),
            path: vec!["/usr/bin".into(), "/bin".into()],
            usual: true,
            local_app_data: Some("C:/Users/u/AppData/Local".into()),
        }
    }

    #[test]
    fn the_keg_only_build_is_looked_for_before_path() {
        let dirs = program_dirs(DepId::Ffmpeg, &places(Os::MacOs));
        let at = |dir: &str| dirs.iter().position(|d| d == Path::new(dir)).unwrap_or_else(|| panic!("{dir} not in {dirs:?}"));
        assert!(at("/home/u/.craftcrew/tools/ffmpeg/current/bin") < at("/opt/homebrew/opt/ffmpeg-full/bin"));
        assert!(at("/opt/homebrew/opt/ffmpeg-full/bin") < at("/usr/local/opt/ffmpeg-full/bin"));
        assert!(at("/usr/local/opt/ffmpeg-full/bin") < at("/usr/bin"), "a Dock PATH has no Homebrew in it");
        assert!(at("/usr/bin") < at("/opt/homebrew/bin"));
        assert_eq!(dirs.iter().filter(|d| *d == Path::new("/usr/bin")).count(), 1, "each folder once");

        // Under CRAFTCREW_DEPS_SEARCH only the named folders and the named brew's prefix.
        let narrow = Places { usual: false, path: vec!["/fake".into()], brew_prefixes: vec!["/brew".into()], ..places(Os::MacOs) };
        assert_eq!(
            program_dirs(DepId::Ffmpeg, &narrow),
            ["/home/u/.craftcrew/tools/ffmpeg/current/bin", "/home/u/.craftcrew/tools/ffmpeg/bin", "/brew/opt/ffmpeg-full/bin", "/fake", "/brew/bin"]
                .map(PathBuf::from)
        );
        assert_eq!(program_dirs(DepId::Homebrew, &narrow), ["/brew/bin", "/fake"].map(PathBuf::from));
    }

    #[test]
    fn windows_and_linux_folders() {
        let dirs = program_dirs(DepId::Python, &places(Os::Windows));
        assert!(dirs.contains(&PathBuf::from("C:/Users/u/AppData/Local").join("Programs").join("Python").join("Python313")));
        assert!(dirs.contains(&PathBuf::from("/home/u").join("scoop").join("shims")));
        assert_eq!(program_names("ffmpeg", Os::Windows), ["ffmpeg.exe", "ffmpeg.cmd", "ffmpeg.bat", "ffmpeg"]);
        assert_eq!(program_names("ffmpeg", Os::Linux), ["ffmpeg"]);
        let dirs = program_dirs(DepId::Python, &places(Os::Linux));
        assert!(dirs.contains(&PathBuf::from("/home/u/.pyenv/shims")));
        assert!(font_dirs(&places(Os::Linux)).contains(&PathBuf::from("/usr/share/fonts")));
        assert_eq!(model_dirs(&places(Os::MacOs)).first(), Some(&PathBuf::from("/home/u/.craftcrew/tools/whisper")));
        assert_eq!(brew_prefix(Path::new("/opt/homebrew/bin/brew")), Some(PathBuf::from("/opt/homebrew")));
        assert_eq!(brew_prefix(Path::new("/tmp/brew")), None);
        assert_eq!(model_name("ggml-large-v3-turbo.bin"), Some("large-v3-turbo"));
        assert_eq!(model_name("ggml-.bin"), None);
    }

    #[test]
    fn every_row_has_a_recipe_where_it_is_listed() {
        for os in [Os::MacOs, Os::Linux, Os::Windows] {
            for pm in [None, Some(LinuxPackages::Apt), Some(LinuxPackages::Dnf), Some(LinuxPackages::Pacman)] {
                let facts = Facts { os, brew: true, winget: true, scoop: true, linux: pm };
                for row in REGISTRY {
                    let recipe = recipe(row.id, &facts);
                    assert_eq!(recipe.is_some(), row.os.contains(&os), "{} on {os:?}", row.id);
                    if let Some(r) = recipe {
                        assert_eq!(r.command().is_none(), r.kind() == RecipeKind::Advice);
                        assert!(!r.summary.is_empty());
                        // Nothing with `sudo` is ever run by CraftCrew itself.
                        if let How::Package { args, .. } = &r.how {
                            assert!(!args.iter().any(|a| a.contains("sudo")));
                        }
                        if let How::Terminal { .. } = &r.how {
                            assert!(r.needs_admin, "{}", row.id);
                        }
                    }
                }
            }
        }
        assert_eq!(
            rows(Os::Windows).map(|d| d.id).collect::<Vec<_>>(),
            [DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel]
        );
        assert_eq!(rows(Os::MacOs).count(), DepId::ALL.len());
    }

    fn status(id: DepId, state: DepState) -> DepStatus {
        let row = dep(id).unwrap();
        DepStatus {
            id,
            title: row.title.to_owned(),
            purpose: row.purpose.to_owned(),
            optional: row.optional,
            state,
            path: None,
            version: (state == DepState::Ok).then(|| "1.0".to_owned()),
            lacking: Vec::new(),
            problem: None,
            recipe: None,
            checked_at: 0,
            deep: false,
        }
    }

    fn machine(os: Os, ok: &[DepId]) -> Vec<DepStatus> {
        rows(os).map(|row| status(row.id, if ok.contains(&row.id) { DepState::Ok } else { DepState::Missing })).collect()
    }

    #[test]
    fn a_plan_installs_what_is_missing_in_order() {
        let mac = Facts { brew: true, ..Facts::bare(Os::MacOs) };
        let rows = machine(Os::MacOs, &[DepId::Homebrew, DepId::Python]);
        let plan = plan(&[DepId::WhisperModel, DepId::FfmpegSkill, DepId::Python, DepId::Ffmpeg], &rows, &mac);
        assert_eq!(plan.shown.ids, [DepId::Ffmpeg, DepId::FfmpegSkill, DepId::WhisperModel]);
        assert_eq!(plan.steps.iter().map(|s| s.id).collect::<Vec<_>>(), plan.shown.ids);
        assert_eq!(plan.shown.commands, ["brew install ffmpeg-full", FFMPEG_SKILL_URL, WHISPER_MODEL_URL]);
        assert!(plan.shown.steps[0].starts_with("Install FFmpeg (full build): `brew install ffmpeg-full` (about 60 MB"), "{:?}", plan.shown.steps);
        assert!(
            plan.shown.steps[1].contains("check its SHA-256 (1c4d1d681315…) and unpack it into ~/.craftcrew/tools/ffmpeg-skill/4.40.11"),
            "{:?}",
            plan.shown.steps
        );
        assert!(
            plan.shown.steps[2].contains("(148 MB download)") && plan.shown.steps[2].ends_with("save it as ~/.craftcrew/tools/whisper/ggml-base.bin"),
            "{:?}",
            plan.shown.steps
        );
        assert_eq!(plan.shown.warnings, ["Python is already there (1.0)."]);
        assert!(plan.shown.size.contains("1.3 MB download") && plan.shown.size.contains("148 MB download"));
        assert_eq!((plan.shown.needs_admin, plan.shown.opens_terminal), (false, false));
    }

    #[test]
    fn without_homebrew_the_plan_says_so_and_adds_no_installer() {
        let mac = Facts::bare(Os::MacOs);
        let rows = machine(Os::MacOs, &[]);
        let plan1 = plan(&[DepId::Ffmpeg, DepId::FfmpegSkill], &rows, &mac);
        assert_eq!(plan1.shown.ids, [DepId::FfmpegSkill], "the download needs no Homebrew");
        assert_eq!(plan1.shown.warnings.len(), 1);
        assert!(
            plan1.shown.warnings[0].starts_with("FFmpeg (full build) needs Homebrew, which is not installed, so nothing is installed for it."),
            "{:?}",
            plan1.shown.warnings
        );
        assert!(plan1.shown.warnings[0].contains("`craftcrew deps install homebrew`"));
        assert!(!plan1.shown.opens_terminal && !plan1.shown.commands.iter().any(|c| c.contains("Homebrew/install")));

        // Asked for by name, Homebrew's installer is a terminal step; what needs it waits.
        let plan2 = plan(&[DepId::Homebrew, DepId::Ffmpeg], &rows, &mac);
        assert_eq!(plan2.shown.ids, [DepId::Homebrew]);
        assert_eq!((plan2.shown.needs_admin, plan2.shown.opens_terminal), (true, true));
        assert_eq!(plan2.shown.commands, [HOMEBREW_INSTALLER]);
        assert!(plan2.shown.warnings[0].starts_with("FFmpeg (full build) comes after Homebrew"), "{:?}", plan2.shown.warnings);
    }

    #[test]
    fn advice_and_rows_of_other_systems_are_not_steps() {
        let linux = Facts::bare(Os::Linux);
        let rows = machine(Os::Linux, &[]);
        let plan1 = plan(&[DepId::Ffmpeg, DepId::Homebrew, DepId::Whisper], &rows, &linux);
        assert!(plan1.steps.is_empty());
        assert_eq!(plan1.shown.size, "nothing to download");
        assert!(plan1.shown.warnings.iter().any(|w| w == "`homebrew` is not used on this system."), "{:?}", plan1.shown.warnings);
        assert!(plan1.shown.warnings.iter().any(|w| w.starts_with("FFmpeg (full build) cannot be installed from here: install FFmpeg 6.1 or newer")));
        let apt = Facts { linux: Some(LinuxPackages::Apt), ..linux };
        let plan2 = plan(&[DepId::Ffmpeg], &rows, &apt);
        assert_eq!((plan2.shown.opens_terminal, plan2.shown.needs_admin), (true, true));
        assert!(plan2.shown.steps[0].starts_with("Open a terminal window for FFmpeg (full build) with `sudo apt-get install -y ffmpeg`"));
    }

    #[test]
    fn the_pins_are_whole_checksums() {
        for sum in [FFMPEG_SKILL_SHA256, WHISPER_MODEL_SHA256] {
            assert!(sum.len() == 64 && sum.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()), "{sum}");
        }
        assert!(WHISPER_MODEL_URL.starts_with("https://") && FFMPEG_SKILL_URL.starts_with("https://"));
    }

    #[test]
    fn recipes_per_system() {
        let mac = recipe(DepId::Ffmpeg, &Facts { brew: true, ..Facts::bare(Os::MacOs) }).unwrap();
        assert_eq!(mac.command().as_deref(), Some("brew install ffmpeg-full"));
        assert_eq!((mac.kind(), mac.needs_admin, mac.needs.as_slice()), (RecipeKind::PackageManager, false, [DepId::Homebrew].as_slice()));
        // Without Homebrew the recipe is the same; the plan says Homebrew comes first.
        assert_eq!(recipe(DepId::Ffmpeg, &Facts::bare(Os::MacOs)).unwrap().needs, [DepId::Homebrew]);

        let apt = recipe(DepId::Ffmpeg, &Facts { linux: Some(LinuxPackages::Apt), ..Facts::bare(Os::Linux) }).unwrap();
        assert_eq!((apt.kind(), apt.command().as_deref(), apt.needs_admin), (RecipeKind::Terminal, Some("sudo apt-get install -y ffmpeg"), true));
        assert_eq!(recipe(DepId::Ffmpeg, &Facts::bare(Os::Linux)).unwrap().kind(), RecipeKind::Advice);

        let win = recipe(DepId::Python, &Facts { winget: true, ..Facts::bare(Os::Windows) }).unwrap();
        assert_eq!(
            win.command().as_deref(),
            Some("winget install --id Python.Python.3.13 -e --accept-source-agreements --accept-package-agreements")
        );
        assert_eq!(
            recipe(DepId::Ffmpeg, &Facts { scoop: true, ..Facts::bare(Os::Windows) }).unwrap().command().as_deref(),
            Some("scoop install ffmpeg")
        );

        let skill = recipe(DepId::FfmpegSkill, &Facts::bare(Os::Linux)).unwrap();
        let How::Download(d) = skill.how else { panic!("a download") };
        assert_eq!((d.sha256.len(), d.unpack, d.dest), (64, Unpack::TarGz { strip: 1 }, "ffmpeg-skill/4.40.11"));
        assert!(d.url.ends_with(&format!("ffmpeg-skill-{FFMPEG_SKILL_VERSION}.tgz")));
        assert_eq!(pinned_skill_dir(Path::new("/t")), Path::new("/t").join(d.dest));

        let brew = recipe(DepId::Homebrew, &Facts::bare(Os::MacOs)).unwrap();
        assert_eq!((brew.kind(), brew.needs_admin), (RecipeKind::Terminal, true));
    }
}
