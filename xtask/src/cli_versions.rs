//! `cargo xtask cli-versions [--probe]`: where the agent CLIs installed on this machine stand
//! against the versions CraftCrew was tested with (`craftcrew_agents::drift::tested`).
//!
//! The CLIs update themselves, so this is what to run before a release and after a CLI moved:
//! it names each CLI's version and its standing, and with `--probe` starts each with a task's
//! arguments and an empty prompt, as `craftcrew doctor` does (nothing is sent to a model; `agy`
//! only when it is signed in, and its empty conversations are deleted again). It fails when a
//! CLI is outside its range or does not take the arguments. Not part of `ci`: it depends on
//! what is installed here and on the accounts.
//!
//! To move a range: run the real-CLI tests (`CRAFTCREW_TEST_REAL_CLI=1 cargo test -p craftcrew-agents the_installed`),
//! then set `to` in `crates/agents/src/drift.rs` and the row in `docs/ARCHITECTURE.md` › CLI
//! versions (a test holds the two together).

use craftcrew_agents::{auth, drift};
use craftcrew_proto::AgentKind;
use craftcrew_proto::drift::{CliProbe, CliStanding, ProbeState};

pub const USAGE: &str = "usage: cargo xtask cli-versions [--probe]";

/// One line for a CLI: its name, version, the range and how it stands.
pub fn line(agent: AgentKind, version: Option<&str>, standing: CliStanding) -> String {
    let range = drift::tested(agent);
    let stands = match standing {
        CliStanding::Tested => "tested",
        CliStanding::Newer => "NEWER than tested",
        CliStanding::Older => "OLDER than tested",
        CliStanding::Unknown => "version not read",
    };
    format!("{:<7} {:<10} tested {}–{}: {stands}", auth::bin_name(agent), version.unwrap_or("?"), range.from, range.to)
}

pub fn cmd(args: &[String]) -> Result<(), String> {
    let probe = match args {
        [] => false,
        [one] if one == "--probe" => true,
        _ => return Err(USAGE.to_owned()),
    };
    let scratch = std::env::temp_dir().join(format!("craftcrew-cli-versions-{}", std::process::id()));
    let mut off = Vec::new();
    for agent in AgentKind::ALL {
        let name = auth::bin_name(*agent);
        let status = auth::check(*agent);
        if status.path.is_none() {
            println!("{name:<7} not installed");
            continue;
        }
        let check = if probe {
            drift::check(&status, &scratch.join(name), &[])
        } else {
            drift::unprobed(&status, CliProbe { state: ProbeState::Skipped, detail: Some("not asked: --probe".to_owned()), notes: Vec::new() })
        };
        println!("{}", line(*agent, check.version.as_deref(), check.standing));
        if probe {
            let detail = check.probe.detail.as_deref().unwrap_or_default();
            match check.probe.state {
                ProbeState::Ok => println!("        takes a task's arguments in every permission mode"),
                ProbeState::Failed => println!("        DOES NOT take a task's arguments: {detail}"),
                ProbeState::Skipped => println!("        arguments not checked: {detail}"),
            }
            for note in &check.probe.notes {
                println!("        note: {note}");
            }
        }
        if matches!(check.standing, CliStanding::Newer | CliStanding::Older) || check.broken() {
            off.push(name);
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    if off.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "outside the tested versions or not taking the arguments: {}. Run `CRAFTCREW_TEST_REAL_CLI=1 cargo test -p craftcrew-agents the_installed`, then move the range in crates/agents/src/drift.rs and docs/ARCHITECTURE.md › CLI versions.",
            off.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_names_the_version_the_range_and_the_standing() {
        assert_eq!(line(AgentKind::Codex, Some("0.171.0"), CliStanding::Tested), "codex   0.171.0    tested 0.162.1–0.171.0: tested");
        assert_eq!(line(AgentKind::Gemini, Some("1.6.0"), CliStanding::Newer), "agy     1.6.0      tested 1.4.3–1.5.25: NEWER than tested");
        assert_eq!(line(AgentKind::Claude, None, CliStanding::Unknown), "claude  ?          tested 2.1.296–2.1.339: version not read");
        assert_eq!(cmd(&["--all".to_owned()]), Err(USAGE.to_owned()));
    }
}
