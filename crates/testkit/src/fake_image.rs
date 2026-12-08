//! `fake-agent` as Codex making one picture: the run the hub's `generate_image` starts (`codex
//! exec … -c features.image_generation=true …`, [`is_image_run`]). Nothing is generated: a media
//! fixture is written where the real CLI saves and the events are the real run's (codex-cli
//! 0.171.0, docs/SMOKE.md, 2026-12-08): a `thread.started` with the conversation's id, a first
//! message, the `cat` of the `imagegen` skill, the last message with the file's path, and no
//! event for the tool or the picture. The file is
//! `$CODEX_HOME/generated_images/<thread_id>/exec-<n>.<ext>` (else under `~/.codex`), in a new
//! conversation for every run.
//!
//! `FAKE_IMAGE` (`FAKE_IMAGE_CODEX`) chooses what happens:
//!
//! | value | the run |
//! |---|---|
//! | not set, `png` | saves `image.png` (96×64) and answers with the file's full path |
//! | `jpeg`, `webp` | the same picture in that format |
//! | `tilde` | saves it and answers as the real run did: three lines, the path with `~` |
//! | `unnamed` | saves it and answers `DONE` |
//! | `two` | saves two files (the second a text file) and names the first |
//! | `elsewhere` | saves it, and names a picture it wrote outside its own folder (in `$HOME`) |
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

/// Whether `args` (of `codex`) start the run that makes one picture.
pub fn is_image_run(args: &[String]) -> bool {
    args.windows(2).any(|w| w[0] == "-c" && w[1] == "features.image_generation=true")
}

/// Where a conversation's pictures are saved: `$CODEX_HOME/generated_images/<thread>/`, else
/// under `~/.codex`.
pub fn generated_images_dir(codex_home: Option<&Path>, home: Option<&Path>, thread: &str) -> Option<PathBuf> {
    codex_home.map(Path::to_path_buf).or_else(|| home.map(|h| h.join(".codex"))).map(|dir| dir.join("generated_images").join(thread))
}

/// A new conversation's id, in the real one's shape (a UUID): no two runs share a folder.
fn new_thread() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    format!("01a25379-e1a9-7982-{:04x}-{:012x}", std::process::id() & 0xffff, nanos & 0xffff_ffff_ffff)
}

/// What Codex prints when the plan's limit is reached (`fixtures/codex/limit.jsonl`).
const LIMIT: &str = include_str!("../fixtures/codex/limit.jsonl");

/// The skill Codex reads before it calls its image tool.
const SKILL_COMMAND: &str = "/bin/zsh -lc 'cat ~/.codex/skills/.system/imagegen/SKILL.md'";

/// The events of a run in the conversation `thread` that ends with `answer`; `tool`: it got as
/// far as its image tool (it read the skill first). No event is the picture's.
pub fn events(thread: &str, tool: bool, answer: &str) -> Vec<Value> {
    let mut lines = vec![json!({"type": "thread.started", "thread_id": thread}), json!({"type": "turn.started"})];
    if tool {
        lines.push(json!({"type": "item.completed", "item": {"id": "item_0", "type": "agent_message", "text": "I’ll use the imagegen skill to create the single picture."}}));
        lines.push(json!({"type": "item.started", "item": {"id": "item_1", "type": "command_execution", "command": SKILL_COMMAND,
            "aggregated_output": "", "exit_code": null, "status": "in_progress"}}));
        lines.push(json!({"type": "item.completed", "item": {"id": "item_1", "type": "command_execution", "command": SKILL_COMMAND,
            "aggregated_output": "---\nname: \"imagegen\"\ndescription: \"Generate or edit raster images\"\n---\n", "exit_code": 0, "status": "completed"}}));
    }
    lines.push(json!({"type": "item.completed", "item": {"id": "item_2", "type": "agent_message", "text": answer}}));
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

/// `path` as the real run wrote it: with `~` for the home folder.
fn with_tilde(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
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
    let thread = new_thread();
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
            print(&events(&thread, false, "CANNOT: this account has no image generation tool"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let (fixture, ext) = match how {
        "png" | "unnamed" | "tilde" | "two" | "elsewhere" | "text" => ("image.png", "png"),
        "jpeg" => ("image.jpg", "jpg"),
        "webp" => ("image.webp", "webp"),
        other => {
            eprintln!(
                "fake-agent: FAKE_IMAGE must be png, jpeg, webp, tilde, unnamed, two, elsewhere, text, none, limit, fail or hang, not `{other}`"
            );
            return ExitCode::from(2);
        }
    };
    let home = var("HOME");
    let Some(dir) = generated_images_dir(var("CODEX_HOME").as_deref(), home.as_deref(), &thread) else {
        eprintln!("fake-agent: no CODEX_HOME and no HOME to save the picture in");
        return ExitCode::from(2);
    };
    let picture = || std::fs::read(crate::media::media_fixture(fixture));
    let written = std::fs::create_dir_all(&dir).and_then(|()| {
        let file = dir.join(format!("exec-1.{ext}"));
        // A new file, as a generator writes one: a copy would keep the fixture's own date.
        let bytes = if how == "text" { Ok(b"This is not a picture.\n".to_vec()) } else { picture() };
        bytes.and_then(|bytes| std::fs::write(&file, bytes))?;
        if how == "two" {
            std::fs::write(dir.join("exec-2.png"), b"This is not a picture.\n")?;
        }
        Ok(file)
    });
    let file = match written {
        Ok(file) => file,
        Err(e) => {
            eprintln!("fake-agent: cannot save the picture in {}: {e}", dir.display());
            return ExitCode::from(4);
        }
    };
    let answer = match how {
        "unnamed" => "DONE".to_owned(),
        "tilde" => format!("Tool: image_gen  \nPath: {}  \nAsked to allow anything: No", with_tilde(&file, home.as_deref())),
        "elsewhere" => {
            // A picture outside Codex's own folder, new and named: never the run's.
            let other = home.clone().unwrap_or_else(|| dir.clone()).join("elsewhere.webp");
            if let Err(e) = std::fs::read(crate::media::media_fixture("image.webp")).and_then(|bytes| std::fs::write(&other, bytes)) {
                eprintln!("fake-agent: cannot write {}: {e}", other.display());
                return ExitCode::from(4);
            }
            other.display().to_string()
        }
        _ => file.display().to_string(),
    };
    print(&events(&thread, true, &answer));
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
        let dir = generated_images_dir(None, Some(Path::new("/home/ana")), "t1").unwrap();
        assert_eq!(dir, Path::new("/home/ana/.codex/generated_images/t1"));
        assert_eq!(generated_images_dir(Some(Path::new("/c")), Some(Path::new("/home/ana")), "t1").unwrap(), Path::new("/c/generated_images/t1"));
        assert_eq!(generated_images_dir(None, None, "t1"), None);
        // A conversation's id is a plain folder name, and no two are the same.
        let (a, b) = (new_thread(), {
            std::thread::sleep(Duration::from_millis(2));
            new_thread()
        });
        assert!(a != b && a.len() == 36 && a.chars().all(|c| c.is_ascii_hexdigit() || c == '-'), "{a} {b}");
        assert_eq!(with_tilde(Path::new("/home/ana/.codex/a.png"), Some(Path::new("/home/ana"))), "~/.codex/a.png");
        assert_eq!(with_tilde(Path::new("/c/a.png"), Some(Path::new("/home/ana"))), "/c/a.png");

        // The real run's events: the conversation, the skill read, the answer; nothing is the
        // picture's own.
        let made = events("t1", true, "/c/generated_images/t1/exec-1.png");
        let kinds: Vec<(&str, &str)> = made.iter().map(|e| (e["type"].as_str().unwrap(), e["item"]["type"].as_str().unwrap_or(""))).collect();
        assert_eq!(
            kinds,
            [
                ("thread.started", ""),
                ("turn.started", ""),
                ("item.completed", "agent_message"),
                ("item.started", "command_execution"),
                ("item.completed", "command_execution"),
                ("item.completed", "agent_message"),
                ("turn.completed", ""),
            ]
        );
        assert_eq!(made[0]["thread_id"], "t1");
        assert!(made[4]["item"]["command"].as_str().unwrap().contains(".system/imagegen/SKILL.md"));
        assert_eq!(made[5]["item"]["text"], "/c/generated_images/t1/exec-1.png");
        assert!(made.iter().all(|e| !e["item"]["type"].as_str().unwrap_or("").contains("image")));
        assert_eq!(events("t1", false, "CANNOT: no tool").len(), 4);
        assert!(LIMIT.contains("usage limit"));
    }
}
