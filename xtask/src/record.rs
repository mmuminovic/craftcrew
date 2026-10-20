//! `cargo xtask record-fixtures`: what the real `claude` and `codex` print, for comparing the
//! hand-written fixtures in `crates/testkit/fixtures/{claude,codex}/` against.
//!
//! Each CLI answers one prompt ("Reply only: OK") read-only, in a temporary folder, through
//! `spawn_agent_process` (no API keys; Codex with `forced_login_method="chatgpt"`), with no MCP
//! server. This spends a tiny bit of the subscription, so it is run by hand, never by `ci`.
//! The output goes to `crates/testkit/fixtures/real/` with the home folder and the temporary
//! folder replaced by `~` and `<cwd>`.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use craftcrew_agents::auth::locate;
use craftcrew_agents::spawn::{AgentStdin, SpawnOptions, path_with_bin_dir, spawn_agent_process};
use craftcrew_proto::AgentKind;

pub const PROMPT: &str = "Reply only: OK";

/// The CLIs recorded. `agy` (Gemini) is not yet: its fixtures are written from its docs.
pub const RECORDED: &[AgentKind] = &[AgentKind::Claude, AgentKind::Codex];

/// The arguments for one read-only answer.
pub fn args(agent: AgentKind) -> Vec<String> {
    let args: &[&str] = match agent {
        AgentKind::Claude => &[
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--permission-mode",
            "plan",
            "--strict-mcp-config",
            "--mcp-config",
            r#"{"mcpServers":{}}"#,
        ],
        AgentKind::Codex => &["exec", "--json", "--sandbox", "read-only", "--skip-git-repo-check", "-"],
        // Not in `RECORDED`.
        AgentKind::Gemini => &[],
    };
    args.iter().map(|a| (*a).to_owned()).collect()
}

struct Recorded {
    version: String,
    stdout: String,
    stderr: String,
    status: String,
}

fn run(bin: &Path, args: &[String], cwd: &Path, stdin: Option<&str>) -> Result<(String, String, String), String> {
    let extra_env = path_with_bin_dir(bin).into_iter().collect();
    let stdin = stdin.map_or(AgentStdin::Null, |s| AgentStdin::Bytes(s.as_bytes().to_vec()));
    let mut p = spawn_agent_process(bin, args, SpawnOptions { cwd: Some(cwd.to_owned()), stdin, extra_env }).map_err(|e| e.to_string())?;
    let mut err_pipe = p.child.stderr.take();
    let err_thread = std::thread::spawn(move || {
        let mut text = Vec::new();
        if let Some(e) = err_pipe.as_mut() {
            let _ = e.read_to_end(&mut text);
        }
        text
    });
    let mut out = Vec::new();
    if let Some(o) = p.child.stdout.as_mut() {
        o.read_to_end(&mut out).map_err(|e| e.to_string())?;
    }
    let status = p.child.wait().map_err(|e| e.to_string())?;
    let err = err_thread.join().unwrap_or_default();
    Ok((String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned(), status.to_string()))
}

fn record(agent: AgentKind, cwd: &Path) -> Result<Recorded, String> {
    let bin = locate(agent).ok_or_else(|| format!("{agent} not found"))?;
    let (version, _, _) = run(&bin, &["--version".to_owned()], cwd, None)?;
    eprintln!("$ {} {}  < \"{PROMPT}\"", bin.display(), args(agent).join(" "));
    let (stdout, stderr, status) = run(&bin, &args(agent), cwd, Some(PROMPT))?;
    Ok(Recorded { version: version.trim().to_owned(), stdout, stderr, status })
}

/// The user's own lists in Claude's `system/init` (plug-ins, skills, slash commands): emptied,
/// they say nothing about the format.
const TRIMMED: &[&str] = &["slash_commands", "skills", "plugins", "capabilities"];

/// `text` with private folders replaced and the user's lists emptied.
fn scrub(text: &str, cwd: &Path) -> String {
    let mut text: String = text
        .lines()
        .map(|line| match serde_json::from_str::<serde_json::Value>(line) {
            Ok(mut v) if v["type"] == "system" && v["subtype"] == "init" => {
                if let Some(map) = v.as_object_mut() {
                    for key in TRIMMED {
                        if let Some(list) = map.get_mut(*key) {
                            *list = serde_json::json!([]);
                        }
                    }
                }
                format!("{v}\n")
            }
            _ => format!("{line}\n"),
        })
        .collect();
    for (path, with) in [(std::fs::canonicalize(cwd).ok(), "<cwd>"), (Some(cwd.to_owned()), "<cwd>")] {
        if let Some(p) = path {
            text = text.replace(&p.display().to_string(), with);
        }
    }
    if let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        text = text.replace(&PathBuf::from(home).display().to_string(), "~");
    }
    text
}

pub fn cmd(root: &Path) -> Result<(), String> {
    let out = root.join("crates/testkit/fixtures/real");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let tmp = std::env::temp_dir().join(format!("craftcrew-record-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let mut summary = Vec::new();
    for agent in RECORDED {
        let r = record(*agent, &tmp);
        let r = match r {
            Ok(r) => r,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&tmp);
                return Err(e);
            }
        };
        let name = agent.as_str();
        for (file, text) in [(format!("{name}.jsonl"), &r.stdout), (format!("{name}.stderr.txt"), &r.stderr)] {
            let path = out.join(file);
            std::fs::write(&path, scrub(text, &tmp)).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        eprintln!("{name}: {} ({}), {} lines", r.version, r.status, r.stdout.lines().count());
        summary.push(format!("{name}\t{}\t{}\t{}", r.version, r.status, args(*agent).join(" ")));
    }
    let _ = std::fs::remove_dir_all(&tmp);
    let path = out.join("versions.txt");
    std::fs::write(&path, format!("{}\n", summary.join("\n"))).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("Recorded in {}", out.display());
    Ok(())
}
