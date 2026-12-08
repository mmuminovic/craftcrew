//! `craftcrew deps`: the programs and files the media tools need, as the daemon found them
//! (`deps.list`); `craftcrew deps check [ID…] [--deep] [--json]` looks again (`deps.check`).

use std::time::Duration;

use craftcrew_ipc::Client;
use craftcrew_proto::deps::{DepId, DepState, DepStatus, RecipeKind};
use serde_json::json;

/// Detection asks the login shell for its `PATH` and several programs for their version; `--deep`
/// also runs the tool pack's own check.
const CHECK_TIMEOUT: Duration = Duration::from_secs(120);

/// `ffmpeg python …`: the rows named, each once.
pub fn parse_ids(ids: &[String]) -> Result<Vec<DepId>, String> {
    let mut parsed = Vec::new();
    for id in ids {
        let id: DepId = id.parse()?;
        if !parsed.contains(&id) {
            parsed.push(id);
        }
    }
    Ok(parsed)
}

pub fn list(client: Client, json: bool) -> Result<(), String> {
    let rows: Vec<DepStatus> = client.with_timeout(CHECK_TIMEOUT).call("deps.list", &serde_json::Value::Null).map_err(|e| e.to_string())?;
    print(&rows, json)
}

pub fn check(client: Client, ids: &[String], deep: bool, json: bool) -> Result<(), String> {
    let ids = parse_ids(ids)?;
    let rows: Vec<DepStatus> =
        client.with_timeout(CHECK_TIMEOUT).call("deps.check", &json!({"ids": ids, "deep": deep})).map_err(|e| e.to_string())?;
    print(&rows, json)?;
    // A required row that cannot be used is a failed check; optional ones only say so.
    let blocked: Vec<&str> = rows.iter().filter(|r| !r.optional && !r.ok()).map(|r| r.id.as_str()).collect();
    if blocked.is_empty() { Ok(()) } else { Err(format!("the media tools cannot run without: {}", blocked.join(", "))) }
}

fn print(rows: &[DepStatus], json: bool) -> Result<(), String> {
    if json {
        outln!("{}", serde_json::to_string_pretty(rows).map_err(|e| e.to_string())?);
    } else {
        out!("{}", describe(rows));
    }
    Ok(())
}

/// The rows as a table, with what is wrong and how to install under each row that is not `ok`.
pub fn describe(rows: &[DepStatus]) -> String {
    let width = rows.iter().map(|r| r.title.chars().count()).max().unwrap_or(0);
    let mut text = String::new();
    for r in rows {
        let mark = match (r.state, r.optional) {
            (DepState::Ok, _) => "✓",
            (DepState::Unknown, _) => "?",
            (_, true) => "–",
            (_, false) => "✗",
        };
        let state = match r.state {
            DepState::Ok => r.version.clone().unwrap_or_else(|| "found".to_owned()),
            DepState::Missing => "missing".to_owned(),
            DepState::TooOld => format!("{} (too old)", r.version.as_deref().unwrap_or("?")),
            DepState::Incomplete => format!("{} (incomplete)", r.version.as_deref().unwrap_or("?")),
            DepState::Unknown => "found, not readable".to_owned(),
        };
        let optional = if r.optional && !r.ok() { " · optional" } else { "" };
        let path = r.path.as_deref().map(|p| format!("  {p}")).unwrap_or_default();
        text.push_str(&format!("  {:<width$}  {mark} {state}{optional}{path}\n", r.title));
        let indent = " ".repeat(width + 6);
        if let Some(problem) = &r.problem {
            text.push_str(&format!("{indent}{problem}\n"));
        }
        if let Some(recipe) = &r.recipe {
            let size = recipe.size.as_deref().map(|s| format!(" ({s})")).unwrap_or_default();
            match (&recipe.command, recipe.kind) {
                (Some(command), RecipeKind::Terminal) => text.push_str(&format!("{indent}To install, in a terminal: {command}{size}\n")),
                (Some(command), _) => text.push_str(&format!("{indent}To install: {command}{size}\n")),
                (None, _) => text.push_str(&format!("{indent}To have it: {}\n", recipe.summary)),
            }
        }
    }
    text
}

/// The "Media tools" part of `craftcrew doctor`; empty for a daemon from before the registry.
pub fn doctor_section(rows: &[DepStatus]) -> String {
    if rows.is_empty() { String::new() } else { format!("\nMedia tools\n{}", describe(rows)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use craftcrew_proto::deps::DepRecipe;

    fn row(id: DepId, title: &str, optional: bool, state: DepState) -> DepStatus {
        DepStatus {
            id,
            title: title.to_owned(),
            purpose: String::new(),
            optional,
            state,
            path: None,
            version: None,
            lacking: Vec::new(),
            problem: None,
            recipe: None,
            checked_at: 0,
            deep: false,
        }
    }

    #[test]
    fn a_table_with_what_to_do_under_each_problem() {
        let mut ffmpeg = row(DepId::Ffmpeg, "FFmpeg (full build)", false, DepState::Incomplete);
        ffmpeg.version = Some("9.1".into());
        ffmpeg.path = Some("/opt/homebrew/bin/ffmpeg".into());
        ffmpeg.problem = Some("this build has no drawtext, subtitles".into());
        ffmpeg.recipe = Some(DepRecipe {
            kind: RecipeKind::PackageManager,
            command: Some("brew install ffmpeg-full".into()),
            summary: String::new(),
            size: Some("about 60 MB".into()),
            needs_admin: false,
            needs: vec![DepId::Homebrew],
        });
        let mut python = row(DepId::Python, "Python", false, DepState::Ok);
        python.version = Some("3.12.4".into());
        python.path = Some("/usr/local/bin/python3".into());
        let mut model = row(DepId::WhisperModel, "Speech model", true, DepState::Missing);
        model.recipe = Some(DepRecipe {
            kind: RecipeKind::Advice,
            command: None,
            summary: "download a model".into(),
            size: None,
            needs_admin: false,
            needs: Vec::new(),
        });
        let brew = row(DepId::Homebrew, "Homebrew", true, DepState::Ok);
        assert_eq!(
            doctor_section(&[ffmpeg, python, model, brew]),
            "\nMedia tools\n\
             \x20 FFmpeg (full build)  ✗ 9.1 (incomplete)  /opt/homebrew/bin/ffmpeg\n\
             \x20                        this build has no drawtext, subtitles\n\
             \x20                        To install: brew install ffmpeg-full (about 60 MB)\n\
             \x20 Python               ✓ 3.12.4  /usr/local/bin/python3\n\
             \x20 Speech model         – missing · optional\n\
             \x20                        To have it: download a model\n\
             \x20 Homebrew             ✓ found\n"
        );
        assert_eq!(doctor_section(&[]), "");
    }

    #[test]
    fn ids_are_checked_before_the_daemon_is_asked() {
        assert_eq!(parse_ids(&["ffmpeg".into(), "python".into(), "ffmpeg".into()]), Ok(vec![DepId::Ffmpeg, DepId::Python]));
        assert!(parse_ids(&["imagemagick".into()]).is_err_and(|e| e.contains("unknown dependency \"imagemagick\"")));
    }
}
