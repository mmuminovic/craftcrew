//! Material folders and files (`craftcrew run --folder`): checked by the daemon, stored with the
//! task, read by the agent (`--add-dir`, a listing in its instructions), opened by the apps in place,
//! kept by a continuation; a folder an app cannot read is refused up front.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::PathBuf;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{Task, TaskFilter, list_tasks};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

/// The material: a concert folder with a logo and a photo in a subfolder, and a notes folder.
fn material(s: &Sandbox) -> (PathBuf, PathBuf) {
    let concert = s.tmp.path().join("Pictures/Concert");
    std::fs::create_dir_all(concert.join("raw")).unwrap();
    std::fs::write(concert.join("logo.svg"), "<svg/>").unwrap();
    std::fs::write(concert.join("raw/stage.jpg"), vec![0u8; 3000]).unwrap();
    std::fs::write(concert.join(".DS_Store"), "x").unwrap();
    let notes = s.tmp.path().join("Notes");
    std::fs::create_dir_all(&notes).unwrap();
    std::fs::write(notes.join("brief.txt"), "Sarajevo Jazz").unwrap();
    (concert.canonicalize().unwrap(), notes.canonicalize().unwrap())
}

fn lab() -> (Sandbox, PathBuf, PathBuf) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let (concert, notes) = material(&s);
    s.craftcrew(&["daemon", "--stop"]);
    let open = json!([{"tool": "app_call", "arguments": {"app": "vectorcraft", "method": "app.open", "params": {"path": concert.join("logo.svg")}}}]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).env("FAKE_MCP_CALLS", open.to_string()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    (s, concert, notes)
}

fn tasks(s: &Sandbox) -> Vec<Task> {
    let mut all = Db::open(s.home().join("craftcrew.db")).unwrap().with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    all.reverse();
    all
}

fn runs(s: &Sandbox) -> Vec<Value> {
    std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

#[test]
fn the_agent_reads_and_the_apps_open_the_material() {
    let (s, concert, notes) = lab();
    let (c, n) = (concert.display().to_string(), notes.display().to_string());
    s.ok(&["run", "Make a poster from the material", "--apps", "vectorcraft", "--folder", &c, "--folder", &n, "--folder", &c]);
    let all = tasks(&s);
    assert_eq!(all[0].folders, [concert.clone(), notes.clone()], "each once, absolute");
    // The agent may read them…
    let argv: Vec<String> = runs(&s)[0]["argv"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_owned()).collect();
    let added: Vec<&str> = argv.windows(2).filter(|w| w[0] == "--add-dir").map(|w| w[1].as_str()).collect();
    assert!(added.contains(&c.as_str()) && added.contains(&n.as_str()), "{argv:?}");
    // …but not edit them (`--add-dir` alone would let `acceptEdits` write there), and it is kept
    // away from CraftCrew's tokens and settings.
    let denied: Vec<&str> =
        argv.iter().skip_while(|a| *a != "--disallowedTools").skip(1).take_while(|a| !a.starts_with("--")).map(String::as_str).collect();
    for rule in [format!("Edit(/{c}/**)"), format!("Write(/{c}/**)"), format!("Edit(/{n}/**)"), format!("Write(/{n}/**)")] {
        assert!(denied.contains(&rule.as_str()), "{rule}: {denied:?}");
    }
    let home = s.home().display().to_string();
    for rule in [
        format!("Read(/{home}/tokens/**)"),
        format!("Write(/{home}/tokens/**)"),
        format!("Read(/{home}/config.toml)"),
        format!("Edit(/{home}/config.toml)"),
    ] {
        assert!(denied.contains(&rule.as_str()), "{rule}: {denied:?}");
    }
    assert_eq!(denied.first(), Some(&"Bash"));
    // …knows what is in them without looking, and that they stay as they are.
    let system = std::fs::read_to_string(s.home().join(format!("prompts/{}.system.md", all[0].id))).unwrap();
    assert!(system.contains("## Material") && system.contains("never change, move or delete them"), "{system}");
    assert!(
        system.contains(&format!("### `{c}`")) && system.contains("- `logo.svg` (6 B)") && system.contains("- `raw/stage.jpg` (3 KB)"),
        "{system}"
    );
    assert!(system.contains("- `brief.txt`") && !system.contains(".DS_Store"), "{system}");
    // The app opened the file where it is.
    let opened: Vec<String> = s
        .app_requests()
        .iter()
        .filter(|r| r["request"]["method"] == "app.open")
        .filter_map(|r| r["request"]["params"]["path"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(opened, [concert.join("logo.svg").display().to_string()]);
    assert_eq!(std::fs::read_to_string(concert.join("logo.svg")).unwrap(), "<svg/>", "the original stays");
    // Shown with the task, and kept by a continuation.
    let shown = s.ok(&["show", &all[0].id]);
    assert!(shown.contains(&format!("material:     {c}")) && shown.contains(&format!("material:     {n}")), "{shown}");
    s.ok(&["continue", &all[0].id, "Now a square version"]);
    assert_eq!(tasks(&s)[1].folders, [concert, notes]);
    let two = runs(&s);
    let resumed: Vec<&str> = two[1]["argv"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(resumed.contains(&format!("Edit(/{c}/**)").as_str()), "a continuation keeps the rules: {resumed:?}");
    // "Dangerously skip permissions" is complete: the material is added, and no rule at all.
    s.ok(&["run", "Anything goes", "--apps", "vectorcraft", "--folder", &c, "--dangerously-skip-permissions"]);
    let all_runs = runs(&s);
    let dangerous: Vec<&str> = all_runs[2]["argv"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(dangerous.last(), Some(&"--dangerously-skip-permissions"), "{dangerous:?}");
    assert!(dangerous.windows(2).any(|w| w[0] == "--add-dir" && w[1] == c), "{dangerous:?}");
    assert!(!dangerous.iter().any(|a| a.contains("disallowed") || a.contains("(/")), "{dangerous:?}");
}

/// Codex is kept from CraftCrew's tokens and settings in every mode but the dangerous one, for a
/// new and a continued task: its permission profile denies both paths (as the daemon has them and
/// as they really are), never beside `--sandbox`, which would leave the profile out.
#[test]
fn codex_is_kept_from_the_tokens_and_the_settings() {
    let (s, _, _) = lab();
    let argv = |run: &Value| -> Vec<String> { run["argv"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_owned()).collect() };
    let home = s.home().display().to_string();
    let real = s.home().canonicalize().unwrap().display().to_string();
    let exchange = s.workspace().join("exchange").display().to_string();
    let banned = |args: &[String], what: &str, parent: &str| {
        let profile: Vec<&String> = args.iter().filter(|a| a.starts_with("permissions.craftcrew=")).collect();
        assert_eq!(profile.len(), 1, "{what}: {args:?}");
        assert!(profile[0].starts_with(&format!("permissions.craftcrew={{extends=\"{parent}\",filesystem={{")), "{what}: {profile:?}");
        for home in [&home, &real] {
            for secret in ["tokens", "config.toml"] {
                assert!(profile[0].contains(&format!("\"{home}/{secret}\"=\"deny\"")), "{what}: {home}/{secret}: {profile:?}");
            }
        }
        assert_eq!(profile[0].contains(&format!("\"{exchange}\"=\"write\"")), parent == ":workspace", "{what}: {profile:?}");
        assert!(args.windows(2).any(|w| w[0] == "-c" && w[1] == "default_permissions=\"craftcrew\""), "{what}: {args:?}");
        assert!(!args.iter().any(|a| a == "--sandbox"), "{what}: {args:?}");
    };
    s.ok(&["run", "Make a poster", "--agent", "codex", "--apps", "vectorcraft"]);
    s.ok(&["run", "Look at the poster", "--agent", "codex", "--apps", "vectorcraft", "--read-only"]);
    s.ok(&["run", "Make a poster", "--agent", "codex", "--apps", "vectorcraft", "--permissions", "auto"]);
    let first = tasks(&s)[0].id.clone();
    s.ok(&["continue", &first, "Now a square version"]);
    s.ok(&["run", "Anything goes", "--agent", "codex", "--apps", "vectorcraft", "--dangerously-skip-permissions"]);
    let all = runs(&s);
    assert_eq!(all.len(), 5);
    let (standard, read, auto, resumed, dangerous) = (argv(&all[0]), argv(&all[1]), argv(&all[2]), argv(&all[3]), argv(&all[4]));
    banned(&standard, "standard", ":workspace");
    assert!(standard.windows(2).any(|w| w[0] == "-c" && w[1] == "sandbox_mode=\"workspace-write\""), "{standard:?}");
    banned(&read, "read", ":read-only");
    assert!(read.windows(2).any(|w| w[0] == "-c" && w[1] == "sandbox_mode=\"read-only\""), "{read:?}");
    banned(&auto, "auto", ":workspace");
    assert!(auto.contains(&"--approve-for-me".to_owned()), "{auto:?}");
    banned(&resumed, "continued", ":workspace");
    assert!(resumed.contains(&"resume".to_owned()), "{resumed:?}");
    // "Dangerously skip permissions" is complete: no profile, no ban.
    assert!(dangerous.contains(&"--dangerously-bypass-approvals-and-sandbox".to_owned()), "{dangerous:?}");
    assert!(!dangerous.iter().any(|a| a.contains("permissions") || a.contains("deny") || a.contains("sandbox_mode")), "{dangerous:?}");
}

#[test]
fn a_folder_the_apps_cannot_read_is_refused() {
    let (s, _, _) = lab();
    // Outside VectorCraft's read root (the sandbox's home).
    let elsewhere = tempfile::tempdir().unwrap();
    let out = s.craftcrew(&["run", "x", "--apps", "vectorcraft", "--folder", elsewhere.path().to_str().unwrap()]);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success());
    assert!(err.contains("VectorCraft reads files only below") && err.contains("apps.vectorcraft.automation_read_roots"), "{err}");
    // Not there.
    let out = s.craftcrew(&["run", "x", "--apps", "vectorcraft", "--folder", "/no/such/folder"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("--folder /no/such/folder"), "{out:?}");
    assert!(tasks(&s).is_empty());
    // Allowed once it is a read root.
    s.ok(&["config", "set", "apps.vectorcraft.automation_read_roots", elsewhere.path().to_str().unwrap()]);
    s.ok(&["run", "x", "--apps", "vectorcraft", "--folder", elsewhere.path().to_str().unwrap()]);
    assert_eq!(tasks(&s).len(), 1);
}

#[test]
fn a_file_is_material_too() {
    let (s, concert, _) = lab();
    let file = concert.join("logo.svg");
    let f = file.display().to_string();
    s.ok(&["run", "Trace the logo", "--apps", "vectorcraft", "--folder", &f]);
    let all = tasks(&s);
    assert_eq!(all[0].folders, [file]);
    // The agent may read its folder and knows its size.
    let argv: Vec<String> = runs(&s)[0]["argv"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_owned()).collect();
    let added: Vec<&str> = argv.windows(2).filter(|w| w[0] == "--add-dir").map(|w| w[1].as_str()).collect();
    assert!(added.contains(&concert.display().to_string().as_str()), "{argv:?}");
    let system = std::fs::read_to_string(s.home().join(format!("prompts/{}.system.md", all[0].id))).unwrap();
    assert!(system.contains(&format!("### `{f}`\n\nA file (6 B)")), "{system}");
}
