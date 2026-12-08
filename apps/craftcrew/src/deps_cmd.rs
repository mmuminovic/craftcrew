//! `craftcrew deps`: the programs and files the media tools need, as the daemon found them
//! (`deps.list`); `craftcrew deps check [ID…] [--deep] [--json]` looks again (`deps.check`);
//! `craftcrew deps install <ID…|--missing> [--yes]` shows the plan (`deps.prepare`), asks once and
//! installs (`deps.install`).

use std::time::Duration;

use craftcrew_ipc::Client;
use craftcrew_proto::deps::{DepId, DepInstallDone, DepInstalled, DepPlan, DepState, DepStatus, RecipeKind};
use craftcrew_proto::ipc::Push;
use serde_json::json;

use crate::exit::{self, Exit};

/// Detection asks the login shell for its `PATH` and several programs for their version; `--deep`
/// also runs the tool pack's own check.
const CHECK_TIMEOUT: Duration = Duration::from_secs(120);

/// [`parse_ids`] for a command: a name that is no row is wrong usage (exit code 2).
fn ids_of(ids: &[String]) -> Result<Vec<DepId>, String> {
    parse_ids(ids).map_err(|e| exit::with(Exit::Usage, e))
}

/// A failure the rows printed already say (`--json`: one document on stdout, and the exit code),
/// or in words.
fn failed(json: bool, message: String) -> String {
    if json { exit::said(Exit::Failure) } else { message }
}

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
    let ids = ids_of(ids)?;
    let rows: Vec<DepStatus> =
        client.with_timeout(CHECK_TIMEOUT).call("deps.check", &json!({"ids": ids, "deep": deep})).map_err(|e| e.to_string())?;
    print(&rows, json)?;
    // A required row that cannot be used is a failed check; optional ones only say so. With
    // `--json` the rows are the answer: the exit code says the check failed, nothing follows them.
    let blocked: Vec<&str> = rows.iter().filter(|r| !r.optional && !r.ok()).map(|r| r.id.as_str()).collect();
    if blocked.is_empty() { Ok(()) } else { Err(failed(json, format!("the media tools cannot run without: {}", blocked.join(", ")))) }
}

fn print(rows: &[DepStatus], json: bool) -> Result<(), String> {
    if json {
        outln!("{}", serde_json::to_string_pretty(rows).map_err(|e| e.to_string())?);
    } else {
        out!("{}", describe(rows));
    }
    Ok(())
}

/// One step may take an hour (a cold `brew install ffmpeg-full`); the daemon gives up on it then.
const STEP_TIMEOUT: Duration = Duration::from_secs(61 * 60);

/// The plan, as the user reads it before agreeing.
pub fn describe_plan(plan: &DepPlan) -> String {
    let mut text = String::new();
    if !plan.steps.is_empty() {
        text.push_str("Media tools: what will be done\n");
        for (i, step) in plan.steps.iter().enumerate() {
            text.push_str(&format!("  {}. {step}\n", i + 1));
        }
        text.push_str(&format!("  Size: {}\n", plan.size));
        if plan.opens_terminal {
            text.push_str("  A terminal window is opened; CraftCrew does not wait for it and never types a password.\n");
        } else if plan.needs_admin {
            text.push_str("  An administrator's password is asked for.\n");
        }
    }
    for warning in &plan.warnings {
        text.push_str(&format!("  Note: {warning}\n"));
    }
    text
}

/// How one row's install ended.
pub fn describe_installed(r: &DepInstalled) -> String {
    let title = &r.status.title;
    match (&r.error, r.opened_terminal) {
        (Some(error), _) => {
            let mut lines = error.lines();
            let mut text = format!("✗ {title}: {}\n", lines.next().unwrap_or_default());
            for line in lines {
                text.push_str(&format!("    {line}\n"));
            }
            text
        }
        (None, true) => format!("→ {title}: a terminal window was opened. Finish there, then run `craftcrew deps check {}`.\n", r.id),
        (None, false) => {
            let version = r.status.version.as_deref().map(|v| format!(" {v}")).unwrap_or_default();
            format!("✓ {title}{version}: installed ({})\n", r.status.path.as_deref().unwrap_or("?"))
        }
    }
}

/// `craftcrew deps install <ID…|--missing> [--yes]`: the plan, one question, then the install with
/// its steps as they happen.
pub fn install(client: Client, ids: &[String], missing: bool, yes: bool, json: bool) -> Result<(), String> {
    let client = client.with_timeout(CHECK_TIMEOUT);
    let ids = match (missing, ids.is_empty()) {
        (true, true) => {
            let rows: Vec<DepStatus> = client.call("deps.check", &json!({})).map_err(|e| e.to_string())?;
            rows.iter().filter(|r| !r.ok()).map(|r| r.id).collect()
        }
        (false, false) => ids_of(ids)?,
        (true, false) => return Err(exit::with(Exit::Usage, "name the rows to install, or give --missing: not both")),
        (false, true) => return Err(exit::with(Exit::Usage, "name the rows to install (`craftcrew deps` lists them), or give --missing")),
    };
    let plan: DepPlan = client.call("deps.prepare", &json!({"ids": ids})).map_err(|e| e.to_string())?;
    if !json {
        out!("{}", describe_plan(&plan));
    }
    if plan.ids.is_empty() {
        // Nothing to run: fine when everything asked for is there, a failure when it is not.
        let rows: Vec<DepStatus> = client.call("deps.list", &serde_json::Value::Null).map_err(|e| e.to_string())?;
        let lacking: Vec<&str> = rows.iter().filter(|r| ids.contains(&r.id) && !r.ok()).map(|r| r.id.as_str()).collect();
        if json {
            outln!("{}", serde_json::to_string_pretty(&json!({"plan": plan, "installed": []})).map_err(|e| e.to_string())?);
        }
        return if lacking.is_empty() {
            if !json {
                outln!("Nothing to install.");
            }
            Ok(())
        } else {
            Err(failed(json, format!("nothing can be installed from here for: {}", lacking.join(", "))))
        };
    }
    if json && !yes {
        // No question can be asked in JSON: the plan alone, and nothing is installed.
        outln!("{}", serde_json::to_string_pretty(&json!({"plan": plan})).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if !yes && !crate::confirm("Continue?")? {
        return Err("cancelled; nothing was changed".into());
    }
    // The steps as they happen: the daemon pushes them while `deps.install` runs.
    let pushes = if json { None } else { client.subscribe().ok() };
    let printer = pushes.map(|pushes| {
        std::thread::spawn(move || {
            let mut last = String::new();
            for push in pushes {
                if let Push::Dep(p) = push
                    && p.step != last
                {
                    outln!("  [{}/{}] {}: {}", (p.done + 1).min(p.total), p.total, p.id, p.step);
                    last = p.step;
                }
            }
        })
    });
    let steps = u32::try_from(plan.ids.len()).unwrap_or(1).max(1);
    let done: Result<DepInstallDone, String> =
        client.with_timeout(STEP_TIMEOUT * steps).call("deps.install", &json!({"ids": plan.ids})).map_err(|e| e.to_string());
    // The connection closes with the client, which ends the printer.
    if let Some(printer) = printer {
        let _ = printer.join();
    }
    let done = done?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&json!({"plan": plan, "installed": done.installed})).map_err(|e| e.to_string())?);
    } else {
        for row in &done.installed {
            out!("{}", describe_installed(row));
        }
    }
    let not_installed: Vec<&str> = done.installed.iter().filter(|r| r.error.is_some()).map(|r| r.id.as_str()).collect();
    // With `--json` each row of `installed` carries its error: nothing follows the document.
    if not_installed.is_empty() { Ok(()) } else { Err(failed(json, format!("not installed: {}", not_installed.join(", ")))) }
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
