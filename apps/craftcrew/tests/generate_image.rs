//! The hub's `generate_image` end to end: an agent (the stand-in Claude, or an MCP client as one)
//! asks `craftcrew mcp --task <id>`, and the daemon starts the stand-in `codex` with its image tool
//! on, which copies a fixture where the real CLI is said to save. Nothing is generated and no
//! subscription is touched.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{AuditEntry, NewTask, insert_task, list_audit, list_events};
use craftcrew_ipc::Client;
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::ipc::{ApprovalInfo, SessionSent, TaskInfo};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use craftcrew_testkit::media::media_fixture;
use serde_json::{Value, json};

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

/// A running task of the stand-in Claude with PhotoCraft, in its own folder.
fn new_task(s: &Sandbox, permission: PermissionMode) -> (String, PathBuf) {
    let task = db(s)
        .with(|c| {
            let t = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: None,
                    apps: vec![CraftApp::PhotoCraft],
                    agent: Some(AgentKind::Claude),
                    permission,
                    permission_source: Some("explicit".into()),
                    prompt: "Make a poster".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            // Its agent "runs": the queue leaves it alone.
            craftcrew_core::repo::set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap();
    let dir = s.workspace().join("tasks").join(&task);
    std::fs::create_dir_all(&dir).unwrap();
    (task, dir)
}

/// The daemon started anew with `env`. `FAKE_IMAGE_CODEX` names a file, so a test says what the
/// next picture's run does ([`Lab::next`]) without another daemon.
struct Lab {
    s: Sandbox,
    how: PathBuf,
    args: PathBuf,
}

impl Lab {
    fn with(s: Sandbox, env: &[(&str, String)]) -> Self {
        let (how, args) = (s.tmp.path().join("fake-image"), s.tmp.path().join("agent-args.jsonl"));
        std::fs::write(&how, "png").unwrap();
        s.craftcrew(&["daemon", "--stop"]);
        let out = s
            .command(&["daemon"])
            .env("FAKE_IMAGE_CODEX", &how)
            .env("FAKE_ARGS_OUT", &args)
            // The shell's own `NVM_DIR` would lead the daemon to a real `codex`.
            .env("NVM_DIR", s.tmp.path().join("no-nvm"))
            .envs(env.iter().map(|(k, v)| (*k, v.as_str())))
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        Self { s, how, args }
    }

    fn new(env: &[(&str, String)]) -> Self {
        Self::with(Sandbox::new(), env)
    }

    /// What the next picture's run does (`craftcrew_testkit::fake_image`).
    fn next(&self, how: &str) {
        std::fs::write(&self.how, how).unwrap();
    }

    fn mcp(&self, task: &str) -> StdioClient {
        StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &self.s.env(), Duration::from_secs(60)).unwrap()
    }

    /// The runs of `codex` that were asked for a picture: what each was started with.
    fn image_runs(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(&self.args).unwrap_or_default();
        let runs: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        runs.into_iter().filter(|r| r["agent"] == "codex" && argv(r).contains(&"features.image_generation=true")).collect()
    }

    fn audit(&self) -> Vec<AuditEntry> {
        db(&self.s).with(|c| list_audit(c, Some("generate_image"), None)).unwrap()
    }

    /// The events of `task` with this `type`.
    fn events(&self, task: &str, kind: &str) -> Vec<Value> {
        let events = db(&self.s).with(|c| list_events(c, task, 0, None)).unwrap();
        events.into_iter().map(|e| e.payload).filter(|e| e["type"] == kind).collect()
    }

    /// Where the stand-in `codex` keeps what its tool "made".
    fn codex_folder(&self) -> PathBuf {
        self.s.tmp.path().join(".codex/generated_images")
    }
}

fn argv(run: &Value) -> Vec<&str> {
    run["argv"].as_array().unwrap().iter().filter_map(Value::as_str).collect()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn done(c: &Client, id: &str) -> TaskInfo {
    let started = Instant::now();
    loop {
        let t: TaskInfo = c.call("tasks.get", &json!({"id": id})).unwrap();
        if t.summary.state.is_terminal() {
            assert_eq!(t.summary.state, TaskState::Done, "{id}: {:?}", t.error);
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{id}: {:?}", t.summary.state);
        std::thread::sleep(Duration::from_millis(20));
    }
}

const JAR: &str = "A glass jar of honey on a wooden table, soft morning light, shallow depth of field";

/// Claude has no image tool: its `generate_image` call gives a PNG in the session's
/// `assets/generated/`, with the prompt in the log beside it, an audit row and an event.
#[test]
fn claudes_call_gives_a_picture_in_the_sessions_assets_with_its_log_audit_row_and_event() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    // What the user's own Codex has: a skill, an MCP server, and the CLI's own `imagegen` skill.
    let codex_home = s.tmp.path().join(".codex");
    for dir in ["skills/mine", "skills/.system/imagegen"] {
        std::fs::create_dir_all(codex_home.join(dir)).unwrap();
        std::fs::write(codex_home.join(dir).join("SKILL.md"), "---\nname: x\ndescription: x\n---\n").unwrap();
    }
    std::fs::write(codex_home.join("config.toml"), "[mcp_servers.figma]\ncommand = \"figma-mcp\"\n").unwrap();
    let calls = json!([{"tool": "generate_image", "arguments": {"prompt": JAR, "size": "square", "name": "hero"}}]);
    let lab = Lab::with(s, &[("FAKE_MCP_CALLS_CLAUDE", calls.to_string())]);
    let c = Client::connect(&lab.s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let sent: SessionSent =
        c.call("sessions.send", &json!({"prompt": "A poster for our honey", "apps": ["photocraft"], "agent": "claude", "mode": "single"})).unwrap();
    done(&c, &sent.task.id);

    // The picture: the fixture, under the name asked for, in the folder for generated pictures.
    let assets = lab.s.workspace().join("sessions").join(&sent.session.id).join("assets");
    let picture = assets.join("generated/hero.png");
    let bytes = std::fs::read(&picture).unwrap();
    assert_eq!(bytes, std::fs::read(media_fixture("image.png")).unwrap());
    assert_eq!(craftcrew_testkit::png::png_size(&bytes), Some((96, 64)));

    // The log beside it: who made it, when, and from which prompt.
    let log = std::fs::read_to_string(assets.join("generated/GENERATED.md")).unwrap();
    assert!(log.starts_with("# Generated pictures\n"), "{log}");
    assert!(log.contains("## hero.png") && log.contains("Codex") && log.contains(JAR) && log.contains("96 × 64"), "{log}");

    // The audit row.
    let audit = lab.audit();
    assert_eq!(audit.len(), 1);
    let row = &audit[0];
    assert_eq!(row.task_id.as_deref(), Some(sent.task.id.as_str()));
    assert_eq!(
        (row.details["generator"].as_str(), row.details["prompt"].as_str(), row.details["size"].as_str()),
        (Some("codex"), Some(JAR), Some("square"))
    );
    assert_eq!(row.details["file"].as_str(), picture.to_str());

    // The events: the picture for the conversation, then a file like any other the hub writes.
    let generated = lab.events(&sent.task.id, "generated");
    assert_eq!(generated.len(), 1, "{generated:?}");
    let event = &generated[0];
    assert_eq!((event["path"].as_str(), event["prompt"].as_str(), event["generator"].as_str()), (picture.to_str(), Some(JAR), Some("codex")));
    assert_eq!(
        (event["width"].as_u64(), event["height"].as_u64(), event["n"].as_u64(), event["max"].as_u64()),
        (Some(96), Some(64), Some(1), Some(8))
    );
    let written: Vec<Value> = lab.events(&sent.task.id, "file_written");
    assert!(written.iter().any(|e| e["path"].as_str() == picture.to_str()), "{written:?}");
    // What runs was said before the generator answered.
    let progress = lab.events(&sent.task.id, "progress");
    assert!(progress.iter().any(|e| e["text"] == "generate_image hero: picture 1 of this message is being made"), "{progress:?}");
    // The stream a client reads has it too.
    let stream: Vec<Value> = c.call("tasks.events", &json!({"id": sent.task.id})).unwrap();
    assert!(stream.iter().any(|e| e["event"]["type"] == "generated"), "{stream:?}");

    // The generator's run: a task's command with the image tool on (what the real run that made
    // a picture was started with), a folder of its own under the cache (gone again), the prompt
    // on stdin, no hub and no API key.
    let runs = lab.image_runs();
    assert_eq!(runs.len(), 1);
    let args = argv(&runs[0]);
    for flag in ["exec", "--json", "--skip-git-repo-check", "forced_login_method=\"chatgpt\"", "features.plugins=false"] {
        assert!(args.contains(&flag), "{flag}: {args:?}");
    }
    // The workspace sandbox, with CraftCrew's tokens and settings out of its reach as for a
    // task's own agent (Codex's permission profile, which does not go with `--sandbox`).
    assert!(args.windows(2).any(|w| w == ["-c", "sandbox_mode=\"workspace-write\""]) && !args.contains(&"--sandbox"), "{args:?}");
    let home = lab.s.home().display().to_string();
    let profile: Vec<&&str> = args.iter().filter(|a| a.starts_with("permissions.craftcrew={extends=\":workspace\"")).collect();
    assert_eq!(profile.len(), 1, "{args:?}");
    for secret in ["tokens", "config.toml"] {
        assert!(profile[0].contains(&format!("\"{home}/{secret}\"=\"deny\"")), "{secret}: {profile:?}");
    }
    assert!(!profile[0].contains("\"write\"") && args.contains(&"default_permissions=\"craftcrew\""), "{args:?}");
    for never in ["--ephemeral", "--ignore-user-config", "--ignore-rules", "--add-dir", "features.image_generation=false"] {
        assert!(!args.contains(&never), "{never}: {args:?}");
    }
    assert!(!args.iter().any(|a| a.contains("mcp_servers.craftcrew") || a.contains("bypass")), "{args:?}");
    // The user's own skill and server are off for it; Codex's own skills stay on, since
    // `imagegen` is how it reaches its image tool.
    assert!(args.contains(&"mcp_servers.figma.enabled=false"), "{args:?}");
    let skills_off: Vec<&&str> = args.iter().filter(|a| a.starts_with("skills.config=")).collect();
    assert_eq!(skills_off.len(), 1, "{args:?}");
    assert!(skills_off[0].contains("/.codex/skills/mine/SKILL.md") && !skills_off[0].contains(".system"), "{skills_off:?}");
    assert!(!args.iter().any(|a| a.contains(".system")), "{args:?}");
    let scratch = Path::new(runs[0]["cwd"].as_str().unwrap());
    assert!(scratch.starts_with(lab.s.home().canonicalize().unwrap().join("cache/generate")), "{scratch:?}");
    assert!(!scratch.exists(), "the scratch folder is removed");
    let stdin = runs[0]["stdin"].as_str().unwrap();
    assert!(stdin.contains(JAR) && stdin.contains("Make exactly one picture") && stdin.contains("square"), "{stdin}");
    assert!(runs[0]["api_vars"].as_object().unwrap().values().all(|v| v == false), "{:?}", runs[0]["api_vars"]);
    // The CLI's own copy stays where it saved it, in its conversation's folder: nothing of the
    // user's Codex is moved or removed.
    let conversations: Vec<PathBuf> = std::fs::read_dir(lab.codex_folder()).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(conversations.len(), 1, "{conversations:?}");
    assert_eq!(std::fs::read(conversations[0].join("exec-1.png")).unwrap(), bytes);
    assert!(codex_home.join("skills/.system/imagegen/SKILL.md").is_file() && codex_home.join("skills/mine/SKILL.md").is_file());

    // The session's own choice (Options › Images), from this message on: off. Claude's call is
    // answered with that, and nothing is started.
    let off: SessionSent = c
        .call(
            "sessions.send",
            &json!({"id": sent.session.id, "prompt": "One more", "apps": ["photocraft"], "agent": "claude", "generate_images": false}),
        )
        .unwrap();
    assert_eq!(off.session.settings.generate_images, Some(false));
    done(&c, &off.task.id);
    let results: Vec<Value> = lab.events(&off.task.id, "tool_result");
    assert!(results.iter().any(|e| e["ok"] == false && e["summary"].as_str().is_some_and(|t| t.contains("turned off for this work"))), "{results:?}");
    assert_eq!(lab.image_runs().len(), 1);
    assert_eq!(lab.audit().len(), 1);

    // An ordinary Codex run of the same session never has the image tool.
    let next: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Now a banner", "apps": ["photocraft"], "agent": "codex"})).unwrap();
    done(&c, &next.task.id);
    let all: Vec<Value> = std::fs::read_to_string(&lab.args).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let ordinary: Vec<&Value> = all.iter().filter(|r| r["agent"] == "codex" && !argv(r).contains(&"features.image_generation=true")).collect();
    assert_eq!(ordinary.len(), 1, "{all:?}");
    assert!(argv(ordinary[0]).windows(2).any(|w| w == ["-c", "features.image_generation=false"]), "{:?}", ordinary[0]);
    assert_eq!(lab.image_runs().len(), 1, "and it made no picture");
}

#[test]
fn a_name_that_is_taken_other_formats_and_a_picture_nothing_names() {
    let lab = Lab::new(&[]);
    let (task, dir) = new_task(&lab.s, PermissionMode::Standard);
    let mut c = lab.mcp(&task);
    let tool = c.list_tools().unwrap().into_iter().find(|t| t["name"] == "generate_image").expect("generate_image is listed");
    assert_eq!(tool["inputSchema"]["required"], json!(["prompt"]));

    // A task of its own has no `assets/`: the pictures go to `generated/` in its folder.
    let r = c.call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let answer: Value = serde_json::from_str(&text(&r)).unwrap();
    assert_eq!(answer["path"].as_str(), dir.join("generated/image.png").to_str());
    assert_eq!(
        (answer["format"].as_str(), answer["generator"].as_str(), answer["made_in_this_message"].as_u64()),
        (Some("png"), Some("codex"), Some(1))
    );
    // The real size, which the generator chose.
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64(), answer["size_asked"].as_str()), (Some(96), Some(64), Some("auto")));
    assert!(answer["note"].as_str().unwrap().contains("It is 96 × 64 px: the generator chooses its own size"), "{answer}");
    // The picture itself comes back too, so the agent sees what was made.
    let image = r.content.iter().find(|c| c["type"] == "image").expect("the picture itself");
    assert_eq!(image["mimeType"], "image/png");

    // The same name again: beside the first, never over it. A JPEG keeps its own extension.
    lab.next("jpeg");
    let r = c.call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(dir.join("generated/image.jpg").is_file());
    lab.next("webp");
    assert!(!c.call_tool("generate_image", json!({"prompt": JAR, "name": "image"})).unwrap().is_error);
    assert!(dir.join("generated/image.webp").is_file());
    lab.next("png");
    assert!(!c.call_tool("generate_image", json!({"prompt": JAR})).unwrap().is_error);
    assert!(dir.join("generated/image-2.png").is_file());

    // However the run answers, the picture is the file that appeared in its conversation's
    // folder: an answer without a path, the real run's answer (three lines, the path with `~`),
    // two new files of which the answer names one, and an answer that names a new picture
    // somewhere else, which is never taken.
    // (In a task of their own: a message makes eight pictures before the user is asked.)
    let (other, other_dir) = new_task(&lab.s, PermissionMode::Standard);
    let mut second = lab.mcp(&other);
    for how in ["unnamed", "tilde", "two", "elsewhere"] {
        lab.next(how);
        let r = second.call_tool("generate_image", json!({"prompt": JAR, "name": how})).unwrap();
        assert!(!r.is_error, "{how}: {}", text(&r));
        let made = std::fs::read(other_dir.join(format!("generated/{how}.png"))).unwrap();
        assert_eq!(made, std::fs::read(media_fixture("image.png")).unwrap(), "{how}");
    }
    assert!(lab.s.tmp.path().join("elsewhere.webp").is_file() && !other_dir.join("generated/elsewhere.webp").exists());
    assert_eq!(lab.events(&other, "generated").len(), 4);

    // A reference of the task goes to the run as `-i`, by its full path; one outside it does not.
    std::fs::copy(media_fixture("image.jpg"), dir.join("product.jpg")).unwrap();
    lab.next("png");
    let r = c.call_tool("generate_image", json!({"prompt": JAR, "references": ["product.jpg"], "size": "9:16", "name": "tall"})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let runs = lab.image_runs();
    let last = argv(runs.last().unwrap());
    let reference = dir.canonicalize().unwrap().join("product.jpg");
    assert!(last.windows(2).any(|w| w[0] == "-i" && Path::new(w[1]) == reference), "{last:?}");
    assert!(runs.last().unwrap()["stdin"].as_str().unwrap().contains("portrait"), "{:?}", runs.last());
    // The stand-in's picture is 96 × 64 whatever was asked: the answer says it is not portrait.
    let answer: Value = serde_json::from_str(&text(&r)).unwrap();
    assert!(answer["note"].as_str().unwrap().contains("NOT the portrait picture that was asked for"), "{answer}");
    let outside = lab.s.tmp.path().join("private.png");
    std::fs::copy(media_fixture("image.png"), &outside).unwrap();
    let r = c.call_tool("generate_image", json!({"prompt": JAR, "references": [outside]})).unwrap();
    assert!(r.is_error && text(&r).contains("outside this task's folders"), "{}", text(&r));
    assert_eq!(lab.image_runs().len(), runs.len(), "nothing was started for it");

    // One log for all of them, one audit row and one event each.
    let log = std::fs::read_to_string(dir.join("generated/GENERATED.md")).unwrap();
    assert_eq!(log.matches("\n## ").count(), 5, "{log}");
    assert!(log.contains("product.jpg"), "the reference is in the log: {log}");
    assert_eq!(lab.audit().len(), 9);
    assert_eq!(lab.events(&task, "generated").len(), 5);
}

/// Each way of not getting a picture says what happened in its own words, and leaves no file, no
/// log entry, no audit row and no event.
#[test]
fn the_plan_limit_a_file_that_is_not_a_picture_and_a_run_that_fails_are_each_their_own_error() {
    let lab = Lab::new(&[("CRAFTCREW_GENERATE_TIMEOUT_MS", "1500".into())]);
    let (task, dir) = new_task(&lab.s, PermissionMode::Standard);
    let mut c = lab.mcp(&task);
    for (how, why) in [
        ("limit", "Codex's plan limit is reached, so it makes no picture now"),
        ("text", "Codex left a file that is not a picture"),
        ("none", "Codex could not make the picture: this account has no image generation tool"),
        ("fail", "Codex failed before it made a picture (exit status: 1): error: stream disconnected before completion"),
        ("hang", "Codex did not finish the picture in 1 s and was stopped"),
    ] {
        lab.next(how);
        let r = c.call_tool("generate_image", json!({"prompt": JAR})).unwrap();
        assert!(r.is_error, "{how}: {r:?}");
        assert!(text(&r).contains(why), "{how}: {}", text(&r));
        // What to do instead is always said.
        assert!(text(&r).contains("render_html") || how == "limit" && text(&r).contains("Do not call generate_image again"), "{how}: {}", text(&r));
    }
    // The limit names when it resets, as Codex said it.
    lab.next("limit");
    let r = c.call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(text(&r).contains("try again at Oct 14th, 2026 3:05 PM"), "{}", text(&r));

    assert!(!dir.join("generated").exists() || std::fs::read_dir(dir.join("generated")).unwrap().next().is_none(), "nothing was saved");
    assert!(lab.audit().is_empty());
    assert!(lab.events(&task, "generated").is_empty() && lab.events(&task, "file_written").is_empty());

    // After all that a picture is still made.
    lab.next("png");
    let r = c.call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
}

#[test]
fn read_mode_refuses_before_anything_is_started() {
    let lab = Lab::new(&[]);
    let (task, dir) = new_task(&lab.s, PermissionMode::Read);
    let mut c = lab.mcp(&task);
    let r = c.call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(
        r.is_error && text(&r).contains("Not allowed in mode \"Read only\"") && text(&r).contains("tell the user what you would generate"),
        "{}",
        text(&r)
    );
    assert!(lab.image_runs().is_empty() && !dir.join("generated").exists());
}

#[test]
fn no_generator_says_which_part_is_missing() {
    // Codex is too old to have the feature.
    let list = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(list.path(), "hooks  stable  true\nshell_tool  under development  false\n").unwrap();
    let lab = Lab::new(&[("FAKE_FEATURES_CODEX", list.path().display().to_string())]);
    let (task, dir) = new_task(&lab.s, PermissionMode::Standard);
    let r = lab.mcp(&task).call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(r.is_error, "{r:?}");
    let said = text(&r);
    assert!(said.starts_with("No picture generator is available on this computer: ") && said.contains("codex update"), "{said}");
    assert!(said.contains("render_html") && said.contains("fetch_file") && said.contains("handoff.md"), "{said}");
    assert!(lab.image_runs().is_empty() && !dir.join("generated").exists());

    // Codex is not installed at all.
    let s = Sandbox::new();
    std::fs::remove_file(s.tmp.path().join("agents-bin/codex")).unwrap();
    let lab = Lab::with(s, &[]);
    let (task, _) = new_task(&lab.s, PermissionMode::Standard);
    let r = lab.mcp(&task).call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(r.is_error && text(&r).contains("No picture generator is available on this computer: Codex is not installed"), "{}", text(&r));

    // Codex is signed in with an API key: never used for a picture either.
    let s = Sandbox::new();
    std::fs::write(s.tmp.path().join("fake-auth"), "codex=api\n").unwrap();
    let lab = Lab::with(s, &[]);
    let (task, _) = new_task(&lab.s, PermissionMode::Standard);
    let r = lab.mcp(&task).call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(r.is_error && text(&r).starts_with("No picture generator is available on this computer: "), "{}", text(&r));
    assert!(lab.image_runs().is_empty());
}

fn pending(s: &Sandbox) -> Vec<ApprovalInfo> {
    serde_json::from_str(&s.ok(&["approvals", "--json"])).unwrap()
}

fn wait_pending(s: &Sandbox) -> ApprovalInfo {
    let started = Instant::now();
    loop {
        if let Some(a) = pending(s).into_iter().next() {
            return a;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "no approval request");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Eight pictures of a message are made without a word; the ninth waits for the user.
#[test]
fn the_ninth_picture_of_a_message_asks_for_approval() {
    let lab = Lab::new(&[]);
    let (task, dir) = new_task(&lab.s, PermissionMode::Standard);
    let mut c = lab.mcp(&task);
    for n in 1..=8u64 {
        let r = c.call_tool("generate_image", json!({"prompt": JAR, "name": format!("p{n}")})).unwrap();
        assert!(!r.is_error, "{n}: {}", text(&r));
        let answer: Value = serde_json::from_str(&text(&r)).unwrap();
        assert_eq!((answer["made_in_this_message"].as_u64(), answer["limit"].as_u64()), (Some(n), Some(8)));
        assert!(pending(&lab.s).is_empty(), "picture {n} asked");
    }

    // The ninth: nothing is started until the user says yes.
    let ninth = std::thread::spawn(move || {
        let r = c.call_tool("generate_image", json!({"prompt": JAR, "name": "p9"})).unwrap();
        (r, c)
    });
    let ask = wait_pending(&lab.s);
    // The question is about the tool itself, not about one of the task's apps.
    assert_eq!(
        (ask.task_id.as_str(), &ask.subject, ask.action.as_str()),
        (task.as_str(), &craftcrew_proto::subject::Subject::tool("generate_image"), "generate_image")
    );
    assert_eq!(ask.params["n"], 9);
    assert_eq!(
        ask.reason.as_deref(),
        Some("make picture 9 of this message with the image generator (the limit is 8 a message; each one uses your plan's allowance)")
    );
    assert_eq!(lab.image_runs().len(), 8, "the ninth has not started");
    lab.s.ok(&["approve", &ask.id.to_string()]);
    let (r, mut c) = ninth.join().unwrap();
    assert!(!r.is_error, "{}", text(&r));
    assert!(dir.join("generated/p9.png").is_file());
    assert_eq!(lab.events(&task, "generated").last().map(|e| e["n"].as_u64()), Some(Some(9)));

    // The tenth asks again; "no" makes nothing and says so.
    let tenth = std::thread::spawn(move || c.call_tool("generate_image", json!({"prompt": JAR, "name": "p10"})).unwrap());
    let ask = wait_pending(&lab.s);
    assert_eq!(ask.params["n"], 10);
    lab.s.ok(&["approve", &ask.id.to_string(), "--deny"]);
    let r = tenth.join().unwrap();
    assert!(r.is_error && text(&r).contains("The user did not allow one more picture"), "{}", text(&r));
    assert!(!dir.join("generated/p10.png").exists());
    assert_eq!(lab.audit().len(), 9);
}

/// The settings and the session's own choice: off, and a limit of the user's.
#[test]
fn turned_off_in_the_settings_and_a_limit_of_the_sessions_own() {
    let s = Sandbox::new();
    s.ok(&["config", "set", "images.generate", "false"]);
    let lab = Lab::with(s, &[]);
    let (task, dir) = new_task(&lab.s, PermissionMode::Standard);
    let r = lab.mcp(&task).call_tool("generate_image", json!({"prompt": JAR})).unwrap();
    assert!(r.is_error && text(&r).contains("Generating pictures is turned off for this work"), "{}", text(&r));
    assert!(lab.image_runs().is_empty() && !dir.join("generated").exists());

    // On again, with one picture a message; the "Dangerously skip permissions" mode is never asked.
    lab.s.ok(&["config", "set", "images.generate", "true"]);
    lab.s.ok(&["config", "set", "images.max_per_message", "1"]);
    let (task, dir) = new_task(&lab.s, PermissionMode::Dangerous);
    let mut c = lab.mcp(&task);
    for name in ["a", "b", "c"] {
        let r = c.call_tool("generate_image", json!({"prompt": JAR, "name": name})).unwrap();
        assert!(!r.is_error, "{}", text(&r));
    }
    assert!(pending(&lab.s).is_empty());
    assert!(dir.join("generated/c.png").is_file());
    // "Auto" never asks, so past the limit it is refused.
    let (task, dir) = new_task(&lab.s, PermissionMode::Auto);
    let mut c = lab.mcp(&task);
    assert!(!c.call_tool("generate_image", json!({"prompt": JAR, "name": "a"})).unwrap().is_error);
    let r = c.call_tool("generate_image", json!({"prompt": JAR, "name": "b"})).unwrap();
    assert!(r.is_error && text(&r).contains("Not allowed in mode"), "{}", text(&r));
    assert!(pending(&lab.s).is_empty() && !dir.join("generated/b.png").exists());
}

/// A template of the user's whose brief has a prompt for an AI image tool.
fn key_visual_template(s: &Sandbox) {
    let dir = s.home().join("templates");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("key-visual.md"),
        "---\nname: Key visual\ncategory: My templates\ndescription: One key visual with a headline.\ngenerator: true\n---\n\
         A key visual for {{PRODUCT}}.\n\n### AI generator prompt\n\nA still of {{PRODUCT}} on {{SURFACE}}; the user generates it in their own tool.\n",
    )
    .unwrap();
}

/// What the stand-in Claude was told with the message that starts with `prompt`.
fn told(lab: &Lab, prompt: &str) -> String {
    let log = std::fs::read_to_string(&lab.args).unwrap();
    let run: Value = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .find(|r: &Value| r["agent"] == "claude" && r["stdin"].as_str().is_some_and(|x| x.starts_with(prompt)))
        .unwrap_or_else(|| panic!("no run of claude for \"{prompt}\" in {log}"));
    run["stdin"].as_str().unwrap().to_owned()
}

fn templates(c: &Client) -> Vec<craftcrew_proto::ipc::TemplateInfo> {
    c.call("templates.list", &Value::Null).unwrap()
}

/// What a template with prompts for an AI tool says, to people and to the agent, follows what
/// this computer can make: with a generator the stills are made in the session.
#[test]
fn with_a_generator_a_templates_stills_are_made_here_and_the_texts_say_so() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    key_visual_template(&s);
    let lab = Lab::with(s, &[]);
    let c = Client::connect(&lab.s.socket()).unwrap().with_timeout(Duration::from_secs(60));

    // For people: the picker's note (`templates.list`) and the terminal.
    let list = templates(&c);
    let mine = list.iter().find(|t| t.id == "key-visual").unwrap();
    let note = mine.generator_note.as_deref().unwrap();
    assert!(mine.generator && note.starts_with("Its pictures are made here, with Codex's own image tool on your subscription"), "{note}");
    assert!(note.contains("Video clips and music need your own AI tool") && !note.contains("makes no picture"), "{note}");
    // Every built-in one says the same, and a template without such prompts says nothing.
    assert!(list.iter().filter(|t| t.generator).all(|t| t.generator_note.as_deref() == Some(note)));
    assert!(list.iter().filter(|t| !t.generator).all(|t| t.generator_note.is_none()));
    let listed = lab.s.ok(&["templates", "list", "key visual"]);
    assert!(listed.contains("key-visual") && listed.contains(&format!("\n* {note}\n")), "{listed}");
    assert!(lab.s.ok(&["templates", "show", "key-visual"]).contains(note));

    // For the agent: the note under the message, and the skill that says how.
    let send = |prompt: &str, extra: Value| -> SessionSent {
        let mut params = json!({"prompt": prompt, "apps": ["photocraft"], "agent": "claude", "mode": "single", "template": "key-visual"});
        for (key, value) in extra.as_object().unwrap() {
            params[key] = value.clone();
        }
        let sent: SessionSent = c.call("sessions.send", &params).unwrap();
        done(&c, &sent.task.id);
        sent
    };
    let sent = send("A key visual for our honey", json!({}));
    let said = told(&lab, "A key visual for our honey");
    assert!(said.contains("**Stills are made here**") && said.contains("`generate_image`") && said.contains("Codex's own image tool"), "{said}");
    assert!(said.contains("This message may make 8 pictures") && said.contains("the skill `image-generation`"), "{said}");
    assert!(said.contains("**Video clips, music and voices are never made from a prompt here.**") && said.contains("`assets/takes/`"), "{said}");
    assert!(!said.contains("CraftCrew makes no picture"), "{said}");
    let folder = Path::new(&sent.session.workdir);
    let skill = std::fs::read_to_string(folder.join(".claude/skills/image-generation/SKILL.md")).unwrap();
    assert!(skill.contains("## Without a generator") && skill.contains("## Never a key"), "{skill}");

    // The session's own limit is the one the note names; turned off for the session, or a
    // read-only message: everything is handed over, as without a generator.
    send("Two more", json!({"id": sent.session.id, "images_per_message": 3}));
    assert!(told(&lab, "Two more").contains("This message may make 3 pictures"));
    send("None now", json!({"id": sent.session.id, "generate_images": false}));
    let off = told(&lab, "None now");
    assert!(off.contains("CraftCrew makes no picture or video from a prompt here") && !off.contains("Stills are made here"), "{off}");
    send("Only look", json!({"permission": "read"}));
    assert!(told(&lab, "Only look").contains("CraftCrew makes no picture or video from a prompt here"));

    // Turned off in the settings: people are told at once.
    lab.s.ok(&["config", "set", "images.generate", "false"]);
    let note = templates(&c).into_iter().find(|t| t.id == "key-visual").unwrap().generator_note.unwrap();
    assert!(note.starts_with("Needs your AI image or video tool"), "{note}");
}

#[test]
fn without_a_generator_a_templates_prompts_are_all_handed_over_and_the_texts_say_so() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    key_visual_template(&s);
    // No Codex on this computer: nothing makes a picture.
    std::fs::remove_file(s.tmp.path().join("agents-bin/codex")).unwrap();
    let lab = Lab::with(s, &[]);
    let c = Client::connect(&lab.s.socket()).unwrap().with_timeout(Duration::from_secs(60));

    let note = templates(&c).into_iter().find(|t| t.id == "key-visual").unwrap().generator_note.unwrap();
    assert_eq!(
        note,
        "Needs your AI image or video tool: CraftCrew writes the prompts and builds the rest in the apps, it makes no picture or video from a prompt."
    );
    let listed = lab.s.ok(&["templates", "list", "key visual"]);
    assert!(listed.contains(&format!("\n* {note}\n")) && !listed.contains("made here"), "{listed}");

    let sent: SessionSent = c
        .call(
            "sessions.send",
            &json!({"prompt": "A key visual for our honey", "apps": ["photocraft"], "agent": "claude", "mode": "single", "template": "key-visual"}),
        )
        .unwrap();
    done(&c, &sent.task.id);
    let said = told(&lab, "A key visual for our honey");
    assert!(said.contains("CraftCrew makes no picture or video from a prompt here (no picture generator is installed and signed in"), "{said}");
    assert!(!said.contains("Stills are made here") && !said.contains("generate_image"), "{said}");
    assert!(said.contains("`handoff.md`") && said.contains("`assets/takes/`"), "{said}");
    // The skill still comes: it says what to do without a generator.
    assert!(Path::new(&sent.session.workdir).join(".claude/skills/image-generation/SKILL.md").is_file());
}
