//! `craftcrew session list | send | mode | agents`: sessions from the terminal, through the daemon
//! (`sessions.list`, `sessions.send`, `sessions.set_mode`, `sessions.get`). A message is followed
//! live like `craftcrew run`.
//! `craftcrew skills list` (`skills.list`).

use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SessionInfo, SessionSent, SessionSummary, SkillInfo};
use craftcrew_proto::{Narrator, SessionMode, TtsProvider};
use serde_json::{Value, json};

use crate::run::{follow, prefix, state_label};

/// `craftcrew session list`.
pub fn list(client: &Client, json: bool) -> Result<(), String> {
    let sessions: Vec<SessionSummary> = client.call("sessions.list", &Value::Null).map_err(|e| e.to_string())?;
    if json {
        println!("{}", serde_json::to_string_pretty(&sessions).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if sessions.is_empty() {
        println!("No sessions yet: `craftcrew session send \"<PROMPT>\"` starts one.");
    }
    for s in &sessions {
        let state = s.state.map_or("empty", state_label);
        println!("{}  {:<40}  {} messages, {state}  {}", s.id, s.title, s.message_count, s.workdir);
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
        SessionMode::Single => println!("session {} \"{}\": one agent for every app from its next message on", s.id, s.title),
        SessionMode::PerApp => println!(
            "session {} \"{}\": an agent per app from its next message on; name one app per message: `craftcrew session send --id {} --app <APP> \"…\"`",
            s.id, s.title, s.id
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
        None => println!("session {} \"{}\": the narrator of the settings from its next message on", s.id, s.title),
        Some(n) => {
            let mut what = n.provider.display_name().to_owned();
            if let Some(voice) = &n.voice {
                what.push_str(&format!(", voice {voice}"));
            }
            if let Some(language) = &n.language {
                what.push_str(&format!(", language {language}"));
            }
            println!("session {} \"{}\": narrator {what} from its next message on", s.id, s.title);
        }
    }
    Ok(())
}

/// `craftcrew session agents <SESSION>`: each app's agent in a session with an agent per app.
pub fn agents(client: &Client, id: &str, json: bool) -> Result<(), String> {
    let info: SessionInfo = client.call("sessions.get", &json!({"id": id})).map_err(|e| e.to_string())?;
    let s = info.summary;
    if json {
        println!("{}", serde_json::to_string_pretty(&s.agents).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if s.mode == SessionMode::Single {
        println!(
            "session {} \"{}\" has one agent for every app; `craftcrew session mode {} per-app` gives it an agent per app.",
            s.id, s.title, s.id
        );
        return Ok(());
    }
    if s.agents.is_empty() {
        println!("No agent has worked in session {} yet: `craftcrew session send --id {} --app <APP> \"…\"`.", s.id, s.id);
        return Ok(());
    }
    println!("{:<12} {:<7} {:>8} {:>8}  STATE", "APP", "AGENT", "MESSAGES", "CONTEXT");
    for a in &s.agents {
        let context = a.context_tokens.map_or_else(|| "—".to_owned(), short_tokens);
        let state = a.state.map_or("—", state_label);
        println!("{:<12} {:<7} {:>8} {:>8}  {state}", a.app.display_name(), a.agent.as_str(), a.messages, context);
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
        println!("{}", serde_json::to_string_pretty(&skills).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if skills.is_empty() {
        println!("No skills.");
    }
    for s in &skills {
        let mark = if s.enabled { "on " } else { "off" };
        let from = if s.builtin { "built-in" } else { "yours" };
        println!("{mark}  {:<22} {from:<9} {}", s.name, s.description);
    }
    println!("Turn one off: `craftcrew config set skills.disabled <NAME>,<NAME>`; your own go in ~/.craftcrew/skills/<NAME>/SKILL.md.");
    Ok(())
}

/// `craftcrew session send`: the message, then (unless `detach`) what the agent does.
pub fn send(client: &Client, params: &Value, detach: bool) -> Result<(), String> {
    // Before the task exists, so nothing it reports is missed.
    let pushes = if detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let sent: SessionSent = client.call("sessions.send", params).map_err(|e| e.to_string())?;
    println!("session {} \"{}\" · message {} · folder {}", sent.session.id, sent.session.title, sent.session.message_count, sent.session.workdir);
    for w in &sent.warnings {
        eprintln!("⚠ {w}");
    }
    match pushes {
        None => {
            println!("{} task {}", prefix(&sent.task), sent.task.id);
            println!("Next message: `craftcrew session send --id {} \"…\"`.", sent.session.id);
            Ok(())
        }
        Some(pushes) => {
            follow(client, &pushes, std::slice::from_ref(&sent.task))?;
            println!("Next message: `craftcrew session send --id {} \"…\"`.", sent.session.id);
            Ok(())
        }
    }
}
