//! The hub's `render_html` with a stand-in backend: what reaches the renderer, what is refused
//! before it, and what the agent is told.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use craftcrew_core::hub::{ApprovalAsk, Hub, HubBackend, HubTask, NarrateArgs, Official};
use craftcrew_core::render::{RenderArgs, Rendered};
use craftcrew_mcp::ToolResult;
use craftcrew_proto::ipc::{AppCommands, AppStatus, Said};
use craftcrew_proto::{AgentEvent, ApprovalDecision, CraftApp, PermissionMode, TtsProvider, TtsVoice};
use serde_json::{Value, json};

/// Writes a small file where the picture goes, like the daemon's renderer.
struct Rendering {
    mode: PermissionMode,
    asked: Vec<(RenderArgs, PathBuf)>,
    events: Vec<AgentEvent>,
}

impl HubBackend for Rendering {
    fn mode(&self, _: CraftApp) -> PermissionMode {
        self.mode
    }
    fn app_status(&mut self, _: CraftApp) -> Result<AppStatus, String> {
        Err("no app".into())
    }
    fn start_app(&mut self, _: CraftApp) -> Result<(), String> {
        Err("no app".into())
    }
    fn call(&mut self, _: CraftApp, _: &str, _: Value, _: bool) -> Result<Value, String> {
        Err("no app".into())
    }
    fn commands(&mut self, _: CraftApp, _: Option<&str>) -> Result<AppCommands, String> {
        Err("no app".into())
    }
    fn screenshot(&mut self, _: CraftApp, _: &Path) -> Result<Value, String> {
        Err("no app".into())
    }
    fn ask_approval(&mut self, _: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
        Err("no".into())
    }
    fn restart_app(&mut self, _: CraftApp) -> Result<(), String> {
        Err("no".into())
    }
    fn event(&mut self, event: AgentEvent) {
        self.events.push(event);
    }
    fn official_tools(&mut self, _: CraftApp) -> Official {
        Official::NoCli
    }
    fn official_call(&mut self, _: CraftApp, _: &str, _: &Value) -> Result<ToolResult, String> {
        Err("no".into())
    }
    fn narrate(&mut self, _: &NarrateArgs, _: &Path) -> Result<Said, String> {
        Err("no".into())
    }
    fn narration_voices(&mut self, _: Option<TtsProvider>, _: Option<&str>) -> Result<Vec<TtsVoice>, String> {
        Ok(Vec::new())
    }
    fn render_html(&mut self, req: &RenderArgs, out_dir: &Path) -> Result<Rendered, String> {
        self.asked.push((req.clone(), out_dir.to_owned()));
        std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
        let path = out_dir.join(format!("{}.png", req.name));
        std::fs::write(&path, b"PNG").map_err(|e| e.to_string())?;
        Ok(Rendered { path, width: req.width, height: req.height, bytes: 3 })
    }
}

fn text_of(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect()
}

/// A session folder with `assets/`, and the task of a message in it.
fn session(root: &Path) -> HubTask {
    let folder = root.join("sessions/s1");
    std::fs::create_dir_all(folder.join("assets")).unwrap();
    HubTask {
        id: "t".into(),
        apps: vec![CraftApp::PhotoCraft],
        workdir: folder.clone(),
        workspace: root.to_owned(),
        exchange: folder.join("exchange"),
        results: folder.join("photocraft/v1"),
        results_by_app: vec![(CraftApp::PhotoCraft, folder.join("photocraft/v1"))],
        assets: folder.join("assets"),
        narrator: None,
        media: false,
    }
}

fn backend(mode: PermissionMode) -> Rendering {
    Rendering { mode, asked: Vec::new(), events: Vec::new() }
}

#[test]
fn a_page_of_the_session_becomes_a_picture_in_its_assets() {
    let tmp = tempfile::tempdir().unwrap();
    let task = session(tmp.path());
    let folder = task.workdir.clone();
    std::fs::write(folder.join("assets/poster.html"), "<h1 style=\"font: 80px serif\">Sale</h1><img src=\"photo.png\">").unwrap();
    let hub = Hub::new(task);
    let mut b = backend(PermissionMode::Standard);

    let r = hub.call(&mut b, "render_html", &json!({"path": "assets/poster.html", "width": 1080, "height": 1350}));
    assert!(!r.is_error, "{}", text_of(&r));
    let (args, out) = &b.asked[0];
    assert_eq!(out, &folder.join("assets"));
    assert_eq!((args.width, args.height, args.name.as_str()), (1080, 1350, "poster"));
    assert_eq!(args.page, folder.join("assets/poster.html").canonicalize().unwrap());
    let answer: Value = serde_json::from_str(&text_of(&r)).unwrap();
    assert_eq!(answer["path"].as_str(), folder.join("assets/poster.png").to_str());
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64(), answer.get("note")), (Some(1080), Some(1350), None));
    // The picture comes back too, and the file is one of the task's.
    assert!(r.content.iter().any(|c| c["type"] == "image" && c["mimeType"] == "image/png"), "{:?}", r.content);
    assert!(b.events.iter().any(|e| matches!(e, AgentEvent::FileWritten { path } if path.ends_with("assets/poster.png"))), "{:?}", b.events);

    // A name of its own, sizes as whole floats (some clients send 1080.0).
    let r = hub.call(&mut b, "render_html", &json!({"path": "assets/poster.html", "width": 1080.0, "height": 1080.0, "name": "square"}));
    assert!(!r.is_error, "{}", text_of(&r));
    assert_eq!((b.asked[1].0.width, b.asked[1].0.name.as_str()), (1080, "square"));
}

#[test]
fn refused_before_any_browser_starts() {
    let tmp = tempfile::tempdir().unwrap();
    let task = session(tmp.path());
    let folder = task.workdir.clone();
    std::fs::write(folder.join("ok.html"), "<p>ok</p>").unwrap();
    std::fs::write(folder.join("cdn.html"), "<link rel=stylesheet href=\"https://fonts.example.com/css?family=Inter\"><p>hi</p>").unwrap();
    std::fs::write(folder.join("beacon.html"), "<p>hi</p><script>fetch('http://127.0.0.1:7990/')</script>").unwrap();
    std::fs::write(folder.join("notes.txt"), "x").unwrap();
    let outside = tmp.path().join("private.html");
    std::fs::write(&outside, "<p>mine</p>").unwrap();
    let hub = Hub::new(task);
    let mut b = backend(PermissionMode::Standard);

    let size = json!({"width": 800, "height": 600});
    let with = |path: &str| {
        let mut args = size.clone();
        args["path"] = json!(path);
        args
    };
    for (args, why) in [
        // A network address in the page.
        (with("cdn.html"), "names a network address (https://fonts.example.com/css?family=Inter)"),
        (with("beacon.html"), "names a network address (http://127.0.0.1:7990/)"),
        // A path outside the session.
        (with(outside.to_str().unwrap()), "outside this task's folders"),
        (with("../../private.html"), "outside this task's folders"),
        (with("/etc/hosts"), "outside this task's folders"),
        (with("https://example.com/"), "is an address, not a file"),
        (with("missing.html"), "does not exist"),
        (with("notes.txt"), "is not a page"),
        // The size and the name.
        (json!({"path": "ok.html", "height": 600}), "needs `width`"),
        (json!({"path": "ok.html", "width": 800.5, "height": 600}), "needs `width`"),
        (json!({"path": "ok.html", "width": 4, "height": 600}), "between 16 and 8192"),
        (json!({"path": "ok.html", "width": 800, "height": 600, "name": "a/b"}), "only letters, digits"),
        (json!({"width": 800, "height": 600}), "needs `path`"),
    ] {
        let r = hub.call(&mut b, "render_html", &args);
        assert!(r.is_error && text_of(&r).contains(why), "{args}: {}", text_of(&r));
    }
    assert!(b.asked.is_empty(), "nothing reached the renderer");
    assert!(!b.events.iter().any(|e| matches!(e, AgentEvent::FileWritten { .. })));

    // Read only: refused, since it writes a file.
    let mut read = backend(PermissionMode::Read);
    let r = hub.call(&mut read, "render_html", &with("ok.html"));
    assert!(r.is_error && text_of(&r).contains("read only"), "{}", text_of(&r));
    assert!(read.asked.is_empty());
}

#[test]
fn the_tool_is_listed_with_its_size_and_path() {
    let tools = craftcrew_core::hub::tool_definitions(&[CraftApp::PhotoCraft]);
    let tool = tools.iter().find(|t| t["name"] == "render_html").unwrap();
    assert_eq!(tool["inputSchema"]["required"], json!(["path", "width", "height"]));
    assert_eq!(tool["inputSchema"]["properties"]["width"]["maximum"], json!(8192));
    assert_eq!(tool["annotations"]["readOnlyHint"], json!(false));
    let said = tool["description"].as_str().unwrap();
    assert!(said.contains("nothing is loaded from the network") && said.contains("assets folder"), "{said}");
}
