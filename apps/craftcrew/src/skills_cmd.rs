//! `craftcrew skills list [--all] | import | preview | check`: the skills agents may get, the
//! user's own skill libraries (`skills.discover`, `skills.import`), what one message would be
//! given (`skills.preview`) and whether the commands the skills name exist (`skills.check`),
//! through the daemon.

use craftcrew_ipc::Client;
use craftcrew_proto::ipc::SkillInfo;
use craftcrew_proto::skills::{FoundSkill, SkillImported, SkillKind, SkillsCheck, SkillsFound, SkillsPreview};
use serde_json::{Value, json};

/// Whether every word is somewhere in `text`.
fn matches(words: &[String], text: &str) -> bool {
    let text = text.to_lowercase();
    words.iter().all(|w| text.contains(w))
}

/// `craftcrew skills list [SEARCH] [--all]`: CraftCrew's skills and, with `--all`, the ones in the
/// user's libraries (`[skills] sources`).
pub fn list(client: &Client, search: &[String], all: bool, json: bool) -> Result<(), String> {
    let words: Vec<String> = search.iter().flat_map(|s| s.split_whitespace()).map(str::to_lowercase).collect();
    let mut skills: Vec<SkillInfo> = client.call("skills.list", &Value::Null).map_err(|e| e.to_string())?;
    skills.retain(|s| matches(&words, &format!("{} {}", s.name, s.description)));
    let mut found: SkillsFound = if all { client.call("skills.discover", &Value::Null).map_err(|e| e.to_string())? } else { SkillsFound::default() };
    found.skills.retain(|s| matches(&words, &format!("{} {} {}", s.id, s.description, s.kind.label())));
    if json {
        let value = if all { json!({"skills": skills, "library": found}) } else { json!(skills) };
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if skills.is_empty() {
        outln!("No skills{}.", if words.is_empty() { "" } else { " match" });
    }
    for s in &skills {
        let mark = if s.enabled { "on " } else { "off" };
        let from = if s.builtin { "built-in" } else { "yours" };
        outln!("{mark}  {:<22} {from:<9} {}", s.name, s.description);
    }
    outln!(
        "On: an agent may be given it for a message it fits (`craftcrew skills preview \"<PROMPT>\" --apps <A,B>`). Turn one off: \
         `craftcrew config set skills.disabled <NAME>,<NAME>`; your own go in ~/.craftcrew/skills/<NAME>/SKILL.md."
    );
    if all {
        library(&found);
    }
    // The user's folders that are not skills: named, with why, instead of silently missing.
    let problems: Vec<String> = client.call("skills.problems", &Value::Null).unwrap_or_default();
    for problem in problems.iter().chain(&found.problems) {
        eprintln!("⚠ not a skill: {problem}");
    }
    Ok(())
}

/// The marks of a library skill: what its copy leaves out and what its text names.
fn marks(skill: &FoundSkill) -> String {
    let mut marks: Vec<String> = skill.flags.iter().map(|f| f.label().to_owned()).collect();
    if !skill.keys.is_empty() {
        marks.retain(|m| m != craftcrew_proto::skills::SkillFlag::ApiKey.label());
        marks.insert(0, format!("names {}", skill.keys.join(", ")));
    }
    let dropped: Vec<&str> = skill.left_out.iter().map(String::as_str).filter(|k| matches!(*k, "allowed-tools" | "hooks")).collect();
    if !dropped.is_empty() {
        marks.push(format!("without its {}", dropped.join(" and ")));
    }
    if skill.installed_as != skill.name {
        marks.push(format!("given as {}", skill.installed_as));
    }
    if marks.is_empty() { String::new() } else { format!(" [{}]", marks.join("; ")) }
}

fn library(found: &SkillsFound) {
    outln!();
    if found.sources.is_empty() {
        outln!(
            "Your own skill libraries are not looked at. Turn them on: \
             `craftcrew config set skills.sources ~/.claude/skills,~/.agents/skills` (they are only read)."
        );
        return;
    }
    for source in &found.sources {
        let state = if source.found { format!("{} skills", source.skills) } else { "not there".to_owned() };
        outln!("{} ({}): {state}", source.path, source.id);
    }
    for s in &found.skills {
        match s.kind {
            SkillKind::Text => outln!("text            {:<34} {}{}", s.id, s.description, marks(s)),
            SkillKind::NeedsPrograms => {
                outln!("needs programs  {:<34} not given to agents: {}{}", s.id, s.reason.as_deref().unwrap_or("it is not only text"), marks(s));
            }
        }
    }
    outln!(
        "A session chooses a text skill by its id (`craftcrew session send --skills claude:<NAME>`); \
         `craftcrew skills import <ID>` copies one to ~/.craftcrew/skills. None is given to an agent otherwise."
    );
}

/// `craftcrew skills import <ID>… [--as NAME]`.
pub fn import(client: &Client, ids: &[String], as_name: Option<&str>, json: bool) -> Result<(), String> {
    if as_name.is_some() && ids.len() != 1 {
        return Err("--as names one skill: import one at a time with it".into());
    }
    let mut done: Vec<SkillImported> = Vec::new();
    for id in ids {
        let imported: SkillImported = client.call("skills.import", &json!({"id": id, "name": as_name})).map_err(|e| e.to_string())?;
        if !json {
            outln!("{id} copied to {} as your skill \"{}\".", imported.path, imported.name);
            if !imported.left_out.is_empty() {
                outln!("  Left out of its frontmatter: {} (a skill is text the agent reads; it grants nothing).", imported.left_out.join(", "));
            }
            for flag in &imported.flags {
                outln!("  ⚠ its text {}: read it before an agent does.", flag.label());
            }
        }
        done.push(imported);
    }
    if json {
        outln!("{}", serde_json::to_string_pretty(&done).map_err(|e| e.to_string())?);
    } else {
        outln!("Yours are given by default; turn one off with `craftcrew config set skills.disabled <NAME>`.");
    }
    Ok(())
}

/// `craftcrew skills preview "<PROMPT>" [--apps A,B] [--template ID] [--session ID] [--skills A,B]`.
pub fn preview(client: &Client, params: &Value, json: bool) -> Result<(), String> {
    let preview: SkillsPreview = client.call("skills.preview", params).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&preview).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if preview.skills.is_empty() {
        outln!("No skills.");
    }
    for s in &preview.skills {
        outln!("{:<24} {:<18} {}", s.name, s.why.label(), s.description);
    }
    outln!("{} of {} skills; their descriptions are {} of at most {} characters.", preview.skills.len(), preview.of, preview.chars, preview.budget);
    for problem in &preview.left_out {
        eprintln!("⚠ left out: {problem}");
    }
    Ok(())
}

/// "1 name" / "3 names".
fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// `craftcrew skills check [NAME…] [--notes]`: every app command the skills, templates and
/// recipes name, against the command lists of the installed versions; by skill, with file and
/// line. Ends with 1 when a name is not a command (`--json`: the report alone, and the code).
pub fn check(client: &Client, only: &[String], notes: bool, json: bool) -> Result<(), String> {
    let report: SkillsCheck = client.call("skills.check", &json!({"only": only})).map_err(|e| e.to_string())?;
    let errors = report.errors();
    // The report is the answer; the exit code says whether it found errors.
    let end = |errors: usize| if errors == 0 { Ok(()) } else { Err(crate::exit::with(crate::exit::Exit::Failure, String::new())) };
    if json {
        outln!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
        return end(errors);
    }
    let mut group = "";
    for finding in report.findings.iter().filter(|f| f.certain || notes) {
        if finding.group != group {
            group = &finding.group;
            outln!("{group}");
        }
        let mark = if finding.certain { "" } else { "note: " };
        outln!("  {}:{}: {mark}{}", finding.file, finding.line, finding.text);
    }
    if report.findings.iter().any(|f| f.certain || notes) {
        outln!();
    }
    let lists: Vec<String> = report
        .lists
        .iter()
        .map(|l| format!("{} {} ({}{})", l.app.display_name(), l.version, l.commands, if l.partial { ", without its window's" } else { "" }))
        .collect();
    if lists.is_empty() {
        outln!("No installed app has a command list stored yet, so nothing could be checked: `craftcrew apps start <APP>` reads an app's list.");
    } else {
        outln!(
            "{} in {} checked against the commands of {}.",
            count(report.names, "command name", "command names"),
            count(report.files, "file", "files"),
            lists.join(", ")
        );
    }
    for app in &report.no_list {
        outln!("Not checked: {}", app.why);
    }
    let uncertain = report.findings.len() - errors;
    let mut summary = vec![if errors == 0 { "No errors".to_owned() } else { count(errors, "name is not a command", "names are not commands") }];
    if uncertain > 0 {
        summary.push(format!("{} could not be decided{}", count(uncertain, "name", "names"), if notes { "" } else { " (`--notes` lists them)" }));
    }
    if report.unchecked > 0 {
        summary.push(format!(
            "{} like no command of an installed app (an app that is not installed, or not a command at all)",
            count(report.unchecked, "name starts", "names start")
        ));
    }
    outln!("{}.", summary.join("; "));
    end(errors)
}
