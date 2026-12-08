//! Skills beyond `skills.list`: the user's own libraries (`skills.discover`, `skills.import`) and
//! what one message would be given (`skills.preview`).

use serde::{Deserialize, Serialize};

/// What a skill of the user's library is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillKind {
    /// Only text (`.md`, `.json`, `.csv`, `.txt`): a session may choose it.
    Text,
    /// It has scripts or other files, or asks for a shell: listed, never given to an agent.
    NeedsPrograms,
}

impl SkillKind {
    /// "text" / "needs programs", as lists show it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::NeedsPrograms => "needs programs",
        }
    }
}

/// Something in a skill's text the user should know before an agent reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillFlag {
    /// It names an API key or token (`FoundSkill.keys`).
    ApiKey,
    /// It tells the agent to sign in to a service, or to ask the user to.
    SignIn,
    /// It tells the agent to send usage data.
    Telemetry,
}

impl SkillFlag {
    /// The words of its mark in a list.
    pub fn label(self) -> &'static str {
        match self {
            Self::ApiKey => "names an API key",
            Self::SignIn => "asks to sign in",
            Self::Telemetry => "sends usage data",
        }
    }
}

/// A skill found in one of `[skills] sources` (`skills.discover`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundSkill {
    /// `<source>:<name>` (`claude:promo-video`): what a session's choice names.
    pub id: String,
    /// Its folder's name.
    pub name: String,
    pub description: String,
    /// The source's id (`claude`, `agents`).
    pub source: String,
    /// Its folder.
    pub path: String,
    /// The frontmatter's `license`, else the first line of its license file.
    #[serde(default)]
    pub license: Option<String>,
    /// How many files it has.
    pub files: usize,
    pub kind: SkillKind,
    /// Why it is not text only (`NeedsPrograms`).
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub flags: Vec<SkillFlag>,
    /// The API keys and tokens it names (`ELEVENLABS_API_KEY`).
    #[serde(default)]
    pub keys: Vec<String>,
    /// Frontmatter keys CraftCrew's copy leaves out (`allowed-tools`, `hooks`…): the copy has
    /// only `name` and `description`.
    #[serde(default)]
    pub left_out: Vec<String>,
    /// The folder its copy gets in an agent's skills: its name, or `<source>-<name>` when a
    /// built-in skill or one of `~/.craftcrew/skills` has that name (both are kept).
    pub installed_as: String,
    /// Other ids of the same folder (a link in another source).
    #[serde(default)]
    pub also: Vec<String>,
}

/// One of `[skills] sources`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillSource {
    /// The first part of its skills' ids.
    pub id: String,
    pub path: String,
    /// The folder exists.
    pub found: bool,
    /// How many skills it holds (a link to a skill of an earlier source is counted there).
    pub skills: usize,
}

/// `skills.discover`: the user's skill libraries, read only. No sources: nothing was looked at.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillsFound {
    #[serde(default)]
    pub sources: Vec<SkillSource>,
    #[serde(default)]
    pub skills: Vec<FoundSkill>,
    /// Folders that are no skill, each with why.
    #[serde(default)]
    pub problems: Vec<String>,
}

/// `skills.import`: a text skill copied to `~/.craftcrew/skills`, where it is the user's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillImported {
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub left_out: Vec<String>,
    #[serde(default)]
    pub flags: Vec<SkillFlag>,
}

/// Why a task gets a skill (`skills.preview`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", rename_all = "snake_case")]
pub enum SkillWhy {
    /// The session chose it.
    Session,
    /// The message's template names it.
    Template,
    /// Every task gets it (`craftcrew-basics`).
    Core,
    /// The session has a narrator.
    Narrator,
    /// One of the user's own (`~/.craftcrew/skills`).
    Own,
    /// It is for an app of the task, or the message's words fit it.
    Fits,
    /// Another skill names it.
    Companion { by: String },
}

impl SkillWhy {
    /// A few words for a list: "for its apps and words", "with promo-video".
    pub fn label(&self) -> String {
        match self {
            Self::Session => "chosen".to_owned(),
            Self::Template => "the template's".to_owned(),
            Self::Core => "always".to_owned(),
            Self::Narrator => "for the narrator".to_owned(),
            Self::Own => "yours".to_owned(),
            Self::Fits => "fits the message".to_owned(),
            Self::Companion { by } => format!("with {by}"),
        }
    }
}

/// One skill of a preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewSkill {
    /// Its name, or its id (`claude:x`) when it is from a library.
    pub name: String,
    pub description: String,
    #[serde(flatten)]
    pub why: SkillWhy,
}

/// `skills.preview`: the skills a message with these apps, words and template would be given.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillsPreview {
    pub skills: Vec<PreviewSkill>,
    /// Their descriptions together, in characters, and the most a task's may add up to.
    pub chars: usize,
    pub budget: usize,
    /// How many skills there are to choose from (built-in and the user's own).
    pub of: usize,
    /// Chosen ids that could not be given, each with why (a library skill that is gone).
    #[serde(default)]
    pub left_out: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preview_skill_says_why_in_one_object() {
        let skill = PreviewSkill { name: "typography".into(), description: "Fonts.".into(), why: SkillWhy::Companion { by: "promo-video".into() } };
        let json = serde_json::to_value(&skill).unwrap();
        assert_eq!(json, serde_json::json!({"name": "typography", "description": "Fonts.", "why": "companion", "by": "promo-video"}));
        assert_eq!(serde_json::from_value::<PreviewSkill>(json).unwrap(), skill);
        let core = PreviewSkill { name: "craftcrew-basics".into(), description: "x".into(), why: SkillWhy::Core };
        assert_eq!(serde_json::to_value(&core).unwrap()["why"], "core");
        assert_eq!(SkillWhy::Companion { by: "promo-video".into() }.label(), "with promo-video");
    }

    #[test]
    fn kinds_and_flags_have_their_words() {
        assert_eq!(serde_json::to_value(SkillKind::NeedsPrograms).unwrap(), "needs_programs");
        assert_eq!(SkillKind::NeedsPrograms.label(), "needs programs");
        assert_eq!(serde_json::to_value(SkillFlag::ApiKey).unwrap(), "api_key");
        let found: SkillsFound = serde_json::from_str("{}").unwrap();
        assert!(found.sources.is_empty() && found.skills.is_empty());
    }
}
