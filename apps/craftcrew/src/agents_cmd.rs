//! `craftcrew agents models [AGENT] [--refresh] [--json]`: what models and efforts each agent CLI
//! offers, as the daemon read them (`agents.models`); `craftcrew agents install <AGENT|all>`
//! (`agents.install`) and `craftcrew agents sign-in <AGENT>` (`agents.sign_in`).

use std::time::Duration;

use craftcrew_ipc::Client;
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{AgentInstall, AgentLogin, AgentModels, AgentSignIn, CatalogSource};
use serde_json::json;

/// Reading the CLIs (up to 20 s each, at the same time) when nothing is kept yet.
const MODELS_TIMEOUT: Duration = Duration::from_secs(90);

pub fn models(client: Client, agent: Option<AgentKind>, refresh: bool, json: bool) -> Result<(), String> {
    let client = client.with_timeout(MODELS_TIMEOUT);
    let catalogs: Vec<AgentModels> = client.call("agents.models", &json!({"agent": agent, "refresh": refresh})).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&catalogs).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let text: Vec<String> = catalogs.iter().map(describe).collect();
    out!("{}", text.join("\n"));
    Ok(())
}

/// An installer may take a while (downloads, then its own setup).
const INSTALL_TIMEOUT: Duration = Duration::from_secs(16 * 60);

/// `claude`, `codex`, `gemini`, or `all`.
pub fn install_targets(text: &str) -> Result<Vec<AgentKind>, String> {
    if text.trim().eq_ignore_ascii_case("all") {
        return Ok(AgentKind::ALL.to_vec());
    }
    text.parse::<AgentKind>().map(|a| vec![a]).map_err(|e| format!("{e}, or all"))
}

pub fn install(client: Client, agents: &[AgentKind], json: bool) -> Result<(), String> {
    let client = client.with_timeout(INSTALL_TIMEOUT);
    let mut done = Vec::new();
    let mut failed = Vec::new();
    for agent in agents {
        if !json {
            outln!("{}: checking…", display_name(*agent));
        }
        match client.call::<_, AgentInstall>("agents.install", &json!({"agent": agent})) {
            Ok(result) => {
                if !json {
                    out!("{}", describe_install(&result));
                }
                done.push(result);
            }
            Err(e) => {
                if !json {
                    outln!("{}: {e}", display_name(*agent));
                }
                failed.push(format!("{}: {e}", display_name(*agent)));
            }
        }
    }
    if json {
        outln!("{}", serde_json::to_string_pretty(&done).map_err(|e| e.to_string())?);
    }
    if failed.is_empty() { Ok(()) } else { Err(failed.join("\n")) }
}

/// What an install did, for people.
pub fn describe_install(r: &AgentInstall) -> String {
    let name = display_name(r.agent);
    let mut text = String::new();
    let place = r.status.path.as_deref().unwrap_or("?");
    let version = r.status.version.as_deref().map(|v| format!(" {v}")).unwrap_or_default();
    text.push_str(&if r.installed {
        format!("{name}{version}: installed ({place})\n")
    } else {
        format!("{name}{version}: already installed ({place})\n")
    });
    if let Some(change) = &r.path_change {
        text.push_str(&format!("  {change}: open a new terminal to use it\n"));
    }
    text.push_str(&match r.status.login {
        AgentLogin::Subscription => {
            format!("  signed in through the subscription{}\n", r.status.auth_method.as_deref().map(|m| format!(" ({m})")).unwrap_or_default())
        }
        _ => format!(
            "  not signed in through a subscription: {}\n  `craftcrew agents sign-in {}` opens a terminal to sign in\n",
            r.status.problem.as_deref().unwrap_or("sign in"),
            r.agent
        ),
    });
    text
}

pub fn sign_in(client: Client, agent: AgentKind) -> Result<(), String> {
    let r: AgentSignIn = client.call("agents.sign_in", &json!({"agent": agent})).map_err(|e| e.to_string())?;
    if r.opened {
        outln!("A terminal is open with `{}`: sign in there with your subscription, then run `craftcrew doctor`.", r.command);
    } else {
        outln!("No terminal could be opened. Run this yourself, then `craftcrew doctor`:\n  {}", r.command);
    }
    Ok(())
}

fn display_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude Code",
        AgentKind::Codex => "Codex",
        AgentKind::Gemini => "Gemini",
    }
}

/// The efforts, the default marked `*`.
fn efforts(list: &[String], default: Option<&str>) -> String {
    list.iter().map(|e| if Some(e.as_str()) == default { format!("{e}*") } else { e.clone() }).collect::<Vec<_>>().join(" ")
}

/// One agent's catalog for people: a header, then a line per model (Claude's aliases on one).
pub fn describe(c: &AgentModels) -> String {
    let name = display_name(c.agent);
    let bin = bin_name(c.agent);
    if let Some(error) = &c.error {
        let mut text = format!("{name} ({error})\n");
        if !c.efforts.is_empty() {
            text.push_str(&format!("  efforts (built in): {}\n", efforts(&c.efforts, c.default_effort.as_deref())));
        }
        return text;
    }
    let from = match c.source {
        CatalogSource::Cli => "from the CLI",
        CatalogSource::Builtin => "built in: the CLI did not say",
    };
    let version = c.cli_version.as_deref().map(|v| format!("{bin} {v}, ")).unwrap_or_default();
    let mut text = format!("{name} ({version}{from})\n");
    if c.agent == AgentKind::Claude {
        let aliases: Vec<&str> = c.models.iter().map(|m| m.id.as_str()).collect();
        text.push_str(&format!("  {:<28} {}   (or a full model name)\n", aliases.join(" "), efforts(&c.efforts, c.default_effort.as_deref())));
        return text;
    }
    if c.models.is_empty() {
        text.push_str(&format!("  no models listed; efforts: {}\n", efforts(&c.efforts, c.default_effort.as_deref())));
    }
    let id_width = c.models.iter().map(|m| m.id.chars().count()).max().unwrap_or(0);
    let name_width = c.models.iter().map(|m| m.name.chars().count()).max().unwrap_or(0);
    for m in &c.models {
        let e = if m.efforts.is_empty() { "(effort in its name)".to_owned() } else { efforts(&m.efforts, m.default_effort.as_deref()) };
        text.push_str(&format!("  {:<id_width$}  {:<name_width$}  {e}\n", m.id, m.name));
    }
    text
}

/// The program's name, for the header (`codex 0.163.0`).
fn bin_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "claude",
        AgentKind::Codex => "codex",
        AgentKind::Gemini => "agy",
    }
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::ipc::AgentModel;

    use super::*;

    fn model(id: &str, name: &str, efforts: &[&str], default: Option<&str>) -> AgentModel {
        AgentModel {
            id: id.into(),
            name: name.into(),
            efforts: efforts.iter().map(|e| (*e).to_owned()).collect(),
            default_effort: default.map(str::to_owned),
        }
    }

    #[test]
    fn a_table_per_agent() {
        let codex = AgentModels {
            agent: AgentKind::Codex,
            models: vec![
                model("gpt-6.1-sol", "GPT-6.1-Sol", &["low", "medium", "ultra"], Some("low")),
                model("gpt-5.6-luna", "GPT-5.6-Luna", &["low", "max"], None),
            ],
            efforts: vec!["low".into(), "medium".into(), "max".into(), "ultra".into()],
            default_effort: Some("low".into()),
            source: CatalogSource::Cli,
            cli_version: Some("0.163.0".into()),
            error: None,
        };
        assert_eq!(
            describe(&codex),
            "Codex (codex 0.163.0, from the CLI)\n  gpt-6.1-sol   GPT-6.1-Sol   low* medium ultra\n  gpt-5.6-luna  GPT-5.6-Luna  low max\n"
        );
        let missing = AgentModels {
            agent: AgentKind::Gemini,
            models: vec![],
            efforts: vec!["low".into()],
            default_effort: None,
            source: CatalogSource::Builtin,
            cli_version: None,
            error: Some("agy is not installed".into()),
        };
        assert!(describe(&missing).starts_with("Gemini (agy is not installed)\n"));
    }
}
