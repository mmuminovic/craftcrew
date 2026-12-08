//! Batch work on image files without an agent, end to end: `craftcrew images …`, the hub's
//! `images_batch` and the recipes `convert-folder` and `resize-folder`, with `fake-craft` installed
//! as `photocraft-cli` and `lightcraft-cli` (it reads PNGs and writes one-colour PNGs of the size
//! the real program would). The real programs and apps are never touched.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, TaskFilter, insert_task, list_approvals, list_audit, list_events, list_tasks};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};
use craftcrew_testkit::png::{png_size, tiny_png};
use craftcrew_testkit::{fake_craft_bin, make_fake_app_bundle};
use serde_json::{Value, json};

const PHOTOCRAFT: &str = "0.7.0";
const LIGHTCRAFT: &str = "0.6.0";

/// `fake-craft` as the `<app>-cli` of `version`, where `craftcrew install-cli` puts it.
fn install_cli(s: &Sandbox, app: CraftApp, version: &str) {
    let bin = s.home().join("bin").join(app.as_str()).join(version);
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(fake_craft_bin().unwrap(), bin.join(format!("{app}-cli"))).unwrap();
}

/// A sandbox with PhotoCraft and LightCraft installed; with `cli`, also their command line programs.
fn sandbox(cli: bool) -> Sandbox {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, PHOTOCRAFT).unwrap();
    make_fake_app_bundle(&apps, CraftApp::LightCraft, LIGHTCRAFT).unwrap();
    if cli {
        install_cli(&s, CraftApp::PhotoCraft, PHOTOCRAFT);
        install_cli(&s, CraftApp::LightCraft, LIGHTCRAFT);
    }
    s
}

fn picture(path: &Path, width: u32, height: u32) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, tiny_png(width, height, [200, 60, 20, 255])).unwrap();
}

/// `<workspace>/shoot` with three pictures: wide, tall and square.
fn shoot(s: &Sandbox) -> PathBuf {
    let dir = s.workspace().join("shoot");
    picture(&dir.join("a.png"), 40, 30);
    picture(&dir.join("b.png"), 30, 40);
    picture(&dir.join("c.png"), 20, 20);
    dir
}

fn size(path: &Path) -> (u32, u32) {
    png_size(&std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

/// The file names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

fn db(s: &Sandbox) -> Db {
    Db::open(s.home().join("craftcrew.db")).unwrap()
}

fn events(s: &Sandbox, task: &str) -> Vec<Value> {
    db(s).with(|c| list_events(c, task, 0, None)).unwrap().into_iter().map(|e| e.payload).collect()
}

/// What the stand-in programs were started with.
fn cli_runs(s: &Sandbox) -> Vec<Vec<String>> {
    s.app_requests()
        .into_iter()
        .filter(|e| e.get("cli").is_some())
        .map(|e| e["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_owned()).collect())
        .collect()
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// A task of an agent that "runs", for calls through the hub.
fn agent_task(s: &Sandbox, apps: &[CraftApp], permission: PermissionMode) -> String {
    s.ok(&["daemon"]);
    db(s)
        .with(|c| {
            let new = NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: None,
                apps: apps.to_vec(),
                agent: Some(AgentKind::Claude),
                permission,
                permission_source: Some("explicit".into()),
                prompt: "Resize the shoot".into(),
                workdir: None,
                parent_task_id: None,
            };
            let t = insert_task(c, &new)?;
            craftcrew_core::repo::set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap()
}

fn mcp(s: &Sandbox, task: &str) -> StdioClient {
    StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &s.env(), Duration::from_secs(60)).unwrap()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn json_of(r: &ToolResult) -> Value {
    assert!(!r.is_error, "{}", text(r));
    serde_json::from_str(&text(r)).unwrap()
}

#[test]
fn three_inputs_give_three_outputs_in_the_task_folder_and_a_table() {
    let s = sandbox(true);
    let dir = shoot(&s);
    let out = s.ok(&["images", "resize", dir.to_str().unwrap(), "--long-edge", "20"]);

    // A row per input, then where they are.
    let rows: Vec<Vec<&str>> = out.lines().take(4).map(|l| l.split_whitespace().collect()).collect();
    assert_eq!(rows[0], ["INPUT", "OUTPUT", "PIXELS", "SIZE"], "{out}");
    assert_eq!(&rows[1][..5], ["a.png", "a_20x15.png", "20", "×", "15"], "{out}");
    assert_eq!(&rows[2][..5], ["b.png", "b_15x20.png", "15", "×", "20"], "{out}");
    assert_eq!(&rows[3][..5], ["c.png", "c_20x20.png", "20", "×", "20"], "{out}");
    let task = out.lines().find_map(|l| l.strip_prefix("task ")).unwrap().to_owned();
    let results = s.workspace().join("tasks").join(&task).join("resized");
    assert!(out.contains(&format!("3 of 3 files resized into {} (photocraft-cli {PHOTOCRAFT}, ", results.display())), "{out}");

    // Three new files of the size asked, only they, in the task's folder; the originals as they were.
    assert_eq!(names(&results), ["a_20x15.png", "b_15x20.png", "c_20x20.png"]);
    assert_eq!((size(&results.join("a_20x15.png")), size(&results.join("b_15x20.png"))), ((20, 15), (15, 20)));
    assert_eq!((names(&dir), size(&dir.join("a.png"))), (vec!["a.png".to_owned(), "b.png".to_owned(), "c.png".to_owned()], (40, 30)));

    // The real program's arguments: Fit Image in a square, never enlarging.
    let runs = cli_runs(&s);
    assert_eq!(runs.len(), 3, "{runs:?}");
    let a = runs.iter().find(|r| r[1].ends_with("/shoot/a.png")).unwrap();
    assert_eq!(
        (a[0].as_str(), a[2].as_str(), a[3].as_str(), a[4].as_str(), a[6].as_str()),
        ("run", "--cmd", "file.automate.fitImage", "--params", "--out"),
        "{a:?}"
    );
    assert_eq!(serde_json::from_str::<Value>(&a[5]).unwrap(), json!({"width": 20, "height": 20, "dontEnlarge": true}));

    // The batch is a task of its own that ended, with the table as its text, its files and progress as events…
    let tasks = db(&s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    assert_eq!(tasks.len(), 1);
    let t = &tasks[0];
    assert_eq!(
        (t.id.as_str(), t.kind, t.state, t.apps.as_slice()),
        (task.as_str(), TaskKind::AppCommand, TaskState::Done, [CraftApp::PhotoCraft].as_slice())
    );
    assert!(
        t.prompt.starts_with("images: resize 1 input to 20 px on the longer side") && t.final_text.as_deref().unwrap().contains("a_20x15.png"),
        "{t:?}"
    );
    let events = events(&s, &task);
    let written: Vec<&str> = events.iter().filter(|e| e["type"] == "file_written").map(|e| e["path"].as_str().unwrap()).collect();
    assert_eq!(written.len(), 3, "{events:?}");
    assert!(written.iter().all(|p| p.contains("/resized/")), "{written:?}");
    let last = events.iter().rfind(|e| e["type"] == "progress").unwrap();
    assert_eq!((last["text"].as_str(), last["done"].as_u64(), last["total"].as_u64()), (Some("images resize: 3 of 3 files"), Some(3), Some(3)));
    // …and one audit record.
    let audit = db(&s).with(|c| list_audit(c, Some("images_batch"), None)).unwrap();
    assert_eq!(audit.len(), 1, "{audit:?}");
    assert_eq!((audit[0].task_id.as_deref(), &audit[0].details["done"], &audit[0].details["failed"]), (Some(task.as_str()), &json!(3), &json!(0)));

    // As JSON; a frame that is filled; another format.
    let done: Value = serde_json::from_str(&s.ok(&[
        "images",
        "resize",
        dir.to_str().unwrap(),
        "--width",
        "10",
        "--height",
        "20",
        "--fit",
        "fill",
        "--format",
        "jpg",
        "--quality",
        "80",
        "--out",
        "story",
        "--json",
    ]))
    .unwrap();
    assert_eq!(
        (&done["op"], &done["done"], &done["failed"], &done["program"]),
        (&json!("resize"), &json!(3), &json!(0), &json!(format!("photocraft-cli {PHOTOCRAFT}")))
    );
    let outputs: Vec<&str> = done["items"].as_array().unwrap().iter().map(|i| i["output"].as_str().unwrap()).collect();
    assert!(outputs.iter().all(|o| o.contains("/story/") && o.ends_with("_10x20.jpg")), "{outputs:?}");
    let crop = cli_runs(&s).into_iter().find(|r| r.contains(&"image.crop".to_owned()) && r[1].ends_with("/a.png")).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&crop[5]).unwrap(),
        json!({"x": 12, "y": 0, "width": 15, "height": 30, "targetWidth": 10, "targetHeight": 20}),
        "the middle of the wide picture, in the frame's proportions"
    );
    assert!(crop.ends_with(&["--quality".to_owned(), "80".to_owned()]), "{crop:?}");
}

#[test]
fn a_taken_name_gets_a_number_a_failed_input_does_not_stop_the_others_and_a_path_outside_is_refused() {
    let s = sandbox(true);
    let dir = shoot(&s);
    // The same name and size from another folder, and a file that is no picture.
    picture(&s.workspace().join("more/a.png"), 40, 30);
    std::fs::write(dir.join("broken.png"), "not a picture").unwrap();
    let more = s.workspace().join("more/a.png");

    let out = s.craftcrew(&["images", "convert", dir.to_str().unwrap(), more.to_str().unwrap(), "--format", "jpg"]);
    assert_eq!(out.status.code(), Some(5), "a batch with a failed file ends as failed work: {out:?}");
    assert!(stderr(&out).contains("error: 1 of 5 files failed"), "{out:?}");
    let table = String::from_utf8_lossy(&out.stdout).into_owned();
    let task = table.lines().find_map(|l| l.strip_prefix("task ")).unwrap().to_owned();
    let results = s.workspace().join("tasks").join(&task).join("converted");
    // Four written, the second `a` beside the first; the broken one is a row with the program's reason.
    assert_eq!(names(&results), ["a_40x30-2.jpg", "a_40x30.jpg", "b_30x40.jpg", "c_20x20.jpg", "errors.txt"]);
    let broken = table.lines().find(|l| l.starts_with("broken.png")).unwrap();
    assert!(broken.contains("FAILED") && broken.contains("not an image this program reads"), "{table}");
    assert!(table.contains("4 of 5 files converted into ") && table.contains("1 failed; the reasons are in "), "{table}");
    let log = std::fs::read_to_string(results.join("errors.txt")).unwrap();
    assert!(log.contains("/shoot/broken.png\t") && log.contains("not an image") && log.lines().count() == 1, "{log}");
    let t = db(&s).with(|c| craftcrew_core::repo::get_task(c, &task)).unwrap().unwrap();
    assert_eq!(t.state, TaskState::Done, "what could be done is done");

    // A batch whose every input fails wrote nothing: failed.
    let out = s.craftcrew(&["images", "convert", dir.join("broken.png").to_str().unwrap(), "--format", "jpg", "--json"]);
    assert_eq!(out.status.code(), Some(5), "{out:?}");
    let failed = db(&s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap().into_iter().find(|t| t.state == TaskState::Failed).unwrap();
    assert!(failed.error.as_deref().unwrap().starts_with("no file was written"), "{failed:?}");

    // Outside the workspace: refused before anything runs, by its path, through `..` and through a link.
    let outside = s.home().parent().unwrap().join("elsewhere");
    picture(&outside.join("private.png"), 10, 10);
    std::os::unix::fs::symlink(&outside, s.workspace().join("link")).unwrap();
    let before = cli_runs(&s).len();
    for path in [outside.join("private.png"), s.workspace().join("shoot/../../elsewhere/private.png"), s.workspace().join("link/private.png")] {
        let out = s.craftcrew(&["images", "convert", dir.to_str().unwrap(), path.to_str().unwrap(), "--format", "jpg"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(stderr(&out).contains("is outside the folders this batch may read") && stderr(&out).contains("Nothing was run"), "{out:?}");
    }
    assert_eq!(cli_runs(&s).len(), before, "no program was started, not even for the inputs inside");
    assert_eq!(names(&outside), ["private.png"]);
    // A results folder is a name under the task's folder, never a path.
    for out_dir in ["../up", "/tmp/x", ".hidden"] {
        let out = s.craftcrew(&["images", "convert", dir.to_str().unwrap(), "--format", "jpg", "--out", out_dir]);
        assert_eq!(out.status.code(), Some(2), "{out_dir}: {out:?}");
    }
    assert_eq!(cli_runs(&s).len(), before);
}

#[test]
fn nothing_runs_without_the_program() {
    let s = sandbox(false);
    let dir = shoot(&s);
    let out = s.craftcrew(&["images", "convert", dir.to_str().unwrap(), "--format", "jpg"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let said = stderr(&out);
    assert!(
        said.contains(
            "`convert` is done by photocraft-cli, which is not installed. Install it with `craftcrew install-cli photocraft`; nothing was run."
        ),
        "{said}"
    );
    let out = s.craftcrew(&["images", "develop", dir.to_str().unwrap(), "--preset", "bw"]);
    assert!(stderr(&out).contains("`craftcrew install-cli lightcraft`"), "{out:?}");
    // No task, no folder, no program.
    assert!(db(&s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap().is_empty());
    assert!(!s.workspace().join("tasks").exists() || names(&s.workspace().join("tasks")).is_empty());
    assert!(cli_runs(&s).is_empty());
    assert_eq!(names(&dir), ["a.png", "b.png", "c.png"]);

    // A program of another release than the app is not used either.
    install_cli(&s, CraftApp::PhotoCraft, "0.6.9");
    let out = s.craftcrew(&["images", "convert", dir.to_str().unwrap(), "--format", "jpg"]);
    assert!(
        stderr(&out).contains("the installed one is 0.6.9 while PhotoCraft is 0.7.0") && stderr(&out).contains("craftcrew install-cli photocraft"),
        "{out:?}"
    );
    assert!(cli_runs(&s).is_empty());

    // An agent is told the same, and its task goes on.
    let task = agent_task(&s, &[CraftApp::LightCraft], PermissionMode::Standard);
    let mut c = mcp(&s, &task);
    let r = c.call_tool("images_batch", json!({"op": "develop", "inputs": [dir], "preset": "bw"})).unwrap();
    assert!(r.is_error && text(&r).contains("craftcrew install-cli lightcraft") && text(&r).contains("nothing was run"), "{}", text(&r));
    c.close();
    assert!(cli_runs(&s).is_empty());
}

#[test]
fn develop_and_an_action_list_run_their_programs() {
    let s = sandbox(true);
    let dir = shoot(&s);
    // LightCraft's program, once per photo.
    let out = s.ok(&["images", "develop", dir.to_str().unwrap(), "--preset", "bw-contrast", "--long-edge", "20", "--quality", "90"]);
    let task = out.lines().find_map(|l| l.strip_prefix("task ")).unwrap().to_owned();
    let results = s.workspace().join("tasks").join(&task).join("developed");
    assert_eq!(names(&results), ["a_20x15.jpg", "b_15x20.jpg", "c_20x20.jpg"], "{out}");
    assert!(out.contains(&format!("(lightcraft-cli {LIGHTCRAFT}, ")), "{out}");
    let render = cli_runs(&s).into_iter().find(|r| r[0] == "render" && r[1].ends_with("/a.png")).unwrap();
    assert_eq!(&render[2..3], ["-o"]);
    assert_eq!(&render[4..], ["--preset", "bw-contrast", "--size", "20", "--quality", "90"]);
    // A preset LightCraft does not have: every row says so.
    let out = s.craftcrew(&["images", "develop", dir.to_str().unwrap(), "--preset", "missing"]);
    assert_eq!(out.status.code(), Some(5), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("unknown preset: missing"), "{out:?}");

    // An action list: one run of PhotoCraft's batch over a folder of the inputs; the results back under their names.
    let actions = s.workspace().join("border.json");
    std::fs::write(&actions, r#"[["file.automate.fitImage", {"width": 10, "height": 10}]]"#).unwrap();
    std::fs::write(dir.join("broken.png"), "not a picture").unwrap();
    let line = ["images", "actions", dir.to_str().unwrap(), "--actions", actions.to_str().unwrap(), "--format", "webp"];
    // An action list can run any command: refused in Auto, without asking.
    let before = cli_runs(&s).len();
    let out = s.craftcrew(&[&line[..], &["--permissions", "auto"]].concat());
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(stderr(&out).contains("an action list can run any PhotoCraft command") && stderr(&out).contains("Nothing was done"), "{out:?}");
    assert_eq!(cli_runs(&s).len(), before);
    // In Standard the user is asked; nobody answers here.
    s.ok(&["config", "set", "approval_timeout_s", "1"]);
    let out = s.craftcrew(&line);
    assert!(stderr(&out).contains("needs the user's approval") && stderr(&out).contains("NOT done"), "{out:?}");
    assert_eq!(cli_runs(&s).len(), before);
    let asked = db(&s)
        .with(|c| list_tasks(c, &TaskFilter::default()))
        .unwrap()
        .into_iter()
        .find(|t| t.prompt.contains("play ") && t.permission == PermissionMode::Standard)
        .unwrap();
    let approvals = db(&s).with(|c| list_approvals(c, &asked.id)).unwrap();
    // The question is about the tool itself (the batch needs no window of the app), in the batch's own words.
    assert_eq!(
        approvals.iter().map(|a| (a.subject.clone(), a.action.as_str())).collect::<Vec<_>>(),
        [(craftcrew_proto::subject::Subject::tool("images_batch"), "images_batch.actions")]
    );
    assert!(approvals[0].reason.as_deref().is_some_and(|r| r.ends_with("(`images_batch`)")), "{:?}", approvals[0].reason);
    // Allowed: it runs, and the file that fails is a row with the program's own reason.
    let out = s.craftcrew(&[&line[..], &["--dangerously-skip-permissions"]].concat());
    assert_eq!(out.status.code(), Some(5), "{out:?}");
    let table = String::from_utf8_lossy(&out.stdout).into_owned();
    let task = table.lines().find_map(|l| l.strip_prefix("task ")).unwrap().to_owned();
    let results = s.workspace().join("tasks").join(&task).join("actions");
    assert_eq!(names(&results), ["a_10x8.webp", "b_8x10.webp", "c_10x10.webp", "errors.txt"], "{table}");
    let broken = table.lines().find(|l| l.starts_with("broken.png")).unwrap();
    assert!(broken.contains("FAILED") && broken.contains("not an image"), "{table}");
    let batch = cli_runs(&s).into_iter().find(|r| r[0] == "batch").unwrap();
    assert_eq!(
        (&batch[1..3], batch[3].as_str(), batch[5].as_str(), batch[7].as_str()),
        (&["--actions".to_owned(), actions.canonicalize().unwrap().display().to_string()][..], "--in", "--out", "--error-log"),
        "{batch:?}"
    );
    assert!(batch.ends_with(&["--format".to_owned(), "webp".to_owned()]), "{batch:?}");
    // The working folder is gone.
    assert!(names(&results).iter().all(|n| !n.starts_with('.')));
}

#[test]
fn an_agent_runs_a_batch_through_the_hub_also_without_apps() {
    let s = sandbox(true);
    let dir = shoot(&s);
    let outside = s.home().parent().unwrap().join("elsewhere");
    picture(&outside.join("private.png"), 10, 10);

    // A task without apps (a session's coordinator) has the tools that need none.
    let task = agent_task(&s, &[], PermissionMode::Standard);
    let mut c = mcp(&s, &task);
    let tools: Vec<String> = c.list_tools().unwrap().iter().filter_map(|t| t["name"].as_str().map(str::to_owned)).collect();
    assert!(tools.contains(&"image_info".to_owned()) && tools.contains(&"images_batch".to_owned()), "{tools:?}");
    assert!(!tools.iter().any(|t| t.starts_with("app_")), "{tools:?}");
    let info = json_of(&c.call_tool("image_info", json!({"paths": [dir]})).unwrap());
    assert_eq!(info["count"], 3);

    let done = json_of(&c.call_tool("images_batch", json!({"op": "convert", "inputs": dir, "format": "webp", "quality": 82})).unwrap());
    assert_eq!((&done["done"], &done["failed"], done["files"].as_array().unwrap().len()), (&json!(3), &json!(0), 3), "{done}");
    let results = s.workspace().join("tasks").join(&task).join("converted");
    assert_eq!(names(&results), ["a_40x30.webp", "b_30x40.webp", "c_20x20.webp"]);
    assert_eq!(done["files"][0]["output"].as_str().map(Path::new).and_then(Path::file_name), Some(std::ffi::OsStr::new("a_40x30.webp")));
    // Again: the names are taken, nothing is replaced.
    let again = json_of(&c.call_tool("images_batch", json!({"op": "convert", "inputs": [dir.join("a.png")], "format": "webp"})).unwrap());
    assert!(again["files"][0]["output"].as_str().unwrap().ends_with("/converted/a_40x30-2.webp"), "{again}");
    let written = events(&s, &task).iter().filter(|e| e["type"] == "file_written").count();
    assert_eq!(written, 4);

    // Wrong arguments say what is wrong; a path outside is refused; nothing runs for either.
    let before = cli_runs(&s).len();
    for (arguments, why) in [
        (json!({"op": "convert", "inputs": [dir]}), "`convert` needs `format`"),
        (json!({"op": "resize", "inputs": [dir], "long_edge": 20, "width": 10}), "not both"),
        (json!({"op": "resize", "inputs": [dir], "longEdge": 20}), "unknown field `longEdge`"),
        (json!({"op": "sharpen", "inputs": [dir]}), "unknown variant `sharpen`"),
        (json!({"op": "convert", "inputs": [outside.join("private.png")], "format": "jpg"}), "is outside the folders this batch may read"),
        (json!({"op": "convert", "inputs": [dir], "format": "jpg", "out": "../../up"}), "`out` is a folder name"),
    ] {
        let r = c.call_tool("images_batch", arguments.clone()).unwrap();
        assert!(r.is_error && text(&r).contains(why), "{arguments}: {}", text(&r));
    }
    assert_eq!(cli_runs(&s).len(), before);
    c.close();

    // Read only: nothing is written, and the reading tool still works.
    let task = agent_task(&s, &[CraftApp::PhotoCraft], PermissionMode::Read);
    let mut c = mcp(&s, &task);
    let r = c.call_tool("images_batch", json!({"op": "resize", "inputs": [dir], "long_edge": 20})).unwrap();
    assert!(r.is_error && text(&r).contains("Not allowed in mode \"Read only\"") && text(&r).contains("Nothing was done"), "{}", text(&r));
    assert!(!c.call_tool("image_info", json!({"paths": [dir]})).unwrap().is_error);
    c.close();
    assert_eq!(cli_runs(&s).len(), before);

    // Dangerous: reads anywhere; the results are still in the task's folder.
    let task = agent_task(&s, &[CraftApp::PhotoCraft], PermissionMode::Dangerous);
    let mut c = mcp(&s, &task);
    let done = json_of(&c.call_tool("images_batch", json!({"op": "resize", "inputs": [outside.join("private.png")], "long_edge": 5})).unwrap());
    assert!(done["files"][0]["output"].as_str().unwrap().contains(&format!("/tasks/{task}/resized/private_5x5.png")), "{done}");
    assert_eq!(names(&outside), ["private.png"]);
    c.close();
}

#[test]
fn the_folder_recipes_run_without_an_agent() {
    let s = sandbox(true);
    let dir = shoot(&s);
    let folder = format!("folder={}", dir.display());

    let list = s.ok(&["recipe", "list"]);
    assert!(list.contains("convert-folder") && list.contains("resize-folder"), "{list}");
    let dry = s.ok(&["recipe", "run", "resize-folder", "--var", &folder, "--var", "long_edge=20", "--dry-run"]);
    assert!(dry.contains("1. resize · images") && dry.contains("apps: PhotoCraft") && dry.contains("images: resize"), "{dry}");
    assert!(cli_runs(&s).is_empty() && s.agent_calls().is_empty(), "a dry run starts nothing");

    let out = s.ok(&["recipe", "run", "resize-folder", "--var", &folder, "--var", "long_edge=20"]);
    let tasks = db(&s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    assert_eq!(tasks.len(), 1, "{out}");
    let t = &tasks[0];
    assert_eq!((t.kind, t.state, t.agent, t.batch_id.is_some()), (TaskKind::AppCommand, TaskState::Done, None, true), "{t:?}");
    let results = s.workspace().join("tasks").join(&t.id).join("resized");
    // The empty `format` and `quality` are parameters not given: each picture keeps its format.
    assert_eq!(names(&results), ["a_20x15.png", "b_15x20.png", "c_20x20.png"]);
    assert!(cli_runs(&s).iter().all(|r| r[0] == "run" && !r.contains(&"--quality".to_owned()) && !r.contains(&"--format".to_owned())));

    s.ok(&["recipe", "run", "convert-folder", "--var", &folder, "--var", "format=webp", "--var", "quality=70"]);
    let tasks = db(&s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    let convert = tasks.iter().find(|t| t.prompt.starts_with("images: convert")).unwrap();
    assert_eq!(names(&s.workspace().join("tasks").join(&convert.id).join("converted")), ["a_40x30.webp", "b_30x40.webp", "c_20x20.webp"]);
    let run = cli_runs(&s).into_iter().find(|r| r[0] == "convert").unwrap();
    assert_eq!(&run[1..5], ["--format", "webp", "--quality", "70"]);
    assert!(s.agent_calls().is_empty(), "no agent ran");

    // A recipe of the user's with a step whose operation or parameter is wrong is refused when it is read.
    let recipes = s.home().join("recipes");
    std::fs::create_dir_all(&recipes).unwrap();
    std::fs::write(
        recipes.join("sharpen.toml"),
        "name = \"Sharpen\"\n\n[[steps]]\nid = \"s\"\nkind = \"images\"\ncommand = \"sharpen\"\nparams = { inputs = [\"/x\"], radius = 2 }\n",
    )
    .unwrap();
    let out = s.craftcrew(&["recipe", "show", recipes.join("sharpen.toml").to_str().unwrap()]);
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), stderr(&out));
    assert!(
        !out.status.success()
            && said.contains("`sharpen` is not an operation on images")
            && said.contains("`radius` is not a parameter of an images step"),
        "{said}"
    );
}

#[test]
fn cancelling_the_task_stops_the_batch_and_keeps_what_was_written() {
    let s = sandbox(true);
    let dir = shoot(&s);
    for n in 0..12 {
        picture(&dir.join(format!("more-{n:02}.png")), 20, 20);
    }
    // The daemon, and so the programs it starts, with a program that takes its time over each file.
    s.ok(&["daemon", "--stop"]);
    let started = s.command(&["daemon"]).env("FAKE_CLI_SLEEP_MS", "700").output().unwrap();
    assert!(started.status.success(), "{started:?}");
    let batch =
        s.command(&["images", "convert", dir.to_str().unwrap(), "--format", "jpg", "--json"]).stdout(std::process::Stdio::piped()).spawn().unwrap();
    // Its task appears while it works.
    let begun = std::time::Instant::now();
    let task = loop {
        let running = db(&s).with(|c| list_tasks(c, &TaskFilter::default())).unwrap().into_iter().find(|t| t.state == TaskState::Running);
        if let Some(t) = running.filter(|_| !cli_runs(&s).is_empty()) {
            break t.id;
        }
        assert!(begun.elapsed() < Duration::from_secs(30), "the batch never started");
        std::thread::sleep(Duration::from_millis(50));
    };
    s.ok(&["cancel", &task]);
    let out = batch.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(5), "{out:?}");
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    // One JSON document on stdout, which says the batch was stopped; the exit code says it failed.
    let done: Value = serde_json::from_str(&printed).unwrap_or_else(|e| panic!("{e}: {printed}"));
    assert_eq!(done["cancelled"], true, "{printed}");
    let (written, failed) = (done["done"].as_u64().unwrap(), done["failed"].as_u64().unwrap());
    assert!(written + failed == 15 && failed > 0, "{printed}");
    assert!(out.stderr.is_empty(), "{out:?}");
    // No program was started for the rest; what was written stays, and nothing half-written is left.
    assert!(cli_runs(&s).len() < 15, "{:?}", cli_runs(&s).len());
    let results = s.workspace().join("tasks").join(&task).join("converted");
    let kept = names(&results);
    assert_eq!(kept.iter().filter(|n| n.ends_with(".jpg")).count() as u64, written, "{kept:?}");
    assert!(kept.iter().all(|n| !n.starts_with('.')), "{kept:?}");
    let t = db(&s).with(|c| craftcrew_core::repo::get_task(c, &task)).unwrap().unwrap();
    assert_eq!(t.state, TaskState::Cancelled);
}
