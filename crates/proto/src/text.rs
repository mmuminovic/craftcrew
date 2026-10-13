//! Lines for people (the CLI's live output, the desktop app's task stream), in plain English where
//! they are words. One place, so `craftcrew run` and the window say the same.

use serde_json::Value;

use crate::{CraftApp, TaskState};

/// A tool call as a line: `→ vectorcraft engine.execute shape.rectangle`. The hub's own events
/// say it best; the agent's report of the same call (`mcp__craftcrew__…`) is not shown twice.
pub fn tool_line(name: &str, input: &Value) -> Option<String> {
    if name.starts_with("mcp__craftcrew__") {
        return None;
    }
    let s = |k: &str| input.get(k).and_then(Value::as_str).unwrap_or("?");
    let app = s("app");
    Some(match name {
        "app_execute" => format!("→ {app} engine.execute {}", s("command")),
        "app_call" => format!("→ {app} {}", s("method")),
        "app_inspect" => format!("→ {app} ui.inspect"),
        "app_screenshot" => format!("→ {app} ui.screenshot"),
        "app_commands" => format!("→ {app} engine.commands"),
        "app_ui" => match s("action") {
            "menu" => format!("→ {app} ui.menu.invoke {}", s("command")),
            action => format!("→ {app} ui.{action}"),
        },
        "apps_list" | "workspace_info" => format!("→ {name}"),
        "transfer" => format!("→ transfer {} {} {} ({})", s("from_app"), s("to_app"), s("format"), s("as")),
        other => match other.split_once("__") {
            // An official tool: `vectorcraft__command_run`.
            Some((app, tool)) if app.parse::<CraftApp>().is_ok() => {
                let id = ["id", "command"].iter().find_map(|k| input.get(*k).and_then(Value::as_str));
                id.map_or_else(|| format!("→ {app} {tool}"), |id| format!("→ {app} {tool} {id}"))
            }
            _ => {
                let what = ["file_path", "path", "pattern", "command"].iter().find_map(|k| input.get(*k).and_then(Value::as_str));
                what.map_or_else(|| format!("→ {other}"), |w| format!("→ {other} {w}"))
            }
        },
    })
}

impl TaskState {
    /// "running", "done", …
    pub const fn label(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::WaitingApproval => "waiting for approval",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Limited => "waiting for plan limit",
            Self::Cancelled => "cancelled",
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn tool_lines() {
        let line = |name: &str, input: Value| tool_line(name, &input);
        assert_eq!(
            line("app_execute", json!({"app": "vectorcraft", "command": "shape.rectangle"})).unwrap(),
            "→ vectorcraft engine.execute shape.rectangle"
        );
        assert_eq!(line("app_call", json!({"app": "photocraft", "method": "document.inspect"})).unwrap(), "→ photocraft document.inspect");
        assert_eq!(
            line("app_ui", json!({"app": "vectorcraft", "action": "menu", "command": "file.new"})).unwrap(),
            "→ vectorcraft ui.menu.invoke file.new"
        );
        assert_eq!(line("app_ui", json!({"app": "vectorcraft", "action": "click"})).unwrap(), "→ vectorcraft ui.click");
        assert_eq!(line("vectorcraft__command_run", json!({"id": "file.new"})).unwrap(), "→ vectorcraft command_run file.new");
        assert_eq!(line("Read", json!({"file_path": "/a.svg"})).unwrap(), "→ Read /a.svg");
        assert_eq!(
            line("transfer", json!({"from_app": "photocraft", "to_app": "vectorcraft", "format": "png", "as": "place"})).unwrap(),
            "→ transfer photocraft vectorcraft png (place)"
        );
        assert_eq!(line("mcp__craftcrew__app_execute", json!({})), None, "the hub reports it");
    }
}
