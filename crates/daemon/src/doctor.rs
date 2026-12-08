//! `doctor`: the agents (signed in through the subscription?), every app, the narrator and the
//! updates the cache knows of, in one answer for `craftcrew doctor` and the desktop app.

use craftcrew_agents::auth;
use craftcrew_agents::env::{is_billing, process_env};
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{AgentLogin, AgentStatus, DoctorReport};

use crate::Daemon;

/// `client_env`: names of the variables in the asking client's environment.
pub fn report(d: &Daemon, client_env: &[String]) -> Result<DoctorReport, String> {
    // The agents' questions take a moment each; ask them while the apps are scanned.
    let (agents, apps) = std::thread::scope(|s| {
        let threads: Vec<_> = AgentKind::ALL.iter().map(|agent| (*agent, s.spawn(|| auth::check(*agent)))).collect();
        let apps = crate::methods::scan_apps(d);
        let agents: Vec<AgentStatus> = threads.into_iter().map(|(agent, t)| t.join().unwrap_or_else(|_| failed(agent))).collect();
        (agents, apps)
    });
    for a in agents.iter().filter(|a| !a.ok()) {
        log::warn!("doctor: {}: {}", a.agent, a.problem.as_deref().unwrap_or("not signed in through the subscription"));
    }
    // With settings that cannot be used the apps cannot be looked for; the report still comes,
    // and says why.
    let settings = crate::settings::health(d);
    let broken = settings.error.is_some();
    Ok(DoctorReport {
        agents,
        apps: if broken { apps.unwrap_or_default() } else { apps? },
        updates: if broken { crate::updates::cached(d).unwrap_or_default() } else { crate::updates::cached(d)? },
        settings,
        shell_api_vars: api_vars(client_env.iter().map(String::as_str)),
        daemon_api_vars: api_vars(process_env().iter().map(|(name, _)| name.as_str())),
        narration: crate::narration::health(d),
        gemini_user_mcp_servers: std::env::home_dir().map(|h| craftcrew_agents::gemini::user_mcp_servers(&h)).unwrap_or_default(),
    })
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
