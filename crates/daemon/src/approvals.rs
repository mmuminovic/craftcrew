//! Approvals of risky actions: the hub asks and waits, the user answers (`craftcrew run` in a terminal,
//! `craftcrew approve`, later the desktop app).
//!
//! - [`ask`]: an earlier "always for this task" for the same kind of action of the same subject
//!   (an app, or a hub tool that works without one: `media_run`, `narrate`, …) answers at once. Otherwise the request is stored (or the same one still waiting is reused),
//!   pushed to every client (`Push::Approval`) and recorded as the task's `ApprovalNeeded`
//!   event; the task is `WaitingApproval` until the answer, or until `approval_timeout_s`, when
//!   it is refused (`timed_out`).
//! - [`decide`]: `approvals.decide`; wakes the waiting call. "Allow always for this command"
//!   (`always_command`) also reviews the request's waiting commands as edits (`crate::reviews`).
//! - Every decision (the user's, a timeout, a reused "always") is written to the audit log.
//! - Only a task that works waits: an ended task is refused at once, a task that ends has its
//!   waiting requests refused ([`deny_for_ended`]), and so have, when the daemon starts, the
//!   requests of whatever it stopped under ([`deny_unowned`]). The task's state goes to
//!   `WaitingApproval` only from `Running`, and back only from `WaitingApproval`: one cancelled
//!   meanwhile stays cancelled.

use std::sync::PoisonError;
use std::time::{Duration, Instant};

use craftcrew_core::config::load_config;
use craftcrew_core::hub::ApprovalAsk;
use craftcrew_core::repo::{
    Approval, NewApproval, decide_approval, get_approval, get_task, insert_approval, insert_audit, list_approvals, move_task_state, pending_approvals,
};
use craftcrew_proto::ipc::{ApprovalInfo, ApprovalRequest, Push};
use craftcrew_proto::subject::Subject;
use craftcrew_proto::{AgentEvent, ApprovalDecision, TaskState};
use serde_json::json;

use crate::Daemon;

/// The audit action of every approval decision.
pub const AUDIT_ACTION: &str = "approval";

pub fn info(a: Approval) -> ApprovalInfo {
    ApprovalInfo {
        id: a.id,
        task_id: a.task_id,
        subject: a.subject,
        action: a.action,
        params: a.params,
        reason: a.reason,
        created_at: a.created_at,
        decision: a.decision,
        decided_at: a.decided_at,
    }
}

fn audit(d: &Daemon, a: &Approval, decision: ApprovalDecision, by: &str) {
    // The subject under its own key, as on the wire: `app`, or `tool` for a hub tool.
    let mut details = json!({"id": a.id, "action": a.action, "params": a.params, "reason": a.reason, "decision": decision, "by": by});
    subject_into(&mut details, &a.subject);
    write_audit(d, a, &details);
}

/// The request's subject in an audit row, under its own key: `app`, or `tool` for a hub tool.
fn subject_into(details: &mut serde_json::Value, subject: &Subject) {
    match subject {
        Subject::App(app) => details["app"] = json!(app),
        Subject::Tool(tool) => details["tool"] = json!(tool),
    }
}

fn write_audit(d: &Daemon, a: &Approval, details: &serde_json::Value) {
    if let Err(e) = d.db.with(|c| insert_audit(c, AUDIT_ACTION, Some(&a.task_id), details)) {
        log::warn!("approval audit #{}: {e}", a.id);
    }
}

/// Ask and wait. `Err` only when the request could not be made at all.
pub fn ask(d: &Daemon, task_id: &str, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
    // Nothing more is done for a task that ended (its agent may still be stopping).
    if let Some(state) = ended(d, task_id) {
        return Err(format!("task {task_id} has ended ({state}): nothing more is done for it, and nobody is asked."));
    }
    let mine = d.db.with(|c| list_approvals(c, task_id)).map_err(|e| e.to_string())?;
    if let Some(always) = mine.iter().find(|a| a.decision == Some(ApprovalDecision::Always) && a.subject == ask.subject && a.action == ask.action) {
        log::info!("approval #{}: \"always for this task\" also covers {} {}", always.id, ask.subject, ask.action);
        audit(d, always, ApprovalDecision::Always, "earlier \"always for this task\"");
        return Ok((always.id, ApprovalDecision::Always));
    }
    let approval =
        match mine.into_iter().find(|a| a.decision.is_none() && a.subject == ask.subject && a.action == ask.action && a.params == ask.params) {
            Some(waiting) => waiting,
            None => {
                let new = NewApproval {
                    task_id: task_id.to_owned(),
                    subject: ask.subject.clone(),
                    action: ask.action.clone(),
                    params: ask.params.clone(),
                    reason: Some(ask.question.clone()),
                };
                let a = d.db.with(|c| insert_approval(c, &new)).map_err(|e| e.to_string())?;
                log::info!("approval #{} for task {task_id}: {} {}", a.id, ask.subject.label(), ask.question);
                d.server.push(&Push::Approval(ApprovalRequest {
                    id: a.id,
                    task_id: a.task_id.clone(),
                    subject: a.subject.clone(),
                    action: a.action.clone(),
                    params: a.params.clone(),
                    reason: a.reason.clone(),
                    created_at: a.created_at,
                }));
                crate::app_calls::record_event(
                    d,
                    task_id,
                    AgentEvent::ApprovalNeeded { request_id: a.id.to_string(), subject: a.subject.clone(), action: a.action.clone() },
                );
                a
            }
        };

    move_state(d, task_id, TaskState::Running, TaskState::WaitingApproval);
    // It ended while the request was made: refused, not left waiting.
    if ended(d, task_id).is_some() {
        deny_for_ended(d, task_id, "the task ended");
    }
    let timeout = Duration::from_secs(load_config(&d.paths).map_or(300, |c| c.approval_timeout_s));
    let decision = wait(d, approval.id, timeout);
    let decision = match decision {
        Some(decision) => decision,
        None => {
            // Nobody answered: refused, unless an answer came in just now.
            let decided = d.db.with(|c| decide_approval(c, approval.id, ApprovalDecision::TimedOut)).unwrap_or(false);
            if decided {
                log::info!("approval #{}: timed out ({} s), denied", approval.id, timeout.as_secs());
                audit(d, &approval, ApprovalDecision::TimedOut, "timed out");
            }
            current(d, approval.id).unwrap_or(ApprovalDecision::TimedOut)
        }
    };
    // Working again, unless the task waits for another approval too. (Only from waiting: a task
    // cancelled or ended meanwhile stays as it ended.)
    let still_waiting = d.db.with(pending_approvals).map(|p| p.iter().any(|a| a.task_id == task_id)).unwrap_or(false);
    if !still_waiting {
        move_state(d, task_id, TaskState::WaitingApproval, TaskState::Running);
    }
    Ok((approval.id, decision))
}

/// `from` → `to` while the task is still `from`.
fn move_state(d: &Daemon, task_id: &str, from: TaskState, to: TaskState) {
    match d.db.with(|c| move_task_state(c, task_id, from, to)) {
        Ok(true) => crate::runner::push_task(d, task_id),
        Ok(false) => {}
        Err(e) => log::warn!("task {task_id}: state {to}: {e}"),
    }
}

/// The state task `task_id` ended in, if it has: done, failed, cancelled, or stopped by a limit
/// (no agent works for it then).
fn ended(d: &Daemon, task_id: &str) -> Option<TaskState> {
    d.db.with(|c| get_task(c, task_id)).ok().flatten().map(|t| t.state).filter(|s| s.is_terminal())
}

fn current(d: &Daemon, id: i64) -> Option<ApprovalDecision> {
    d.db.with(|c| get_approval(c, id)).ok().flatten().and_then(|a| a.decision)
}

/// The decision of `id`, waiting for it at most `timeout`.
fn wait(d: &Daemon, id: i64, timeout: Duration) -> Option<ApprovalDecision> {
    let deadline = Instant::now() + timeout;
    let (lock, cv) = &d.approvals;
    let mut guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        if let Some(decision) = current(d, id) {
            return Some(decision);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        // Woken by a decision; the timeout also catches one made by another process.
        guard = cv.wait_timeout(guard, left.min(Duration::from_secs(1))).map_or_else(|e| e.into_inner().0, |(g, _)| g);
    }
}

/// `approvals.decide`: the user's answer to a waiting request, given through the client on
/// `ctx` (its name is written with the decision: `craftcrew`, `craftcrew-app`, `craftcrew-mcp`).
/// With `always_command` (and `approved`), the request's commands waiting for review are reviewed
/// as edits: "Allow always for this command", in every task and version from now on.
pub fn decide(d: &Daemon, id: i64, decision: ApprovalDecision, always_command: bool, ctx: &craftcrew_ipc::Ctx) -> Result<ApprovalInfo, String> {
    if decision == ApprovalDecision::TimedOut {
        return Err("the decision must be approved, denied or always".into());
    }
    let approval = d.db.with(|c| get_approval(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no approval #{id}"))?;
    if let Some(done) = approval.decision {
        return Err(format!("approval #{id} is already decided ({done})"));
    }
    // "Allow always for this command" reviews an app's command; a hub tool has none to review.
    let reviewed_app = match (&approval.subject, always_command) {
        (Subject::App(app), true) => Some(*app),
        (Subject::Tool(tool), true) => {
            return Err(format!(
                "approval #{id} is about the hub tool {tool}, not an app's command: there is no command to allow always. Decide it with approved, denied or always (for this task)."
            ));
        }
        (_, false) => None,
    };
    let decided = d.db.with(|c| decide_approval(c, id, decision)).map_err(|e| e.to_string())?;
    if !decided {
        return Err(format!("approval #{id} was decided in the meantime"));
    }
    // Who decided: the program the answer came through, and the task it runs under if any.
    let mut details = crate::origin::sign(
        ctx,
        json!({"id": approval.id, "action": approval.action, "params": approval.params, "reason": approval.reason, "decision": decision}),
    );
    subject_into(&mut details, &approval.subject);
    if let (true, Some(map)) = (always_command, details.as_object_mut()) {
        map.insert("always_command".into(), json!(true));
    }
    write_audit(d, &approval, &details);
    log::info!("approval #{id}: {decision} (by {})", crate::origin::who(ctx));
    if let Some(app) = reviewed_app {
        let marked = crate::reviews::allow_always(d, app, &approval.action, &approval.params);
        log::info!("approval #{id}: reviewed as edits: {}", marked.join(", "));
    }
    // Working again before the answer returns, unless the task waits for another approval too:
    // whoever decided and then asks how the task is doing is not told it still waits. (The call
    // that waited does the same when it wakes; only from waiting, so an ended task stays ended.)
    let still_waiting = d.db.with(pending_approvals).map(|p| p.iter().any(|a| a.task_id == approval.task_id)).unwrap_or(true);
    if !still_waiting {
        move_state(d, &approval.task_id, TaskState::WaitingApproval, TaskState::Running);
    }
    let (lock, cv) = &d.approvals;
    drop(lock.lock().unwrap_or_else(PoisonError::into_inner));
    cv.notify_all();
    let after = d.db.with(|c| get_approval(c, id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no approval #{id}"))?;
    Ok(info(after))
}

/// The waiting approvals of a task that ended (`why`: it was cancelled, it ended) are refused, so
/// nothing it asked for happens later and no request is left waiting for it.
pub fn deny_for_ended(d: &Daemon, task_id: &str, why: &str) {
    let waiting = d.db.with(|c| list_approvals(c, task_id)).unwrap_or_default();
    let mut denied = false;
    for a in waiting.into_iter().filter(|a| a.decision.is_none()) {
        if d.db.with(|c| decide_approval(c, a.id, ApprovalDecision::Denied)).unwrap_or(false) {
            log::info!("approval #{}: denied, {why} (task {task_id})", a.id);
            audit(d, &a, ApprovalDecision::Denied, why);
            denied = true;
        }
    }
    if denied {
        notify(d);
    }
}

/// When the daemon starts: the waiting approvals of every task that does not work (the daemon
/// stopped under whoever asked, so nobody waits for the answer) are refused.
pub fn deny_unowned(d: &Daemon) {
    for a in d.db.with(pending_approvals).unwrap_or_default() {
        let works = d.db.with(|c| get_task(c, &a.task_id)).ok().flatten().is_some_and(|t| !t.state.is_terminal());
        if !works && d.db.with(|c| decide_approval(c, a.id, ApprovalDecision::Denied)).unwrap_or(false) {
            log::info!("approval #{}: denied, its task {} does not work any more", a.id, a.task_id);
            audit(d, &a, ApprovalDecision::Denied, "the daemon stopped while it waited");
        }
    }
}

/// Wake the calls that wait for a decision.
fn notify(d: &Daemon) {
    let (lock, cv) = &d.approvals;
    drop(lock.lock().unwrap_or_else(PoisonError::into_inner));
    cv.notify_all();
}

/// `approvals.list`: the waiting ones, or all (of one task, if given).
pub fn list(d: &Daemon, all: bool, task_id: Option<&str>) -> Result<Vec<ApprovalInfo>, String> {
    let approvals = match (all, task_id) {
        (_, Some(task)) => d.db.with(|c| list_approvals(c, task)),
        (false, None) => d.db.with(pending_approvals),
        (true, None) => d.db.with(craftcrew_core::repo::all_approvals),
    }
    .map_err(|e| e.to_string())?;
    Ok(approvals.into_iter().filter(|a| all || a.decision.is_none()).map(info).collect())
}
