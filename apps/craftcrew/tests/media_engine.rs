//! The media engine through the daemon: `media_tools` and `media_run` of the hub, for the fake
//! Claude, Codex and Gemini agents in every permission mode. The tool pack's server is
//! `fake-ffmpeg-skill` (`CRAFTCREW_MEDIA_SERVER`): no Python, no FFmpeg.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, Task, TaskFilter, get_task, insert_task, list_audit, list_events, list_tasks};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::ipc::ApprovalInfo;
use craftcrew_proto::subject::Subject;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};
use craftcrew_testkit::{fake_ffmpeg_skill_bin, make_fake_app_bundle};
use serde_json::{Value, json};

struct Lab {
    s: Sandbox,
    /// The user's material: `clip.mp4` is in it.
    material: PathBuf,
    /// A folder that is neither the workspace nor material.
    outside: PathBuf,
}

impl Lab {
    fn clip(&self) -> PathBuf {
        self.material.join("clip.mp4")
    }

    /// What the stand-in server wrote down: its starts and the calls that reached it.
    fn server_log(&self) -> Vec<Value> {
        let log = std::fs::read_to_string(self.s.tmp.path().join("media.jsonl")).unwrap_or_default();
        log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    fn db(&self) -> Db {
        Db::open(self.s.home().join("craftcrew.db")).unwrap()
    }

    fn last_task(&self) -> Task {
        self.db().with(|c| list_tasks(c, &TaskFilter::default())).unwrap().into_iter().max_by_key(|t| t.created_at).unwrap()
    }

    /// The results of the task's `media_run` calls, in order: `(ok, summary)`.
    fn media_results(&self, task: &str) -> Vec<(bool, String)> {
        let events = self.db().with(|c| list_events(c, task, 0, None)).unwrap();
        events
            .iter()
            .filter(|e| e.payload["type"] == "tool_result" && e.payload["name"] == "media_run")
            .map(|e| (e.payload["ok"] == true, e.payload["summary"].as_str().unwrap_or_default().to_owned()))
            .collect()
    }
}

/// VectorCraft installed, a material folder with a clip, and the daemon started anew with the
/// stand-in media server (unless `server` is false) and `env`.
fn lab(server: bool, env: &[(&str, String)]) -> Lab {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let root = std::fs::canonicalize(s.tmp.path()).unwrap();
    let (material, outside) = (root.join("material"), root.join("outside"));
    for folder in [&material, &outside] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(material.join("clip.mp4"), b"not really a video").unwrap();
    // `agy` is signed in when its folder is in the home.
    std::fs::create_dir_all(s.tmp.path().join(".gemini/antigravity-cli")).unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let mut daemon = s.command(&["daemon"]);
    // Without the sandbox's stand-in `ffmpeg` and `ffprobe`: the registry finds only what `env` names.
    daemon.env_remove("CRAFTCREW_FFMPEG").env_remove("CRAFTCREW_FFPROBE");
    daemon.env("FAKE_MEDIA_LOG", s.tmp.path().join("media.jsonl")).envs(env.iter().map(|(k, v)| (*k, v.as_str())));
    if server {
        daemon.env("CRAFTCREW_MEDIA_SERVER", fake_ffmpeg_skill_bin().unwrap());
    }
    let out = daemon.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Lab { s, material, outside }
}

fn runs(pid: u64) -> bool {
    let out = std::process::Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().unwrap();
    let stat = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    !stat.is_empty() && !stat.starts_with('Z')
}

fn gone_within(pid: u64, time: Duration) -> bool {
    let until = Instant::now() + time;
    while runs(pid) {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

#[test]
fn the_same_calls_by_mode_for_every_agent() {
    // What every agent does, in every mode: a reading, a new file in the task's folder, a file
    // outside the task's folders, and a look.
    let probe = |clip: &Path| json!({"tool": "media_run", "arguments": {"tool": "probe", "arguments": {"inputs": [clip]}}});
    let cut = |clip: &Path, output: &str| json!({"tool": "media_run", "arguments": {"tool": "cut", "arguments": {"input": clip, "output": output}}});
    let lab = {
        // The calls name the lab's own folders, which exist only once it is made: a first lab
        // gives the paths, the daemon is then started again with the calls.
        let lab = lab(true, &[]);
        let calls = json!([
            {"tool": "media_tools", "arguments": {}},
            probe(&lab.clip()),
            cut(&lab.clip(), "$TASK_DIR/cut.mp4"),
            cut(&lab.clip(), &lab.outside.join("out.mp4").display().to_string()),
            {"tool": "media_run", "arguments": {"tool": "look", "arguments": {"input": lab.clip(), "tiles": "2x2"}}},
        ]);
        lab.s.craftcrew(&["daemon", "--stop"]);
        let out = lab
            .s
            .command(&["daemon"])
            .env("FAKE_MEDIA_LOG", lab.s.tmp.path().join("media.jsonl"))
            .env("CRAFTCREW_MEDIA_SERVER", fake_ffmpeg_skill_bin().unwrap())
            .env("FAKE_MCP_CALLS", calls.to_string())
            // A key in the daemon's own environment must not reach the media tools.
            .env("OPENAI_API_KEY", "sk-test-not-a-key")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        // A risky call in the Standard mode waits for the user: here for one second.
        lab.s.ok(&["config", "set", "approval_timeout_s", "1"]);
        lab
    };
    let material = lab.material.display().to_string();
    let modes: [(PermissionMode, &[&str], [bool; 4]); 4] = [
        (PermissionMode::Read, &["--read-only"], [true, false, false, true]),
        (PermissionMode::Standard, &["--permissions", "standard"], [true, true, false, true]),
        (PermissionMode::Auto, &["--permissions", "auto"], [true, true, false, true]),
        (PermissionMode::Dangerous, &["--dangerously-skip-permissions"], [true, true, true, true]),
    ];
    let mut tasks = 0;
    for agent in ["claude", "codex", "gemini"] {
        for (mode, flags, expected) in &modes {
            let mut args = vec!["run", "Cut the clip", "--apps", "vectorcraft", "--agent", agent, "--folder", &material];
            args.extend(flags.iter());
            let out = lab.s.craftcrew(&args);
            let shown = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert!(out.status.success(), "{agent} {mode}: {shown}");
            tasks += 1;
            let task = lab.last_task();
            assert_eq!((task.state, task.permission), (TaskState::Done, *mode), "{agent}: {shown}");
            let results = lab.media_results(&task.id);
            let allowed: Vec<bool> = results.iter().map(|(ok, _)| *ok).collect();
            assert_eq!(allowed, expected, "{agent} {mode}: {results:?}");
            let folder = task.workdir.clone().unwrap_or_else(|| lab.s.workspace().join("tasks").join(&task.id));
            // The refusals say why, and name no way around.
            match mode {
                PermissionMode::Read => assert!(results[1].1.contains("Read only") && results[1].1.contains("writes a file"), "{}", results[1].1),
                // Asked; nobody answers here, so it is refused when the time is up.
                PermissionMode::Standard => assert!(results[2].1.contains("no answer came in time"), "{}", results[2].1),
                PermissionMode::Auto => assert!(results[2].1.contains("Auto mode risky actions are denied"), "{}", results[2].1),
                PermissionMode::Dangerous => {
                    assert!(lab.outside.join("out.mp4").is_file(), "{agent}: dangerous writes where it is told");
                    std::fs::remove_file(lab.outside.join("out.mp4")).unwrap();
                }
            }
            assert_eq!(folder.join("cut.mp4").is_file(), expected[1], "{agent} {mode}");
            assert!(!lab.outside.join("out.mp4").exists(), "{agent} {mode}: nothing outside the task's folders");
            assert!(folder.join("screenshots/01-look.png").is_file(), "{agent} {mode}: the look");

            // Its own server: started once, in the task's folder, fenced unless dangerous, without
            // the key; only the allowed calls reached it; and it ended with the task.
            let log = lab.server_log();
            let starts: Vec<&Value> = log.iter().filter_map(|e| e.get("start")).collect();
            assert_eq!(starts.len(), tasks, "one server per task");
            let start = starts[tasks - 1];
            assert_eq!(start["cwd"].as_str().map(PathBuf::from), Some(std::fs::canonicalize(&folder).unwrap()), "{start}");
            assert_eq!((&start["api_vars"], &start["no_bytecode"], &start["full"]), (&json!([]), &json!("1"), &json!("1")), "{start}");
            let roots: Vec<PathBuf> = start["roots"].as_str().map(|r| std::env::split_paths(r).collect()).unwrap_or_default();
            if *mode == PermissionMode::Dangerous {
                assert!(start["roots"].is_null(), "no fence in the dangerous mode: {start}");
            } else {
                assert!(roots.contains(&folder) && roots.contains(&lab.material) && roots.contains(&lab.s.workspace()), "{roots:?}");
                assert!(!roots.iter().any(|r| lab.outside.starts_with(r)), "{roots:?}");
            }
            let reached = log.iter().skip_while(|e| e.get("start") != Some(start)).filter(|e| e.get("call").is_some()).count();
            assert_eq!(reached, expected.iter().filter(|ok| **ok).count(), "{agent} {mode}: {log:?}");
            assert!(gone_within(start["pid"].as_u64().unwrap(), Duration::from_secs(10)), "{agent} {mode}: the server outlived its task");
        }
    }
    // Every file written is in the audit, with its task; a reading only where nothing fenced it.
    let audit: Vec<Value> = serde_json::from_str(&lab.s.ok(&["audit", "--json"])).unwrap();
    let media: Vec<&Value> = audit.iter().filter(|a| a["action"] == "media_run").collect();
    let of = |tool: &str| media.iter().filter(|a| a["details"]["tool"] == tool).count();
    // cut: 2 per agent in standard and auto (one allowed each), 2 in dangerous; look: 4; probe: 1.
    assert_eq!((of("cut"), of("look"), of("probe")), (3 * 4, 3 * 4, 3), "{media:?}");
    assert!(media.iter().all(|a| a["task_id"].is_string()), "{media:?}");
    let written =
        media.iter().filter(|a| a["details"]["tool"] == "cut").filter(|a| a["details"]["files"].as_array().is_some_and(|f| f.len() == 1)).count();
    assert_eq!(written, 12);
}

/// A task without apps whose agent "runs" (the queue leaves it alone).
fn task_without_apps(lab: &Lab, permission: PermissionMode) -> String {
    lab.db()
        .with(|c| {
            let t = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: None,
                    apps: Vec::new(),
                    agent: Some(AgentKind::Claude),
                    permission,
                    permission_source: Some("explicit".into()),
                    prompt: "x".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            craftcrew_core::repo::set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap()
}

fn hub(lab: &Lab, task: &str) -> StdioClient {
    StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &lab.s.env(), Duration::from_secs(60)).unwrap()
}

#[test]
fn a_task_without_apps_has_the_media_tools() {
    let lab = lab(true, &[]);
    let task = task_without_apps(&lab, PermissionMode::Standard);
    let mut hub = hub(&lab, &task);
    let names: Vec<String> = hub.list_tools().unwrap().iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
    // A task in no app that makes something: the media tools, and pictures, voice-overs and files.
    assert_eq!(
        names,
        [
            "apps_list",
            "workspace_info",
            "render_html",
            "generate_image",
            "narrate",
            "narration_voices",
            "captions_merge",
            "transcribe",
            "fetch_file",
            "image_info",
            "images_batch",
            "media_tools",
            "media_run",
            "media_job"
        ]
    );
    assert!(lab.server_log().is_empty(), "listing the hub's tools starts no server");

    let listed: Value = serde_json::from_str(&text(&hub.call_tool("media_tools", json!({})).unwrap())).unwrap();
    let tools: Vec<(&str, &str)> =
        listed["tools"].as_array().unwrap().iter().map(|t| (t["tool"].as_str().unwrap(), t["role"].as_str().unwrap())).collect();
    assert_eq!(tools, [("probe", "reads"), ("check", "reads"), ("look", "looks"), ("cut", "writes"), ("export", "writes")]);
    assert_eq!(listed["tools"][3]["does"], "Cut a clip or several segments out of a video and (optionally) join them.");
    let cut: Value = serde_json::from_str(&text(&hub.call_tool("media_tools", json!({"tool": "cut"})).unwrap())).unwrap();
    assert_eq!(cut["examples"][0]["command"], "cut.py input.mp4 --start 1:20 --end 2:05");
    assert!(cut["arguments"]["properties"]["start"].is_object(), "{cut}");

    // A file in the task's own folder, named relatively: the server gets the absolute path.
    let folder = lab.s.workspace().join("tasks").join(&task);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("take.mov"), b"x").unwrap();
    let probed = hub.call_tool("media_run", json!({"tool": "probe", "arguments": {"inputs": ["take.mov"]}})).unwrap();
    assert!(!probed.is_error, "{}", text(&probed));
    // Without `output` the result goes next to the input, which here is the task's folder.
    let made = hub.call_tool("media_run", json!({"tool": "export", "arguments": {"input": "take.mov", "preset": "web"}})).unwrap();
    assert!(!made.is_error && folder.join("take_export.mov").is_file(), "{}", text(&made));
    // Next to the user's material it is not written: an output is asked for, before the server.
    let refused = hub.call_tool("media_run", json!({"tool": "export", "arguments": {"input": lab.clip()}})).unwrap();
    assert!(refused.is_error, "the material is not this task's: {}", text(&refused));
    let log = lab.server_log();
    let calls: Vec<&Value> = log.iter().filter_map(|e| e.get("call")).collect();
    assert_eq!(calls.len(), 2, "{log:?}");
    assert_eq!(calls[0], &json!({"tool": "probe", "arguments": {"inputs": [folder.join("take.mov")]}}));
    assert_eq!(log.iter().filter(|e| e.get("start").is_some()).count(), 1);

    // The files are events of the task, and a look comes back as a picture.
    let looked = hub.call_tool("media_run", json!({"tool": "look", "arguments": {"input": "take.mov"}})).unwrap();
    assert_eq!(looked.content.iter().filter(|c| c["type"] == "image").count(), 1, "{looked:?}");
    let events = lab.db().with(|c| list_events(c, &task, 0, None)).unwrap();
    let written: Vec<&str> = events.iter().filter(|e| e.payload["type"] == "file_written").filter_map(|e| e.payload["path"].as_str()).collect();
    assert_eq!(written.len(), 2, "{written:?}");
    assert!(written[0].ends_with("take_export.mov") && written[1].ends_with("screenshots/01-look.png"), "{written:?}");

    // The server ends with the task.
    let pid = log.iter().find_map(|e| e.get("start")).unwrap()["pid"].as_u64().unwrap();
    assert!(runs(pid));
    lab.s.ok(&["cancel", &task]);
    assert!(gone_within(pid, Duration::from_secs(10)), "the media server outlived its task");
    // And none is started for a task that has ended.
    let late = hub.call_tool("media_run", json!({"tool": "probe", "arguments": {"inputs": ["take.mov"]}})).unwrap();
    assert!(late.is_error && text(&late).contains("This task has ended"), "{}", text(&late));
    assert_eq!(lab.server_log().iter().filter(|e| e.get("start").is_some()).count(), 1);
}

#[test]
fn a_missing_dependency_is_a_sentence_for_the_agent_and_a_notice_for_the_user() {
    // No stand-in server, and the sandbox finds no program anywhere.
    let lab = lab(false, &[]);
    let task = task_without_apps(&lab, PermissionMode::Standard);
    let mut hub = hub(&lab, &task);
    let first = hub.call_tool("media_tools", json!({})).unwrap();
    let said = text(&first);
    assert!(first.is_error && said.contains("The media tools are not ready on this computer"), "{said}");
    assert!(said.contains("FFmpeg (full build) is missing; Python is missing; Media tool pack (ffmpeg-skill) is missing"), "{said}");
    assert!(said.contains("craftcrew deps install --missing"), "{said}");
    assert!(said.contains("Do not try to do this work another way"), "{said}");
    let second = hub.call_tool("media_run", json!({"tool": "probe", "arguments": {"inputs": ["a.mp4"]}})).unwrap();
    assert!(second.is_error && text(&second).contains("not ready"), "{}", text(&second));
    // The user is told once, in the task's events.
    let events = lab.db().with(|c| list_events(c, &task, 0, None)).unwrap();
    let notices: Vec<&str> = events.iter().filter(|e| e.payload["type"] == "error").filter_map(|e| e.payload["message"].as_str()).collect();
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].starts_with("The media tools are not ready: ") && notices[0].contains("Settings › Media tools"), "{}", notices[0]);
    assert!(lab.server_log().is_empty());
}

/// The manual check with the real tool pack: Python, FFmpeg and `ffmpeg-skill` as installed on
/// this machine, through the daemon and the hub, with no app and no agent.
///
/// Run it by hand with the programs named (nothing is looked for):
/// `CRAFTCREW_TEST_SKILL=<ffmpeg-skill folder> CRAFTCREW_TEST_PYTHON=<python3>
/// CRAFTCREW_TEST_FFMPEG=<ffmpeg> CRAFTCREW_TEST_CLIP=<a short video> cargo test -p craftcrew
/// --test media_engine real_tool_pack -- --ignored --nocapture`.
#[test]
#[ignore = "manual: needs Python, FFmpeg and a copy of ffmpeg-skill; see the comment"]
fn real_tool_pack_through_the_hub() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("set {name}"));
    let (skill, python, ffmpeg, clip) =
        (var("CRAFTCREW_TEST_SKILL"), var("CRAFTCREW_TEST_PYTHON"), var("CRAFTCREW_TEST_FFMPEG"), var("CRAFTCREW_TEST_CLIP"));
    let ffprobe = Path::new(&ffmpeg).with_file_name("ffprobe").display().to_string();
    let lab =
        lab(false, &[("CRAFTCREW_FFMPEG_SKILL", skill), ("CRAFTCREW_PYTHON", python), ("CRAFTCREW_FFMPEG", ffmpeg), ("CRAFTCREW_FFPROBE", ffprobe)]);
    println!("--- craftcrew deps\n{}", lab.s.ok(&["deps"]));
    // The two risky calls below wait for the user, who is not here: one second each.
    lab.s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let task = task_without_apps(&lab, PermissionMode::Standard);
    let folder = lab.s.workspace().join("tasks").join(&task);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(&clip, folder.join("clip.mp4")).unwrap();
    let mut hub = hub(&lab, &task);
    let mut show = |title: &str, tool: &str, arguments: Value| {
        let started = Instant::now();
        let r = hub.call_tool(tool, arguments.clone()).unwrap();
        let said = text(&r);
        let images = r.content.iter().filter(|c| c["type"] == "image").count();
        let shown: String = said.chars().take(1400).collect();
        println!(
            "--- {title}: {tool} {arguments}\n    {} in {} ms, {} chars, {images} image(s)\n{shown}",
            if r.is_error { "ERROR" } else { "ok" },
            started.elapsed().as_millis(),
            said.len()
        );
        r
    };
    let listed = show("the tools", "media_tools", json!({}));
    assert!(!listed.is_error);
    let tools: Value = serde_json::from_str(&text(&listed)).unwrap();
    assert!(tools["tools"].as_array().unwrap().len() >= 12, "{tools}");
    assert!(!show("one tool", "media_tools", json!({"tool": "look"})).is_error);
    let probed = show("a reading", "media_run", json!({"tool": "probe", "arguments": {"inputs": ["clip.mp4"]}}));
    assert!(!probed.is_error);
    let looked = show("a look", "media_run", json!({"tool": "look", "arguments": {"input": "clip.mp4", "tiles": "2x2"}}));
    assert!(!looked.is_error && looked.content.iter().any(|c| c["type"] == "image"));
    let cut = show(
        "a tool that writes",
        "media_run",
        json!({"tool": "cut", "arguments": {"input": "clip.mp4", "start": "1", "end": "3", "output": "cut.mp4"}}),
    );
    assert!(!cut.is_error && folder.join("cut.mp4").is_file());
    let outside = show(
        "outside the task's folders",
        "media_run",
        json!({"tool": "cut", "arguments": {"input": "clip.mp4", "start": "1", "end": "3", "output": lab.outside.join("cut.mp4")}}),
    );
    assert!(outside.is_error && !lab.outside.join("cut.mp4").exists());
    let again =
        show("over a file", "media_run", json!({"tool": "cut", "arguments": {"input": "clip.mp4", "start": "1", "end": "3", "output": "cut.mp4"}}));
    assert!(again.is_error);
    let events = lab.db().with(|c| list_events(c, &task, 0, None)).unwrap();
    for e in events.iter().filter(|e| e.payload["type"] == "file_written") {
        println!("--- file_written {}", e.payload["path"]);
    }
    println!("--- craftcrew audit\n{}", lab.s.ok(&["audit"]));
    lab.s.ok(&["cancel", &task]);
}

fn waiting(lab: &Lab) -> Vec<ApprovalInfo> {
    serde_json::from_str(&lab.s.ok(&["approvals", "--json"])).unwrap()
}

/// The request that waits, once there is one.
fn wait_for_request(lab: &Lab) -> ApprovalInfo {
    let started = Instant::now();
    loop {
        if let Some(a) = waiting(lab).into_iter().next() {
            return a;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "no approval request");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// `media_run` on a thread of its own: in the Standard mode it waits for the user.
fn run_in_background(mut hub: StdioClient, arguments: Value) -> std::thread::JoinHandle<(ToolResult, StdioClient)> {
    std::thread::spawn(move || {
        let r = hub.call_tool("media_run", arguments).unwrap();
        (r, hub)
    })
}

#[test]
fn writing_over_a_file_waits_for_the_user_in_standard_is_refused_in_auto_and_works_in_dangerous() {
    let lab = lab(true, &[]);
    let calls = |lab: &Lab| lab.server_log().iter().filter(|e| e.get("call").is_some()).count();
    let prepare = |task: &str| {
        let folder = lab.s.workspace().join("tasks").join(task);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("take.mov"), b"take").unwrap();
        std::fs::write(folder.join("final.mov"), b"the old one").unwrap();
        folder
    };
    let over = json!({"tool": "cut", "arguments": {"input": "take.mov", "output": "final.mov", "overwrite": true}});

    // Standard: the call waits, the user is asked with the media tools as the subject.
    let task = task_without_apps(&lab, PermissionMode::Standard);
    let folder = prepare(&task);
    let call = run_in_background(hub(&lab, &task), over.clone());
    let a = wait_for_request(&lab);
    assert_eq!((a.subject.clone(), a.action.as_str(), a.task_id.as_str()), (Subject::tool("media_run"), "cut.overwrite", task.as_str()));
    assert_eq!(a.reason, Some(format!("media tool `cut`: it would write over the existing file {}", folder.join("final.mov").display())));
    assert_eq!(a.params["tool"], "cut");
    assert_eq!(lab.db().with(|c| get_task(c, &task)).unwrap().unwrap().state, TaskState::WaitingApproval);
    assert_eq!((calls(&lab), std::fs::read(folder.join("final.mov")).unwrap()), (0, b"the old one".to_vec()), "nothing done before the answer");
    let listed = lab.s.ok(&["approvals"]);
    assert!(listed.contains("Media tools") && listed.contains("write over the existing file") && listed.contains("— waiting"), "{listed}");
    // "Allow always for this command" is for an app's command: refused, and the request still waits.
    let wrong = lab.s.craftcrew(&["approve", &a.id.to_string(), "--always-command"]);
    assert!(!wrong.status.success() && String::from_utf8_lossy(&wrong.stderr).contains("about the hub tool media_run"), "{wrong:?}");
    assert_eq!(waiting(&lab).len(), 1);
    // Allowed: the call goes on and the file is replaced.
    let answer = lab.s.ok(&["approve", &a.id.to_string()]);
    assert!(answer.contains("allowed — Media tools: media tool `cut`"), "{answer}");
    let (r, agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert_ne!(std::fs::read(folder.join("final.mov")).unwrap(), b"the old one".to_vec());
    assert_eq!(calls(&lab), 1);
    assert_eq!(lab.db().with(|c| get_task(c, &task)).unwrap().unwrap().state, TaskState::Running);

    // Denied: not done, and the agent is told not to try another way.
    let call = run_in_background(agent, over.clone());
    let b = wait_for_request(&lab);
    lab.s.ok(&["approve", &b.id.to_string(), "--deny"]);
    let (r, agent) = call.join().unwrap();
    assert!(
        r.is_error && text(&r).contains("The user did not allow this") && text(&r).contains("do not try it again in another way"),
        "{}",
        text(&r)
    );
    assert_eq!(calls(&lab), 1);

    // "Always for this task": the same tool and risk are not asked about again in this task.
    let call = run_in_background(agent, over.clone());
    let c = wait_for_request(&lab);
    lab.s.ok(&["approve", &c.id.to_string(), "--always"]);
    let (r, mut agent) = call.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let again = agent.call_tool("media_run", over.clone()).unwrap();
    assert!(!again.is_error && waiting(&lab).is_empty(), "{}", text(&again));
    assert_eq!(calls(&lab), 3);
    // Every decision is in the audit, under the tool.
    let mut audit = lab.db().with(|c| list_audit(c, Some("approval"), None)).unwrap();
    audit.reverse();
    let decisions: Vec<(&str, &str)> = audit.iter().map(|r| (r.details["decision"].as_str().unwrap(), r.details["by"].as_str().unwrap())).collect();
    // `by` is the program the answer came through (`craftcrew approve` here).
    assert_eq!(
        decisions,
        [("approved", "craftcrew"), ("denied", "craftcrew"), ("always", "craftcrew"), ("always", "earlier \"always for this task\"")]
    );
    assert!(audit.iter().all(|r| r.details["tool"] == "media_run" && r.details.get("app").is_none()), "{audit:?}");
    drop(agent);
    lab.s.ok(&["cancel", &task]);

    // Auto: refused without asking. Dangerous: done without asking.
    let auto = task_without_apps(&lab, PermissionMode::Auto);
    prepare(&auto);
    let r = hub(&lab, &auto).call_tool("media_run", over.clone()).unwrap();
    assert!(r.is_error && text(&r).contains("in Auto mode risky actions are denied without asking"), "{}", text(&r));
    assert_eq!((calls(&lab), waiting(&lab).len()), (3, 0));
    let dangerous = task_without_apps(&lab, PermissionMode::Dangerous);
    let folder = prepare(&dangerous);
    let r = hub(&lab, &dangerous).call_tool("media_run", over).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert_ne!(std::fs::read(folder.join("final.mov")).unwrap(), b"the old one".to_vec());
    assert_eq!((calls(&lab), waiting(&lab).len()), (4, 0));
    let asked = lab.db().with(|c| list_audit(c, Some("approval"), None)).unwrap().len();
    assert_eq!(asked, 4, "no request in Auto or Dangerous");
    for task in [auto, dangerous] {
        lab.s.ok(&["cancel", &task]);
    }
}

/// A task with a take in its folder, and its hub.
fn task_with_a_take(lab: &Lab) -> (String, PathBuf, StdioClient) {
    let task = task_without_apps(lab, PermissionMode::Standard);
    let folder = lab.s.workspace().join("tasks").join(&task);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("take.mov"), b"take").unwrap();
    let hub = hub(lab, &task);
    (task, folder, hub)
}

/// The process ids of the stand-in servers started so far, oldest first.
fn server_pids(lab: &Lab) -> Vec<u64> {
    lab.server_log().iter().filter_map(|e| e["start"]["pid"].as_u64()).collect()
}

#[test]
fn work_longer_than_a_call_runs_in_the_background_and_is_read_as_a_job() {
    // One call may take a second here; an export takes six.
    let lab = lab(true, &[("CRAFTCREW_MEDIA_CALL_TIMEOUT_MS", "1000".to_owned()), ("FAKE_MEDIA_SLOW_MS", "6000".to_owned())]);
    let (task, folder, mut hub) = task_with_a_take(&lab);
    let export =
        |output: &str, background: bool| json!({"tool": "export", "background": background, "arguments": {"input": "take.mov", "output": output}});

    // In the call itself it is given up, and the answer says what to do instead.
    let r = hub.call_tool("media_run", export("at-once.mov", false)).unwrap();
    assert!(r.is_error && text(&r).contains("`export` did not finish within 1 second") && text(&r).contains("`background: true`"), "{}", text(&r));
    assert!(!folder.join("at-once.mov").exists());

    // In the background: an id at once.
    let started = Instant::now();
    let r = hub.call_tool("media_run", export("film.mov", true)).unwrap();
    let said: Value = serde_json::from_str(&text(&r)).unwrap();
    assert!(!r.is_error && started.elapsed() < Duration::from_secs(3), "{said}");
    assert_eq!((&said["job"], &said["tool"], &said["state"]), (&json!("m1"), &json!("export"), &json!("running")));
    assert_eq!(said["outputs"], json!([folder.join("film.mov")]));
    // Asked at once: still running. The task's own server answers meanwhile.
    let r = hub.call_tool("media_job", json!({"id": "m1", "wait_seconds": 0})).unwrap();
    let said: Value = serde_json::from_str(&text(&r)).unwrap();
    assert!(!r.is_error && said["state"] == "running" && !folder.join("film.mov").exists(), "{said}");
    let probed = hub.call_tool("media_run", json!({"tool": "probe", "arguments": {"inputs": ["take.mov"]}})).unwrap();
    assert!(!probed.is_error, "{}", text(&probed));
    let r = hub.call_tool("media_job", json!({"id": "m1", "wait_seconds": 1})).unwrap();
    let said: Value = serde_json::from_str(&text(&r)).unwrap();
    assert!(
        said["state"] == "running"
            && said["progress"].as_str().is_some_and(|p| p.starts_with("media export (job m1): ") && p.ends_with("% (encoding)")),
        "{said}"
    );

    // Waited for: it ended well past the call's own limit, and its result is read here.
    let r = hub.call_tool("media_job", json!({"id": "m1", "wait_seconds": 30})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let about: Value = serde_json::from_str(r.content[0]["text"].as_str().unwrap()).unwrap();
    assert_eq!((&about["state"], &about["files"]), (&json!("done"), &json!([folder.join("film.mov")])));
    assert!(about["elapsed_s"].as_u64().is_some_and(|s| (5..30).contains(&s)), "{about}");
    let result: Value = serde_json::from_str(r.content[1]["text"].as_str().unwrap()).unwrap();
    assert_eq!((&result["status"], &result["output"]), (&json!("ok"), &json!(folder.join("film.mov"))));
    assert!(folder.join("film.mov").is_file());
    // Asked again, the same; a job that was never started is named as such.
    let again = hub.call_tool("media_job", json!({"id": "m1"})).unwrap();
    assert_eq!(again.content, r.content);
    let none = hub.call_tool("media_job", json!({"id": "m9"})).unwrap();
    assert!(none.is_error && text(&none).contains("no media job \"m9\" in this task; its jobs: m1."), "{}", text(&none));

    // The task's events: started, how far, finished, and the file; the audit has the run.
    let events = lab.db().with(|c| list_events(c, &task, 0, None)).unwrap();
    let progress: Vec<&Value> = events.iter().filter(|e| e.payload["type"] == "progress").map(|e| &e.payload).collect();
    let lines: Vec<&str> = progress.iter().filter_map(|p| p["text"].as_str()).filter(|t| t.contains("(job m1)")).collect();
    assert_eq!(lines.first().copied(), Some("media export (job m1): started in the background"), "{lines:?}");
    assert_eq!(lines.last().copied(), Some("media export (job m1): finished"), "{lines:?}");
    let counted: Vec<&&Value> = progress.iter().filter(|p| p["total"] == 100).collect();
    assert!(!counted.is_empty() && counted.len() <= 4, "about one in two seconds: {lines:?}");
    assert!(counted.iter().all(|p| p["text"].as_str().is_some_and(|t| t.ends_with("% (encoding)")) && p["done"].as_u64().is_some_and(|d| d <= 100)));
    let written: Vec<&str> = events.iter().filter(|e| e.payload["type"] == "file_written").filter_map(|e| e.payload["path"].as_str()).collect();
    assert_eq!(written, [folder.join("film.mov").display().to_string()]);
    let audit = lab.db().with(|c| list_audit(c, Some("media_run"), None)).unwrap();
    let of_the_job: Vec<&Value> = audit.iter().map(|r| &r.details).filter(|d| d["job"] == "m1").collect();
    assert_eq!(of_the_job.len(), 1, "{audit:?}");
    assert_eq!(
        (&of_the_job[0]["tool"], &of_the_job[0]["ok"], &of_the_job[0]["mode"], &of_the_job[0]["files"]),
        (&json!("export"), &json!(true), &json!("standard"), &json!([folder.join("film.mov")]))
    );
    // The job had a server of its own, which may take as long as the settings say (two hours)
    // and is gone once the job ended.
    let starts: Vec<Value> = lab.server_log().iter().filter(|e| e.get("start").is_some()).map(|e| e["start"].clone()).collect();
    let jobs: Vec<&Value> = starts.iter().filter(|s| s["timeout"] == "7140").collect();
    assert_eq!(jobs.len(), 1, "{starts:?}");
    assert!(gone_within(jobs[0]["pid"].as_u64().unwrap(), Duration::from_secs(5)));

    // Two at once, not three; the answer names the ones that run.
    lab.s.ok(&["config", "set", "media.job_minutes", "30"]);
    for (n, id) in [(2, "m2"), (3, "m3")] {
        let r = hub.call_tool("media_run", export(&format!("film-{n}.mov"), true)).unwrap();
        assert!(!r.is_error && text(&r).contains(&format!("\"job\":\"{id}\"")), "{}", text(&r));
    }
    let r = hub.call_tool("media_run", export("film-4.mov", true)).unwrap();
    assert!(
        r.is_error && text(&r).contains("2 media jobs of this task are running already (m2, m3)") && text(&r).contains("Nothing was started"),
        "{}",
        text(&r)
    );
    // The limit is read when a job starts.
    assert_eq!(lab.server_log().iter().filter(|e| e["start"]["timeout"] == "1740").count(), 2);
    lab.s.ok(&["cancel", &task]);
}

#[test]
fn a_background_job_is_stopped_with_its_task_and_with_the_daemon() {
    // An export that would take ten minutes.
    let lab = lab(true, &[("FAKE_MEDIA_SLOW_MS", "600000".to_owned())]);
    let export = json!({"tool": "export", "background": true, "arguments": {"input": "take.mov", "output": "film.mov"}});

    // Cancelled: the job's server is gone at once, nothing was written, and the task's events
    // do not call that an error.
    let (task, folder, mut hub) = task_with_a_take(&lab);
    let r = hub.call_tool("media_run", export.clone()).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let pid = *server_pids(&lab).last().unwrap();
    assert!(runs(pid));
    lab.s.ok(&["cancel", &task]);
    assert!(gone_within(pid, Duration::from_secs(5)), "the job's server outlived its task");
    assert!(!folder.join("film.mov").exists());
    let after = hub.call_tool("media_job", json!({"id": "m1"})).unwrap();
    assert!(after.is_error && text(&after).contains("This task has ended: its media jobs were stopped with it."), "{}", text(&after));
    let events = lab.db().with(|c| list_events(c, &task, 0, None)).unwrap();
    assert!(events.iter().all(|e| e.payload["type"] != "error"), "{:?}", events.iter().map(|e| &e.payload).collect::<Vec<_>>());
    drop(hub);

    // The daemon stops: so does the job of a task that still runs.
    let (_task, folder, mut hub) = task_with_a_take(&lab);
    let r = hub.call_tool("media_run", export).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let pid = *server_pids(&lab).last().unwrap();
    assert!(runs(pid));
    lab.s.ok(&["daemon", "--stop"]);
    assert!(gone_within(pid, Duration::from_secs(5)), "the job's server outlived the daemon");
    assert!(!folder.join("film.mov").exists());
}
