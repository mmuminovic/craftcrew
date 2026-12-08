//! `craftcrew history prune`: remove what CraftCrew keeps of its own past beyond a number of days
//! (the daemon does it: `history.prune`), or say what would go.

use std::time::Duration;

use craftcrew_ipc::Client;
use craftcrew_proto::history::{PruneReport, PruneRequest};

/// A long history takes a while to remove, and the database is written again once.
const TIMEOUT: Duration = Duration::from_secs(900);

pub fn prune(client: Client, older_than_days: u32, dry_run: bool, json: bool) -> Result<(), String> {
    let report: PruneReport =
        client.with_timeout(TIMEOUT).call("history.prune", &PruneRequest { older_than_days, dry_run }).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
    } else {
        out!("{}", describe(&report, older_than_days));
    }
    Ok(())
}

/// A size for people: `512 B`, `3.4 KB`, `78.9 MB`.
fn size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1000.0;
    let mut unit = 0;
    while value >= 999.95 && unit + 1 < UNITS.len() {
        value /= 1000.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS.get(unit).copied().unwrap_or("TB"))
}

/// What went, or what would go, in words.
pub fn describe(r: &PruneReport, days: u32) -> String {
    let day = if days == 1 { "1 day".to_owned() } else { format!("{days} days") };
    let before = r.events_before.or(r.tasks_before).map(craftcrew_core::time::utc_minute).unwrap_or_default();
    let kept = format!(
        "Kept whatever its age: the audit, every task's prompt, answer and files, and the steps of {}.\n",
        match r.kept_tasks {
            0 => "each session's last message".to_owned(),
            1 => "1 task (a session's last message, or one that has not ended)".to_owned(),
            n => format!("{n} tasks (each session's last message, and what has not ended)"),
        }
    );
    if r.is_empty() {
        return format!("Nothing is older than {day} (before {before}): there is nothing to remove.\n{kept}");
    }
    let mut out = if r.dry_run {
        format!("Older than {day} (before {before}), this would be removed:\n")
    } else {
        format!("Removed what was older than {day} (before {before}):\n")
    };
    let rows = [
        (r.events, "steps of tasks (events)", if r.dry_run { size(r.event_bytes) } else { String::new() }),
        (r.app_commands, "app commands (tasks of one command, with their steps)", String::new()),
        (r.prompt_files, "prompt files of ended tasks", size(r.prompt_bytes)),
        (r.capabilities, "command lists of old app versions", String::new()),
    ];
    let width = rows.iter().map(|(n, ..)| n.to_string().len()).max().unwrap_or(1);
    for (count, what, bytes) in rows {
        if count > 0 {
            let bytes = if bytes.is_empty() { String::new() } else { format!(", {bytes}") };
            out.push_str(&format!("  {count:>width$}  {what}{bytes}\n"));
        }
    }
    out.push_str(&kept);
    match (r.dry_run, r.db_bytes_after) {
        (true, _) => out.push_str(&format!(
            "Nothing was removed: this was a dry run. The database is {} now; run it without --dry-run to remove them.\n",
            size(r.db_bytes_before)
        )),
        (false, Some(after)) => out.push_str(&format!("The database went from {} to {}.\n", size(r.db_bytes_before), size(after))),
        (false, None) => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dry_run_says_what_would_go_and_a_run_what_went() {
        let dry = PruneReport {
            dry_run: true,
            events_before: Some(1_796_000_000_000),
            tasks_before: Some(1_796_000_000_000),
            events: 120_340,
            event_bytes: 78_900_000,
            app_commands: 1204,
            prompt_files: 2301,
            prompt_bytes: 19_800_000,
            capabilities: 0,
            kept_tasks: 14,
            db_bytes_before: 131_000_000,
            db_bytes_after: None,
        };
        assert_eq!(
            describe(&dry, 30),
            "Older than 30 days (before 2026-11-30 00:53 UTC), this would be removed:\n\
             \x20 120340  steps of tasks (events), 78.9 MB\n\
             \x20   1204  app commands (tasks of one command, with their steps)\n\
             \x20   2301  prompt files of ended tasks, 19.8 MB\n\
             Kept whatever its age: the audit, every task's prompt, answer and files, and the steps of 14 tasks (each session's last message, and what has not ended).\n\
             Nothing was removed: this was a dry run. The database is 131.0 MB now; run it without --dry-run to remove them.\n"
        );
        let done = PruneReport { dry_run: false, db_bytes_after: Some(48_200_000), capabilities: 3, ..dry.clone() };
        let text = describe(&done, 30);
        assert!(
            text.starts_with("Removed what was older than 30 days (before 2026-11-30 00:53 UTC):\n  120340  steps of tasks (events)\n"),
            "{text}"
        );
        assert!(text.contains("       3  command lists of old app versions\n"), "{text}");
        assert!(text.ends_with("The database went from 131.0 MB to 48.2 MB.\n"), "{text}");
        let nothing = PruneReport { dry_run: true, events_before: Some(0), kept_tasks: 0, ..PruneReport::default() };
        assert_eq!(
            describe(&nothing, 1),
            "Nothing is older than 1 day (before 1970-01-01 00:00 UTC): there is nothing to remove.\n\
             Kept whatever its age: the audit, every task's prompt, answer and files, and the steps of each session's last message.\n"
        );
        assert_eq!(
            [size(0), size(999), size(1000), size(1_250_000), size(999_960_000), size(5_000_000_000_000_000)],
            ["0 B", "999 B", "1.0 KB", "1.2 MB", "1.0 GB", "5000.0 TB"]
        );
    }
}
