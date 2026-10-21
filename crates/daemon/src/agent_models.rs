//! `agents.models {agent?, refresh?}`: what models and efforts each agent CLI offers
//! (`craftcrew_agents::models`), kept in `~/.craftcrew/cache/agents/<agent>-models.json` for a
//! day and only while the CLI's version stays the same.
//!
//! Reading a CLI takes seconds, so it happens on the asking connection's thread with no lock held,
//! the agents at the same time. A catalog with an `error` (CLI not found, failed) is answered but
//! not kept, so installing or signing in shows up on the next call.

use std::path::{Path, PathBuf};

use craftcrew_agents::models;
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::AgentModels;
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

fn write(file: &Path, kept: &Kept) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(kept).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())
}
