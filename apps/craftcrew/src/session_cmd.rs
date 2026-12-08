//! `craftcrew session list | send | mode | agents`: sessions from the terminal, through the daemon
//! (`sessions.list`, `sessions.send`, `sessions.set_mode`, `sessions.get`). A message is followed
//! live like `craftcrew run`.
//! Work in phases: `session send --plan-first [--auto-accept] [--auto-next] [--wait]`, `session phases`,
//! `session decide`, `session next`, `session auto` and `session cancel-project` (`phases.*`).
//! `craftcrew skills list` (`skills.list`, `skills.problems`), `craftcrew templates list` / `show` (`templates.list`,
//! `templates.get`).

use std::time::{Duration, Instant};

use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{MessageAnswer, PhaseInfo, PhasePartKind, ProjectInfo, SessionInfo, SessionSent, SessionSummary, SkillInfo, TemplateInfo};
use craftcrew_proto::phases::{PhaseReport, plain_text_plan, plain_text_report};
use craftcrew_proto::{Narrator, PhaseDecision, PhaseState, ProjectState, SessionMode, TaskState, TtsProvider};
use serde_json::{Value, json};

use crate::exit::{self, Exit};
use crate::run::{follow, prefix, state_label};

/// `craftcrew session list`.
pub fn list(client: &Client, json: bool) -> Result<(), String> {
    let sessions: Vec<SessionSummary> = client.call("sessions.list", &Value::Null).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&sessions).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if sessions.is_empty() {
        outln!("No sessions yet: `craftcrew session send \"<PROMPT>\"` starts one.");
    }
    for s in &sessions {
        let state = s.state.map_or("empty", state_label);
        outln!("{}  {:<40}  {} messages, {state}  {}", s.id, s.title, s.message_count, s.workdir);
        // A message that works: how far it is, and what holds a part that waits or looks stalled.
        for line in s.progress.iter().flat_map(craftcrew_proto::progress::MessageProgress::lines) {
            outln!("        {line}");
        }
    }
    Ok(())
}

/// `single` or `per-app` (`per_app` too).
fn parse_mode(text: &str) -> Result<SessionMode, String> {
    match text.trim().replace('-', "_").as_str() {
        "single" => Ok(SessionMode::Single),
        "per_app" => Ok(SessionMode::PerApp),
        other => Err(format!("unknown session mode \"{other}\"; allowed values: single, per-app")),
    }
}

/// `craftcrew session mode <SESSION> single|per-app`.
pub fn set_mode(client: &Client, id: &str, mode: &str) -> Result<(), String> {
    let mode = parse_mode(mode)?;
    let s: SessionSummary = client.call("sessions.set_mode", &json!({"id": id, "mode": mode})).map_err(|e| e.to_string())?;
    match s.mode {
        SessionMode::Single => outln!("session {} \"{}\": one agent for every app from its next message on", s.id, s.title),
        SessionMode::PerApp => outln!(
            "session {} \"{}\": an agent per app from its next message on; name one app per message: `craftcrew session send --id {} --app <APP> \"…\"`",
            s.id,
            s.title,
            s.id
        ),
    }
    Ok(())
}

/// A narrator from the command line: `edge` / `elevenlabs` (with a voice and language), or
/// `default` (`None`: the settings').
pub fn narrator(provider: &str, voice: Option<String>, language: Option<String>) -> Result<Option<Narrator>, String> {
    let provider = provider.trim().to_ascii_lowercase();
    if provider == "default" {
        if voice.is_some() || language.is_some() {
            return Err("the default narrator takes its voice and language from the settings: leave out --voice and --language".into());
        }
        return Ok(None);
    }
    let provider: TtsProvider =
        provider.parse().map_err(|_| format!("unknown narrator \"{provider}\"; allowed values: edge, elevenlabs, default"))?;
    Ok(Some(Narrator { provider, voice, language }))
}

/// `craftcrew session narrator <SESSION> edge|elevenlabs|default [--voice] [--language]`.
pub fn set_narrator(client: &Client, id: &str, provider: &str, voice: Option<String>, language: Option<String>) -> Result<(), String> {
    let narrator = narrator(provider, voice, language)?;
    let s: SessionSummary = client.call("sessions.set_narrator", &json!({"id": id, "narrator": narrator})).map_err(|e| e.to_string())?;
    match &s.narrator {
        None => outln!("session {} \"{}\": the narrator of the settings from its next message on", s.id, s.title),
        Some(n) => {
            let mut what = n.provider.display_name().to_owned();
            if let Some(voice) = &n.voice {
                what.push_str(&format!(", voice {voice}"));
            }
            if let Some(language) = &n.language {
                what.push_str(&format!(", language {language}"));
            }
            outln!("session {} \"{}\": narrator {what} from its next message on", s.id, s.title);
        }
    }
    Ok(())
}

/// `craftcrew session agents <SESSION>`: each app's agent in a session with an agent per app.
pub fn agents(client: &Client, id: &str, json: bool) -> Result<(), String> {
    let info: SessionInfo = client.call("sessions.get", &json!({"id": id})).map_err(|e| e.to_string())?;
    let s = info.summary;
    if json {
        outln!("{}", serde_json::to_string_pretty(&s.agents).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if s.mode == SessionMode::Single {
        outln!("session {} \"{}\" has one agent for every app; `craftcrew session mode {} per-app` gives it an agent per app.", s.id, s.title, s.id);
        return Ok(());
    }
    if s.agents.is_empty() {
        outln!("No agent has worked in session {} yet: `craftcrew session send --id {} --app <APP> \"…\"`.", s.id, s.id);
        return Ok(());
    }
    outln!("{:<12} {:<7} {:>8} {:>8}  STATE", "APP", "AGENT", "MESSAGES", "CONTEXT");
    for a in &s.agents {
        let context = a.context_tokens.map_or_else(|| "—".to_owned(), short_tokens);
        let state = a.state.map_or("—", state_label);
        outln!("{:<12} {:<7} {:>8} {:>8}  {state}", a.app.display_name(), a.agent.as_str(), a.messages, context);
    }
    Ok(())
}

/// `950`, `46K`, `1.2M`.
fn short_tokens(n: u64) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..999_500 => format!("{}K", n.saturating_add(500) / 1_000),
        _ => {
            let tenths = n.saturating_add(50_000) / 100_000;
            if tenths.is_multiple_of(10) { format!("{}M", tenths / 10) } else { format!("{}.{}M", tenths / 10, tenths % 10) }
        }
    }
}

/// `craftcrew skills list`.
pub fn skills(client: &Client, json: bool) -> Result<(), String> {
    let skills: Vec<SkillInfo> = client.call("skills.list", &Value::Null).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&skills).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if skills.is_empty() {
        outln!("No skills.");
    }
    for s in &skills {
        let mark = if s.enabled { "on " } else { "off" };
        let from = if s.builtin { "built-in" } else { "yours" };
        outln!("{mark}  {:<22} {from:<9} {}", s.name, s.description);
    }
    outln!("Turn one off: `craftcrew config set skills.disabled <NAME>,<NAME>`; your own go in ~/.craftcrew/skills/<NAME>/SKILL.md.");
    // The user's folders that are not skills: named, with why, instead of silently missing.
    let problems: Vec<String> = client.call("skills.problems", &Value::Null).unwrap_or_default();
    for problem in &problems {
        eprintln!("⚠ not a skill: {problem}");
    }
    Ok(())
}

/// `craftcrew templates list [SEARCH]`: by category, each with its id, name and skills.
pub fn templates(client: &Client, search: &[String], json: bool) -> Result<(), String> {
    let all: Vec<TemplateInfo> = client.call("templates.list", &Value::Null).map_err(|e| e.to_string())?;
    let words: Vec<String> = search.iter().flat_map(|s| s.split_whitespace()).map(str::to_lowercase).collect();
    let shown: Vec<&TemplateInfo> = all
        .iter()
        .filter(|t| {
            let text = format!("{} {} {} {} {}", t.id, t.name, t.category, t.description, t.skills.join(" ")).to_lowercase();
            words.iter().all(|w| text.contains(w))
        })
        .collect();
    if json {
        outln!("{}", serde_json::to_string_pretty(&shown).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if shown.is_empty() {
        outln!("No templates{}.", if words.is_empty() { "" } else { " match" });
    }
    let mut category = None;
    for t in &shown {
        if category != Some(&t.category) {
            if category.is_some() {
                outln!();
            }
            outln!("{}", t.category);
            category = Some(&t.category);
        }
        let from = if t.builtin { "" } else { "  (yours)" };
        let tool = if t.generator { "  *" } else { "" };
        outln!("  {:<44} {}{from}{tool}", t.id, t.name);
    }
    if let Some(first) = shown.iter().find(|t| t.generator) {
        // The daemon says how things stand on this computer: pictures made here, or all of it the user's.
        outln!("\n* {}", first.generator_note.as_deref().unwrap_or(GENERATOR_NOTE));
    }
    outln!(
        "\nUse one: `craftcrew session send --template <ID> \"what you want\"`; see it: `craftcrew templates show <ID>`; yours go in ~/.craftcrew/templates/<ID>.md."
    );
    // The user's files that are not templates: named, with why, instead of silently missing.
    let problems: Vec<String> = client.call("templates.problems", &Value::Null).unwrap_or_default();
    for problem in &problems {
        eprintln!("⚠ not a template: {problem}");
    }
    Ok(())
}

/// Said of a template with prompts for an AI tool when the daemon does not say it itself
/// (`TemplateInfo.generator_note`).
const GENERATOR_NOTE: &str = "Needs your AI image, video or music tool: CraftCrew writes the prompts and builds the rest in the apps.";

/// `craftcrew templates show <ID>`.
pub fn template(client: &Client, id: &str, json: bool) -> Result<(), String> {
    let t: TemplateInfo = client.call("templates.get", &serde_json::json!({"id": id})).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&t).map_err(|e| e.to_string())?);
        return Ok(());
    }
    outln!("{} · {} ({})", t.name, t.category, t.id);
    if !t.description.is_empty() {
        outln!("{}", t.description);
    }
    if !t.skills.is_empty() {
        outln!("Skills: {}", t.skills.join(", "));
    }
    if t.plan_first {
        outln!("Made for work in phases: a message sent with it plans first (--no-plan: as one message).");
    }
    if t.generator {
        outln!("{}", t.generator_note.as_deref().unwrap_or(GENERATOR_NOTE));
    }
    if !t.fields.is_empty() {
        outln!("Fields the agent fills from your request: {}", t.fields.join(", "));
    }
    outln!("\n{}", t.body.unwrap_or_default());
    Ok(())
}

/// `craftcrew session send`: the message, then (unless `detach`) what is done with it, to its
/// answer: one agent's task, or a crew's plan, its steps and its answer. With Plan first (asked
/// for, or because the template is made for phases), the plan (or with `wait`, the work until it
/// stops at a decision or ends).
pub fn send(client: &Client, params: &Value, detach: bool, wait: bool) -> Result<(), String> {
    // Before the task exists, so nothing it reports is missed.
    let pushes = if detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let sent: SessionSent = client.call("sessions.send", params).map_err(|e| e.to_string())?;
    outln!("session {} \"{}\" · message {} · folder {}", sent.session.id, sent.session.title, sent.session.message_count, sent.session.workdir);
    for w in &sent.warnings {
        eprintln!("⚠ {w}");
    }
    let next = format!("Next message: `craftcrew session send --id {} \"…\"`.", sent.session.id);
    let Some(pushes) = pushes else {
        outln!("{} task {}", prefix(&sent.task), sent.task.id);
        outln!("{next}");
        return Ok(());
    };
    // Work in phases: the plan's task, then where the project stands.
    let planning = sent.task.phase.as_ref().is_some_and(|part| part.kind == PhasePartKind::Plan);
    if planning {
        follow(client, &pushes, std::slice::from_ref(&sent.task))?;
        // The plan is checked when its task ends: a moment later.
        let p = if wait { wait_project(client, &sent.session.id)? } else { settle(client, &sent.session.id)? };
        print_project(client, &sent.session.id, &p)?;
        return followed(&p);
    }
    // The message, to its answer: a crew's tasks come one after the other as its plan says.
    let answer = follow_message(client, &pushes, &sent)?;
    let p = prefix(&sent.task);
    let asks = match (&answer.text, &answer.error) {
        (Some(text), _) => crate::run::print_answer(&p, text),
        (None, Some(e)) => {
            outln!("{p} {e}");
            false
        }
        (None, None) => false,
    };
    outln!("{next}");
    if answer.state != TaskState::Done {
        return Err(exit::with(Exit::TaskFailed, format!("the message did not finish ({})", state_label(answer.state))));
    }
    // The agent asked instead of working: the work waits for the user's answer.
    if asks { Err(exit::waits()) } else { Ok(()) }
}

/// Follow every task of the message `sent` started until the message has answered (or failed, or
/// was cancelled): its first task, then each task the daemon adds to it.
fn follow_message(
    client: &Client,
    pushes: &std::sync::mpsc::Receiver<craftcrew_proto::ipc::Push>,
    sent: &SessionSent,
) -> Result<MessageAnswer, String> {
    let ask = || client.call::<_, MessageAnswer>("sessions.answer", &json!({"id": sent.session.id, "task": sent.task.id})).map_err(|e| e.to_string());
    let mut seen = vec![sent.task.id.clone()];
    crate::run::follow_with(client, pushes, std::slice::from_ref(&sent.task), false)?;
    loop {
        let answer = ask()?;
        let new: Vec<_> = answer.tasks.iter().filter(|t| !seen.contains(&t.id)).cloned().collect();
        if new.is_empty() {
            if !answer.open {
                return Ok(answer);
            }
            std::thread::sleep(Duration::from_millis(200));
            continue;
        }
        seen.extend(new.iter().map(|t| t.id.clone()));
        crate::run::follow_with(client, pushes, &new, false)?;
    }
}

/// `craftcrew session phases <SESSION> [--json]`.
pub fn phases(client: &Client, id: &str, as_json: bool) -> Result<(), String> {
    let p: Option<ProjectInfo> = client.call("phases.get", &json!({"session": id})).map_err(|e| e.to_string())?;
    if as_json {
        outln!("{}", serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?);
        return Ok(());
    }
    match p {
        Some(p) => print_project(client, id, &p),
        None => Err(format!("session {id} is not working in phases: `craftcrew session send --id {id} --plan-first \"…\"` starts it")),
    }
}

/// `plan` or a phase's number.
fn target(text: &str) -> Result<Value, String> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("plan") {
        return Ok(json!("plan"));
    }
    text.parse::<u32>().map(|n| json!(n)).map_err(|_| format!("\"{text}\" is not a target: plan, or a phase's number (1, 2, …)"))
}

/// `craftcrew session decide <SESSION> plan|<N> approve|improve|decline [--comment] [--wait]`.
pub fn decide(client: &Client, id: &str, on: &str, decision: &str, comment: Option<&str>, wait: bool) -> Result<(), String> {
    let target = target(on)?;
    let decision: PhaseDecision = decision.trim().to_ascii_lowercase().parse().map_err(|e: craftcrew_proto::ParseError| e.to_string())?;
    let comment = comment.map(str::trim).filter(|c| !c.is_empty());
    if decision == PhaseDecision::Improve && comment.is_none() {
        return Err("improve needs --comment: what should change".into());
    }
    let mut params = json!({"session": id, "target": target, "decision": decision});
    if let Some(c) = comment {
        params["comment"] = json!(c);
    }
    let p: ProjectInfo = client.call("phases.decide", &params).map_err(|e| e.to_string())?;
    let what = if target == json!("plan") { "the plan".to_owned() } else { format!("phase {target}") };
    outln!("{what}: {decision}");
    finish(client, id, p, wait)
}

/// `craftcrew session next <SESSION> [--wait]`.
pub fn next(client: &Client, id: &str, wait: bool) -> Result<(), String> {
    let p: ProjectInfo = client.call("phases.start_next", &json!({"session": id})).map_err(|e| e.to_string())?;
    if let Some(n) = p.current {
        outln!("phase {n} started");
    }
    finish(client, id, p, wait)
}

/// After a move: with `wait`, until the work stops at a decision or ends; the work as it stands.
fn finish(client: &Client, id: &str, p: ProjectInfo, wait: bool) -> Result<(), String> {
    if !wait {
        return print_project(client, id, &p);
    }
    let p = wait_project(client, id)?;
    print_project(client, id, &p)?;
    followed(&p)
}

/// How a command that followed the work in phases ends, for a script: 6 when the work stopped
/// for the user (the command has printed what waits), 5 when it failed or was cancelled.
fn followed(p: &ProjectInfo) -> Result<(), String> {
    match p.state {
        ProjectState::Failed => Err(exit::with(Exit::TaskFailed, "the work in phases failed")),
        ProjectState::Cancelled => Err(exit::with(Exit::TaskFailed, "the work in phases was cancelled")),
        ProjectState::PlanReview | ProjectState::PhaseReview => Err(exit::waits()),
        ProjectState::Planning if p.asking => Err(exit::waits()),
        ProjectState::Planning | ProjectState::Running | ProjectState::Done | ProjectState::Declined => Ok(()),
    }
}

/// `on` / `off`.
fn on_off(text: &str, flag: &str) -> Result<bool, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" => Ok(true),
        "off" | "false" | "no" => Ok(false),
        other => Err(format!("{flag} takes on or off, not \"{other}\"")),
    }
}

/// `craftcrew session auto <SESSION> [--accept on|off] [--next on|off]`.
pub fn auto(client: &Client, id: &str, accept: Option<&str>, next: Option<&str>) -> Result<(), String> {
    if accept.is_none() && next.is_none() {
        return Err("say what to change: --accept on|off and/or --next on|off".into());
    }
    let mut params = json!({"session": id});
    if let Some(a) = accept {
        params["auto_accept"] = json!(on_off(a, "--accept")?);
    }
    if let Some(n) = next {
        params["auto_next"] = json!(on_off(n, "--next")?);
    }
    let p: ProjectInfo = client.call("phases.set_auto", &params).map_err(|e| e.to_string())?;
    let word = |on: bool| if on { "on" } else { "off" };
    outln!("session {id}: auto-accept {}, auto-next {} (from the next decision on)", word(p.auto_accept), word(p.auto_next));
    Ok(())
}

/// `craftcrew session cancel-project <SESSION>`.
pub fn cancel_project(client: &Client, id: &str) -> Result<(), String> {
    let p: ProjectInfo = client.call("phases.cancel", &json!({"session": id})).map_err(|e| e.to_string())?;
    outln!("session {id}: the work in phases is {}; the session takes other messages again", p.state);
    Ok(())
}

/// How often the work is looked at while waiting.
const POLL: Duration = Duration::from_millis(400);

/// The work stops for the user: a decision waits, the plan asks, or it is over.
pub fn stopped(p: &ProjectInfo) -> bool {
    !matches!(p.state, ProjectState::Planning | ProjectState::Running) || p.asking
}

fn project_of(client: &Client, id: &str) -> Result<ProjectInfo, String> {
    let p: Option<ProjectInfo> = client.call("phases.get", &json!({"session": id})).map_err(|e| e.to_string())?;
    p.ok_or_else(|| format!("session {id} is not working in phases"))
}

/// The work until it stops ([`stopped`]), with a line for every phase that starts or ends.
fn wait_project(client: &Client, id: &str) -> Result<ProjectInfo, String> {
    let mut seen: Vec<(u32, PhaseState, u32)> = Vec::new();
    let mut said_state = None;
    loop {
        let p = project_of(client, id)?;
        if said_state != Some(p.state) {
            eprintln!("· {}", project_words(&p));
            said_state = Some(p.state);
        }
        for ph in &p.phases {
            let now = (ph.n, ph.state, ph.iteration);
            if ph.iteration > 0 && !seen.contains(&now) {
                if seen.iter().any(|(n, _, _)| *n == ph.n) || ph.state != PhaseState::Pending {
                    eprintln!("· phase {} {} (v{}): {}", ph.n, ph.id, ph.iteration, phase_words(ph));
                }
                seen.retain(|(n, _, _)| *n != ph.n);
                seen.push(now);
            }
        }
        if stopped(&p) {
            return Ok(p);
        }
        std::thread::sleep(POLL);
    }
}

/// A moment for the plan's check to land after its task ended.
fn settle(client: &Client, id: &str) -> Result<ProjectInfo, String> {
    let started = Instant::now();
    loop {
        let p = project_of(client, id)?;
        if p.state != ProjectState::Planning || p.asking || started.elapsed() > Duration::from_secs(10) {
            return Ok(p);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn phase_words(ph: &PhaseInfo) -> &'static str {
    match ph.state {
        PhaseState::Pending => "pending",
        PhaseState::Running => "running",
        PhaseState::Review => "waits for your decision",
        PhaseState::Approved if ph.auto_approved => "approved automatically",
        PhaseState::Approved => "approved",
        PhaseState::Declined => "declined",
        PhaseState::Failed => "failed",
        PhaseState::Stale => "stale: runs again",
    }
}

fn project_words(p: &ProjectInfo) -> String {
    match p.state {
        ProjectState::Planning if p.asking => "the plan has questions for you: answer with `craftcrew session send --id <SESSION> \"…\"`".into(),
        ProjectState::Planning => "writing the plan".into(),
        ProjectState::PlanReview => "the plan waits for your decision".into(),
        ProjectState::Running => format!("phase {} is working", p.current.unwrap_or(0)),
        ProjectState::PhaseReview => {
            match (p.phases.iter().find(|ph| matches!(ph.state, PhaseState::Review | PhaseState::Failed | PhaseState::Declined)), p.next) {
                (Some(ph), _) => format!("phase {} waits for your decision", ph.n),
                (None, Some(n)) => format!("phase {n} is ready to start"),
                _ => "it waits for you".into(),
            }
        }
        ProjectState::Done => "done".into(),
        ProjectState::Declined => "the plan was declined".into(),
        ProjectState::Cancelled => "cancelled".into(),
        ProjectState::Failed => "failed".into(),
    }
}

/// The session's folder (for the reports' paths).
fn workdir(client: &Client, id: &str) -> Option<String> {
    let list: Vec<SessionSummary> = client.call("sessions.list", &Value::Null).ok()?;
    list.into_iter().find(|s| s.id == id).map(|s| s.workdir)
}

/// The work in phases as text: its state, why it stopped, the plan, every phase, the latest report
/// (its files and previews as full paths) and what to do next.
fn print_project(client: &Client, id: &str, p: &ProjectInfo) -> Result<(), String> {
    outln!("Work in phases · {} · plan v{} · auto-accept {}, auto-next {}", project_words(p), p.plan_version, on(p.auto_accept), on(p.auto_next));
    if let Some(reason) = &p.stopped_reason {
        outln!("Stopped: {reason}");
    }
    if let Some(error) = &p.error {
        outln!("Error: {error}");
    }
    if let Some(plan) = &p.plan {
        outln!();
        out!("{}", plain_text_plan(plan));
    }
    if !p.phases.is_empty() {
        outln!("\nPhases:");
        for ph in &p.phases {
            let run = if ph.iteration > 0 { format!(" (v{})", ph.iteration) } else { String::new() };
            outln!("  {}. {:<14} {}{run}", ph.n, ph.id, phase_words(ph));
        }
    }
    // The latest report: the phase that waits, else the one that changed last.
    let latest = p
        .phases
        .iter()
        .find(|ph| ph.report.is_some() && matches!(ph.state, PhaseState::Review | PhaseState::Failed | PhaseState::Declined))
        .or_else(|| p.phases.iter().filter(|ph| ph.report.is_some()).max_by_key(|ph| ph.updated_at));
    if let Some(ph) = latest
        && let Some(report) = &ph.report
    {
        let folder = workdir(client, id).unwrap_or_default();
        let full = |list: &[String]| -> Vec<String> {
            list.iter().map(|f| if folder.is_empty() { f.clone() } else { std::path::Path::new(&folder).join(f).display().to_string() }).collect()
        };
        let shown = PhaseReport { files: full(&report.files), previews: full(&report.previews), ..report.clone() };
        outln!("\nPhase {} ({}) v{} — {}:", ph.n, ph.id, ph.iteration, phase_words(ph));
        out!("{}", plain_text_report(&shown));
        if let Some(file) = &ph.report_file {
            outln!("Report: {}", if folder.is_empty() { file.clone() } else { std::path::Path::new(&folder).join(file).display().to_string() });
        }
    }
    outln!();
    match (p.state, p.phases.iter().find(|ph| matches!(ph.state, PhaseState::Review | PhaseState::Failed | PhaseState::Declined)), p.next) {
        (ProjectState::PlanReview, _, _) => outln!("Next: `craftcrew session decide {id} plan approve|improve|decline [--comment \"…\"]`"),
        (ProjectState::PhaseReview, Some(ph), _) => {
            outln!("Next: `craftcrew session decide {id} {} approve|improve|decline [--comment \"…\"]`", ph.n);
        }
        (ProjectState::PhaseReview, None, Some(_)) => outln!("Next: `craftcrew session next {id}`"),
        (ProjectState::Done, _, _) if p.auto_approved_count > 0 => outln!(
            "{} phases, {} approved automatically — review them: `craftcrew session decide {id} <N> approve|improve|decline`",
            p.phases.len(),
            p.auto_approved_count
        ),
        (ProjectState::Running | ProjectState::Planning, _, _) => outln!("Follow it: `craftcrew session phases {id}`"),
        _ => {}
    }
    Ok(())
}

fn on(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}
