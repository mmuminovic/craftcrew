//! `agents.models {agent?, refresh?}`: what models and efforts each agent CLI offers
//! (`craftcrew_agents::models`), kept in `~/.craftcrew/cache/agents/<agent>-models.json` for a
//! day and only while the CLI's version stays the same.
//!
//! `agents.capabilities {agent?, refresh?}`: what each agent can make from a prompt
//! (`craftcrew_agents::capabilities`) and the programs that render code ([`crate::render`]). The
//! sign-in is asked every time (it changes without the CLI changing); Codex's feature list, the
//! one slow question, is kept in `cache/agents/codex-features.json` under the same rules as a
//! catalog.
//!
//! Reading a CLI takes seconds, so it happens on the asking connection's thread with no lock held,
//! the agents at the same time. A catalog with an `error` (CLI not found, failed) is answered but
//! not kept, so installing or signing in shows up on the next call.

use std::path::{Path, PathBuf};

use craftcrew_agents::models;
use craftcrew_agents::{auth, capabilities as caps};
use craftcrew_core::config::Config;
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_proto::AgentKind;
use craftcrew_proto::capabilities::{AgentCapabilities, Capabilities};
use craftcrew_proto::ipc::{AgentLogin, AgentModels, AgentStatus};
use serde::{Deserialize, Serialize};

use crate::Daemon;

/// How long a catalog is kept.
const TTL_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Serialize, Deserialize)]
struct Kept {
    fetched_at: i64,
    catalog: AgentModels,
}

fn file(d: &Daemon, agent: AgentKind) -> PathBuf {
    d.paths.dir(Dir::Cache).join("agents").join(format!("{agent}-models.json"))
}

/// The catalog of `agent`, or of every agent, in [`AgentKind::ALL`]'s order.
pub fn models(d: &Daemon, agent: Option<AgentKind>, refresh: bool) -> Vec<AgentModels> {
    let agents: Vec<AgentKind> = agent.map_or_else(|| AgentKind::ALL.to_vec(), |a| vec![a]);
    std::thread::scope(|s| {
        let threads: Vec<_> = agents.iter().map(|&a| (a, s.spawn(move || one(&file(d, a), a, refresh)))).collect();
        threads
            .into_iter()
            .map(|(a, t)| t.join().unwrap_or_else(|_| models::builtin(a, None, Some("reading the catalog did not finish".to_owned()))))
            .collect()
    })
}

/// The kept catalog when it is younger than a day and of the installed version; otherwise read
/// anew (and kept when it has no error).
fn one(file: &Path, agent: AgentKind, refresh: bool) -> AgentModels {
    let kept: Option<Kept> = std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let now = now_ms();
    if !refresh
        && let Some(kept) = kept
        && now - kept.fetched_at < TTL_MS
        && kept.catalog.cli_version.is_some()
        && kept.catalog.cli_version == models::cli_version(agent)
    {
        return kept.catalog;
    }
    let catalog = models::read(agent);
    if catalog.error.is_none() {
        if let Err(e) = write(file, &Kept { fetched_at: now, catalog: catalog.clone() }) {
            log::warn!("{agent}: cannot keep the model catalog in {}: {e}", file.display());
        }
    } else {
        log::info!("{agent}: model catalog: {}", catalog.error.as_deref().unwrap_or_default());
    }
    catalog
}

/// `agent`'s kept catalog, however old: for checking a task's choice without asking the CLI.
fn kept(d: &Daemon, agent: AgentKind) -> Option<AgentModels> {
    let kept: Kept = serde_json::from_slice(&std::fs::read(file(d, agent)).ok()?).ok()?;
    Some(kept.catalog)
}

/// Before a task of `agent` is queued: are the model and effort it will start with (its own, else
/// `[agents.<agent>]`) something the CLI offers? `Err`: an effort the model does not take; `Ok`:
/// warnings (`craftcrew_agents::models::check`). Without a kept catalog nothing is checked.
pub fn check_choice(d: &Daemon, config: &Config, agent: AgentKind, model: Option<&str>, effort: Option<&str>) -> Result<Vec<String>, String> {
    let defaults = config.agents.of(agent);
    let model = model.map(str::to_owned).or_else(|| defaults.model());
    let effort = effort.map(str::to_owned).or_else(|| defaults.effort());
    if model.is_none() && effort.is_none() {
        return Ok(Vec::new());
    }
    let Some(catalog) = kept(d, agent) else {
        log::info!("{agent}: no model catalog kept yet (`craftcrew agents models` reads it); the model and effort are not checked");
        return Ok(Vec::new());
    };
    models::check(&catalog, model.as_deref(), effort.as_deref())
}

/// Codex's kept answer to `codex features list`.
#[derive(Serialize, Deserialize)]
struct KeptFeatures {
    fetched_at: i64,
    cli_version: Option<String>,
    text: String,
}

/// What `agent` (or every agent, in [`AgentKind::ALL`]'s order) can make, and the render programs.
pub fn capabilities(d: &Daemon, agent: Option<AgentKind>, refresh: bool) -> Capabilities {
    let agents: Vec<AgentKind> = agent.map_or_else(|| AgentKind::ALL.to_vec(), |a| vec![a]);
    let agents = std::thread::scope(|s| {
        let threads: Vec<_> = agents.iter().map(|&a| (a, s.spawn(move || capabilities_of(d, &sign_in(a), refresh)))).collect();
        threads
            .into_iter()
            .map(|(a, t)| {
                t.join().unwrap_or_else(|_| AgentCapabilities {
                    image: craftcrew_proto::capabilities::Capability::Unknown,
                    ..AgentCapabilities::none(a, craftcrew_proto::capabilities::CapabilitySource::Known, "the check did not finish")
                })
            })
            .collect()
    });
    Capabilities { agents, render: crate::render::tools(d) }
}

/// How `agent` is installed and signed in, as far as its capabilities need: Claude makes nothing
/// whatever its sign-in, so only its version is asked.
fn sign_in(agent: AgentKind) -> AgentStatus {
    if agent != AgentKind::Claude {
        return auth::check(agent);
    }
    let path = auth::locate(agent);
    AgentStatus {
        agent,
        version: path.as_deref().and_then(|bin| models::version_at(bin, &[])),
        path: path.map(|p| p.display().to_string()),
        login: AgentLogin::Unknown,
        auth_method: None,
        subscription_type: None,
        problem: None,
    }
}

/// What the agent of `status` (a sign-in check already made, e.g. by `doctor`) can make. Codex's
/// feature list comes from what was kept when it is younger than a day and of the installed
/// version, unless `refresh`.
pub fn capabilities_of(d: &Daemon, status: &AgentStatus, refresh: bool) -> AgentCapabilities {
    if !caps::needs_features(status) {
        return caps::judge(status, None);
    }
    let file = d.paths.dir(Dir::Cache).join("agents").join("codex-features.json");
    let kept: Option<KeptFeatures> = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let now = now_ms();
    if !refresh
        && let Some(kept) = kept
        && now - kept.fetched_at < TTL_MS
        && kept.cli_version.is_some()
        && kept.cli_version == status.version
    {
        return caps::judge(status, Some(&Ok(kept.text)));
    }
    let answer = match status.path.as_deref() {
        Some(bin) => caps::ask_features(Path::new(bin), &[]),
        None => Err(caps::CODEX_NOT_INSTALLED.to_owned()),
    };
    match &answer {
        // Only an answer CraftCrew can read is kept: a failure is asked again next time.
        Ok(text) if !matches!(caps::image_feature(text), caps::ImageFeature::Unreadable(_)) => {
            let kept = KeptFeatures { fetched_at: now, cli_version: status.version.clone(), text: text.clone() };
            if let Err(e) = write(&file, &kept) {
                log::warn!("codex: cannot keep the feature list in {}: {e}", file.display());
            }
        }
        Ok(_) => log::info!("codex: `codex features list` printed nothing CraftCrew recognizes"),
        Err(e) => log::info!("codex: {e}"),
    }
    caps::judge(status, Some(&answer))
}

fn write<T: Serialize>(file: &Path, kept: &T) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(kept).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())
}
