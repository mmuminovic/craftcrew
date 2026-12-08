//! What each agent CLI can make from a prompt, and the programs that render a picture from code
//! (`agents.capabilities`; docs/ARCHITECTURE.md › AI generation). Pictures and video are only ever
//! made by an agent CLI's own built-in tool under its subscription: CraftCrew calls no image or
//! video service itself.

use serde::{Deserialize, Serialize};

use crate::AgentKind;

/// Whether an agent can make something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Capability {
    Yes,
    No,
    /// The CLI could not be asked, or answered something CraftCrew does not recognize.
    #[default]
    Unknown,
}

impl Capability {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
            Self::Unknown => "unknown",
        }
    }
}

/// What an [`AgentCapabilities`] rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CapabilitySource {
    /// The CLI said so itself (`codex features list`).
    Cli,
    /// Not asked: the CLI has no way to say. Taken from what its own files and documentation
    /// describe (`agy`'s `generate_image`), so the first real run may prove it wrong.
    Assumed,
    /// Nothing to ask: the agent has no such tool (Claude Code).
    #[default]
    Known,
}

/// `agents.capabilities`: what one agent CLI can make from a prompt on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCapabilities {
    pub agent: AgentKind,
    /// A still picture from a prompt, on the subscription.
    pub image: Capability,
    /// A video clip from a prompt. No agent CLI makes one on a subscription today.
    pub video: Capability,
    /// How it makes a picture, when it can: the tool's name and what it is billed to.
    pub how: Option<String>,
    /// Why not, or why it is not known, and what to do, for people.
    pub reason: Option<String>,
    pub checked: CapabilitySource,
    /// The CLI's version, when it was found.
    pub cli_version: Option<String>,
}

impl AgentCapabilities {
    /// An agent that makes no picture and no video, with why.
    pub fn none(agent: AgentKind, checked: CapabilitySource, reason: impl Into<String>) -> Self {
        Self { agent, image: Capability::No, video: Capability::No, how: None, reason: Some(reason.into()), checked, cli_version: None }
    }
}

/// A program on this computer that turns code into a picture or a clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderTool {
    /// `chromium` (any Chromium browser: Chrome, Chromium, Edge, Brave), `node` or `ffmpeg` (the
    /// one of the dependency registry).
    pub name: String,
    /// Where it was found; `None`: not found.
    pub path: Option<String>,
    /// What it is for, or what is missing without it, for people.
    pub note: String,
}

/// `agents.capabilities`: every agent (or the one asked for), then the render programs.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Capabilities {
    /// In [`AgentKind::ALL`]'s order.
    pub agents: Vec<AgentCapabilities>,
    #[serde(default)]
    pub render: Vec<RenderTool>,
}

impl Capabilities {
    /// The first agent that can make a picture, in the list's order.
    pub fn image_maker(&self) -> Option<AgentKind> {
        self.agents.iter().find(|a| a.image == Capability::Yes).map(|a| a.agent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wire_names() {
        let c = AgentCapabilities {
            agent: AgentKind::Codex,
            image: Capability::Yes,
            video: Capability::No,
            how: Some("image_gen".into()),
            reason: None,
            checked: CapabilitySource::Cli,
            cli_version: Some("0.171.0".into()),
        };
        let v = serde_json::to_value(&c).unwrap_or_default();
        assert_eq!(
            (v["agent"].as_str(), v["image"].as_str(), v["video"].as_str(), v["checked"].as_str()),
            (Some("codex"), Some("yes"), Some("no"), Some("cli"))
        );
        // An answer without `render` (an agent asked for alone) still reads.
        let all: Capabilities = serde_json::from_value(serde_json::json!({"agents": [v]})).unwrap_or_default();
        assert_eq!(all.image_maker(), Some(AgentKind::Codex));
        assert_eq!(AgentCapabilities::none(AgentKind::Claude, CapabilitySource::Known, "no tool").image, Capability::No);
        assert_eq!(Capability::default().as_str(), "unknown");
    }
}
