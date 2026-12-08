//! Has an agent CLI moved away from the versions CraftCrew was written and tested with? A part
//! of `doctor`'s answer: the installed version against the tested range, and whether the CLI
//! still takes the arguments CraftCrew starts it with (asked with an empty prompt, so nothing is
//! sent to a model).

use serde::{Deserialize, Serialize};

use crate::AgentKind;

/// Where the installed version stands against the tested range.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CliStanding {
    /// No CLI, or a version that cannot be read.
    #[default]
    Unknown,
    /// Within the range.
    Tested,
    /// Older than the oldest tested version.
    Older,
    /// Newer than the newest tested version: the CLIs update themselves.
    Newer,
}

/// How the CLI answered CraftCrew's arguments with an empty prompt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeState {
    /// Not asked (`CliProbe::detail` says why: no CLI, not signed in, no answer in time).
    #[default]
    Skipped,
    /// As the tested versions answer: the arguments are taken.
    Ok,
    /// Differently (`CliProbe::detail`: what it said): an argument it no longer knows, or
    /// another answer to an empty prompt.
    Failed,
}

/// The empty-prompt check of one CLI, in every permission mode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliProbe {
    #[serde(default)]
    pub state: ProbeState,
    /// Why it was skipped, or what the CLI said when it failed.
    #[serde(default)]
    pub detail: Option<String>,
    /// What the CLI warned about while taking the arguments (e.g. a mode the account does not
    /// have), each with the permission mode it was said in.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// One agent CLI against the versions CraftCrew was tested with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliCheck {
    pub agent: AgentKind,
    /// The installed version; `None`: no CLI, or `--version` could not be read.
    #[serde(default)]
    pub version: Option<String>,
    /// The oldest and the newest version CraftCrew was tested with.
    pub tested_from: String,
    pub tested_to: String,
    #[serde(default)]
    pub standing: CliStanding,
    #[serde(default)]
    pub probe: CliProbe,
}

impl CliCheck {
    /// `2.1.296–2.1.339`.
    pub fn range(&self) -> String {
        format!("{}–{}", self.tested_from, self.tested_to)
    }

    /// The CLI as people know it, with its version: `Codex 0.180.0`.
    fn named(&self) -> String {
        let name = match self.agent {
            AgentKind::Claude => "Claude Code",
            AgentKind::Codex => "Codex",
            AgentKind::Gemini => "agy",
        };
        match &self.version {
            Some(version) => format!("{name} {version}"),
            None => name.to_owned(),
        }
    }

    /// The CLI no longer answers as the tested versions do: tasks with it may fail.
    pub fn broken(&self) -> bool {
        self.probe.state == ProbeState::Failed
    }

    /// What is off, for people: a version outside the tested range (with what the empty-prompt
    /// check found), arguments the CLI does not take, and what the CLI itself warned about.
    /// Empty for a tested version that takes the arguments quietly.
    pub fn warnings(&self) -> Vec<String> {
        let mut out = Vec::new();
        let named = self.named();
        let range = self.range();
        let detail = self.probe.detail.as_deref().unwrap_or("no reason given");
        let checked = match self.probe.state {
            ProbeState::Ok => "it still takes the arguments CraftCrew starts it with".to_owned(),
            ProbeState::Failed => "and it does not take the arguments CraftCrew starts it with (below)".to_owned(),
            ProbeState::Skipped => format!("its arguments were not checked ({detail})"),
        };
        match self.standing {
            CliStanding::Newer => out.push(format!(
                "{named} is newer than the versions CraftCrew was tested with ({range}); {checked}. If its tasks misbehave, update CraftCrew."
            )),
            CliStanding::Older => out.push(format!("{named} is older than the versions CraftCrew was tested with ({range}); {checked}. Update it.")),
            CliStanding::Tested | CliStanding::Unknown => {}
        }
        if self.broken() {
            out.push(format!(
                "{named} does not answer CraftCrew's arguments as the tested versions ({range}) do: {detail}. Its tasks may fail until CraftCrew is updated for it."
            ));
        }
        out.extend(self.probe.notes.iter().map(|note| format!("{named}: {note}")));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(version: &str, standing: CliStanding, state: ProbeState, detail: Option<&str>) -> CliCheck {
        CliCheck {
            agent: AgentKind::Codex,
            version: Some(version.to_owned()),
            tested_from: "0.162.1".into(),
            tested_to: "0.171.0".into(),
            standing,
            probe: CliProbe { state, detail: detail.map(str::to_owned), notes: Vec::new() },
        }
    }

    #[test]
    fn a_tested_version_that_takes_the_arguments_says_nothing() {
        let c = check("0.171.0", CliStanding::Tested, ProbeState::Ok, None);
        assert_eq!(c.range(), "0.162.1–0.171.0");
        assert!(c.warnings().is_empty() && !c.broken());
        // Nothing to check without a CLI either.
        let none = CliCheck { version: None, ..check("", CliStanding::Unknown, ProbeState::Skipped, Some("not installed")) };
        assert!(none.warnings().is_empty());
    }

    #[test]
    fn a_version_outside_the_range_is_named_with_what_the_check_found() {
        assert_eq!(
            check("0.180.0", CliStanding::Newer, ProbeState::Ok, None).warnings(),
            [
                "Codex 0.180.0 is newer than the versions CraftCrew was tested with (0.162.1–0.171.0); it still takes the arguments CraftCrew starts it with. If its tasks misbehave, update CraftCrew."
            ]
        );
        assert_eq!(
            check("0.150.0", CliStanding::Older, ProbeState::Skipped, Some("not signed in")).warnings(),
            [
                "Codex 0.150.0 is older than the versions CraftCrew was tested with (0.162.1–0.171.0); its arguments were not checked (not signed in). Update it."
            ]
        );
        let broken = check("0.180.0", CliStanding::Newer, ProbeState::Failed, Some("error: unexpected argument '--skip-git-repo-check' found"));
        assert!(broken.broken());
        assert_eq!(
            broken.warnings(),
            [
                "Codex 0.180.0 is newer than the versions CraftCrew was tested with (0.162.1–0.171.0); and it does not take the arguments CraftCrew starts it with (below). If its tasks misbehave, update CraftCrew.",
                "Codex 0.180.0 does not answer CraftCrew's arguments as the tested versions (0.162.1–0.171.0) do: error: unexpected argument '--skip-git-repo-check' found. Its tasks may fail until CraftCrew is updated for it.",
            ]
        );
    }

    #[test]
    fn what_the_cli_warned_about_is_passed_on() {
        let mut c = check("1.5.25", CliStanding::Tested, ProbeState::Ok, None);
        c.agent = AgentKind::Gemini;
        c.probe.notes = vec!["in the Auto mode: --mode auto is not available for this account; continuing in the default mode.".into()];
        assert_eq!(c.warnings(), ["agy 1.5.25: in the Auto mode: --mode auto is not available for this account; continuing in the default mode."]);
        // An answer of a daemon from before the check reads as "nothing known".
        let old: CliCheck = serde_json::from_str(r#"{"agent":"claude","tested_from":"2.1.296","tested_to":"2.1.339"}"#).unwrap();
        assert_eq!((old.standing, old.probe.state), (CliStanding::Unknown, ProbeState::Skipped));
    }
}
