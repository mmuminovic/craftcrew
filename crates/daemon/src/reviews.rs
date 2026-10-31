//! What each version brought, and the user's reviews of new commands (`docs/APPS.md` › How
//! CraftCrew knows what each version can do):
//!
//! - [`summarize`]: when a version's list is stored (headless after installing, or the app's own),
//!   it is compared with the previous version (the one updated from, else the newest older one
//!   stored) and the `CommandsSummary` is kept with it and written to the audit (`commands_diff`).
//! - A new command the rules take for an edit only by default, with a suspicious word in its id
//!   or parameters, waits for the user's review: until then it is `Risky` with `Risk::Unreviewed`
//!   in the command list ([`overlay`]), which the policy reads, so Standard asks and Auto refuses.
//! - [`review`]: the user's verdict (`edit` or `risky`) per (app, command), for every version from
//!   then on; also written by "Allow always for this command" of an approval ([`allow_always`]).

use std::collections::BTreeMap;

use craftcrew_core::db::now_ms;
use craftcrew_core::policy::{batch_steps, param_rule_commands};
use craftcrew_core::repo::{
    Capabilities, CommandsSource, delete_review, get_capabilities, insert_audit, list_capabilities, list_reviews, list_summaries, list_updates,
    put_review, put_summary,
};
use craftcrew_craft::capabilities::{UNKNOWN, parse, summarize as compare, suspicious_word, without_ui};
use craftcrew_craft::releases::Version;
use craftcrew_proto::ipc::{CommandInfo, CommandsSummary, NOT_REVIEWED, Unreviewed, WhatsNew};
use craftcrew_proto::{CommandKind, CraftApp, ReviewVerdict, Risk};
use serde_json::{Value, json};

use crate::Daemon;

/// How long after an install the Updates screen and `craftcrew updates` tell what it brought.
pub const WHATS_NEW_DAYS: i64 = 14;
/// The audit action of a summary.
pub const AUDIT_DIFF: &str = "commands_diff";
/// The audit action of a review.
pub const AUDIT_REVIEW: &str = "command_review";
/// The `basis` of a command classified by the user's review.
const REVIEWED: &str = "your review";
/// The `basis` of a command waiting for one.
const WAITING: &str = "new, not reviewed";

/// The version `version` is compared with, and whether that one is newer (a rollback: the
/// summary is for information only).
fn previous_of(d: &Daemon, app: CraftApp, version: &str) -> Option<(String, bool)> {
    let stored: Vec<String> = d.db.with(|c| list_capabilities(c, app)).ok()?.into_iter().map(|c| c.version).collect();
    let updates = d.db.with(|c| list_updates(c, Some(app), Some(50))).unwrap_or_default();
    let newer = |a: &str, b: &str| matches!((Version::parse(a), Version::parse(b)), (Some(a), Some(b)) if a > b);
    // The latest change to this version (still `started` while the install reads the list).
    let updated_from = updates.iter().find(|u| u.to_version == version && u.result != "failed").and_then(|u| u.from_version.clone());
    if let Some(from) = updated_from.filter(|f| f != version && stored.contains(f)) {
        let informative = newer(&from, version);
        return Some((from, informative));
    }
    stored.into_iter().filter(|v| newer(version, v)).reduce(|a, b| if newer(&b, &a) { b } else { a }).map(|v| (v, false))
}

/// Compare the stored list of `version` with the previous version's and keep the summary (and
/// audit it). Nothing for a first version. Failures are only logged.
pub fn summarize(d: &Daemon, app: CraftApp, version: &str) {
    let name = app.display_name();
    let Some((previous, informative)) = previous_of(d, app, version) else {
        log::info!("{name} {version}: no earlier version stored; nothing to compare");
        return;
    };
    let get = |v: &str| d.db.with(|c| get_capabilities(c, app, v)).ok().flatten();
    let (Some(old), Some(new)) = (get(&previous), get(version)) else { return };
    // A list read headless from the CLI has no window commands: compared with one read from the
    // app, they would look removed (or new), so two lists read in different ways leave them out.
    let summary = if old.source == new.source {
        compare(app, &previous, &old.commands, version, &new.commands, informative, &param_rule_commands(app))
    } else {
        log::info!("{name} {previous} ({}) → {version} ({}): compared without the window's commands", old.source.as_str(), new.source.as_str());
        compare(app, &previous, &without_ui(&old.commands), version, &without_ui(&new.commands), informative, &param_rule_commands(app))
    };
    let value = serde_json::to_value(&summary).unwrap_or(Value::Null);
    if let Err(e) = d.db.with(|c| put_summary(c, app, version, &value)) {
        log::warn!("{name} {version}: the summary was not kept: {e}");
        return;
    }
    let details = json!({
        "app": app, "version": version, "previous": previous, "informative": informative, "source": new.source.as_str(),
        "added": summary.added.len(), "removed": summary.removed.len(), "changed": summary.changed.len(),
        "suspicious": summary.suspicious, "removed_documented": summary.removed_documented,
    });
    if let Err(e) = d.db.with(|c| insert_audit(c, AUDIT_DIFF, None, &details)) {
        log::warn!("{name} {version}: audit: {e}");
    }
    log::info!(
        "{name} {previous} → {version}: {} new, {} removed, {} changed; {} to review",
        summary.added.len(),
        summary.removed.len(),
        summary.changed.len(),
        summary.suspicious.len()
    );
    for id in &summary.removed_documented {
        log::warn!("{name} {version}: documented risky command `{id}` no longer exists");
    }
}

/// The commands of `list` (the installed version's, as parsed) waiting for review: suspicious in
/// the summary of any stored version (the first one names where it came), still suspicious by
/// the rules, and not reviewed.
fn waiting(d: &Daemon, app: CraftApp, list: &[CommandInfo], reviews: &BTreeMap<String, ReviewVerdict>) -> Vec<Unreviewed> {
    let summaries = d.db.with(|c| list_summaries(c, app)).unwrap_or_default();
    let mut out: Vec<Unreviewed> = Vec::new();
    for (version, summary) in summaries {
        let Ok(summary) = serde_json::from_value::<CommandsSummary>(summary) else { continue };
        for id in summary.suspicious.iter().filter(|id| !summary.informative && !reviews.contains_key(*id)) {
            if out.iter().any(|u| &u.id == id) {
                continue;
            }
            let Some(info) = list.iter().find(|c| &c.id == id) else { continue };
            let Some(word) = suspicious_word(info) else { continue };
            out.push(Unreviewed { id: id.clone(), label: info.label.clone(), version: version.clone(), word: word.to_owned() });
        }
    }
    out
}

/// The command list with the user's reviews and the commands waiting for one: a reviewed command
/// is what the user said, a waiting one is `Risky` (`Risk::Unreviewed`). Only commands the rules
/// know nothing about (`basis` unknown) are affected: the document and the name rules come first.
pub fn overlay(d: &Daemon, app: CraftApp, commands: &mut [CommandInfo]) {
    let reviews = d.db.with(|c| list_reviews(c, app)).unwrap_or_default();
    let waiting = waiting(d, app, commands, &reviews);
    for c in commands.iter_mut().filter(|c| c.basis == UNKNOWN) {
        if let Some(verdict) = reviews.get(&c.id) {
            let (kind, note) = match verdict {
                ReviewVerdict::Edit => (CommandKind::Modify, None),
                ReviewVerdict::Risky => (CommandKind::Risky, Some("you marked it risky".to_owned())),
            };
            (c.kind, c.risk, c.note, c.basis) = (kind, None, note, REVIEWED.to_owned());
        } else if let Some(w) = waiting.iter().find(|w| w.id == c.id) {
            let note = format!("new in {} and {NOT_REVIEWED}", w.version);
            (c.kind, c.risk, c.note, c.basis) = (CommandKind::Risky, Some(Risk::Unreviewed), Some(note), WAITING.to_owned());
        }
    }
}

/// What the installed version (`caps`) of `app` brought, and what waits for review.
fn whats_new_of(d: &Daemon, app: CraftApp, caps: &Capabilities) -> WhatsNew {
    let summary =
        d.db.with(|c| list_summaries(c, app))
            .unwrap_or_default()
            .into_iter()
            .find(|(v, _)| *v == caps.version)
            .and_then(|(_, s)| serde_json::from_value(s).ok())
            .unwrap_or_default();
    let reviews = d.db.with(|c| list_reviews(c, app)).unwrap_or_default();
    let mut unreviewed = waiting(d, app, &parse(app, &caps.commands), &reviews);
    // The installed version's own first.
    unreviewed.sort_by_key(|u| u.version != caps.version);
    let updated_at =
        d.db.with(|c| list_updates(c, Some(app), Some(50)))
            .unwrap_or_default()
            .into_iter()
            .find(|u| u.to_version == caps.version && u.result == "ok")
            .map(|u| u.ts);
    WhatsNew { app, version: caps.version.clone(), summary, unreviewed, updated_at, headless: caps.source == CommandsSource::Cli }
}

/// `app.whats_new`: the installed version of `app`, or of every installed app with a stored list.
pub fn whats_new(d: &Daemon, app: Option<CraftApp>) -> Result<Vec<WhatsNew>, String> {
    let apps: Vec<CraftApp> = app.map_or_else(|| CraftApp::ALL.to_vec(), |a| vec![a]);
    let mut out = Vec::new();
    for app in apps {
        let Ok(version) = crate::commands::installed_version(d, app) else { continue };
        if let Some(caps) = d.db.with(|c| get_capabilities(c, app, &version)).map_err(|e| e.to_string())? {
            out.push(whats_new_of(d, app, &caps));
        }
    }
    Ok(out)
}

/// What the Updates screen shows of `app`: what it brought when it was installed in the last
/// [`WHATS_NEW_DAYS`] days, or while commands wait for review.
pub fn recent(d: &Daemon, app: CraftApp) -> Option<WhatsNew> {
    let news = whats_new(d, Some(app)).ok()?.into_iter().next()?;
    let recent = news.updated_at.is_some_and(|at| now_ms() - at < WHATS_NEW_DAYS * 86_400_000);
    (recent || !news.unreviewed.is_empty()).then_some(news)
}

/// `app.review`: the user's verdict on `command` of `app` (`None`: forget it, so it may wait for
/// review again). Only commands the rules know nothing about can be reviewed.
pub fn review(d: &Daemon, app: CraftApp, command: &str, verdict: Option<ReviewVerdict>, by: &str) -> Result<(), String> {
    let name = app.display_name();
    match verdict {
        Some(verdict) => {
            if let Ok(list) = crate::commands::commands(d, app, None, false, None)
                && let Some(c) = list.commands.iter().find(|c| c.id == command)
                && c.basis != UNKNOWN
                && c.basis != REVIEWED
                && c.basis != WAITING
            {
                return Err(format!(
                    "{name}: `{command}` is classified by {} ({}); a review applies only to commands the rules do not know",
                    c.basis,
                    c.kind.label()
                ));
            }
            d.db.with(|c| put_review(c, app, command, verdict, now_ms())).map_err(|e| e.to_string())?;
        }
        None => {
            if !d.db.with(|c| delete_review(c, app, command)).map_err(|e| e.to_string())? {
                return Err(format!("{name}: `{command}` has no review"));
            }
        }
    }
    let details = json!({"app": app, "command": command, "verdict": verdict, "by": by});
    if let Err(e) = d.db.with(|c| insert_audit(c, AUDIT_REVIEW, None, &details)) {
        log::warn!("{name}: audit: {e}");
    }
    log::info!("{name}: `{command}` reviewed: {}", verdict.map_or("forgotten", ReviewVerdict::as_str));
    Ok(())
}

/// "Allow always for this command" of an approval: the commands of the request (`action`, or the
/// steps of a batch in `params`) that wait for review become edits. The ids marked.
pub fn allow_always(d: &Daemon, app: CraftApp, action: &str, params: &Value) -> Vec<String> {
    let Ok(list) = crate::commands::commands(d, app, None, false, None) else { return Vec::new() };
    let mut ids: Vec<&str> = vec![action];
    // A command's own parameters, or a batch's.
    let inner = params.get("params").unwrap_or(params);
    ids.extend(batch_steps(params).into_iter().chain(batch_steps(inner)).map(|(id, _)| id));
    let waiting: Vec<String> =
        list.commands.iter().filter(|c| c.risk == Some(Risk::Unreviewed) && ids.contains(&c.id.as_str())).map(|c| c.id.clone()).collect();
    for id in &waiting {
        if let Err(e) = review(d, app, id, Some(ReviewVerdict::Edit), "approval: allow always for this command") {
            log::warn!("{e}");
        }
    }
    waiting
}
