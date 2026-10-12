//! `ork transfer` and `ork razmena clean`.
//!
//! `ork transfer <OD> <DO> --format <F> --as place|open` starts the daemon's transfer and shows it
//! like `ork run` does: without AI it is one `transfer` task; with `--with-agent`, or when an app
//! cannot do a step without AI, an agent task („jedan agent za sve“) does it. A transfer that
//! finds that out only while running ends `neuspeh` and its agent task (`parent`) is followed
//! next.
//!
//! `ork razmena clean --older-than <dani>` lists the old files in `~/Orkestar/razmena/` and
//! deletes them after a confirmation (`--yes` in scripts).

use orkestar_ipc::Client;
use orkestar_proto::ipc::{ExchangeCleaned, TaskSummary, TransferRequest, TransferStarted};
use orkestar_proto::{AgentKind, CraftApp, TaskKind, TransferAs};
use serde_json::json;

/// What `ork transfer` was asked.
#[derive(Debug, Clone)]
pub struct TransferArgs {
    pub from: CraftApp,
    pub to: CraftApp,
    pub format: String,
    pub as_: TransferAs,
    pub name: Option<String>,
    pub with_agent: bool,
    pub agent: Option<AgentKind>,
    pub permission: Option<orkestar_proto::PermissionMode>,
    pub detach: bool,
}

pub fn transfer(client: &Client, a: TransferArgs) -> Result<(), String> {
    // Before the task exists, so nothing it reports is missed.
    let pushes = if a.detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let req = TransferRequest {
        from: Some(a.from),
        file: None,
        to: a.to,
        format: a.format,
        as_: a.as_,
        name: a.name,
        with_agent: a.with_agent,
        agent: a.agent,
        permission: a.permission,
    };
    let started: TransferStarted = client.call("transfer", &req).map_err(|e| e.to_string())?;
    if let Some(why) = &started.agent_reason {
        outln!("Prenos radi agent: {why}.");
    }
    if let Some(line) = orkestar_core::permissions::danger_line(usize::from(started.task.permission.is_dangerous())) {
        outln!("{line}");
    }
    if a.detach {
        outln!("zadatak {} ({})", started.task.id, started.task.kind);
        outln!("Prati: `ork show {}`; odobrenja: `ork approvals`.", started.task.id);
        return Ok(());
    }
    let pushes = pushes.ok_or("nema push veze")?;
    let followed = crate::run::follow(client, &pushes, std::slice::from_ref(&started.task));
    if followed.is_ok() || started.task.kind != TaskKind::Transfer {
        return followed;
    }
    // Not possible without AI after all: its agent task goes on.
    let next: Vec<TaskSummary> = client.call("tasks.list", &json!({"parent": started.task.id})).map_err(|e| e.to_string())?;
    match next.into_iter().find(|t| t.kind == TaskKind::Agent) {
        Some(agent) => {
            outln!("Prenos nastavlja agent ({}).", agent.id);
            crate::run::follow(client, &pushes, &[agent])
        }
        None => followed,
    }
}

/// `1,2 MB`, `830 B`.
fn size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    let text = if b < KB {
        format!("{bytes} B")
    } else if b < KB * KB {
        format!("{:.1} KB", b / KB)
    } else if b < KB * KB * KB {
        format!("{:.1} MB", b / KB / KB)
    } else {
        format!("{:.1} GB", b / KB / KB / KB)
    };
    text.replace('.', ",")
}

pub fn clean(client: &Client, older_than_days: u32, yes: bool, json_out: bool) -> Result<(), String> {
    let ask = |dry_run: bool| -> Result<ExchangeCleaned, String> {
        client.call("razmena.clean", &json!({"older_than_days": older_than_days, "dry_run": dry_run})).map_err(|e| e.to_string())
    };
    let found = ask(true)?;
    if found.files.is_empty() {
        if json_out {
            outln!("{}", serde_json::to_string_pretty(&found).map_err(|e| e.to_string())?);
        } else {
            outln!("U {} nema fajlova starijih od {older_than_days} dana.", found.dir);
        }
        return Ok(());
    }
    if !json_out {
        for f in &found.files {
            outln!("  {f}");
        }
        outln!("{} fajlova ({}) starijih od {older_than_days} dana u {}.", found.files.len(), size(found.bytes), found.dir);
    }
    if !yes && !crate::confirm("Obrisati ih?")? {
        outln!("Ništa nije obrisano.");
        return Ok(());
    }
    let done = ask(false)?;
    if json_out {
        outln!("{}", serde_json::to_string_pretty(&done).map_err(|e| e.to_string())?);
    } else {
        outln!("Obrisano: {} fajlova ({}).", done.files.len(), size(done.bytes));
    }
    Ok(())
}

/// `--older-than 7`, `7d`, `7 dana`.
pub fn parse_days(text: &str) -> Result<u32, String> {
    let t = text.trim().to_lowercase();
    let digits = t.trim_end_matches(|c: char| !c.is_ascii_digit()).trim();
    let rest = t.get(digits.len()..).unwrap_or_default().trim();
    if !matches!(rest, "" | "d" | "dan" | "dana") {
        return Err(format!("„{text}“ nije broj dana (npr. 7)"));
    }
    digits.parse().map_err(|_| format!("„{text}“ nije broj dana (npr. 7)"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_sizes() {
        assert_eq!(parse_days("7"), Ok(7));
        assert_eq!(parse_days("30d"), Ok(30));
        assert_eq!(parse_days("2 dana"), Ok(2));
        assert_eq!(parse_days("0"), Ok(0));
        assert!(parse_days("nedelja").is_err());
        assert!(parse_days("-1").is_err());
        assert_eq!((size(830), size(1_300_000)), ("830 B".to_owned(), "1,2 MB".to_owned()));
    }
}
