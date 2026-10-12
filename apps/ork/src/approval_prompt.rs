//! Answering approvals from the terminal: `ork approvals --watch` now, and `ork run` (which
//! calls [`watch`] for its own tasks).
//!
//! In a terminal every waiting request is asked directly:
//! „PhotoCraft želi: zatvori dokument bez čuvanja (`file.close`). Dozvoli? [d/n/u]“ — `d` allows
//! it, `n` refuses it, `u` allows it and the same action in the same app for the rest of the
//! task. Without a terminal the requests are only shown, with the `ork approve` to answer them.

use std::io::{BufRead, IsTerminal, Write as _};

use orkestar_ipc::Client;
use orkestar_proto::ApprovalDecision;
use orkestar_proto::ipc::{ApprovalInfo, ApprovalRequest, Push};
use serde_json::json;

/// The question for one request.
pub fn question(a: &ApprovalInfo) -> String {
    let what = a.reason.clone().unwrap_or_else(|| format!("`{}`", a.action));
    format!("{} želi: {what}. Dozvoli? [d/n/u]", a.app.display_name())
}

/// `d`/`da` allow, `n`/`ne` refuse, `u`/`uvek` allow for the rest of the task.
pub fn parse_answer(text: &str) -> Option<ApprovalDecision> {
    match text.trim().to_lowercase().as_str() {
        "d" | "da" | "y" | "yes" => Some(ApprovalDecision::Approved),
        "n" | "ne" | "no" => Some(ApprovalDecision::Denied),
        "u" | "uvek" | "a" | "always" => Some(ApprovalDecision::Always),
        _ => None,
    }
}

/// The Serbian word for a decision.
pub fn decision_label(d: ApprovalDecision) -> &'static str {
    match d {
        ApprovalDecision::Approved => "dozvoljeno",
        ApprovalDecision::Denied => "odbijeno",
        ApprovalDecision::Always => "dozvoljeno do kraja zadatka",
        ApprovalDecision::TimedOut => "odbijeno (isteklo vreme)",
    }
}

fn from_request(r: ApprovalRequest) -> ApprovalInfo {
    ApprovalInfo {
        id: r.id,
        task_id: r.task_id,
        app: r.app,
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
        print!("#{} {} ", a.id, question(a));
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) | Err(_) => return false,
            Ok(_) => {}
        }
        let Some(decision) = parse_answer(&line) else {
            println!("Odgovori sa d (dozvoli), n (odbij) ili u (uvek za ovaj zadatak).");
            continue;
        };
        match decide(client, a.id, decision) {
            Ok(done) => println!("#{}: {}", done.id, done.decision.map_or("?", decision_label)),
            Err(e) => println!("#{}: {e}", a.id),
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
            println!("#{} čeka odobrenje — {} (`ork approve {}`, `--deny` ili `--always`)", a.id, question(&a), a.id);
            true
        }
    };
    for a in waiting {
        if !handle(a) {
            return Ok(());
        }
    }
    if !interactive {
        println!("Čekam nove zahteve za odobrenje (Ctrl-C za kraj)…");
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
    use orkestar_proto::CraftApp;

    use super::*;

    #[test]
    fn the_question() {
        let a = ApprovalInfo {
            id: 3,
            task_id: "abc123".into(),
            app: CraftApp::PhotoCraft,
            action: "file.close".into(),
            params: json!({}),
            reason: Some("zatvori dokument bez čuvanja (`file.close`)".into()),
            created_at: 0,
            decision: None,
            decided_at: None,
        };
        assert_eq!(question(&a), "PhotoCraft želi: zatvori dokument bez čuvanja (`file.close`). Dozvoli? [d/n/u]");
    }

    #[test]
    fn answers() {
        assert_eq!(parse_answer("d\n"), Some(ApprovalDecision::Approved));
        assert_eq!(parse_answer(" DA "), Some(ApprovalDecision::Approved));
        assert_eq!(parse_answer("n"), Some(ApprovalDecision::Denied));
        assert_eq!(parse_answer("u"), Some(ApprovalDecision::Always));
        assert_eq!(parse_answer("uvek"), Some(ApprovalDecision::Always));
        assert_eq!(parse_answer(""), None);
        assert_eq!(parse_answer("možda"), None);
    }
}
