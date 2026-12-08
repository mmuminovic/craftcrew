//! Pictures with the prompt (`craftcrew run --image`, a picture file among the material): Codex
//! and Claude Code are handed the picture itself, `agy` its path; a file that is not a picture
//! that can be sent, or too many of them, is not sent and the stream says so; a file given as
//! `--image` must be a picture. The daemon runs `fake-agent`, which records what it was handed.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{TaskFilter, list_tasks};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::make_fake_app_bundle;
use craftcrew_testkit::media::media_fixture;
use serde_json::{Value, json};

/// VectorCraft installed, `agy` signed in, the daemon recording what each agent got; and a
/// folder of the user's with two pictures, a scan of a kind that is not sent and a brief.
fn lab() -> (Sandbox, PathBuf) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    std::fs::create_dir_all(s.tmp.path().join(".gemini/antigravity-cli")).unwrap();
    let pictures = s.tmp.path().join("Pictures");
    std::fs::create_dir_all(&pictures).unwrap();
    std::fs::copy(media_fixture("image.jpg"), pictures.join("photo.jpg")).unwrap();
    std::fs::copy(media_fixture("image.png"), pictures.join("logo.png")).unwrap();
    std::fs::write(pictures.join("scan.tiff"), b"II*\0\x08\0\0\0").unwrap();
    std::fs::write(pictures.join("brief.txt"), "Sarajevo Jazz").unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    (s, pictures.canonicalize().unwrap())
}

fn runs(s: &Sandbox) -> Vec<Value> {
    std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn text(p: &Path) -> String {
    p.display().to_string()
}

#[test]
fn each_agent_gets_the_pictures_of_the_message() {
    let (s, pictures) = lab();
    let (photo, logo, scan, brief) = (pictures.join("photo.jpg"), pictures.join("logo.png"), pictures.join("scan.tiff"), pictures.join("brief.txt"));
    let size = |p: &Path| std::fs::metadata(p).unwrap().len();
    let not_shown = "error: Not shown to the agent with this message (it can still open the files): scan.tiff (is not a PNG, JPEG or WebP picture)";

    // Codex: `--image <file>` for the picture given as one and for the picture among the
    // material, the given one first; the scan and the brief are material only.
    let out = s.ok(&[
        "run",
        "Edit this photo",
        "--agent",
        "codex",
        "--apps",
        "vectorcraft",
        "--folder",
        &text(&logo),
        "--folder",
        &text(&scan),
        "--folder",
        &text(&brief),
        "--image",
        &text(&photo),
    ]);
    assert!(out.contains(not_shown), "{out}");
    let codex = &runs(&s)[0];
    assert_eq!(
        codex["images"],
        json!([
            {"path": text(&photo), "media_type": "image/jpeg", "bytes": size(&photo)},
            {"path": text(&logo), "media_type": "image/png", "bytes": size(&logo)},
        ])
    );
    let stdin = codex["stdin"].as_str().unwrap();
    assert!(
        stdin.ends_with(&format!("Pictures sent with this message (attached), in this order:\n1. `{}`\n2. `{}`\n", text(&photo), text(&logo))),
        "{stdin}"
    );
    // The picture is material like any attached file.
    let task = Db::open(s.home().join("craftcrew.db")).unwrap().with(|c| list_tasks(c, &TaskFilter::default())).unwrap().remove(0);
    assert_eq!(task.folders, [photo.clone(), logo.clone(), scan.clone(), brief.clone()]);

    // A continuation resumes the conversation that has the pictures: they are not sent again.
    s.ok(&["continue", &task.id, "Make it warmer"]);
    let again = &runs(&s)[1];
    assert_eq!(again["images"], json!([]));
    assert!(!again["argv"].as_array().unwrap().contains(&json!("--image")), "{again}");

    // Claude Code: the pictures inside the prompt, each under the name of its file.
    let out = s.ok(&["run", "Edit this photo", "--agent", "claude", "--apps", "vectorcraft", "--image", &text(&photo), "--image", &text(&logo)]);
    assert!(!out.contains("Not shown"), "{out}");
    let claude = &runs(&s)[2];
    assert_eq!(
        claude["images"],
        json!([
            {"media_type": "image/jpeg", "bytes": size(&photo), "label": format!("Picture 1: `{}`", text(&photo))},
            {"media_type": "image/png", "bytes": size(&logo), "label": format!("Picture 2: `{}`", text(&logo))},
        ])
    );
    let message: Value = serde_json::from_str(claude["stdin"].as_str().unwrap()).unwrap();
    let last = message["message"]["content"].as_array().unwrap().last().unwrap();
    assert!(last["text"].as_str().unwrap().starts_with("Edit this photo"), "{last}");

    // Gemini: nothing can be attached, so its prompt names the file to open.
    s.ok(&["run", "Edit this photo", "--agent", "gemini", "--apps", "vectorcraft", "--image", &text(&photo)]);
    let gemini = &runs(&s)[3];
    assert_eq!(gemini["images"], json!([]));
    let event: Value = serde_json::from_str(gemini["stdin"].as_str().unwrap()).unwrap();
    let content = event["message"]["content"].as_str().unwrap();
    assert!(content.contains("not attached: open each with your file viewer") && content.ends_with(&format!("1. `{}`\n", text(&photo))), "{content}");

    // Through a session's message too (`sessions.send {images}`).
    s.ok(&["session", "send", "Use this logo", "--agent", "codex", "--apps", "vectorcraft", "--image", &text(&logo)]);
    let session = runs(&s).pop().unwrap();
    assert_eq!(session["images"], json!([{"path": text(&logo), "media_type": "image/png", "bytes": size(&logo)}]));
}

#[test]
fn a_file_given_as_a_picture_must_be_one_and_only_four_are_shown() {
    let (s, pictures) = lab();
    let (scan, brief) = (pictures.join("scan.tiff"), pictures.join("brief.txt"));
    // Not a picture that can be sent: nothing is started, and the reason is said.
    for (file, why) in [(&brief, "is not a PNG, JPEG or WebP picture"), (&scan, "is not a PNG, JPEG or WebP picture")] {
        let out = s.craftcrew(&["run", "Edit this", "--agent", "codex", "--apps", "vectorcraft", "--image", &text(file)]);
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!out.status.success(), "{said}");
        assert!(said.contains(&format!("{} {why}, so it cannot be sent as a picture (attach it as material instead)", text(file))), "{said}");
    }
    let out = s.craftcrew(&["run", "Edit this", "--agent", "codex", "--apps", "vectorcraft", "--image", "/nowhere/photo.jpg"]);
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("--image /nowhere/photo.jpg"), "{out:?}");
    assert!(runs(&s).is_empty(), "no agent was started");

    // Six pictures: the first four are sent, the others named.
    let mut args: Vec<String> = ["run", "Compare these", "--agent", "codex", "--apps", "vectorcraft"].iter().map(|a| (*a).to_owned()).collect();
    for n in 1..=6 {
        let shot = pictures.join(format!("shot-{n}.png"));
        std::fs::copy(media_fixture("image.png"), &shot).unwrap();
        args.extend(["--image".to_owned(), text(&shot)]);
    }
    let out = s.ok(&args.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(
        out.contains("error: Not shown to the agent with this message (it can still open the files): shot-5.png, shot-6.png (only the first 4 pictures of a message are shown)"),
        "{out}"
    );
    let got: Vec<String> = runs(&s)[0]["images"].as_array().unwrap().iter().map(|i| i["path"].as_str().unwrap().to_owned()).collect();
    assert_eq!(got, (1..=4).map(|n| text(&pictures.join(format!("shot-{n}.png")))).collect::<Vec<_>>());
}
