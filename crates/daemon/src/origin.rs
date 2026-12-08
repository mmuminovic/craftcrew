//! Who is on a connection, and what a connection may not do.
//!
//! A connection says its program's name in `hello` and, when an agent of a task started the
//! program, the task ([`Ctx::client`], [`Ctx::task`]). The name goes into the audit beside what
//! the connection decided. A connection of a task that is not in Dangerous mode decides no
//! approval, reviews no command and changes no setting: the agent would be answering its own
//! request, or giving itself another mode. A task in Dangerous mode asks nothing anyway, and
//! may.
//!
//! It is what the client says of itself: `craftcrew` run by an agent says it, an agent that
//! writes to the socket by hand need not. Who may open the socket at all is decided by the
//! socket file's permissions (the user's own processes).

use craftcrew_core::repo::{get_task, insert_audit};
use craftcrew_ipc::Ctx;
use serde_json::{Value, json};

use crate::Daemon;

/// The audit action of a changed permission setting.
pub const PERMISSION_SETTING: &str = "permission_setting";

/// The name the connection gave in `hello`.
pub fn who(ctx: &Ctx) -> &str {
    ctx.client.as_deref().unwrap_or("unknown")
}

/// `by` and, for a client started by a task's agent, `by_task`, added to an audit row's details.
pub fn sign(ctx: &Ctx, mut details: Value) -> Value {
    if let Value::Object(map) = &mut details {
        map.insert("by".into(), json!(who(ctx)));
        if let Some(task) = &ctx.task {
            map.insert("by_task".into(), json!(task));
        }
    }
    details
}

/// Refuses `what` (words: "decide an approval") for a connection of a task that is not in
/// Dangerous mode. `instead` says who does it.
pub fn not_a_task_s_own(d: &Daemon, ctx: &Ctx, what: &str, instead: &str) -> Result<(), String> {
    let Some(id) = &ctx.task else { return Ok(()) };
    let mode = d.db.with(|c| get_task(c, id)).map_err(|e| e.to_string())?.map(|t| t.permission);
    match mode {
        Some(mode) if mode.is_dangerous() => Ok(()),
        Some(mode) => {
            log::warn!("{} of task {id} ({mode}) was refused: {what}", who(ctx));
            Err(format!(
                "this was started by the agent of task {id}, which runs in {} mode: an agent does not {what} for itself. {instead} (Only a task in Dangerous mode may: it asks nothing.)",
                mode.label()
            ))
        }
        None => {
            log::warn!("{} of an unknown task {id} was refused: {what}", who(ctx));
            Err(format!(
                "this was started under task {id} ({} in the environment), which the daemon does not know: it does not {what}. {instead}",
                craftcrew_proto::ipc::TASK_VAR
            ))
        }
    }
}

/// Whether a request asks for Dangerous mode: `permission` or `explicit` is `dangerous`, in the
/// params or in an object of them (a session's settings, a brief).
pub fn asks_for_dangerous(params: &Value) -> bool {
    let named = |v: &Value| ["permission", "explicit"].iter().any(|key| v.get(key).and_then(Value::as_str) == Some("dangerous"));
    named(params) || params.as_object().is_some_and(|map| map.values().any(|v| v.is_object() && named(v)))
}

/// Whether `key` of `config.toml` decides what agents may do without asking: `default_permission`,
/// `apps.<app>.default_permission`, `confirm_dangerous`, `apps_lifecycle.ask_before_restart_in_dangerous`.
pub fn is_permission_setting(key: &str) -> bool {
    let key = key.trim();
    matches!(key, "default_permission" | "confirm_dangerous" | "apps_lifecycle.ask_before_restart_in_dangerous")
        || key.strip_prefix("apps.").and_then(|rest| rest.split_once('.')).is_some_and(|(_, name)| name == "default_permission")
}

/// The audit row of a permission setting that changed from `from` to `to` (`None`: not set, the
/// default holds). Nothing is written when it is the same.
pub fn audit_setting(d: &Daemon, ctx: &Ctx, key: &str, from: Option<&str>, to: Option<&str>) {
    if !is_permission_setting(key) || from == to {
        return;
    }
    let details = sign(ctx, json!({"key": key.trim(), "from": from, "to": to}));
    if let Err(e) = d.db.with(|c| insert_audit(c, PERMISSION_SETTING, None, &details)) {
        log::warn!("audit of the setting {key}: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_for_dangerous_mode_is_told_from_the_others() {
        for p in [
            json!({"prompt": "x", "permission": "dangerous"}),
            json!({"explicit": "dangerous", "apps": []}),
            json!({"id": "s1", "settings": {"permission": "dangerous"}}),
        ] {
            assert!(asks_for_dangerous(&p), "{p}");
        }
        for p in [
            json!({"prompt": "permission dangerous", "permission": "standard"}),
            json!({"prompt": "dangerous"}),
            json!({"permission": null}),
            json!(null),
            json!({"steps": [{"permission": "dangerous"}]}),
        ] {
            assert!(!asks_for_dangerous(&p), "{p}");
        }
    }

    #[test]
    fn the_settings_that_decide_what_agents_may_do() {
        for key in [
            "default_permission",
            "confirm_dangerous",
            "apps.photocraft.default_permission",
            " apps.vectorcraft.default_permission ",
            "apps_lifecycle.ask_before_restart_in_dangerous",
        ] {
            assert!(is_permission_setting(key), "{key}");
        }
        for key in [
            "approval_timeout_s",
            "apps.photocraft.control_port",
            "agents.claude.model",
            "apps.default_permission",
            "history.keep_days",
            "default_permission.x",
        ] {
            assert!(!is_permission_setting(key), "{key}");
        }
    }
}
