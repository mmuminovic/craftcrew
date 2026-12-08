//! Answering approvals from the terminal: `craftcrew approvals --watch` now, and `craftcrew run` (which
//! calls [`watch`] for its own tasks).
//!
//! In a terminal every waiting request is asked directly:
//! "PhotoCraft wants to: close the document without saving (`file.close`). Allow? [y/n/a]" — `y`
//! allows it, `n` refuses it, `a` allows it and the same action in the same app for the rest of
//! the task. Without a terminal the requests are only shown, with the `craftcrew approve` to answer them.

use std::io::{BufRead, IsTerminal, Write as _};

use craftcrew_ipc::Client;
use craftcrew_proto::ApprovalDecision;
use craftcrew_proto::ipc::{ApprovalInfo, ApprovalRequest, Push};
use serde_json::json;

/// The question for one request.
pub fn question(a: &ApprovalInfo) -> String {
    let what = a.reason.clone().unwrap_or_else(|| format!("`{}`", a.action));
    format!("{} wants to: {what}. Allow? [y/n/a]", a.subject.label())
}

/// `y`/`yes` allow, `n`/`no` refuse, `a`/`always` allow for the rest of the task.
pub fn parse_answer(text: &str) -> Option<ApprovalDecision> {
    match text.trim().to_lowercase().as_str() {
        "y" | "yes" => Some(ApprovalDecision::Approved),
        "n" | "no" => Some(ApprovalDecision::Denied),
        "a" | "always" => Some(ApprovalDecision::Always),
        _ => None,
    }
}

/// The word for a decision.
pub fn decision_label(d: ApprovalDecision) -> &'static str {
    match d {
        ApprovalDecision::Approved => "allowed",
        ApprovalDecision::Denied => "denied",
        ApprovalDecision::Always => "allowed for the rest of the task",
        ApprovalDecision::TimedOut => "denied (timed out)",
    }
}

fn from_request(r: ApprovalRequest) -> ApprovalInfo {
    ApprovalInfo {
        id: r.id,
        task_id: r.task_id,
        subject: r.subject,
        action: r.action,
        params: r.params,
        reason: r.reason,
        created_at: r.created_at,
        decision: None,
        decided_at: None,
    }
}

/// `approvals.decide`.
pub fn decide(client: &Client, id: i64, decision: ApprovalDecision) -> Result<ApprovalInfo, String> {
    client.call("approvals.decide", &json!({"id": id, "decision": decision})).map_err(|e| e.to_string())
}

/// Ask about one request in the terminal; `false` when stdin closed.
fn ask(client: &Client, a: &ApprovalInfo, input: &mut impl BufRead) -> bool {
    loop {
        out!("#{} {} ", a.id, question(a));
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) | Err(_) => return false,
            Ok(_) => {}
        }
        let Some(decision) = parse_answer(&line) else {
            outln!("Answer y (allow), n (deny) or a (always for this task).");
            continue;
        };
        match decide(client, a.id, decision) {
            Ok(done) => outln!("#{}: {}", done.id, done.decision.map_or("?", decision_label)),
            Err(e) => outln!("#{}: {e}", a.id),
        }
        return true;
    }
}

/// Answer the waiting requests (of `tasks` only, if given), and new ones as they come, until
/// stdin closes or the daemon goes away.
pub fn watch(client: &Client, tasks: Option<&[String]>) -> Result<(), String> {
    let pushes = client.subscribe().map_err(|e| e.to_string())?;
    let interactive = std::io::stdin().is_terminal();
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mine = |a: &ApprovalInfo| tasks.is_none_or(|t| t.contains(&a.task_id));
    let waiting: Vec<ApprovalInfo> = client.call("approvals.list", &json!({})).map_err(|e| e.to_string())?;
    let mut handle = |a: ApprovalInfo| -> bool {
        if !mine(&a) || a.decision.is_some() {
            return true;
        }
        if interactive {
            ask(client, &a, &mut input)
        } else {
            outln!("#{} waiting for approval — {} (`craftcrew approve {}`, `--deny` or `--always`)", a.id, question(&a), a.id);
            true
        }
    };
    for a in waiting {
        if !handle(a) {
            return Ok(());
        }
    }
    if !interactive {
        outln!("Waiting for new approval requests (Ctrl-C to stop)…");
    }
    for push in pushes {
        if let Push::Approval(request) = push
            && !handle(from_request(request))
        {
            return Ok(());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::CraftApp;

    use super::*;

    #[test]
    fn the_question() {
        let a = ApprovalInfo {
            id: 3,
            task_id: "abc123".into(),
            subject: CraftApp::PhotoCraft.into(),
            action: "file.close".into(),
            params: json!({}),
            reason: Some("close the document without saving (`file.close`)".into()),
            created_at: 0,
            decision: None,
            decided_at: None,
        };
        assert_eq!(question(&a), "PhotoCraft wants to: close the document without saving (`file.close`). Allow? [y/n/a]");
    }

    #[test]
    fn answers() {
        assert_eq!(parse_answer("y\n"), Some(ApprovalDecision::Approved));
        assert_eq!(parse_answer(" YES "), Some(ApprovalDecision::Approved));
        assert_eq!(parse_answer("n"), Some(ApprovalDecision::Denied));
        assert_eq!(parse_answer("a"), Some(ApprovalDecision::Always));
        assert_eq!(parse_answer("always"), Some(ApprovalDecision::Always));
        assert_eq!(parse_answer(""), None);
        assert_eq!(parse_answer("maybe"), None);
    }
}
