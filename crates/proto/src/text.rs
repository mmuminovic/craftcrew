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
        "app_tools" => input.get("filter").and_then(Value::as_str).map_or_else(|| format!("→ {app} tools"), |f| format!("→ {app} tools {f}")),
        "app_tool" => {
            let id = input.get("arguments").and_then(|a| ["id", "command"].iter().find_map(|k| a.get(*k).and_then(Value::as_str)));
            id.map_or_else(|| format!("→ {app} {}", s("tool")), |id| format!("→ {app} {} {id}", s("tool")))
        }
        "app_wait" => match (input.get("job").filter(|j| !j.is_null()), input.get("path").and_then(Value::as_str)) {
            (Some(job), _) => format!("→ {app} wait for job {}", job.as_str().map_or_else(|| job.to_string(), str::to_owned)),
            (None, Some(path)) => format!("→ {app} wait for {path}"),
            (None, None) => format!("→ {app} wait"),
        },
        "app_ui" => match s("action") {
            "menu" => format!("→ {app} ui.menu.invoke {}", s("command")),
            action => format!("→ {app} ui.{action}"),
        },
        "apps_list" | "workspace_info" => format!("→ {name}"),
        "transfer" => format!("→ transfer {} {} {} ({})", s("from_app"), s("to_app"), s("format"), s("as")),
        "narrate" => {
            let text = s("text");
            let text = if text.chars().count() > 40 { format!("{}…", text.chars().take(39).collect::<String>()) } else { text.to_owned() };
            let name = input.get("name").and_then(Value::as_str).unwrap_or("narration");
            format!("→ narrate {name}: \"{text}\"")
        }
        "narration_voices" => {
            input.get("language").and_then(Value::as_str).map_or_else(|| "→ narration_voices".to_owned(), |l| format!("→ narration_voices {l}"))
        }
        "generate_image" => {
            let prompt = s("prompt");
            let prompt = if prompt.chars().count() > 60 { format!("{}…", prompt.chars().take(59).collect::<String>()) } else { prompt.to_owned() };
            let name = input.get("name").and_then(Value::as_str).unwrap_or("image");
            format!("→ generate_image {name}: \"{prompt}\"")
        }
        "captions_merge" => {
            let clips = input.get("clips").and_then(Value::as_array).map_or(0, Vec::len);
            let name = input.get("name").and_then(Value::as_str).unwrap_or("captions");
            format!("→ captions_merge {name} ({clips} clips)")
        }
        other => match other.split_once("__") {
            // An official tool: `vectorcraft__command_run`.
            Some((app, tool)) if app.parse::<CraftApp>().is_ok() => {
                let id = ["id", "command"].iter().find_map(|k| input.get(*k).and_then(Value::as_str));
                id.map_or_else(|| format!("→ {app} {tool}"), |id| format!("→ {app} {tool} {id}"))
            }
            // An agent's own tool (Claude Code's `Write`, Codex's `shell` and `apply_patch`, agy's
            // `write_to_file`): its name and what it is about, on one line.
            _ => {
                let what = OWN_TOOL_KEYS.iter().find_map(|k| input.get(*k).and_then(Value::as_str)).map(one_line);
                // A patch names its first file; the others are counted.
                let more = input.get("changes").and_then(Value::as_array).map_or(0, |c| c.len().saturating_sub(1));
                match (what, more) {
                    (Some(w), 0) => format!("→ {other} {w}"),
                    (Some(w), more) => format!("→ {other} {w} (+{more})"),
                    (None, _) => format!("→ {other}"),
                }
            }
        },
    })
}

/// The parameters of an agent's own tool that say what a call is about, first found first: the
/// file, then the pattern, the command, the address, the query (the capitalized ones are agy's).
const OWN_TOOL_KEYS: &[&str] =
    &["file_path", "notebook_path", "path", "TargetFile", "AbsolutePath", "pattern", "command", "CommandLine", "url", "Url", "query", "Query"];

/// The most a tool line shows of a command or a path.
const TOOL_LINE_CHARS: usize = 120;

/// `text` on one line of at most [`TOOL_LINE_CHARS`] characters (a shell command may be a script).
fn one_line(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= TOOL_LINE_CHARS {
        return line;
    }
    format!("{}…", line.chars().take(TOOL_LINE_CHARS - 1).collect::<String>())
}

/// A progress event as a line: `… FilmCraft: file.exportMedia 42% (job 3, 35 s)`.
pub fn progress_line(text: &str) -> String {
    format!("… {text}")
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
        assert_eq!(line("narrate", json!({"text": "Welcome to CraftCrew", "name": "intro"})).unwrap(), "→ narrate intro: \"Welcome to CraftCrew\"");
        assert_eq!(
            line("narrate", json!({"text": "A long narration that goes on and on about the video"})).unwrap(),
            "→ narrate narration: \"A long narration that goes on and on ab…\""
        );
        assert_eq!(line("narration_voices", json!({"language": "bs"})).unwrap(), "→ narration_voices bs");
        assert_eq!(
            line("captions_merge", json!({"clips": [{"srt": "a.srt", "at_s": 0}, {"srt": "b.srt", "at_s": 4}], "name": "cut"})).unwrap(),
            "→ captions_merge cut (2 clips)"
        );
        assert_eq!(
            line("generate_image", json!({"prompt": "A glass jar of honey", "name": "hero"})).unwrap(),
            "→ generate_image hero: \"A glass jar of honey\""
        );
        assert_eq!(line("generate_image", json!({"prompt": "x".repeat(80)})).unwrap(), format!("→ generate_image image: \"{}…\"", "x".repeat(59)));
        assert_eq!(line("mcp__craftcrew__app_execute", json!({})), None, "the hub reports it");
        // What an agent does outside the hub: Codex's shell, patch and search, agy's file tools.
        assert_eq!(line("shell", json!({"command": "/bin/zsh -lc 'ls assets'"})).unwrap(), "→ shell /bin/zsh -lc 'ls assets'");
        assert_eq!(
            line("apply_patch", json!({"path": "/w/assets/notes.md", "changes": [{"path": "/w/assets/notes.md", "kind": "add"}]})).unwrap(),
            "→ apply_patch /w/assets/notes.md"
        );
        assert_eq!(
            line("apply_patch", json!({"path": "/w/a.md", "changes": [{"path": "/w/a.md"}, {"path": "/w/b.md"}, {"path": "/w/c.md"}]})).unwrap(),
            "→ apply_patch /w/a.md (+2)"
        );
        assert_eq!(line("web_search", json!({"query": "A3 poster size"})).unwrap(), "→ web_search A3 poster size");
        assert_eq!(line("write_to_file", json!({"TargetFile": "/w/notes.md", "CodeContent": "x"})).unwrap(), "→ write_to_file /w/notes.md");
        assert_eq!(line("run_command", json!({"CommandLine": "ls"})).unwrap(), "→ run_command ls");
        // A script as a command stays one short line.
        let script = format!("bash -lc 'set -e\n{}'", "echo a very long line; ".repeat(20));
        let shown = line("shell", json!({"command": script})).unwrap();
        assert!(!shown.contains('\n') && shown.ends_with('…') && shown.chars().count() == "→ shell ".chars().count() + 120, "{shown}");
    }
}
