//! `doctor`: the agents (signed in through the subscription? what can each make?), every app, the narrator and the
//! updates the cache knows of, in one answer for `craftcrew doctor` and the desktop app.
//!
//! Each agent CLI is also held against the versions CraftCrew was tested with
//! (`craftcrew_agents::drift`): its version against the range, and whether it still takes a
//! task's arguments, asked with an empty prompt. That check is kept per CLI and version in
//! `~/.craftcrew/cache/agents/<agent>-cli-check.json` ([`CHECK_KEPT_MS`]; a failed one
//! [`FAILED_KEPT_MS`], a skipped one not at all), because it starts the CLI four times and `agy`
//! opens an empty conversation of its own each time.

use craftcrew_agents::auth;
use craftcrew_agents::env::{is_billing, process_env};
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_proto::AgentKind;
use craftcrew_proto::drift::{CliCheck, CliProbe, ProbeState};
use craftcrew_proto::ipc::{AgentLogin, AgentStatus, DoctorReport};
use craftcrew_proto::isolation::CodexUserExtras;
use serde::{Deserialize, Serialize};

use crate::Daemon;

/// How long a CLI's passed check is kept for the same CLI and version: a week.
pub const CHECK_KEPT_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// How long a failed one is kept: an hour (it is asked again soon, in case it was passing).
pub const FAILED_KEPT_MS: i64 = 60 * 60 * 1000;

/// A CLI's empty-prompt check as it is kept: for which CLI, version and sign-in it was made.
#[derive(Serialize, Deserialize)]
struct KeptCheck {
    checked_at: i64,
    path: String,
    version: Option<String>,
    signed_in: bool,
    probe: CliProbe,
}

/// `status`'s CLI against the tested versions; the empty-prompt check comes from what was kept
/// for this CLI, version and sign-in, else it is made now.
fn cli_check(d: &Daemon, status: &AgentStatus) -> CliCheck {
    let Some(path) = status.path.clone() else {
        return craftcrew_agents::drift::check(status, std::path::Path::new(""), &[]);
    };
    let dir = d.paths.dir(Dir::Cache).join("agents");
    let file = dir.join(format!("{}-cli-check.json", status.agent));
    let kept: Option<KeptCheck> = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let now = now_ms();
    if let Some(kept) = kept
        && kept.path == path
        && kept.version == status.version
        && kept.signed_in == status.ok()
        && now - kept.checked_at < if kept.probe.state == ProbeState::Ok { CHECK_KEPT_MS } else { FAILED_KEPT_MS }
    {
        return craftcrew_agents::drift::unprobed(status, kept.probe);
    }
    let scratch = dir.join(format!("probe-{}", status.agent));
    let check = craftcrew_agents::drift::check(status, &scratch, &[]);
    let _ = std::fs::remove_dir_all(&scratch);
    if check.probe.state == ProbeState::Skipped {
        let _ = std::fs::remove_file(&file);
    } else {
        let kept = KeptCheck { checked_at: now, path, version: status.version.clone(), signed_in: status.ok(), probe: check.probe.clone() };
        let written = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, serde_json::to_vec(&kept).unwrap_or_default()));
        if let Err(e) = written {
            log::warn!("{}: cannot keep the CLI check in {}: {e}", status.agent, file.display());
        }
    }
    check
}

/// `client_env`: names of the variables in the asking client's environment.
pub fn report(d: &Daemon, client_env: &[String]) -> Result<DoctorReport, String> {
    // The agents' questions take a moment each; ask them while the apps are scanned.
    let (agents, apps, deps) = std::thread::scope(|s| {
        let threads: Vec<_> = AgentKind::ALL
            .iter()
            .map(|agent| {
                let asked = s.spawn(|| {
                    let status = auth::check(*agent);
                    let check = cli_check(d, &status);
                    (status, check)
                });
                (*agent, asked)
            })
            .collect();
        // The first look for the media tools' programs may ask the login shell, which can be slow.
        let deps = s.spawn(|| crate::deps::list(d));
        let apps = crate::methods::scan_apps(d);
        let agents: Vec<(AgentStatus, CliCheck)> = threads
            .into_iter()
            .map(|(agent, t)| {
                t.join().unwrap_or_else(|_| {
                    let status = failed(agent);
                    let check = craftcrew_agents::drift::unprobed(&status, CliProbe::default());
                    (status, check)
                })
            })
            .collect();
        (agents, apps, deps.join().unwrap_or_default())
    });
    let (agents, cli_checks): (Vec<AgentStatus>, Vec<CliCheck>) = agents.into_iter().unzip();
    for a in agents.iter().filter(|a| !a.ok()) {
        log::warn!("doctor: {}: {}", a.agent, a.problem.as_deref().unwrap_or("not signed in through the subscription"));
    }
    for warning in cli_checks.iter().flat_map(CliCheck::warnings) {
        log::warn!("doctor: {warning}");
    }
    // From the sign-ins just checked; Codex's feature list is kept a day (`agents.capabilities`).
    let capabilities = agents.iter().map(|a| crate::agent_models::capabilities_of(d, a, false)).collect();
    // With settings that cannot be used the apps cannot be looked for; the report still comes,
    // and says why.
    let settings = crate::settings::health(d);
    let broken = settings.error.is_some();
    Ok(DoctorReport {
        capabilities,
        agents,
        apps: if broken { apps.unwrap_or_default() } else { apps? },
        updates: if broken { crate::updates::cached(d).unwrap_or_default() } else { crate::updates::cached(d)? },
        settings,
        shell_api_vars: api_vars(client_env.iter().map(String::as_str)),
        daemon_api_vars: api_vars(process_env().iter().map(|(name, _)| name.as_str())),
        narration: crate::narration::health(d),
        gemini_user_mcp_servers: std::env::home_dir().map(|h| craftcrew_agents::gemini::user_mcp_servers(&h)).unwrap_or_default(),
        deps,
        codex_user: codex_user(d),
        cli_checks,
    })
}

/// What a Codex task would load of the user's own, and whether the settings leave it out now.
fn codex_user(d: &Daemon) -> CodexUserExtras {
    let Some(home) = std::env::home_dir() else { return CodexUserExtras::default() };
    let codex_home = craftcrew_agents::codex::codex_home(&home, std::env::var_os("CODEX_HOME").as_deref());
    let extras = craftcrew_agents::codex::user_extras(&home, &codex_home);
    // Settings that cannot be read: the defaults, which is what a task would get too.
    let config = craftcrew_core::config::load_config(&d.paths).unwrap_or_default();
    CodexUserExtras {
        skills: u32::try_from(extras.skills.len()).unwrap_or(u32::MAX),
        plugins: extras.plugins,
        mcp_servers: extras.mcp_servers,
        skills_isolated: config.isolate_skills,
        mcp_isolated: config.isolate_mcp,
    }
}

/// The names among `names` that would bill an API instead of the subscription, sorted, each once.
fn api_vars<'a>(names: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut found: Vec<String> = names.filter(|n| is_billing(n)).map(str::to_owned).collect();
    found.sort_unstable();
    found.dedup();
    found
}

fn failed(agent: AgentKind) -> AgentStatus {
    AgentStatus {
        agent,
        path: None,
        version: None,
        login: AgentLogin::Unknown,
        auth_method: None,
        subscription_type: None,
        problem: Some("sign-in check did not finish".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_billing_variables_are_reported() {
        let names = ["PATH", "OPENAI_API_KEY", "ANTHROPIC_MODEL", "CLAUDE_CODE_USE_VERTEX", "OPENAI_API_KEY", "ELEVENLABS_API_KEY"];
        assert_eq!(api_vars(names.into_iter()), ["CLAUDE_CODE_USE_VERTEX", "OPENAI_API_KEY"]);
    }
}
