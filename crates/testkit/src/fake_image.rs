//! `fake-agent` as Codex making one picture: the run the hub's `generate_image` starts (`codex
//! exec … -c features.image_generation=true …`, [`is_image_run`]). Nothing is generated: a media
//! fixture is copied to where the real CLI is said to save (`$CODEX_HOME/generated_images/`, else
//! `~/.codex/…`), and the events name it as the real ones are expected to.
//!
//! `FAKE_IMAGE` (`FAKE_IMAGE_CODEX`) chooses what happens:
//!
//! | value | the run |
//! |---|---|
//! | not set, `png` | saves `image.png` (96×64) and prints the tool's item with `saved_path`, then the answer with the path |
//! | `jpeg`, `webp` | the same picture in that format |
//! | `unnamed` | saves the picture, but no event names it (the answer is "Done.") |
//! | `answer` | saves it; only the answer names it (no item of the tool) |
//! | `text` | saves a text file named `.png` and names it |
//! | `none` | saves nothing and answers `CANNOT: …` |
//! | `limit` | prints Codex's usage-limit error and fails (exit 1) |
//! | `fail` | prints an error on stderr and fails (exit 1) |
//! | `hang` | reads the prompt and never answers (for a time limit or a cancel) |
//!
//! The value may also be the path of a file that holds one of these words, so a test can change
//! what the next run does without starting the daemon again. `FAKE_DELAY_MS` is waited before
//! the answer, as in a task's run.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use serde_json::{Value, json};

use crate::fake_agent_run::FAKE_THREAD_ID;

/// Whether `args` (of `codex`) start the run that makes one picture.
pub fn is_image_run(args: &[String]) -> bool {
    args.windows(2).any(|w| w[0] == "-c" && w[1] == "features.image_generation=true")
}

/// Where the fake saves: `$CODEX_HOME/generated_images/<thread>/`, else under `~/.codex`.
pub fn generated_images_dir(codex_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    codex_home.map(Path::to_path_buf).or_else(|| home.map(|h| h.join(".codex"))).map(|dir| dir.join("generated_images").join(FAKE_THREAD_ID))
}

/// The file the next picture gets in `dir`: `ig_<n>.<ext>`, after the ones there.
fn next_file(dir: &Path, ext: &str) -> PathBuf {
    let taken = std::fs::read_dir(dir).map(|d| d.filter_map(Result::ok).count()).unwrap_or(0);
    dir.join(format!("ig_{}.{ext}", taken + 1))
}

/// What Codex prints when the plan's limit is reached (`fixtures/codex/limit.jsonl`).
const LIMIT: &str = include_str!("../fixtures/codex/limit.jsonl");

/// The events of a run that made `picture` (`item`: the tool's own item is printed; `answer`:
/// what the agent says at the end).
pub fn events(picture: Option<&Path>, item: bool, answer: &str) -> Vec<Value> {
    let mut lines = vec![json!({"type": "thread.started", "thread_id": FAKE_THREAD_ID}), json!({"type": "turn.started"})];
    if let Some(path) = picture.filter(|_| item) {
        lines.push(json!({"type": "item.completed", "item": {"id": "item_0", "type": "image_generation", "status": "completed",
            "saved_path": path, "revised_prompt": "A test pattern of colored bars."}}));
    }
    lines.push(json!({"type": "item.completed", "item": {"id": "item_1", "type": "agent_message", "text": answer}}));
    lines.push(json!({"type": "turn.completed", "usage": {"input_tokens": 1200, "cached_input_tokens": 0, "output_tokens": 40}}));
    lines
}

fn print(lines: &[Value]) {
    let mut stdout = std::io::stdout().lock();
    for line in lines {
        if writeln!(stdout, "{line}").and_then(|()| stdout.flush()).is_err() {
            return;
        }
    }
}

/// The run: `how` is `FAKE_IMAGE`, `delay` is `FAKE_DELAY_MS`.
pub fn main(how: Option<&str>, delay: Option<Duration>) -> ExitCode {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    // A file's path: the word is in the file.
    let from_file = how.filter(|h| Path::new(h).is_absolute()).and_then(|file| std::fs::read_to_string(file).ok());
    let how = from_file.as_deref().map(str::trim).or(how).filter(|h| !h.is_empty()).unwrap_or("png");
    if how == "hang" {
        std::thread::sleep(Duration::from_secs(600));
        return ExitCode::from(1);
    }
    if let Some(delay) = delay {
        std::thread::sleep(delay);
    }
    match how {
        "limit" => {
            print!("{LIMIT}");
            return ExitCode::from(1);
        }
        "fail" => {
            eprintln!("error: stream disconnected before completion");
            return ExitCode::from(1);
        }
        "none" => {
            print(&events(None, false, "CANNOT: this account has no image generation tool"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let (fixture, ext) = match how {
        "png" | "unnamed" | "answer" | "text" => ("image.png", "png"),
        "jpeg" => ("image.jpg", "jpg"),
        "webp" => ("image.webp", "webp"),
        other => {
            eprintln!("fake-agent: FAKE_IMAGE must be png, jpeg, webp, unnamed, answer, text, none, limit, fail or hang, not `{other}`");
            return ExitCode::from(2);
        }
    };
    let Some(dir) = generated_images_dir(var("CODEX_HOME").as_deref(), var("HOME").as_deref()) else {
        eprintln!("fake-agent: no CODEX_HOME and no HOME to save the picture in");
        return ExitCode::from(2);
    };
    let written = std::fs::create_dir_all(&dir).and_then(|()| {
        let file = next_file(&dir, ext);
        // A new file, as a generator writes one: a copy would keep the fixture's own date.
        let bytes = if how == "text" { Ok(b"This is not a picture.\n".to_vec()) } else { std::fs::read(crate::media::media_fixture(fixture)) };
        bytes.and_then(|bytes| std::fs::write(&file, bytes)).map(|()| file)
    });
    let file = match written {
        Ok(file) => file,
        Err(e) => {
            eprintln!("fake-agent: cannot save the picture in {}: {e}", dir.display());
            return ExitCode::from(4);
        }
    };
    match how {
        "unnamed" => print(&events(Some(&file), false, "Done.")),
        "answer" => print(&events(Some(&file), false, &format!("Here it is.\n{}", file.display()))),
        _ => print(&events(Some(&file), true, &file.display().to_string())),
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_image_run_is_told_by_its_feature_switch() {
        let args = |list: &[&str]| list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
        assert!(is_image_run(&args(&["-c", "forced_login_method=\"chatgpt\"", "exec", "--json", "-c", "features.image_generation=true", "-"])));
        assert!(!is_image_run(&args(&["exec", "--json", "-c", "features.image_generation=false", "-"])));
        assert!(!is_image_run(&args(&["exec", "--json", "-"])));
    }

    #[test]
    fn where_it_saves_and_what_it_prints() {
        let dir = generated_images_dir(None, Some(Path::new("/home/ana"))).unwrap();
        assert_eq!(dir, Path::new("/home/ana/.codex/generated_images").join(FAKE_THREAD_ID));
        assert_eq!(
            generated_images_dir(Some(Path::new("/c")), Some(Path::new("/home/ana"))).unwrap(),
            Path::new("/c/generated_images").join(FAKE_THREAD_ID)
        );
        assert_eq!(generated_images_dir(None, None), None);

        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(next_file(tmp.path(), "png"), tmp.path().join("ig_1.png"));
        std::fs::write(tmp.path().join("ig_1.png"), b"x").unwrap();
        assert_eq!(next_file(tmp.path(), "webp"), tmp.path().join("ig_2.webp"));

        let made = events(Some(Path::new("/c/ig_1.png")), true, "/c/ig_1.png");
        assert_eq!(made[2]["item"]["type"], "image_generation");
        assert_eq!(made[2]["item"]["saved_path"], "/c/ig_1.png");
        assert_eq!(made[3]["item"]["text"], "/c/ig_1.png");
        // Without the tool's item only the answer is there.
        let unnamed = events(Some(Path::new("/c/ig_1.png")), false, "Done.");
        assert_eq!(unnamed.len(), 4);
        assert!(unnamed.iter().all(|e| e["item"]["type"] != "image_generation"));
        assert!(LIMIT.contains("usage limit"));
    }
}
