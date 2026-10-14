//! `craftcrew session list | send`: sessions from the terminal, through the daemon
//! (`sessions.list`, `sessions.send`). A message is followed live like `craftcrew run`.

use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SessionSent, SessionSummary};
use serde_json::Value;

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

/// `craftcrew session send`: the message, then (unless `detach`) what the agent does.
pub fn send(client: &Client, params: &Value, detach: bool) -> Result<(), String> {
    // Before the task exists, so nothing it reports is missed.
    let pushes = if detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let sent: SessionSent = client.call("sessions.send", params).map_err(|e| e.to_string())?;
    println!("session {} \"{}\" · message {} · folder {}", sent.session.id, sent.session.title, sent.session.message_count, sent.session.workdir);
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
