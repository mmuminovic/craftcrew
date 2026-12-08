//! The hub's `render_html` end to end: an MCP client talks to `craftcrew mcp --task <id>`, the
//! daemon renders with `fake-browser` (`CRAFTCREW_BROWSER`). No real browser is started.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{BIN, Sandbox};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_events};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind};
use serde_json::{Value, json};

/// A sandbox whose daemon runs with `env` (the browser to use, how it behaves), and a running
/// task in it with its folder made.
fn lab(env: &[(&str, String)], permission: PermissionMode) -> (Sandbox, String, PathBuf) {
    let s = Sandbox::new();
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let task = db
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
            craftcrew_core::repo::set_task_state(c, &t.id, craftcrew_proto::TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap();
    let dir = s.workspace().join("tasks").join(&task);
    std::fs::create_dir_all(&dir).unwrap();
    (s, task, dir)
}

fn fake_browser() -> (&'static str, String) {
    ("CRAFTCREW_BROWSER", craftcrew_testkit::fake_browser_bin().unwrap().display().to_string())
}

fn mcp(s: &Sandbox, task: &str) -> StdioClient {
    StdioClient::start(Path::new(BIN), ["mcp", "--task", task], &s.env(), Duration::from_secs(60)).unwrap()
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

fn written(s: &Sandbox, task: &str) -> Vec<String> {
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let events = db.with(|c| list_events(c, task, 0, None)).unwrap();
    events.into_iter().filter(|e| e.payload["type"] == "file_written").filter_map(|e| e.payload["path"].as_str().map(str::to_owned)).collect()
}

#[test]
fn a_page_of_the_task_becomes_a_png_in_its_folder() {
    let log = tempfile::NamedTempFile::new().unwrap();
    let (s, task, dir) = lab(&[fake_browser(), ("FAKE_BROWSER_LOG", log.path().display().to_string())], PermissionMode::Standard);
    let mut c = mcp(&s, &task);

    let tools = c.list_tools().unwrap();
    let tool = tools.iter().find(|t| t["name"] == "render_html").expect("render_html is listed");
    assert_eq!(tool["inputSchema"]["required"], json!(["path", "width", "height"]));

    std::fs::write(dir.join("poster.html"), "<h1 style=\"font:90px serif\">Spring sale</h1><img src=\"photo.png\">").unwrap();
    let r = c.call_tool("render_html", json!({"path": "poster.html", "width": 540, "height": 675})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let answer: Value = serde_json::from_str(&text(&r)).unwrap();
    let png = dir.join("poster.png");
    assert_eq!(answer["path"].as_str(), png.to_str());
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(540), Some(675)));
    let bytes = std::fs::read(&png).unwrap();
    assert_eq!(craftcrew_testkit::png::png_size(&bytes), Some((540, 675)));
    assert_eq!(answer["bytes"].as_u64(), Some(bytes.len() as u64));
    // The picture comes back as an image, and the file is one of the task's.
    let image = r.content.iter().find(|c| c["type"] == "image").expect("the picture itself");
    assert_eq!(image["mimeType"], "image/png");
    assert_eq!(written(&s, &task), [png.display().to_string()]);

    // Again, with a name: beside the first, never over it.
    let again = c.call_tool("render_html", json!({"path": dir.join("poster.html"), "width": 540, "height": 540, "name": "poster"})).unwrap();
    assert!(!again.is_error, "{}", text(&again));
    assert!(dir.join("poster-2.png").is_file());
    assert_eq!(std::fs::read(&png).unwrap(), bytes);

    // The browser ran headless with a profile of its own under the cache, which is gone again.
    let calls: Vec<Value> = std::fs::read_to_string(log.path()).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(calls.len(), 2);
    let args: Vec<&str> = calls[0]["args"].as_array().unwrap().iter().filter_map(|a| a.as_str()).collect();
    assert!(
        args.contains(&"--headless=new") && args.contains(&"--window-size=540,675") && args.contains(&"--proxy-server=http://127.0.0.1:9"),
        "{args:?}"
    );
    let profile = args.iter().find_map(|a| a.strip_prefix("--user-data-dir=")).unwrap();
    assert!(Path::new(profile).starts_with(s.home().join("cache/render")), "{profile}");
    assert!(!Path::new(profile).exists(), "the scratch folder is removed");
}

#[test]
fn no_browser_is_a_plain_error() {
    let missing = std::env::temp_dir().join("craftcrew-no-such-browser");
    let (s, task, dir) = lab(&[("CRAFTCREW_BROWSER", missing.display().to_string())], PermissionMode::Standard);
    std::fs::write(dir.join("card.html"), "<p>hi</p>").unwrap();
    let mut c = mcp(&s, &task);
    let r = c.call_tool("render_html", json!({"path": "card.html", "width": 400, "height": 300})).unwrap();
    assert!(r.is_error, "{r:?}");
    assert!(text(&r).contains("No Chromium browser was found on this computer (Google Chrome, Chromium, Microsoft Edge or Brave)"), "{}", text(&r));
    assert!(!dir.join("card.png").exists());
    assert!(written(&s, &task).is_empty());
}

#[test]
fn a_path_outside_the_task_and_a_network_address_are_refused() {
    let log = tempfile::NamedTempFile::new().unwrap();
    let (s, task, dir) = lab(&[fake_browser(), ("FAKE_BROWSER_LOG", log.path().display().to_string())], PermissionMode::Standard);
    let outside = s.tmp.path().join("private.html");
    std::fs::write(&outside, "<p>not the task's</p>").unwrap();
    std::fs::write(dir.join("cdn.html"), "<script src=\"https://cdn.example.com/chart.js\"></script><canvas></canvas>").unwrap();
    std::fs::write(dir.join("font.html"), "<style>@import url(//fonts.example.com/inter.css);</style><p>hi</p>").unwrap();
    let mut c = mcp(&s, &task);

    for (path, why) in [
        (outside.display().to_string(), "outside this task's folders"),
        ("../../../private.html".to_owned(), "outside this task's folders"),
        ("cdn.html".to_owned(), "names a network address (https://cdn.example.com/chart.js)"),
        ("font.html".to_owned(), "names a network address (//fonts.example.com/inter.css)"),
    ] {
        let r = c.call_tool("render_html", json!({"path": path, "width": 400, "height": 300})).unwrap();
        assert!(r.is_error && text(&r).contains(why), "{path}: {}", text(&r));
    }
    assert_eq!(std::fs::read_to_string(log.path()).unwrap(), "", "no browser was started");
    assert!(written(&s, &task).is_empty());
}

#[test]
fn a_browser_that_hangs_is_stopped_and_read_only_is_refused() {
    let env = [fake_browser(), ("FAKE_BROWSER", "hang".to_owned()), ("CRAFTCREW_RENDER_TIMEOUT_MS", "400".to_owned())];
    let (s, task, dir) = lab(&env, PermissionMode::Standard);
    std::fs::write(dir.join("slow.html"), "<p>hi</p>").unwrap();
    let mut c = mcp(&s, &task);
    let started = std::time::Instant::now();
    let r = c.call_tool("render_html", json!({"path": "slow.html", "width": 400, "height": 300})).unwrap();
    assert!(r.is_error && text(&r).contains("did not finish the picture"), "{}", text(&r));
    assert!(started.elapsed() < Duration::from_secs(30), "{:?}", started.elapsed());
    assert!(!dir.join("slow.png").exists());

    let (s, task, dir) = lab(&[fake_browser()], PermissionMode::Read);
    std::fs::write(dir.join("card.html"), "<p>hi</p>").unwrap();
    let mut c = mcp(&s, &task);
    let r = c.call_tool("render_html", json!({"path": "card.html", "width": 400, "height": 300})).unwrap();
    assert!(r.is_error && text(&r).contains("read only"), "{}", text(&r));
    assert!(!dir.join("card.png").exists());
}
