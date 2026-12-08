//! `craftcrew mcp` for looking at what was made: the sessions, a session's results by app and
//! version, a file as something the client's model can see (an image made small, a video's
//! poster with its data, a text), a task's files with its subfolders, and the lists and checks
//! around them (templates, skills, narration, a screenshot, health).

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{BIN, Sandbox, sandbox_with_apps};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::{FakeEdge, make_fake_app_bundle};
use serde_json::{Value, json};

/// The most bytes of one picture in a tool result (`mcp_files::PICTURE_BYTES`).
const PICTURE_BYTES: usize = 600 * 1024;

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

/// The first text block as JSON (the tool's answer; captions and images follow it).
fn json_of(r: &ToolResult) -> Value {
    assert!(!r.is_error, "{}", text(r));
    serde_json::from_str(r.content[0]["text"].as_str().unwrap()).unwrap()
}

/// The image blocks of a result, decoded: (bytes, MIME type, width, height).
fn images(r: &ToolResult) -> Vec<(usize, String, u32, u32)> {
    r.content
        .iter()
        .filter(|b| b["type"] == "image")
        .map(|b| {
            let data = decode(b["data"].as_str().unwrap());
            let picture = image::load_from_memory(&data).unwrap();
            (data.len(), b["mimeType"].as_str().unwrap().to_owned(), picture.width(), picture.height())
        })
        .collect()
}

/// Standard base64, as an MCP image block carries it.
fn decode(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let (mut bits, mut count) = (0_u32, 0_u8);
    for c in text.bytes().filter(|c| *c != b'=') {
        bits = (bits << 6) | u32::try_from(ALPHABET.iter().position(|a| *a == c).unwrap()).unwrap();
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push(u8::try_from((bits >> count) & 0xff).unwrap());
        }
    }
    out
}

/// A picture of noise: as a PNG far heavier than one tool result may be.
fn big_png(path: &Path, width: u32, height: u32) {
    let mut seed = 11_u32;
    let img = image::RgbImage::from_fn(width, height, |_, _| {
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        image::Rgb([next(), next(), next()])
    });
    img.save(path).unwrap();
}

/// VectorCraft installed; every run of the agent "makes" a large poster in the app's version
/// folder, a note beside it and a clip in `assets/`.
fn lab() -> (Sandbox, StdioClient, PathBuf) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let source = s.tmp.path().join("poster-source.png");
    big_png(&source, 2000, 1500);
    assert!(std::fs::metadata(&source).unwrap().len() > 4 * 1024 * 1024);
    let writes = json!({
        "vectorcraft/v1/poster.png": source,
        "vectorcraft/v1/notes.md": "text:# Poster\nOrange on black.",
        "assets/clip.mp4": "clip.mp4",
    });
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_WRITE_FILES", writes.to_string()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let client = StdioClient::start(Path::new(BIN), ["mcp"], &s.env(), Duration::from_secs(120)).unwrap();
    (s, client, source)
}

#[test]
fn a_session_s_results_are_listed_and_its_image_comes_small() {
    let (s, mut c, source) = lab();
    let sent = json_of(
        &c.call_tool(
            "session_send",
            json!({"prompt": "A poster for the jazz night", "apps": ["vectorcraft"], "agent": "claude", "wait_seconds": 60}),
        )
        .unwrap(),
    );
    let (session, task) = (sent["session"].as_str().unwrap().to_owned(), sent["task"].as_str().unwrap().to_owned());
    assert_eq!(sent["message"]["open"], false, "{sent}");

    // The sessions, the latest first.
    let listed = json_of(&c.call_tool("list_sessions", json!({})).unwrap());
    let first = &listed["sessions"][0];
    assert_eq!((first["session"].as_str(), first["messages"].as_u64()), (Some(session.as_str()), Some(1)), "{listed}");
    let workdir = PathBuf::from(first["workdir"].as_str().unwrap());

    // What it made: by app and version, then the other folders, with kind and size.
    let files = json_of(&c.call_tool("session_files", json!({"session": session})).unwrap());
    assert_eq!((files["files"].as_u64(), files["messages"][0]["message"].as_u64()), (Some(3), Some(1)), "{files}");
    let groups = files["messages"][0]["groups"].as_array().unwrap();
    let version = groups.iter().find(|g| g["app"] == "vectorcraft").unwrap_or_else(|| panic!("{files}"));
    assert_eq!(version["version"], 1);
    let poster = version["files"].as_array().unwrap().iter().find(|f| f["kind"] == "image").unwrap();
    let poster_path = poster["path"].as_str().unwrap().to_owned();
    assert_eq!(PathBuf::from(&poster_path), workdir.join("vectorcraft/v1/poster.png"));
    assert_eq!(poster["bytes"].as_u64(), Some(std::fs::metadata(&source).unwrap().len()));
    assert!(version["files"].as_array().unwrap().iter().any(|f| f["kind"] == "document" && f["path"].as_str().unwrap().ends_with("notes.md")));
    let assets = groups.iter().find(|g| g["folder"] == "assets").unwrap_or_else(|| panic!("{files}"));
    assert_eq!(assets["files"][0]["kind"], "video");
    // One message by its number or by a task of it; a session that does not exist is said.
    let by_task = json_of(&c.call_tool("session_files", json!({"session": session, "message": task})).unwrap());
    assert_eq!(by_task["files"], 3);
    let r = c.call_tool("session_files", json!({"session": "nosuchsession"})).unwrap();
    assert!(r.is_error && text(&r).contains("no session \"nosuchsession\""), "{}", text(&r));

    // The image: 4 MB on disk, handed over as a picture under the limit, at most 1024 px.
    let r = c.call_tool("get_file", json!({"path": poster_path})).unwrap();
    let got = json_of(&r);
    assert_eq!((got["kind"].as_str(), got["width"].as_u64(), got["height"].as_u64()), (Some("image"), Some(2000), Some(1500)), "{got}");
    let pictures = images(&r);
    assert_eq!(pictures.len(), 1);
    let (bytes, mime, width, height) = pictures[0].clone();
    assert!(bytes <= PICTURE_BYTES, "{bytes} bytes");
    assert!(std::fs::metadata(&source).unwrap().len() > 6 * bytes as u64, "far smaller than the file");
    assert_eq!(mime, "image/jpeg");
    assert!(width <= 1024 && height <= 1024 && width > height, "{width}x{height}");
    assert_eq!((got["shown"]["width"].as_u64(), got["shown"]["height"].as_u64()), (Some(u64::from(width)), Some(u64::from(height))));
    // Smaller when asked.
    let small = images(&c.call_tool("get_file", json!({"path": poster_path, "max_px": 200})).unwrap());
    assert_eq!((small[0].2, small[0].3), (200, 150));

    // A text comes as text; a video with its data and, when FFmpeg gives one, its poster.
    let notes = json_of(&c.call_tool("get_file", json!({"path": workdir.join("vectorcraft/v1/notes.md")})).unwrap());
    assert_eq!((notes["kind"].as_str(), notes["text"].as_str()), (Some("document"), Some("# Poster\nOrange on black.")));
    let r = c.call_tool("get_file", json!({"path": workdir.join("assets/clip.mp4")})).unwrap();
    let clip = json_of(&r);
    assert_eq!(clip["kind"], "video");
    assert!(clip["media"].is_object() || clip["media_error"].is_string(), "{clip}");
    assert!(clip["poster"].is_object() || clip["poster_error"].is_string(), "{clip}");
    assert_eq!(images(&r).len(), usize::from(clip["poster"].is_object()));

    // Only the workspace is read.
    let r = c.call_tool("get_file", json!({"path": source})).unwrap();
    assert!(r.is_error && text(&r).contains("outside the CraftCrew workspace"), "{}", text(&r));
    let r = c.call_tool("get_file", json!({"path": workdir.join("nope.png")})).unwrap();
    assert!(r.is_error && text(&r).contains("no file"), "{}", text(&r));

    // The task of the message: its own files (not the whole session folder), and its pictures.
    let status = json_of(&c.call_tool("task_status", json!({"id": task})).unwrap());
    let listed: Vec<&str> = status["files"].as_array().unwrap().iter().map(|f| f.as_str().unwrap()).collect();
    assert_eq!(listed.len(), 3, "{status}");
    assert!(listed.contains(&poster_path.as_str()), "{status}");
    assert_eq!(status["session"].as_str(), Some(session.as_str()));
    let r = c.call_tool("task_result", json!({"id": task, "max_px": 512})).unwrap();
    let result = json_of(&r);
    assert_eq!(result["shown"], json!([poster_path]));
    let pictures = images(&r);
    assert_eq!(pictures.len(), 1);
    assert!(pictures[0].0 <= PICTURE_BYTES && pictures[0].2 <= 512, "{:?}", pictures[0]);
    assert!(text(&r).contains("poster.png (2000×1500, shown at "), "{}", text(&r));
    c.close();
    drop(s);
}

#[test]
fn a_task_s_files_are_listed_with_their_subfolders() {
    let (s, mut c, _) = lab();
    let started = json_of(
        &c.call_tool("run_task", json!({"prompt": "Draw a poster", "apps": ["vectorcraft"], "agent": "claude", "wait_seconds": 60})).unwrap(),
    );
    let task = &started["tasks"][0];
    assert_eq!(task["state"], "done", "{started}");
    let workdir = PathBuf::from(task["workdir"].as_str().unwrap());
    let files: Vec<PathBuf> = task["files"].as_array().unwrap().iter().map(|f| PathBuf::from(f.as_str().unwrap())).collect();
    for file in ["vectorcraft/v1/poster.png", "vectorcraft/v1/notes.md", "assets/clip.mp4"] {
        assert!(files.contains(&workdir.join(file)), "{file} in {files:?}");
    }
    let inside: Vec<String> = files.iter().map(|f| f.strip_prefix(&workdir).unwrap().to_string_lossy().into_owned()).collect();
    assert!(
        files.iter().all(|f| f.is_file()) && inside.iter().all(|f| !f.starts_with('.') && !f.contains("/.")),
        "files only, nothing hidden: {inside:?}"
    );
    // The result's picture comes with task_result, small.
    let r = c.call_tool("task_result", json!({"id": task["id"]})).unwrap();
    let pictures = images(&r);
    assert_eq!(pictures.len(), 1, "{}", text(&r));
    assert!(pictures[0].0 <= PICTURE_BYTES && pictures[0].2 <= 1024);

    // A file to work on goes into the task's folder.
    let input = s.tmp.path().join("brief.txt");
    std::fs::write(&input, "Use orange.").unwrap();
    let with_input = json_of(
        &c.call_tool(
            "run_task",
            json!({"prompt": "Follow the brief", "apps": ["vectorcraft"], "agent": "claude", "input": input, "wait_seconds": 60}),
        )
        .unwrap(),
    );
    let folder = PathBuf::from(with_input["tasks"][0]["workdir"].as_str().unwrap());
    assert_eq!(std::fs::read_to_string(folder.join("brief.txt")).unwrap(), "Use orange.");
    assert!(with_input["tasks"][0]["files"].as_array().unwrap().contains(&json!(folder.join("brief.txt"))), "{with_input}");
    c.close();
}

#[test]
fn lists_narration_a_screenshot_and_health() {
    let (s, mut c, _) = lab();
    let edge = FakeEdge::start().unwrap();
    s.ok(&["config", "set", "narration.edge.url", &edge.url()]);
    s.ok(&["config", "set", "narration.edge.voices_url", &edge.voices_url()]);

    let templates = json_of(&c.call_tool("list_templates", json!({})).unwrap());
    let all = templates["templates"].as_array().unwrap();
    assert!(all.len() > 10 && all.iter().all(|t| t["template"].is_string() && t["name"].is_string()), "{}", all.len());
    let one = all[0]["template"].as_str().unwrap();
    let found = json_of(&c.call_tool("list_templates", json!({"search": one})).unwrap());
    assert!(found["templates"].as_array().unwrap().iter().any(|t| t["template"] == one));
    assert!(found["templates"].as_array().unwrap().len() < all.len());
    assert_eq!(json_of(&c.call_tool("list_templates", json!({"search": "zzzzqqqq"})).unwrap())["templates"], json!([]));

    let skills = json_of(&c.call_tool("list_skills", json!({})).unwrap());
    assert!(skills.as_array().unwrap().iter().any(|k| k["builtin"] == true && k["description"].as_str().is_some_and(|d| !d.is_empty())), "{skills}");

    // Narration: the daemon's answer, with the files in the workspace.
    let said = json_of(&c.call_tool("narrate", json!({"text": "Hello world", "name": "intro"})).unwrap());
    assert_eq!(PathBuf::from(said["audio"].as_str().unwrap()), s.workspace().join("narration/intro.wav"), "{said}");
    assert!(said["duration_ms"].as_u64().unwrap() > 0 && said["srt"].is_string(), "{said}");
    let r = c.call_tool("narrate", json!({})).unwrap();
    assert!(r.is_error && text(&r).contains("missing `text`"), "{}", text(&r));

    // A screenshot of the app as it is: the app runs with its channel first.
    s.ok(&["apps", "start", "vectorcraft"]);
    let r = c.call_tool("app_screenshot", json!({"app": "vectorcraft", "max_px": 300})).unwrap();
    let shot = json_of(&r);
    assert_eq!(shot["app"], "vectorcraft");
    let pictures = images(&r);
    assert_eq!(pictures.len(), 1);
    assert!(pictures[0].2 <= 300 && pictures[0].3 <= 300 && pictures[0].0 <= PICTURE_BYTES, "{:?}", pictures[0]);
    let r = c.call_tool("app_screenshot", json!({"app": "photocraft"})).unwrap();
    assert!(r.is_error, "an app that is not installed: {}", text(&r));

    // Health: the agents and the apps, and a wrong settings file as a problem.
    let health = json_of(&c.call_tool("health", json!({})).unwrap());
    assert!(health["agents"].as_array().unwrap().iter().any(|a| a["agent"] == "claude" && a["installed"] == true), "{health}");
    assert!(health["apps"].as_array().unwrap().iter().any(|a| a["app"] == "vectorcraft"), "{health}");
    assert!(health["narration"].is_object(), "{health}");
    // The programs media work needs, each with its state; a required one that cannot be used is a problem.
    let deps = health["deps"].as_array().unwrap();
    assert!(deps.iter().any(|d| d["id"] == "ffmpeg" && d["state"].is_string() && d["optional"] == false), "{health}");
    let problems: Vec<&str> = health["problems"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
    for dep in deps.iter().filter(|d| d["optional"] == false) {
        let title = dep["title"].as_str().unwrap();
        assert_eq!(problems.iter().any(|p| p.starts_with(&format!("{title}: "))), dep["state"] != "ok", "{title}: {health}");
    }
    assert_eq!(health["ok"], problems.is_empty());
    let config = s.home().join("config.toml");
    std::fs::write(&config, format!("default_permision = \"read\"\n{}", s.config())).unwrap();
    let health = json_of(&c.call_tool("health", json!({})).unwrap());
    assert_eq!(health["ok"], false);
    assert!(health["problems"].as_array().unwrap().iter().any(|p| p.as_str().unwrap().contains("default_permision")), "{health}");
    c.close();
}

#[test]
fn the_documentation_names_every_tool() {
    let (_s, mut c, _) = lab();
    let names: Vec<String> = c.list_tools().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_owned()).collect();
    for tool in ["list_sessions", "session_files", "get_file", "list_templates", "list_skills", "narrate", "app_screenshot", "health"] {
        assert!(names.contains(&tool.to_owned()), "{tool} in {names:?}");
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for doc in ["docs/ARCHITECTURE.md", "docs/GUIDE.md"] {
        let text = std::fs::read_to_string(root.join(doc)).unwrap();
        let missing: Vec<&String> = names.iter().filter(|name| !text.contains(&format!("`{name}`"))).collect();
        assert!(missing.is_empty(), "{doc} does not name these tools of `craftcrew mcp`: {missing:?}");
    }
    c.close();
}
