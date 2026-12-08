//! What an agent CLI would load of the user's own, and whether CraftCrew's tasks leave it out
//! (`isolate_skills`, `isolate_mcp`): a part of `doctor`'s answer.

use serde::{Deserialize, Serialize};

/// Codex: the user's own skills, plugins and MCP servers (`~/.agents/skills`, `~/.codex/skills`,
/// `~/.codex/config.toml`), which every Codex run loads unless a task turns them off.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodexUserExtras {
    /// How many `SKILL.md` files of the user's Codex would load (the CLI's own skills in
    /// `~/.codex/skills/.system` are not counted: they stay in every task).
    #[serde(default)]
    pub skills: u32,
    /// The plugins that are on in `config.toml` (`name@marketplace`): each may bring skills, hooks
    /// and MCP servers.
    #[serde(default)]
    pub plugins: Vec<String>,
    /// The MCP servers in `config.toml`.
    #[serde(default)]
    pub mcp_servers: Vec<String>,
    /// `isolate_skills` as it is now: tasks leave the skills and the plugins out.
    #[serde(default)]
    pub skills_isolated: bool,
    /// `isolate_mcp` as it is now: tasks leave the MCP servers out.
    #[serde(default)]
    pub mcp_isolated: bool,
}

impl CodexUserExtras {
    /// Nothing of the user's own to load or to leave out.
    pub fn is_empty(&self) -> bool {
        self.skills == 0 && self.plugins.is_empty() && self.mcp_servers.is_empty()
    }

    /// The lines `doctor` shows: what stays out of tasks and what they load besides CraftCrew's
    /// own, each with the setting that decides it. Empty when the user has none of it.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let count = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let mut skills = Vec::new();
        if self.skills > 0 {
            skills.push(count(self.skills as usize, "skill", "skills"));
        }
        if !self.plugins.is_empty() {
            skills.push(format!("{} ({})", count(self.plugins.len(), "plugin", "plugins"), self.plugins.join(", ")));
        }
        if !skills.is_empty() {
            let what = skills.join(" and ");
            // What a plugin brings besides skills is named only when there is a plugin.
            let with_plugins = if self.plugins.is_empty() { "" } else { ", the plugins with their hooks and MCP servers" };
            lines.push(if self.skills_isolated {
                format!("Codex tasks leave out your own {what}; with isolate_skills = false they would load them{with_plugins}.")
            } else {
                format!("Codex tasks also load your own {what}{with_plugins} (isolate_skills = false).")
            });
        }
        if !self.mcp_servers.is_empty() {
            let what = format!("{} ({})", count(self.mcp_servers.len(), "MCP server", "MCP servers"), self.mcp_servers.join(", "));
            lines.push(if self.mcp_isolated {
                format!("Codex tasks leave out your own {what}; with isolate_mcp = false they would load them.")
            } else {
                format!("Codex tasks also load your own {what} (isolate_mcp = false).")
            });
        }
        lines
    }

    /// Whether a task loads something of the user's own as things are set now: a warning rather
    /// than a note.
    pub fn loads_something(&self) -> bool {
        (!self.skills_isolated && (self.skills > 0 || !self.plugins.is_empty())) || (!self.mcp_isolated && !self.mcp_servers.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_say_what_stays_out_and_what_is_loaded() {
        let mut c = CodexUserExtras {
            skills: 19,
            plugins: vec!["ecc@ecc".into()],
            mcp_servers: vec!["node_repl".into(), "rea".into()],
            skills_isolated: true,
            mcp_isolated: true,
        };
        assert_eq!(
            c.lines(),
            [
                "Codex tasks leave out your own 19 skills and 1 plugin (ecc@ecc); with isolate_skills = false they would load them, the plugins with their hooks and MCP servers.",
                "Codex tasks leave out your own 2 MCP servers (node_repl, rea); with isolate_mcp = false they would load them.",
            ]
        );
        assert!(!c.loads_something());
        (c.skills_isolated, c.mcp_isolated) = (false, false);
        assert_eq!(
            c.lines(),
            [
                "Codex tasks also load your own 19 skills and 1 plugin (ecc@ecc), the plugins with their hooks and MCP servers (isolate_skills = false).",
                "Codex tasks also load your own 2 MCP servers (node_repl, rea) (isolate_mcp = false).",
            ]
        );
        assert!(c.loads_something());
        let only_skill = CodexUserExtras { skills: 1, ..CodexUserExtras::default() };
        assert_eq!(only_skill.lines().len(), 1);
        assert!(only_skill.lines()[0].contains("your own 1 skill (isolate_skills = false)"), "{:?}", only_skill.lines());
        assert!(CodexUserExtras::default().is_empty() && CodexUserExtras::default().lines().is_empty());
        // An answer of a daemon from before this: nothing.
        assert_eq!(serde_json::from_str::<CodexUserExtras>("{}").unwrap(), CodexUserExtras::default());
    }
}
