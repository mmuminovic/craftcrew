//! The permission flags against the installed `claude` and `codex`: every flag and value
//! `permission_args` uses must be in their `--help`. Skipped when a CLI is not on PATH. Only
//! `--help` and `codex login status` run: nothing spends the subscription.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io::Read as _;
use std::path::{Path, PathBuf};

use craftcrew_agents::permissions::{PermissionArgsOpts, permission_args};
use craftcrew_agents::spawn::{SpawnOptions, spawn_agent_process};
use craftcrew_proto::{AgentKind, PermissionMode};

fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

/// stdout and stderr of `bin args`, run as an agent is.
fn run(bin: &Path, args: &[&str]) -> String {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    // The folder of a Node CLI must be on PATH for `#!/usr/bin/env node`.
    let path = format!("{}:{}", bin.parent().unwrap().display(), std::env::var("PATH").unwrap_or_default());
    let mut p = spawn_agent_process(bin, &args, SpawnOptions { extra_env: vec![("PATH".into(), path)], ..Default::default() }).unwrap();
    let mut out = String::new();
    p.child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
    p.child.stderr.take().unwrap().read_to_string(&mut out).unwrap();
    p.child.wait().unwrap();
    out
}

/// Every argument of every mode, new session and resume.
fn all_args(agent: AgentKind, is_resume: bool) -> Vec<String> {
    let opts = PermissionArgsOpts { workspace_dir: Path::new("/Users/ana/CraftCrew"), is_resume };
    PermissionMode::ALL.iter().flat_map(|m| permission_args(agent, *m, &opts)).collect()
}

/// `--flag` is in `help` as a word of its own.
fn has_flag(help: &str, flag: &str) -> bool {
    help.split(|c: char| c.is_whitespace() || c == ',').any(|w| w == flag)
}

#[test]
fn claude_knows_every_flag_and_value() {
    let Some(claude) = on_path("claude") else {
        eprintln!("claude is not on PATH: test skipped");
        return;
    };
    let help = run(&claude, &["--help"]);
    let args = all_args(AgentKind::Claude, false);
    for flag in args.iter().filter(|a| a.starts_with("--")) {
        assert!(has_flag(&help, flag), "claude --help has no {flag}");
    }
    for (flag, value) in args.windows(2).filter_map(|w| Some((w.first()?, w.get(1)?))) {
        if flag == "--permission-mode" || flag == "--permission-prompts" {
            assert!(help.contains(&format!("\"{value}\"")), "claude --help: {flag} does not offer \"{value}\"");
        }
    }
    assert_eq!(all_args(AgentKind::Claude, true), args, "resuming changes nothing for Claude");
}

#[test]
fn codex_knows_every_flag_and_value() {
    let Some(codex) = on_path("codex") else {
        eprintln!("codex is not on PATH: test skipped");
        return;
    };
    let exec = run(&codex, &["exec", "--help"]);
    let resume = run(&codex, &["exec", "resume", "--help"]);
    for (help, args, what) in [(&exec, all_args(AgentKind::Codex, false), "exec"), (&resume, all_args(AgentKind::Codex, true), "exec resume")] {
        for flag in args.iter().filter(|a| a.starts_with('-')) {
            assert!(has_flag(help, flag), "codex {what} --help has no {flag}");
        }
        for (flag, value) in args.windows(2).filter_map(|w| Some((w.first()?, w.get(1)?))) {
            if flag == "--sandbox" {
                assert!(help.contains("possible values:") && has_flag(help, value), "codex {what} --help: --sandbox does not offer {value}");
            }
        }
    }
    // The `-c` settings of a resume: Codex refuses an unknown value of a known key, so loading
    // the configuration with them (`login status`) proves both.
    let settings: Vec<String> = all_args(AgentKind::Codex, true);
    let mut check: Vec<&str> = settings.iter().filter(|a| a.starts_with("-c") || a.contains('=')).map(String::as_str).collect();
    check.extend(["login", "status"]);
    let out = run(&codex, &check);
    assert!(!out.contains("Error loading configuration"), "codex does not accept {settings:?}: {out}");
    // And it does refuse a wrong value, so the check above means something.
    let out = run(&codex, &["-c", "approvals_reviewer=\"bogus\"", "login", "status"]);
    assert!(out.contains("Error loading configuration"), "{out}");
}

/// `agy` is not installed here, so its flags are checked against its docs: each one is a flag the
/// headless or modes page names, with a documented value. With `agy` on PATH, its `--help` too.
#[test]
fn gemini_uses_only_documented_flags() {
    const DOCUMENTED: &[&str] = &["--mode", "--sandbox", "--dangerously-skip-permissions"];
    for is_resume in [false, true] {
        let args = all_args(AgentKind::Gemini, is_resume);
        for flag in args.iter().filter(|a| a.starts_with("--")) {
            assert!(DOCUMENTED.contains(&flag.as_str()), "{flag}");
        }
        for (flag, value) in args.windows(2).filter_map(|w| Some((w.first()?, w.get(1)?))) {
            if flag == "--mode" {
                assert!(["plan", "accept-edits", "auto"].contains(&value.as_str()), "--mode {value}");
            }
        }
    }
    let opts = PermissionArgsOpts { workspace_dir: Path::new("/Users/ana/CraftCrew"), is_resume: false };
    assert_eq!(permission_args(AgentKind::Gemini, PermissionMode::Read, &opts), ["--mode", "plan", "--sandbox"]);
    assert_eq!(permission_args(AgentKind::Gemini, PermissionMode::Standard, &opts), ["--mode", "accept-edits", "--sandbox"]);
    assert_eq!(permission_args(AgentKind::Gemini, PermissionMode::Auto, &opts), ["--mode", "auto"]);
    assert_eq!(permission_args(AgentKind::Gemini, PermissionMode::Dangerous, &opts), ["--dangerously-skip-permissions"]);
    let Some(agy) = on_path("agy") else {
        eprintln!("agy is not on PATH: --help not checked");
        return;
    };
    let help = run(&agy, &["--help"]);
    for flag in DOCUMENTED {
        assert!(has_flag(&help, flag), "agy --help has no {flag}");
    }
}
