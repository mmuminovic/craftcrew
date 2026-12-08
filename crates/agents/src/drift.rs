//! Has an agent CLI moved away from the versions CraftCrew was written and tested with?
//!
//! The CLIs update themselves (`agy` went from 1.4.3 to 1.5.25 on its own), and an adapter is
//! only as right as the version it was checked against. Two things are looked at, for `doctor`:
//!
//! - **The version** against [`tested`]: the oldest and the newest version the adapter's
//!   arguments, fixtures and probes were checked with. Raise `to` after the real-CLI tests of
//!   this crate (`the_installed_…`) passed with a newer CLI (`cargo xtask cli-versions` shows
//!   where each stands).
//! - **The arguments**, with [`probe`]: the CLI is started with exactly what
//!   [`crate::adapter::AgentAdapter::build_command`] gives a task, in every permission mode, and
//!   with an empty stdin. No prompt, so nothing is sent to a model; a tested version answers in
//!   a known way, and a CLI that dropped or renamed a flag says so instead:
//!
//!   | CLI | Answer of a tested version to an empty prompt |
//!   |---|---|
//!   | `claude -p …` | "Input must be provided either through stdin or as a prompt argument", exit 1 |
//!   | `codex exec …` | "No prompt provided via stdin.", exit 1 |
//!   | `agy --input-format stream-json …` | its `init` event on stdout, exit 0 |
//!
//!   `agy` is asked only when it is signed in: without a sign-in it would start its OAuth flow.
//!   Signed in, it opens an empty conversation for each start (416 KB in
//!   `~/.gemini/antigravity-cli/conversations/`); the probe deletes exactly those afterwards
//!   (`agy conversations clean --yes <id>…`, by the ids its `init` events named), and the
//!   daemon keeps the result per version rather than asking each time. What a CLI warns about
//!   on the way (`agy`: "--mode auto is not available for this account") is passed on.

use std::path::Path;
use std::time::Duration;

use craftcrew_proto::drift::{CliCheck, CliProbe, CliStanding, ProbeState};
use craftcrew_proto::ipc::AgentStatus;
use craftcrew_proto::{AgentKind, PermissionMode};
use serde_json::Value;

use crate::adapter::{AgentRunOptions, McpHub, get_adapter};
use crate::spawn::{AgentStdin, SpawnOptions};

/// The oldest and the newest version of a CLI that CraftCrew was tested with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tested {
    pub from: &'static str,
    pub to: &'static str,
}

/// The tested versions of `agent`'s CLI (`docs/ARCHITECTURE.md` › CLI versions names the same).
pub const fn tested(agent: AgentKind) -> Tested {
    match agent {
        AgentKind::Claude => Tested { from: "2.1.296", to: "2.1.339" },
        AgentKind::Codex => Tested { from: "0.162.1", to: "0.171.0" },
        AgentKind::Gemini => Tested { from: "1.4.3", to: "1.5.25" },
    }
}

/// How long one start of the probe may take before it is ended.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(20);

/// The numbers of a version, up to the first part that is not one: `2.1.339` → `[2, 1, 339]`,
/// `1.6.0-beta.2` → `[1, 6, 0]`.
pub fn version_numbers(version: &str) -> Vec<u64> {
    let mut out = Vec::new();
    for part in version.trim().trim_start_matches('v').split('.') {
        let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
        let Ok(n) = digits.parse() else { break };
        out.push(n);
        if digits.len() != part.len() {
            break;
        }
    }
    out
}

/// Where `version` stands against `agent`'s tested range.
pub fn standing(agent: AgentKind, version: Option<&str>) -> CliStanding {
    let numbers = version.map(version_numbers).unwrap_or_default();
    if numbers.is_empty() {
        return CliStanding::Unknown;
    }
    let range = tested(agent);
    if numbers < version_numbers(range.from) {
        CliStanding::Older
    } else if numbers > version_numbers(range.to) {
        CliStanding::Newer
    } else {
        CliStanding::Tested
    }
}

/// The first line of `text` that says something, at most 240 characters.
fn first_line(text: &str) -> Option<String> {
    text.lines().map(str::trim).find(|l| !l.is_empty()).map(|l| l.chars().take(240).collect())
}

/// What a CLI says about an argument it does not take, in the words of the three parsers
/// (commander, clap, Go's `flag`).
const REFUSALS: &[&str] = &["unknown option", "unknown argument", "unexpected argument", "invalid value", "not defined", "unrecognized"];

/// How `agent`'s CLI answered its arguments with an empty stdin: `Ok` with what it warned about
/// when it answered as a tested version does, else what it said instead.
pub fn judge(agent: AgentKind, success: bool, stdout: &str, stderr: &str) -> Result<Vec<String>, String> {
    let said = || {
        let all = format!("{stderr}\n{stdout}");
        // The line that names the argument, before a usage text that follows it.
        all.lines()
            .map(str::trim)
            .find(|l| REFUSALS.iter().any(|r| l.to_ascii_lowercase().contains(r)))
            .map(|l| l.chars().take(240).collect())
            .or_else(|| first_line(&all))
            .unwrap_or_else(|| "it said nothing".to_owned())
    };
    let known = match agent {
        AgentKind::Claude => stdout.contains("Input must be provided") || stderr.contains("Input must be provided"),
        AgentKind::Codex => stdout.contains("No prompt provided") || stderr.contains("No prompt provided"),
        AgentKind::Gemini => {
            success && stdout.lines().any(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v.get("event").and_then(Value::as_str) == Some("init")))
        }
    };
    if !known {
        return Err(said());
    }
    Ok(stderr.lines().filter_map(|l| l.trim().strip_prefix("warning:")).map(|w| w.trim().to_owned()).filter(|w| !w.is_empty()).collect())
}

/// The conversation `agy` opened for a start: the `conversation_id` of its `init` event.
pub fn agy_conversation(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| v.get("event").and_then(Value::as_str) == Some("init"))
        .and_then(|v| v.get("conversation_id").and_then(Value::as_str).map(str::to_owned))
        // An id and nothing else: it becomes an argument of `agy conversations clean`.
        .filter(|id| id.starts_with(|c: char| c.is_ascii_alphanumeric()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}

/// The options of a task as the runner sets them, for a start in `scratch` (made here) that
/// sends nothing: the hub, CraftCrew's instructions, a turn limit, material and the secrets, so
/// every argument a task gets is among the ones checked.
fn probe_options(agent: AgentKind, bin: &Path, scratch: &Path, mode: PermissionMode) -> std::io::Result<AgentRunOptions> {
    let material = scratch.join("material");
    std::fs::create_dir_all(scratch.join(crate::claude::EXCHANGE_DIR))?;
    std::fs::create_dir_all(&material)?;
    let mut opts = AgentRunOptions::new(scratch, scratch, "", mode);
    opts.bin = Some(bin.to_path_buf());
    opts.max_turns = Some(1);
    opts.read_dirs = vec![material];
    opts.secret_dirs = vec![scratch.join("tokens")];
    opts.secret_files = vec![scratch.join("config.toml")];
    opts.mcp_hub = Some(McpHub { craftcrew: scratch.join("craftcrew"), task_id: "probe".to_owned() });
    if agent == AgentKind::Claude {
        let (config, system) = (scratch.join("mcp.json"), scratch.join("system.md"));
        std::fs::write(&config, r#"{"mcpServers":{}}"#)?;
        std::fs::write(&system, "This is a check of the command line. There is no task.\n")?;
        opts.mcp_config_path = Some(config);
        opts.append_system_prompt_file = Some(system);
    }
    Ok(opts)
}

/// Start `agent`'s CLI at `bin` with a task's arguments and an empty stdin, once per permission
/// mode (at the same time), in the folder `scratch`, and judge the answers ([`judge`]).
/// `signed_in`: the CLI is signed in through the subscription; `agy` is asked only then.
/// `extra_env` is laid over the cleaned environment, as for an agent.
pub fn probe(agent: AgentKind, bin: &Path, signed_in: bool, scratch: &Path, extra_env: &[(String, String)]) -> CliProbe {
    let skipped = |why: String| CliProbe { state: ProbeState::Skipped, detail: Some(why), notes: Vec::new() };
    if agent == AgentKind::Gemini && !signed_in {
        return skipped("agy is not signed in, and asking it would start its sign-in".to_owned());
    }
    let answers: Vec<(PermissionMode, Result<crate::auth::Answer, String>)> = std::thread::scope(|s| {
        let threads: Vec<_> = PermissionMode::ALL
            .iter()
            .map(|mode| {
                let run = s.spawn(move || {
                    let dir = scratch.join(mode.to_string());
                    let opts = probe_options(agent, bin, &dir, *mode).map_err(|e| format!("{}: {e}", dir.display()))?;
                    let spec = get_adapter(agent).build_command(&opts);
                    let mut env: Vec<(String, String)> = crate::spawn::path_with_bin_dir(bin).into_iter().collect();
                    env.extend_from_slice(extra_env);
                    let options = SpawnOptions { cwd: Some(dir), stdin: AgentStdin::Bytes(Vec::new()), extra_env: env };
                    crate::auth::ask_with(bin, &spec.args, options, PROBE_TIMEOUT)
                });
                (*mode, run)
            })
            .collect();
        threads.into_iter().map(|(mode, t)| (mode, t.join().unwrap_or_else(|_| Err("the check did not finish".to_owned())))).collect()
    });
    // `agy` opened a conversation for each start: those, and only those, are deleted again.
    if agent == AgentKind::Gemini {
        let opened: Vec<String> = answers.iter().filter_map(|(_, a)| a.as_ref().ok().and_then(|a| agy_conversation(&a.stdout))).collect();
        if !opened.is_empty() {
            let mut args = vec!["conversations", "clean", "--yes"];
            args.extend(opened.iter().map(String::as_str));
            match crate::auth::ask(bin, &args, extra_env) {
                Ok(a) if a.success => {}
                Ok(a) => log::info!("agy: the check's empty conversations were not deleted: {}", first_line(&a.stderr).unwrap_or_default()),
                Err(e) => log::info!("agy: the check's empty conversations were not deleted: {e}"),
            }
        }
    }
    let mut probe = CliProbe { state: ProbeState::Ok, detail: None, notes: Vec::new() };
    let mut unanswered = None;
    for (mode, answer) in answers {
        match answer {
            Err(why) => unanswered = Some(why),
            Ok(a) => match judge(agent, a.success, &a.stdout, &a.stderr) {
                Ok(notes) => probe.notes.extend(notes.into_iter().map(|n| format!("in the \"{}\" mode: {n}", mode.label()))),
                Err(said) if probe.state != ProbeState::Failed => {
                    probe.state = ProbeState::Failed;
                    probe.detail = Some(format!("in the \"{}\" mode it said: {said}", mode.label()));
                }
                Err(_) => {}
            },
        }
    }
    // A start that could not be made or did not end says nothing about the arguments.
    if probe.state == ProbeState::Ok
        && let Some(why) = unanswered
    {
        return CliProbe { notes: probe.notes, ..skipped(why) };
    }
    probe
}

/// `status`'s CLI against the tested versions, with the empty-prompt check in `scratch`
/// ([`probe`]; skipped without a CLI).
pub fn check(status: &AgentStatus, scratch: &Path, extra_env: &[(String, String)]) -> CliCheck {
    let probe = match status.path.as_deref() {
        Some(bin) => probe(status.agent, Path::new(bin), status.ok(), scratch, extra_env),
        None => CliProbe { state: ProbeState::Skipped, detail: Some("the CLI is not installed".to_owned()), notes: Vec::new() },
    };
    unprobed(status, probe)
}

/// `status`'s CLI against the tested versions, with a check made earlier (or none).
pub fn unprobed(status: &AgentStatus, probe: CliProbe) -> CliCheck {
    let range = tested(status.agent);
    CliCheck {
        agent: status.agent,
        version: status.version.clone(),
        tested_from: range.from.to_owned(),
        tested_to: range.to.to_owned(),
        standing: standing(status.agent, status.version.as_deref()),
        probe,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_their_numbers() {
        assert_eq!(version_numbers("2.1.339"), [2, 1, 339]);
        assert_eq!(version_numbers("v1.6.0-beta.2"), [1, 6, 0]);
        assert_eq!(version_numbers("nightly"), Vec::<u64>::new());
        // 2.1.1000 is newer than 2.1.339, which a comparison of the text would not say.
        assert_eq!(standing(AgentKind::Claude, Some("2.1.1000")), CliStanding::Newer);
        for (agent, version, stands) in [
            (AgentKind::Claude, "2.1.296", CliStanding::Tested),
            (AgentKind::Claude, "2.1.339", CliStanding::Tested),
            (AgentKind::Claude, "2.1.295", CliStanding::Older),
            (AgentKind::Claude, "2.2.0", CliStanding::Newer),
            (AgentKind::Codex, "0.162.0", CliStanding::Older),
            (AgentKind::Codex, "0.165.3", CliStanding::Tested),
            (AgentKind::Codex, "0.171.1", CliStanding::Newer),
            (AgentKind::Gemini, "1.2.4", CliStanding::Older),
            (AgentKind::Gemini, "1.5.25", CliStanding::Tested),
            (AgentKind::Gemini, "1.5", CliStanding::Tested),
            (AgentKind::Gemini, "2", CliStanding::Newer),
        ] {
            assert_eq!(standing(agent, Some(version)), stands, "{agent} {version}");
        }
        assert_eq!(standing(AgentKind::Codex, None), CliStanding::Unknown);
        assert_eq!(standing(AgentKind::Codex, Some("unknown")), CliStanding::Unknown);
    }

    #[test]
    fn the_answers_to_an_empty_prompt() {
        // What the installed CLIs said (Claude Code 2.1.339, codex-cli 0.171.0, agy 1.5.25).
        let claude = "Error: Input must be provided either through stdin or as a prompt argument when using --print\n";
        assert_eq!(judge(AgentKind::Claude, false, "", claude), Ok(vec![]));
        assert_eq!(judge(AgentKind::Codex, false, "", "Reading prompt from stdin...\nNo prompt provided via stdin.\n"), Ok(vec![]));
        let init = r#"{"event":"init","conversation_id":"83025ee3-0acb-4595-b0db-dfbe01f70693","init":{"cwd":"/tmp/x","tools":[],"permission_mode":"request-review"}}"#;
        assert_eq!(judge(AgentKind::Gemini, true, init, ""), Ok(vec![]));
        assert_eq!(
            judge(AgentKind::Gemini, true, init, "warning: --mode auto is not available for this account; continuing in the default mode.\n"),
            Ok(vec!["--mode auto is not available for this account; continuing in the default mode.".to_owned()])
        );
        // An argument the CLI does not know, in each parser's words.
        assert_eq!(
            judge(AgentKind::Claude, false, "", "error: unknown option '--strict-mcp-config'\n"),
            Err("error: unknown option '--strict-mcp-config'".into())
        );
        assert_eq!(
            judge(
                AgentKind::Codex,
                false,
                "",
                "error: unexpected argument '--skip-git-repo-check' found\n\n  tip: a similar argument exists\n\nUsage: codex exec [OPTIONS]\n"
            ),
            Err("error: unexpected argument '--skip-git-repo-check' found".into())
        );
        assert_eq!(
            judge(AgentKind::Gemini, false, "", "flags provided but not defined: -sandbox\nUsage of agy:\n  --add-dir  Add a directory\n"),
            Err("flags provided but not defined: -sandbox".into())
        );
        assert_eq!(agy_conversation(init).as_deref(), Some("83025ee3-0acb-4595-b0db-dfbe01f70693"));
        assert_eq!(agy_conversation(r#"{"event":"init","conversation_id":"--older-than"}"#), None, "only an id");
        assert_eq!(agy_conversation(r#"{"event":"result","conversation_id":"abc"}"#), None);
        // Another answer than the known one is a change too; and so is none.
        assert_eq!(
            judge(AgentKind::Gemini, true, r#"{"event":"result","status":"SUCCESS"}"#, ""),
            Err(r#"{"event":"result","status":"SUCCESS"}"#.into())
        );
        assert_eq!(judge(AgentKind::Codex, true, "", ""), Err("it said nothing".into()));
    }
}
