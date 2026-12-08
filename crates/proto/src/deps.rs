//! The dependency registry on the wire: the programs and files the media tools need (FFmpeg,
//! Python, the tool pack, speech to text, the caption font), how each is found on this machine and
//! how CraftCrew would install it (`deps.list`, `deps.check`, `deps.prepare`, `deps.install`,
//! `DoctorReport.deps`). The rules are in `craftcrew_core::deps`.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// How many minutes one step of `deps.install` may take before the daemon stops it (a cold
/// `brew install ffmpeg-full` pours a hundred formulae). The one number the daemon, the terminal
/// and the window go by.
pub const STEP_MINUTES: u64 = 60;

/// [`STEP_MINUTES`] as a time.
pub const STEP_LIMIT: Duration = Duration::from_secs(STEP_MINUTES * 60);

/// How long a client waits for the answer of `deps.install` over `steps` rows: each step's limit
/// and a minute more, so the daemon's own answer about a step that ran out of time (with its log)
/// arrives before the client gives up.
pub fn install_wait(steps: usize) -> Duration {
    Duration::from_secs((STEP_MINUTES + 1) * 60).saturating_mul(u32::try_from(steps.max(1)).unwrap_or(u32::MAX))
}

/// What a client says of the limit before the user agrees.
pub fn step_limit_note() -> String {
    format!("A step that takes longer than {STEP_MINUTES} minutes is stopped; what was installed before it stays.")
}

/// A row of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DepId {
    /// FFmpeg with `ffprobe`, a build with every filter the media tools use.
    #[serde(rename = "ffmpeg")]
    Ffmpeg,
    /// Python 3.10 or newer: the tool pack is Python scripts.
    #[serde(rename = "python")]
    Python,
    /// The pinned `ffmpeg-skill` tool pack.
    #[serde(rename = "ffmpeg-skill")]
    FfmpegSkill,
    /// whisper.cpp's command line program (speech to text).
    #[serde(rename = "whisper")]
    Whisper,
    /// A whisper.cpp model file.
    #[serde(rename = "whisper-model")]
    WhisperModel,
    /// DejaVu Sans, the default face of captions and titles.
    #[serde(rename = "caption-font")]
    CaptionFont,
    /// Homebrew, which installs the rows above on macOS.
    #[serde(rename = "homebrew")]
    Homebrew,
}

impl DepId {
    /// Every row, in the order they are listed.
    pub const ALL: [DepId; 7] =
        [DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel, DepId::CaptionFont, DepId::Homebrew];

    pub const fn as_str(self) -> &'static str {
        match self {
            DepId::Ffmpeg => "ffmpeg",
            DepId::Python => "python",
            DepId::FfmpegSkill => "ffmpeg-skill",
            DepId::Whisper => "whisper",
            DepId::WhisperModel => "whisper-model",
            DepId::CaptionFont => "caption-font",
            DepId::Homebrew => "homebrew",
        }
    }
}

impl std::fmt::Display for DepId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for DepId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let wanted = s.trim().to_ascii_lowercase();
        DepId::ALL
            .into_iter()
            .find(|id| id.as_str() == wanted)
            .ok_or_else(|| format!("unknown dependency \"{s}\": expected one of {}", DepId::ALL.map(DepId::as_str).join(", ")))
    }
}

/// What detection found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepState {
    /// Found, new enough, with everything the media tools use.
    Ok,
    /// Not found anywhere CraftCrew looks.
    Missing,
    /// Found, but older than the media tools accept.
    TooOld,
    /// Found and new enough, but something the media tools use is not in it (`DepStatus::lacking`).
    Incomplete,
    /// Found, but it did not answer in a way CraftCrew can read: never reported as missing.
    Unknown,
}

impl DepState {
    pub const fn as_str(self) -> &'static str {
        match self {
            DepState::Ok => "ok",
            DepState::Missing => "missing",
            DepState::TooOld => "too_old",
            DepState::Incomplete => "incomplete",
            DepState::Unknown => "unknown",
        }
    }
}

impl std::fmt::Display for DepState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How a dependency gets onto this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipeKind {
    /// A package manager command CraftCrew runs itself (Homebrew, winget, scoop): no password.
    PackageManager,
    /// A command opened in a terminal window the user sees (anything with `sudo`, Homebrew's own
    /// installer): CraftCrew never types a password.
    Terminal,
    /// A download whose SHA-256 is checked, unpacked under `~/.craftcrew/tools/`.
    Download,
    /// Nothing CraftCrew can run: what the user can do.
    Advice,
}

/// How the dependency would be installed on this system, shown before the user agrees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepRecipe {
    pub kind: RecipeKind,
    /// The exact command or address, as it would be run or fetched (`None` for advice).
    pub command: Option<String>,
    /// One sentence for people.
    pub summary: String,
    /// What it takes on disk or over the network, for people ("60 MB + up to 102 formulae").
    pub size: Option<String>,
    /// It asks for an administrator's password.
    pub needs_admin: bool,
    /// Rows that must be `ok` first.
    #[serde(default)]
    pub needs: Vec<DepId>,
}

/// One row, as detection last saw it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepStatus {
    pub id: DepId,
    /// For people ("FFmpeg (full build)").
    pub title: String,
    /// What it is needed for.
    pub purpose: String,
    /// The media tools work without it (speech to text, the caption font).
    pub optional: bool,
    pub state: DepState,
    /// The program or file found (also when it is too old or incomplete).
    pub path: Option<String>,
    pub version: Option<String>,
    /// `incomplete`: what is not in it (`drawtext`, `subtitles`, `ffprobe`…), required things only.
    #[serde(default)]
    pub lacking: Vec<String>,
    /// One sentence for people when the state is not `ok`, or a note worth knowing when it is.
    #[serde(default)]
    pub problem: Option<String>,
    /// How it would be installed here; `None` when it is `ok` or the row has no recipe on this system.
    #[serde(default)]
    pub recipe: Option<DepRecipe>,
    /// When this was detected (ms since the epoch).
    pub checked_at: i64,
    /// The slower checks ran too (`deps.check {deep: true}`).
    #[serde(default)]
    pub deep: bool,
}

impl DepStatus {
    pub fn ok(&self) -> bool {
        self.state == DepState::Ok
    }
}

/// `deps.prepare {ids}`: what `deps.install` would do. Nothing is changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DepPlan {
    /// The rows that would be installed, in order (a row something else needs comes first).
    pub ids: Vec<DepId>,
    /// What will happen, in order, for people.
    pub steps: Vec<String>,
    /// The exact commands and addresses, in order.
    pub commands: Vec<String>,
    /// Size of everything together, for people.
    pub size: String,
    /// A step asks for an administrator's password.
    pub needs_admin: bool,
    /// A step opens a terminal window and is finished there by the user.
    pub opens_terminal: bool,
    /// Worth knowing before agreeing (also: what cannot be installed from here, and why).
    pub warnings: Vec<String>,
}

/// `Push::Dep`: where an install is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepProgress {
    pub id: DepId,
    /// What is happening now: the step, or the installer's current line.
    pub step: String,
    /// Steps finished, of `total`.
    pub done: u32,
    pub total: u32,
}

/// What one row's install came to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepInstalled {
    pub id: DepId,
    /// Something ran (`false`: the row was `ok` already, or it has only advice).
    pub ran: bool,
    /// A terminal window was opened; the user finishes there, then checks again.
    #[serde(default)]
    pub opened_terminal: bool,
    /// `~/.craftcrew/logs/deps/<id>-install.log`.
    #[serde(default)]
    pub log: Option<String>,
    /// Why it did not get installed, with the installer's last lines.
    #[serde(default)]
    pub error: Option<String>,
    /// The row, detected again afterwards.
    pub status: DepStatus,
}

/// `deps.install {ids}` result: one entry per row of the plan, in its order.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DepInstallDone {
    pub installed: Vec<DepInstalled>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_waits_as_long_as_the_daemon_lets_the_steps_take() {
        assert_eq!(STEP_LIMIT, Duration::from_secs(60 * 60));
        // Longer than the steps together, so the daemon's own answer about a slow step arrives.
        for steps in [1usize, 2, 5] {
            let all = STEP_LIMIT.saturating_mul(u32::try_from(steps).unwrap_or(u32::MAX));
            assert!(install_wait(steps) > all && install_wait(steps) <= all + Duration::from_secs(60 * steps as u64), "{steps}");
        }
        assert_eq!(install_wait(0), install_wait(1));
        assert!(install_wait(usize::MAX) > install_wait(5));
        assert!(step_limit_note().contains("longer than 60 minutes"));
    }

    #[test]
    fn ids_read_as_they_are_written() {
        for id in DepId::ALL {
            assert_eq!(id.as_str().parse::<DepId>(), Ok(id));
            assert_eq!(serde_json::to_value(id).ok(), Some(serde_json::Value::String(id.as_str().to_owned())));
        }
        assert_eq!(" FFmpeg ".parse::<DepId>(), Ok(DepId::Ffmpeg));
        assert!("ffmpeg-full".parse::<DepId>().is_err_and(|e| e.contains("whisper-model")));
    }

    #[test]
    fn a_doctor_answer_from_before_the_registry_is_read() {
        let old = r#"{"agents":[],"apps":[],"updates":[],"shell_api_vars":[],"daemon_api_vars":[]}"#;
        let report: crate::ipc::DoctorReport = serde_json::from_str(old).unwrap_or_else(|e| panic!("{e}"));
        assert!(report.deps.is_empty());
    }

    #[test]
    fn a_status_without_the_newer_fields_is_read() {
        let old = r#"{"id":"ffmpeg","title":"FFmpeg","purpose":"p","optional":false,"state":"too_old","path":null,"version":"5.1","checked_at":1}"#;
        let status: DepStatus = serde_json::from_str(old).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((status.state, status.lacking.len(), status.recipe.is_none(), status.deep), (DepState::TooOld, 0, true, false));
    }
}
