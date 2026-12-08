//! `craftcrew agents models [AGENT] [--refresh] [--json]`: what models and efforts each agent CLI
//! offers, as the daemon read them (`agents.models`); `craftcrew agents install <AGENT|all>`
//! (`agents.install`) and `craftcrew agents sign-in <AGENT>` (`agents.sign_in`);
//! `craftcrew agents capabilities [AGENT] [--refresh] [--json]`: what each can make from a prompt
//! (`agents.capabilities`).

use std::time::Duration;

use craftcrew_ipc::Client;
use craftcrew_proto::AgentKind;
use craftcrew_proto::capabilities::{AgentCapabilities, Capabilities, Capability};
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

pub fn capabilities(client: Client, agent: Option<AgentKind>, refresh: bool, json: bool) -> Result<(), String> {
    let client = client.with_timeout(MODELS_TIMEOUT);
    let all: Capabilities = client.call("agents.capabilities", &json!({"agent": agent, "refresh": refresh})).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?);
        return Ok(());
    }
    out!("{}", describe_capabilities(&all));
    Ok(())
}

/// One agent on one line: `Codex:  images ✓  video ✗  <how, or why not>` (`craftcrew doctor` too).
pub fn capability_line(c: &AgentCapabilities) -> String {
    let mark = |c: Capability| match c {
        Capability::Yes => "✓",
        Capability::No => "✗",
        Capability::Unknown => "?",
    };
    let note = c.how.clone().or_else(|| c.reason.clone()).unwrap_or_default();
    format!("  {:<12} images {}  video {}  {note}", format!("{}:", display_name(c.agent)), mark(c.image), mark(c.video)).trim_end().to_owned() + "\n"
}

/// What every agent can make and the render programs, for people.
pub fn describe_capabilities(all: &Capabilities) -> String {
    let mut text = String::from("What each agent can make from a prompt (subscription only, no API keys)\n");
    for c in &all.agents {
        text.push_str(&capability_line(c));
    }
    if !all.render.is_empty() {
        text.push_str("\nPictures and clips from code\n");
        for tool in &all.render {
            let place = tool.path.as_deref().map_or_else(|| "✗ not found".to_owned(), |p| format!("✓ {p}"));
            text.push_str(&format!("  {:<12} {place}\n               {}\n", format!("{}:", tool.name), tool.note));
        }
    }
    text.push_str(&format!(
        "\n{}\n",
        match all.image_maker() {
            Some(agent) => format!(
                "Pictures are made by {}; no agent makes a video on a subscription, so video prompts are written for your own tool.",
                display_name(agent)
            ),
            None => "No agent on this computer makes a picture from a prompt: prompts are written for your own image or video tool.".to_owned(),
        }
    ));
    text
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
    fn capabilities_for_people() {
        let codex = AgentCapabilities {
            agent: AgentKind::Codex,
            image: Capability::Yes,
            video: Capability::No,
            how: Some("Codex's built-in image_gen tool".into()),
            reason: None,
            checked: craftcrew_proto::capabilities::CapabilitySource::Cli,
            cli_version: Some("0.171.0".into()),
        };
        let claude = AgentCapabilities::none(
            AgentKind::Claude,
            craftcrew_proto::capabilities::CapabilitySource::Known,
            "Claude Code has no image or video tool.",
        );
        let unknown = AgentCapabilities {
            image: Capability::Unknown,
            ..AgentCapabilities::none(AgentKind::Gemini, craftcrew_proto::capabilities::CapabilitySource::Cli, "")
        };
        assert_eq!(capability_line(&codex), "  Codex:       images ✓  video ✗  Codex's built-in image_gen tool\n");
        assert_eq!(capability_line(&claude), "  Claude Code: images ✗  video ✗  Claude Code has no image or video tool.\n");
        assert_eq!(capability_line(&unknown), "  Gemini:      images ?  video ✗\n");
        let render = vec![
            craftcrew_proto::capabilities::RenderTool { name: "chromium".into(), path: Some("/x/chrome".into()), note: "Google Chrome".into() },
            craftcrew_proto::capabilities::RenderTool { name: "node".into(), path: None, note: "Node.js was not found".into() },
        ];
        let text = describe_capabilities(&Capabilities { agents: vec![claude.clone(), codex], render });
        assert!(
            text.contains("\nPictures and clips from code\n  chromium:    ✓ /x/chrome\n               Google Chrome\n  node:        ✗ not found\n"),
            "{text}"
        );
        assert!(
            text.ends_with("Pictures are made by Codex; no agent makes a video on a subscription, so video prompts are written for your own tool.\n"),
            "{text}"
        );
        let none = describe_capabilities(&Capabilities { agents: vec![claude], render: vec![] });
        assert!(
            none.ends_with("No agent on this computer makes a picture from a prompt: prompts are written for your own image or video tool.\n"),
            "{none}"
        );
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
