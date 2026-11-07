//! `cargo xtask smoke`: the whole chain with the real apps (VectorCraft, PhotoCraft) and the real
//! agents on the user's subscriptions. Run by hand only (it spends a little of both
//! subscriptions), never from `cargo xtask ci`.
//!
//! 1. Before anything: VectorCraft and PhotoCraft must not be running. One opened without
//!    CraftCrew's channel (or running at all) stops the smoke with a message; the user's app is
//!    never restarted or quit.
//! 2. `craftcrew doctor`: both agents signed in through the subscription, both apps installed.
//! 3. Both apps started with CraftCrew's channel, each with an isolated profile
//!    (`VECTORCRAFT_CONFIG_DIR`, `PHOTOCRAFT_CONFIG_DIR` → a temporary folder) and CraftCrew's own
//!    `CRAFTCREW_HOME` / `CRAFTCREW_WORKSPACE` in the same temporary folder.
//! 4. A read-only prompt in both apps, once with Claude and once with Codex (`--read-only`,
//!    `per_app`).
//! 5. A standard task (Claude): a NEW VectorCraft document, a rectangle, a PNG exported into the
//!    task folder, a screenshot.
//! 6. The same with Codex and `--dangerously-skip-permissions`.
//! 7. Checks: screenshots and exported PNGs in the task folders, `dangerous_run` in the audit, the
//!    user's own app profiles untouched.
//! 8. The apps the smoke started are closed; the result is appended to `docs/SMOKE.md`.
//!
//! Between 2 and 3, the newer apps ([`HEADLESS_APPS`]) that are installed are checked headless
//! only: `craftcrew app <app> commands --headless` reads each one's command list from its
//! `<app>-cli` with a scratch `HOME`. Their windows are never opened; an app that is not installed
//! or has no CLI is only noted. This step does not stop the chain.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use serde_json::Value;

const APPS: &[&str] = &["vectorcraft", "photocraft"];

/// The apps added with the plan "New ArtCraft apps", checked only headless through their CLI.
const HEADLESS_APPS: &[&str] = &["deckcraft", "gridcraft", "wordcraft", "pdfcraft", "cadcraft", "solidcraft", "texturecraft", "materialcraft"];

const READ_ONLY_PROMPT: &str = "This is a read-only check. Call apps_list, then app_inspect for your app, and in one \
sentence say what is open in it. Do not change anything.";

const DRAW_PROMPT: &str = "In VectorCraft create a NEW document (command file.new). Draw one rectangle in it. Then \
export the document as PNG into this task's folder (workspace_info gives the path) named rectangle.png and take a \
screenshot (app_screenshot). Do not open, close or save any other documents. At the end, write the path to the PNG.";

struct Step {
    name: String,
    ok: bool,
    detail: String,
    took: Duration,
}

struct Smoke {
    craftcrew: PathBuf,
    dir: PathBuf,
    steps: Vec<Step>,
    tasks: Vec<String>,
}

impl Smoke {
    fn env(&self) -> Vec<(String, String)> {
        let p = |n: &str| self.dir.join(n).display().to_string();
        vec![
            ("CRAFTCREW_HOME".into(), p("h")),
            ("CRAFTCREW_WORKSPACE".into(), p("w")),
            ("VECTORCRAFT_CONFIG_DIR".into(), p("vectorcraft-profile")),
            ("PHOTOCRAFT_CONFIG_DIR".into(), p("photocraft-profile")),
        ]
    }

    /// `craftcrew args`, its output shown as it comes and returned.
    fn craftcrew(&self, args: &[&str]) -> (bool, String) {
        eprintln!("$ craftcrew {}", args.join(" "));
        let child =
            Command::new(&self.craftcrew).args(args).envs(self.env()).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
        let out = match child.and_then(|c| c.wait_with_output()) {
            Ok(out) => out,
            Err(e) => return (false, format!("craftcrew did not start: {e}")),
        };
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        eprint!("{text}");
        (out.status.success(), text)
    }

    fn json(&self, args: &[&str]) -> Result<Value, String> {
        let (ok, text) = self.craftcrew(args);
        if !ok {
            return Err(text);
        }
        serde_json::from_str(&text).map_err(|e| format!("{e}: {text}"))
    }

    fn step(&mut self, name: &str, f: impl FnOnce(&mut Self) -> Result<String, String>) -> bool {
        eprintln!("\n=== {name}");
        let started = Instant::now();
        let result = f(self);
        let ok = result.is_ok();
        let detail = result.unwrap_or_else(|e| e);
        eprintln!("=== {name}: {}", if ok { "OK" } else { "FAILED" });
        self.steps.push(Step { name: name.to_owned(), ok, detail, took: started.elapsed() });
        ok
    }

    /// The newest `n` tasks (oldest first).
    fn newest(&self, n: usize) -> Result<Vec<Value>, String> {
        let list = self.json(&["tasks", "--json", "--limit", &n.to_string()])?;
        let mut tasks: Vec<Value> = list.as_array().cloned().unwrap_or_default();
        tasks.reverse();
        Ok(tasks)
    }

    /// `craftcrew run …`, then every task of it must be done and must have reached its app through the
    /// hub (a `[app·agent] → app …` line: an agent that could not reach CraftCrew's MCP server
    /// still ends "done", saying it could not).
    fn run_and_check(&mut self, args: &[&str], expect: usize) -> Result<(Vec<Value>, String), String> {
        let mut all = vec!["run"];
        all.extend_from_slice(args);
        let (ok, text) = self.craftcrew(&all);
        let tasks = self.newest(expect)?;
        for t in &tasks {
            if let Some(id) = t["id"].as_str() {
                self.tasks.push(id.to_owned());
            }
        }
        if !ok {
            return Err(format!("craftcrew run failed:\n{}", tail(&text, 25)));
        }
        let mut infos = Vec::new();
        for t in &tasks {
            let id = t["id"].as_str().unwrap_or_default();
            let info = self.json(&["show", id, "--json"])?;
            if info["state"] != "done" {
                return Err(format!("task {id}: {} ({})", info["state"], info["error"]));
            }
            let agent = info["agent"].as_str().unwrap_or("?");
            for app in info["apps"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                if !text.contains(&format!("[{app}·{agent}] → {app} ")) {
                    return Err(format!("task {id}: {agent} did not reach the app {app} through CraftCrew: {}", info["final_text"]));
                }
            }
            infos.push(info);
        }
        Ok((infos, text))
    }
}

fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    all.get(all.len().saturating_sub(lines)..).unwrap_or_default().join("\n")
}

/// Every file under `path` with its modification time (a missing path: empty).
fn snapshot(path: &Path) -> BTreeMap<PathBuf, SystemTime> {
    let mut out = BTreeMap::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(p) = stack.pop() {
        let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
        if meta.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&p) {
                stack.extend(entries.filter_map(Result::ok).map(|e| e.path()));
            }
        } else if let Ok(m) = meta.modified() {
            out.insert(p, m);
        }
    }
    out
}

/// The user's own profiles of the two apps (what an isolated profile must leave alone).
fn user_profiles() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    vec![
        home.join("Library/Application Support/VectorCraft"),
        home.join("Library/Application Support/PhotoCraft"),
        home.join("Library/Preferences/ai.storyteller.photocraft.plist"),
        home.join("Library/Preferences/ai.storyteller.vectorcraft.plist"),
    ]
}

/// PNG files in a task folder: exported ones (in the folder) and screenshots (`screenshots/`).
fn pngs(dir: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let list = |d: &Path| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(d)
            .map(|r| r.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "png")).collect())
            .unwrap_or_default();
        v.sort();
        v
    };
    (list(dir), list(&dir.join("screenshots")))
}

fn is_png(path: &Path) -> bool {
    std::fs::read(path).is_ok_and(|b| b.starts_with(b"\x89PNG"))
}

/// A drawing task's results: an exported PNG and at least one screenshot.
fn drawn(info: &Value) -> Result<String, String> {
    let dir = PathBuf::from(info["workdir"].as_str().unwrap_or_default());
    let (exported, shots) = pngs(&dir);
    let exported: Vec<&PathBuf> = exported.iter().filter(|p| is_png(p)).collect();
    if exported.is_empty() {
        return Err(format!("no exported PNG in {}", dir.display()));
    }
    if shots.is_empty() {
        return Err(format!("no screenshot in {}", dir.join("screenshots").display()));
    }
    Ok(format!(
        "exported: {}; screenshots: {}",
        exported.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "),
        shots.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
    ))
}

fn running_apps() -> Vec<String> {
    let Ok(out) = Command::new("/bin/ps").args(["-axww", "-o", "command="]).output() else { return Vec::new() };
    let ps = String::from_utf8_lossy(&out.stdout).into_owned();
    ["VectorCraft", "PhotoCraft"]
        .iter()
        .filter(|name| ps.lines().any(|l| l.contains(&format!("/{name}.app/Contents/MacOS/{name}"))))
        .map(|n| (*n).to_owned())
        .collect()
}

pub fn cmd(root: &Path) -> Result<(), String> {
    // Before anything: the user's own apps are left alone.
    let running = running_apps();
    if !running.is_empty() {
        return Err(format!(
            "{} already running. The smoke uses only apps that are not running, so it does not touch your work (it never \
             restarts or quits an app opened without CraftCrew's channel). Quit it and run the smoke again.",
            running.join(" and ")
        ));
    }
    let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["build", "-p", "craftcrew"])
        .current_dir(root)
        .status()
        .map_err(|e| format!("cargo build: {e}"))?;
    if !status.success() {
        return Err("cargo build -p craftcrew failed".into());
    }
    let dir = std::env::temp_dir().join(format!("craftcrew-smoke-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut smoke = Smoke { craftcrew: root.join("target/debug/craftcrew"), dir: dir.clone(), steps: Vec::new(), tasks: Vec::new() };
    let profiles_before: Vec<_> = user_profiles().iter().map(|p| snapshot(p)).collect();
    let started_at = SystemTime::now();
    let mut started_apps = Vec::new();

    let ok = smoke.step("craftcrew doctor: subscriptions and apps", |s| {
        let report = s.json(&["doctor", "--json"])?;
        let agents = report["agents"].as_array().cloned().unwrap_or_default();
        let mut found = Vec::new();
        for a in &agents {
            if a["login"] != "subscription" {
                return Err(format!("{}: {}", a["agent"], a["problem"]));
            }
            found.push(format!(
                "{} {} ({})",
                a["agent"].as_str().unwrap_or("?"),
                a["version"].as_str().unwrap_or("?"),
                a["auth_method"].as_str().unwrap_or("?")
            ));
        }
        for app in APPS {
            let a = report["apps"].as_array().and_then(|l| l.iter().find(|x| x["app"] == *app)).cloned().unwrap_or_default();
            if a["installed"] != true {
                return Err(format!("{app} is not installed"));
            }
            found.push(format!("{app} {}", a["version"].as_str().unwrap_or("?")));
        }
        Ok(found.join(", "))
    });
    if ok {
        // Not part of the chain: it opens no window and spends no subscription.
        smoke.step("the newer apps' command lists, headless (no window)", headless_lists);
    }
    let ok = ok
        && smoke.step("VectorCraft and PhotoCraft with the channel (isolated profile)", |s| {
            s.craftcrew(&["config", "set", "approval_timeout_s", "60"]);
            let mut out = Vec::new();
            for app in APPS {
                let status = s.json(&["apps", "status", app, "--json"])?;
                match status["state"].as_str() {
                    Some("running_without_channel") => {
                        return Err(format!(
                            "{app} is open without CraftCrew's channel; the smoke does not restart it. Quit it and run the smoke again."
                        ));
                    }
                    Some("not_running") => {}
                    other => return Err(format!("{app}: unexpected state {other:?}")),
                }
                let (ok, text) = s.craftcrew(&["apps", "start", app]);
                if !ok {
                    return Err(text);
                }
                started_apps.push((*app).to_owned());
                out.push(text.lines().next().unwrap_or_default().to_owned());
            }
            Ok(out.join("; "))
        });
    let ok = ok
        && smoke.step("read-only, both apps, Claude", |s| {
            let (infos, _) =
                s.run_and_check(&[READ_ONLY_PROMPT, "--apps", "vectorcraft,photocraft", "--mode", "per_app", "--agent", "claude", "--read-only"], 2)?;
            Ok(infos
                .iter()
                .map(|i| format!("{}: {}", i["id"].as_str().unwrap_or("?"), i["final_text"].as_str().unwrap_or("").trim()))
                .collect::<Vec<_>>()
                .join(" | "))
        });
    let ok = ok
        && smoke.step("read-only, both apps, Codex", |s| {
            let (infos, _) =
                s.run_and_check(&[READ_ONLY_PROMPT, "--apps", "vectorcraft,photocraft", "--mode", "per_app", "--agent", "codex", "--read-only"], 2)?;
            Ok(infos
                .iter()
                .map(|i| format!("{}: {}", i["id"].as_str().unwrap_or("?"), i["final_text"].as_str().unwrap_or("").trim()))
                .collect::<Vec<_>>()
                .join(" | "))
        });
    let ok = ok
        && smoke.step("standard: new VectorCraft document, rectangle, PNG (Claude)", |s| {
            let (infos, text) = s.run_and_check(&[DRAW_PROMPT, "--apps", "vectorcraft", "--agent", "claude"], 1)?;
            // The standard mode gives Claude no shell.
            if let Some(line) = text.lines().find(|l| l.contains("] → Bash")) {
                return Err(format!("the standard mode let Bash through: {line}"));
            }
            infos.first().map_or_else(|| Err("no task".into()), drawn)
        });
    let ok = ok
        && smoke.step("dangerously skip permissions: the same (Codex)", |s| {
            let (infos, _) = s.run_and_check(&[DRAW_PROMPT, "--apps", "vectorcraft", "--agent", "codex", "--dangerously-skip-permissions"], 1)?;
            let result = infos.first().map_or_else(|| Err("no task".into()), drawn)?;
            let audit = s.json(&["audit", "--dangerous", "--json"])?;
            let id = infos.first().and_then(|i| i["id"].as_str()).unwrap_or_default();
            if !audit.as_array().is_some_and(|a| a.iter().any(|r| r["task_id"] == id)) {
                return Err(format!("no dangerous_run record for {id} in the audit"));
            }
            Ok(format!("{result}; audit: dangerous_run for {id}"))
        });
    let _ = ok;

    // Close what the smoke started (its own new documents only: the profiles are isolated).
    for app in &started_apps {
        smoke.craftcrew(&["apps", "stop", app, "--force"]);
    }
    smoke.craftcrew(&["daemon", "--stop"]);

    smoke.step("the user's app profiles untouched", |_| {
        let mut changed = Vec::new();
        for (path, before) in user_profiles().iter().zip(&profiles_before) {
            let after = snapshot(path);
            for (file, time) in &after {
                if before.get(file) != Some(time) && *time >= started_at {
                    changed.push(file.display().to_string());
                }
            }
        }
        if changed.is_empty() {
            Ok(format!("{} files in the profiles, none changed", profiles_before.iter().map(BTreeMap::len).sum::<usize>()))
        } else {
            Err(format!("changed: {}", changed.join(", ")))
        }
    });

    let report = write_report(root, &smoke)?;
    eprintln!("\n{report}");
    if smoke.steps.iter().all(|s| s.ok) { Ok(()) } else { Err(format!("smoke failed; results are in docs/SMOKE.md, files in {}", dir.display())) }
}

/// Each installed app of [`HEADLESS_APPS`]: its command list read headless from its CLI. Not
/// installed or without a CLI is noted, not a failure; a CLI that does not answer is.
fn headless_lists(s: &mut Smoke) -> Result<String, String> {
    let mut found = Vec::new();
    let mut failed = Vec::new();
    for app in HEADLESS_APPS {
        let status = s.json(&["apps", "status", app, "--json"])?;
        if status["installed"] != true {
            found.push(format!("{app}: not installed"));
            continue;
        }
        let version = status["version"].as_str().unwrap_or("?");
        if status["cli_version"].is_null() {
            found.push(format!("{app} {version}: no {app}-cli (`craftcrew install-cli {app}`)"));
            continue;
        }
        match s.json(&["app", app, "commands", "--headless", "--json"]) {
            Ok(list) => found.push(format!("{app} {version}: {} commands", list["total"].as_u64().unwrap_or(0))),
            Err(e) => failed.push(format!("{app} {version}: {}", tail(&e, 3))),
        }
    }
    if failed.is_empty() { Ok(found.join("; ")) } else { Err(format!("{}; ok: {}", failed.join("; "), found.join("; "))) }
}

/// Append this run to `docs/SMOKE.md`; returns the section.
fn write_report(root: &Path, smoke: &Smoke) -> Result<String, String> {
    let date = Command::new("/bin/date")
        .args(["-u", "+%Y-%m-%d %H:%M UTC"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default();
    let mut text = format!(
        "\n## {date} — `cargo xtask smoke`: the whole chain with the real apps and subscriptions\n\n\
         Temporary folder: `{}` (`CRAFTCREW_HOME`, `CRAFTCREW_WORKSPACE`, isolated app profiles).\n\n\
         | step | result | duration | details |\n|---|---|---|---|\n",
        smoke.dir.display()
    );
    for s in &smoke.steps {
        let detail = s.detail.replace('\n', " ").replace('|', "\\|");
        let detail: String = detail.chars().take(600).collect();
        text.push_str(&format!("| {} | {} | {} s | {} |\n", s.name, if s.ok { "OK" } else { "**FAILED**" }, s.took.as_secs(), detail));
    }
    if !smoke.tasks.is_empty() {
        text.push_str(&format!("\nTasks: {}.\n", smoke.tasks.iter().map(|t| format!("`{t}`")).collect::<Vec<_>>().join(", ")));
    }
    let path = root.join("docs/SMOKE.md");
    let mut all = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    all.push_str(&text);
    std::fs::write(&path, all).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(text)
}
