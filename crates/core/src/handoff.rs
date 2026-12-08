//! A session's hand-off: what the user was asked to make in a tool of their own, and what came
//! back (docs/ARCHITECTURE.md › AI generation). No agent CLI makes a video on a subscription, so
//! the agent writes the prompts and the user brings the clips.
//!
//! - **`handoff.md`** is written by the agent, anywhere in the session's folder (`work/`, an
//!   app's version folder); the one changed last counts. Each clip to bring is a section: a
//!   heading whose first word is the name its takes start with, and the prompt in a fenced block
//!   marked `prompt`. Sections without such a block are for people only.
//!
//!   ````text
//!   ## clip01 — the pour (6 s, 9:16)
//!   Tool: the user's video tool, 6 s, 9:16. Start frame: assets/keyframes/clip01.png
//!
//!   ```prompt
//!   The hand tilts the bottle; the liquid falls in one stream …
//!   ```
//!   ````
//! - **`assets/takes/`** ([`crate::layout::takes_dir`]) is the inbox: the user puts what they
//!   made there. A file is a clip's take when its name starts with the clip's name (`clip01.mp4`,
//!   `clip01_takeB.mov`, `clip01-2.mp4`). Only pictures, video and sound count; hidden files and
//!   downloads still under way (`.part`, `.crdownload`, …) do not.
//! - A take is **new** when it came into the inbox after the session's last message started: that
//!   message has not seen it, so the user is offered "Continue with these takes".

use std::path::{Path, PathBuf};

use craftcrew_proto::handoff::{HandoffClip, HandoffState, SessionHandoff};

/// The hand-off's file name.
pub const HANDOFF: &str = "handoff.md";
/// The file types that count as a take.
pub const TAKE_TYPES: &[&str] =
    &["mp4", "mov", "m4v", "webm", "mkv", "avi", "png", "jpg", "jpeg", "webp", "gif", "tif", "tiff", "wav", "mp3", "m4a", "aac", "flac", "ogg"];
/// The endings of a download that is not finished.
const PARTIAL: &[&str] = &["part", "partial", "crdownload", "download", "tmp"];
/// How deep the inbox and the session's folder are looked into.
const DEPTH: usize = 3;
/// Folders of a session that hold no hand-off.
const NOT_WORK: &[&str] = &[crate::layout::DECLINED, crate::layout::SCREENSHOTS, crate::layout::EXCHANGE];
/// The most characters of a section's notes that are kept.
const NOTES_MAX: usize = 600;
/// The most file names a continue message lists.
const LISTED: usize = 12;

/// One clip a hand-off asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub notes: Option<String>,
}

/// The clips `text` (a `handoff.md`) asks for: every section with a fenced block marked `prompt`.
pub fn parse(text: &str) -> Vec<Clip> {
    struct Open {
        heading: String,
        notes: Vec<String>,
        prompt: Option<String>,
    }
    let mut clips: Vec<Clip> = Vec::new();
    let mut close = |open: Option<Open>| {
        let Some(Open { heading, notes, prompt: Some(prompt) }) = open else { return };
        let (id, title) = heading_parts(&heading);
        if id.is_empty() || prompt.trim().is_empty() || clips.iter().any(|c| c.id.eq_ignore_ascii_case(&id)) {
            return;
        }
        let notes: String = notes.join("\n").trim().chars().take(NOTES_MAX).collect();
        clips.push(Clip { id, title, prompt: prompt.trim().to_owned(), notes: (!notes.is_empty()).then_some(notes) });
    };
    let mut open: Option<Open> = None;
    // Inside a fenced block: its fence, and whether it is the section's prompt.
    let mut fence: Option<(String, bool)> = None;
    let mut block: Vec<&str> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some((marker, is_prompt)) = &fence {
            if trimmed.starts_with(marker.as_str()) && trimmed.trim_end().chars().all(|c| marker.starts_with(c)) {
                if *is_prompt
                    && let Some(section) = open.as_mut()
                    && section.prompt.is_none()
                {
                    section.prompt = Some(block.join("\n"));
                }
                fence = None;
                block.clear();
            } else {
                block.push(line);
            }
            continue;
        }
        let ticks = trimmed.chars().take_while(|c| *c == '`').count();
        let tildes = trimmed.chars().take_while(|c| *c == '~').count();
        if ticks >= 3 || tildes >= 3 {
            let n = ticks.max(tildes);
            let marker: String = trimmed.chars().take(n).collect();
            let info = trimmed.get(n..).unwrap_or_default().trim().to_ascii_lowercase();
            fence = Some((marker, info == "prompt" || info.starts_with("prompt ")));
            continue;
        }
        let hashes = trimmed.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && trimmed.get(hashes..).is_some_and(|rest| rest.starts_with(' ')) {
            close(open.take());
            open = Some(Open { heading: trimmed.get(hashes..).unwrap_or_default().trim().to_owned(), notes: Vec::new(), prompt: None });
            continue;
        }
        if let Some(section) = open.as_mut() {
            section.notes.push(line.trim_end().to_owned());
        }
    }
    close(open.take());
    clips
}

/// A section's heading as the clip's name (its first word, as a file name starts) and the rest.
fn heading_parts(heading: &str) -> (String, String) {
    let heading = heading.trim().trim_matches('`');
    let (first, rest) = heading.split_once(char::is_whitespace).unwrap_or((heading, ""));
    // Marks around the name (`**clip01**:`), never a part of it.
    let id = first.trim_matches(['`', '*', ':', '.', ',']);
    let is_name = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let title = rest.trim().trim_start_matches(['—', '–', '-', ':', '·']).trim().to_owned();
    (if is_name { id.to_owned() } else { String::new() }, title)
}

/// A file in the inbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Take {
    /// Its path relative to the inbox, with `/`.
    pub name: String,
    pub path: PathBuf,
    /// When it came into the inbox, in milliseconds since 1970: the later of its last change and,
    /// where the system keeps it, of when it was put there.
    pub arrived_ms: i64,
}

/// The takes in `inbox`, by name.
pub fn takes(inbox: &Path) -> Vec<Take> {
    let mut found = Vec::new();
    collect(inbox, inbox, DEPTH, &mut found);
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

fn collect(inbox: &Path, dir: &Path, depth: usize, found: &mut Vec<Take>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if file_name.starts_with('.') {
            continue;
        }
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        if meta.is_dir() {
            if depth > 1 {
                collect(inbox, &path, depth - 1, found);
            }
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
        if PARTIAL.contains(&ext.as_str()) || !TAKE_TYPES.contains(&ext.as_str()) || meta.len() == 0 {
            continue;
        }
        let Ok(relative) = path.strip_prefix(inbox) else { continue };
        let name = relative.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
        found.push(Take { name, path, arrived_ms: arrived(&meta) });
    }
}

/// When a file came to where it is.
fn arrived(meta: &std::fs::Metadata) -> i64 {
    let ms = |t: std::io::Result<std::time::SystemTime>| {
        t.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).and_then(|d| i64::try_from(d.as_millis()).ok()).unwrap_or(0)
    };
    let modified = ms(meta.modified());
    // Copying or moving a file in keeps its last change; its inode's change time (Unix) or its
    // creation time (elsewhere) is when it was put here.
    #[cfg(unix)]
    let placed = {
        use std::os::unix::fs::MetadataExt as _;
        meta.ctime().saturating_mul(1000).saturating_add(meta.ctime_nsec() / 1_000_000)
    };
    #[cfg(not(unix))]
    let placed = ms(meta.created());
    modified.max(placed)
}

/// Whether the file `take` (a path relative to the inbox) is a take of the clip `id`: its file
/// name starts with the clip's name, and the name ends there (`clip1` is not `clip10.mp4`).
pub fn is_take_of(id: &str, take: &str) -> bool {
    let file = take.rsplit('/').next().unwrap_or(take).to_ascii_lowercase();
    let id = id.to_ascii_lowercase();
    file.strip_prefix(&id).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric()))
}

/// The session's `handoff.md`: the one changed last among those in its folders.
pub fn find_file(folder: &Path) -> Option<PathBuf> {
    fn walk(dir: &Path, depth: usize, top: bool, found: &mut Vec<(std::time::SystemTime, PathBuf)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(meta) = std::fs::metadata(&path) else { continue };
            if meta.is_dir() {
                let skipped = name.starts_with('.') || (top && NOT_WORK.contains(&name.as_str()));
                if depth > 1 && !skipped {
                    walk(&path, depth - 1, false, found);
                }
            } else if name.eq_ignore_ascii_case(HANDOFF) {
                found.push((meta.modified().unwrap_or(std::time::UNIX_EPOCH), path));
            }
        }
    }
    let mut found = Vec::new();
    walk(folder, DEPTH, true, &mut found);
    found.into_iter().max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1))).map(|(_, path)| path)
}

/// The hand-off of the session in `folder`; `None`: it asks for no clip and its inbox is empty.
///
/// `seen_until_ms` is when the session's last message started (`None`: it has none): a take that
/// came in later is new. `settled`: that message is over, so a new message may be sent.
pub fn read(folder: &Path, seen_until_ms: Option<i64>, settled: bool) -> Option<SessionHandoff> {
    let file = find_file(folder);
    let clips = file.as_deref().and_then(|f| std::fs::read_to_string(f).ok()).map(|text| parse(&text)).unwrap_or_default();
    let inbox = crate::layout::takes_dir(folder);
    let takes = takes(&inbox);
    if clips.is_empty() && takes.is_empty() {
        return None;
    }
    let mut other: Vec<String> = Vec::new();
    let mut by_clip: Vec<Vec<String>> = vec![Vec::new(); clips.len()];
    for take in &takes {
        // The longest name wins, so `clip1b.mp4` is `clip1b`'s and not `clip1`'s.
        let owner = clips.iter().enumerate().filter(|(_, c)| is_take_of(&c.id, &take.name)).max_by_key(|(_, c)| c.id.len()).map(|(i, _)| i);
        match owner.and_then(|i| by_clip.get_mut(i)) {
            Some(list) => list.push(take.name.clone()),
            None => other.push(take.name.clone()),
        }
    }
    let new_takes: Vec<String> = takes.iter().filter(|t| seen_until_ms.is_none_or(|seen| t.arrived_ms > seen)).map(|t| t.name.clone()).collect();
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let expected = count(clips.len());
    let received = if clips.is_empty() { count(takes.len()) } else { count(by_clip.iter().filter(|t| !t.is_empty()).count()) };
    let missing: Vec<&str> = clips.iter().zip(&by_clip).filter(|(_, t)| t.is_empty()).map(|(c, _)| c.id.as_str()).collect();
    let state = if !new_takes.is_empty() {
        HandoffState::NewTakes
    } else if missing.is_empty() {
        HandoffState::Complete
    } else {
        HandoffState::Waiting
    };
    let plural = |n: usize, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
    let of = if expected > 0 { format!(" ({received} of {expected})") } else { String::new() };
    let status = match state {
        HandoffState::Waiting => format!("Waiting for your clips{of}"),
        HandoffState::NewTakes => format!("{} in assets/takes{of}", plural(new_takes.len(), "new clip", "new clips")),
        HandoffState::Complete if expected > 0 => format!("All {} are in", plural(clips.len(), "clip", "clips")),
        HandoffState::Complete => format!("{} in assets/takes", plural(takes.len(), "clip", "clips")),
    };
    let continue_message = (state == HandoffState::NewTakes && settled).then(|| continue_message(&new_takes, &missing, file.is_some()));
    let clips =
        clips.into_iter().zip(by_clip).map(|(c, takes)| HandoffClip { id: c.id, title: c.title, prompt: c.prompt, notes: c.notes, takes }).collect();
    Some(SessionHandoff {
        file: file.map(|f| f.display().to_string()),
        inbox: inbox.display().to_string(),
        clips,
        other_takes: other,
        expected,
        received,
        new_takes,
        state,
        status,
        continue_message,
    })
}

/// What "Continue with these takes" sends as the session's next message.
fn continue_message(new_takes: &[String], missing: &[&str], has_file: bool) -> String {
    let mut names: Vec<String> = new_takes.iter().take(LISTED).map(|n| format!("`{n}`")).collect();
    if new_takes.len() > LISTED {
        names.push(format!("and {} more", new_takes.len() - LISTED));
    }
    let mut text = format!("Continue with these takes. I put them in `assets/takes/`: {}.", names.join(", "));
    text.push_str(if has_file {
        " Look at each one against `handoff.md` and its prompt, choose the take per clip and say why, then go on with the next step."
    } else {
        " Look at each one, say what it is good for, then go on with the next step."
    });
    if !missing.is_empty() {
        text.push_str(&format!(" Still to come: {}; work with what is here and say what waits for them.", missing.join(", ")));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const HANDOFF_MD: &str = "# Hand-off\n\nMake each clip in your video tool and put it in `assets/takes/`, named as its section.\n\n\
        ## clip01 — the pour (6 s, 9:16)\nTool: your video tool, 6 s, 9:16.\nStart frame: `assets/keyframes/clip01.png`\n\n\
        ```prompt\nThe hand tilts the bottle.\nThe liquid falls in one stream.\n```\n\n\
        ## clip02: the smile\n\n~~~prompt\nShe looks up and smiles.\n~~~\n\n\
        ### `clip10` the logo\n```prompt\nThe logo settles.\n```\n\n\
        ## Labels\nEvery platform wants its AI label.\n\n```text\nnot a prompt\n```\n\n\
        ## clip01 again\n```prompt\nA second section with a taken name is left out.\n```\n";

    #[test]
    fn the_clips_a_hand_off_asks_for() {
        let clips = parse(HANDOFF_MD);
        assert_eq!(clips.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["clip01", "clip02", "clip10"]);
        assert_eq!(clips[0].title, "the pour (6 s, 9:16)");
        assert_eq!(clips[0].prompt, "The hand tilts the bottle.\nThe liquid falls in one stream.");
        assert_eq!(clips[0].notes.as_deref(), Some("Tool: your video tool, 6 s, 9:16.\nStart frame: `assets/keyframes/clip01.png`"));
        assert_eq!((clips[1].title.as_str(), clips[1].prompt.as_str(), clips[1].notes.as_deref()), ("the smile", "She looks up and smiles.", None));
        assert_eq!((clips[2].id.as_str(), clips[2].title.as_str()), ("clip10", "the logo"));

        // A hand-off for people only (a creator brief, what to check before publishing): no clips.
        assert!(parse("# Hand-off\n\n1. Send the brief.\n2. Put the footage in `raw/`.\n\n```\nsome text\n```\n").is_empty());
        assert!(parse("").is_empty());
        // A heading whose first word is no file name, an empty prompt, a block never closed.
        assert!(parse("## (next) steps\n```prompt\nx\n```\n").is_empty());
        assert!(parse("## café\n```prompt\nx\n```\n").is_empty());
        assert_eq!(
            parse("## **clip03**: the end\n```prompt\nx\n```\n").first().map(|c| (c.id.clone(), c.title.clone())),
            Some(("clip03".into(), "the end".into()))
        );
        assert!(parse("## clip01\n```prompt\n\n```\n").is_empty());
        assert!(parse("## clip01\n```prompt\nnever closed").is_empty());
    }

    #[test]
    fn a_take_belongs_to_the_clip_its_name_starts_with() {
        for (take, yes) in [
            ("clip01.mp4", true),
            ("clip01_takeB.mov", true),
            ("clip01-2.mp4", true),
            ("Clip01 final.MP4", true),
            ("day1/clip01.mp4", true),
            ("clip010.mp4", false),
            ("clip01b.mp4", false),
            ("my-clip01.mp4", false),
        ] {
            assert_eq!(is_take_of("clip01", take), yes, "{take}");
        }
    }

    fn session() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("work")).unwrap();
        tmp
    }

    fn put(folder: &Path, name: &str) {
        let file = crate::layout::takes_dir(folder).join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, b"clip").unwrap();
    }

    #[test]
    fn a_session_without_a_hand_off_has_none() {
        let tmp = session();
        assert_eq!(read(tmp.path(), None, true), None);
        // A hand-off that asks for no clip, and an empty inbox.
        std::fs::write(tmp.path().join("work/handoff.md"), "# Hand-off\n\nSend the brief to the creator.\n").unwrap();
        std::fs::create_dir_all(crate::layout::takes_dir(tmp.path())).unwrap();
        assert_eq!(read(tmp.path(), Some(0), true), None);
    }

    #[test]
    fn takes_are_counted_per_clip_and_new_ones_offer_to_continue() {
        let tmp = session();
        let folder = tmp.path();
        std::fs::write(folder.join("work/handoff.md"), HANDOFF_MD).unwrap();

        // Nothing brought yet.
        let h = read(folder, Some(i64::MAX), true).unwrap();
        assert_eq!((h.state, h.status.as_str(), h.expected, h.received), (HandoffState::Waiting, "Waiting for your clips (0 of 3)", 3, 0));
        assert_eq!(h.file.as_deref(), folder.join("work/handoff.md").to_str());
        assert_eq!(h.inbox, folder.join("assets/takes").display().to_string());
        assert_eq!(h.clips.iter().map(|c| (c.id.as_str(), c.takes.len())).collect::<Vec<_>>(), [("clip01", 0), ("clip02", 0), ("clip10", 0)]);
        assert_eq!(h.clips[1].prompt, "She looks up and smiles.");
        assert_eq!((h.new_takes.len(), h.continue_message), (0, None));

        // Two takes of one clip, one of another, a file that is no clip's, and what does not count.
        for name in ["clip01.mp4", "clip01_takeB.mov", "clip10.mp4", "moodboard.png"] {
            put(folder, name);
        }
        for name in [".DS_Store", "clip02.mp4.crdownload", "clip02.part", "notes.txt"] {
            put(folder, name);
        }
        std::fs::write(crate::layout::takes_dir(folder).join("clip02.mp4"), b"").unwrap();
        // The session's last message started long before they came: all new.
        let h = read(folder, Some(1_000), true).unwrap();
        assert_eq!((h.state, h.expected, h.received), (HandoffState::NewTakes, 3, 2));
        assert_eq!(h.status, "4 new clips in assets/takes (2 of 3)");
        assert_eq!(h.clips[0].takes, ["clip01.mp4", "clip01_takeB.mov"]);
        assert_eq!(h.clips[2].takes, ["clip10.mp4"]);
        assert!(h.clips[1].takes.is_empty());
        assert_eq!(h.other_takes, ["moodboard.png"]);
        assert_eq!(h.new_takes, ["clip01.mp4", "clip01_takeB.mov", "clip10.mp4", "moodboard.png"]);
        let message = h.continue_message.unwrap();
        assert!(
            message.starts_with(
                "Continue with these takes. I put them in `assets/takes/`: `clip01.mp4`, `clip01_takeB.mov`, `clip10.mp4`, `moodboard.png`."
            ),
            "{message}"
        );
        assert!(message.contains("against `handoff.md`") && message.contains("Still to come: clip02;"), "{message}");

        // The same files while the last message still works: new, but nothing to send yet.
        let working = read(folder, Some(1_000), false).unwrap();
        assert_eq!((working.state, working.continue_message), (HandoffState::NewTakes, None));

        // A message that started after they came has seen them: waiting for the one still missing.
        let h = read(folder, Some(i64::MAX), true).unwrap();
        assert_eq!((h.state, h.status.as_str(), h.continue_message), (HandoffState::Waiting, "Waiting for your clips (2 of 3)", None));
        // The last one comes, and is seen.
        put(folder, "sub/clip02-final.mp4");
        let h = read(folder, Some(i64::MAX), true).unwrap();
        assert_eq!((h.state, h.status.as_str(), h.received), (HandoffState::Complete, "All 3 clips are in", 3));
        assert_eq!(h.clips[1].takes, ["sub/clip02-final.mp4"]);
    }

    /// Templates name subfolders of the inbox (`assets/takes/stills/`, `assets/takes/clips/`):
    /// a take there counts like one beside them, for its clip, and its name keeps the folder.
    #[test]
    fn takes_in_subfolders_of_the_inbox_count() {
        let tmp = session();
        let folder = tmp.path();
        std::fs::write(folder.join("work/handoff.md"), HANDOFF_MD).unwrap();
        for name in ["stills/clip01.png", "clips/clip02.mp4", "clips/day2/clip10_b.mov", "clips/notes.txt", "clips/clip02.mp4.part"] {
            put(folder, name);
        }
        let h = read(folder, None, true).unwrap();
        assert_eq!((h.expected, h.received, h.state), (3, 3, HandoffState::NewTakes));
        assert_eq!(
            h.clips.iter().map(|c| (c.id.as_str(), c.takes.clone())).collect::<Vec<_>>(),
            [
                ("clip01", vec!["stills/clip01.png".to_owned()]),
                ("clip02", vec!["clips/clip02.mp4".to_owned()]),
                ("clip10", vec!["clips/day2/clip10_b.mov".to_owned()])
            ]
        );
        assert!(h.other_takes.is_empty());
        assert!(h.continue_message.unwrap().contains("`clips/clip02.mp4`, `clips/day2/clip10_b.mov`, `stills/clip01.png`"));
        // Deeper than three folders is not looked into.
        put(folder, "a/b/c/clip01.mp4");
        assert_eq!(read(folder, None, true).unwrap().clips[0].takes, ["stills/clip01.png"]);
    }

    #[test]
    fn takes_without_a_hand_off_that_lists_clips() {
        let tmp = session();
        put(tmp.path(), "a.mp4");
        // A session with no message yet: nothing has seen them.
        let h = read(tmp.path(), None, true).unwrap();
        assert_eq!((h.file.as_deref(), h.expected, h.received, h.state), (None, 0, 1, HandoffState::NewTakes));
        assert_eq!(h.status, "1 new clip in assets/takes");
        assert_eq!(h.other_takes, ["a.mp4"]);
        assert!(h.continue_message.unwrap().contains("Look at each one, say what it is good for"));
        let seen = read(tmp.path(), Some(i64::MAX), true).unwrap();
        assert_eq!((seen.state, seen.status.as_str()), (HandoffState::Complete, "1 clip in assets/takes"));
    }

    /// Every skill that tells the agent to write a `handoff.md` names the inbox, the example in
    /// `video-prompts` is one this module reads, and the note that goes with every template that
    /// hands prompts over says the same.
    #[test]
    fn every_hand_off_a_skill_describes_names_the_inbox() {
        let mut describing = Vec::new();
        for (name, files) in crate::skills::BUILTIN {
            for (path, body) in *files {
                if body.contains(HANDOFF) {
                    assert!(body.contains("`assets/takes/`"), "{name}/{path} describes {HANDOFF} without naming `assets/takes/`");
                    describing.push(*name);
                }
            }
        }
        assert!(describing.contains(&"video-prompts") && describing.contains(&"ai-commercial"), "{describing:?}");

        let skill = crate::skills::BUILTIN
            .iter()
            .find(|(name, _)| *name == "video-prompts")
            .and_then(|(_, files)| files.iter().find(|(path, _)| *path == "SKILL.md"))
            .map(|(_, body)| *body)
            .unwrap();
        // The example between the two four-tick fences, without its list indent.
        let example: Vec<&str> = skill.split("````").nth(1).unwrap().lines().map(|l| l.strip_prefix("  ").unwrap_or(l)).collect();
        let clips = parse(&example.join("\n"));
        assert_eq!(clips.len(), 1, "{example:?}");
        assert_eq!(
            (clips[0].id.as_str(), clips[0].title.as_str(), clips[0].prompt.as_str()),
            ("clip02", "the pour (6 s, 9:16)", "<the whole prompt>")
        );
        assert!(clips[0].notes.as_deref().unwrap().contains("Start frame: `assets/keyframes/clip02.png`"));
        // The example is inside a fence, so the skill itself asks for no clip.
        assert!(parse(skill).is_empty());

        let template = crate::templates::builtin().into_iter().find(|t| t.generator).unwrap();
        // With a picture generator and without one: the clips are handed over either way.
        let making = [
            crate::templates::Making::default(),
            crate::templates::Making { pictures: Some(crate::templates::Pictures { by: craftcrew_proto::AgentKind::Codex, per_message: 8 }) },
        ];
        for making in making {
            let note = crate::templates::note(&template, crate::templates::NoteFor::Agent, true, making);
            assert!(note.contains("`handoff.md`") && note.contains("`assets/takes/`") && note.contains("marked `prompt`"), "{note}");
        }
        assert!(crate::layout::instructions(Path::new("/s")).contains("`/s/assets/takes`"));
    }

    #[test]
    fn the_hand_off_changed_last_counts_and_declined_work_does_not() {
        let tmp = session();
        let folder = tmp.path();
        for dir in ["filmcraft/v1", "filmcraft/v2", "_declined/filmcraft/v3", ".claude/skills/x"] {
            std::fs::create_dir_all(folder.join(dir)).unwrap();
        }
        assert_eq!(find_file(folder), None);
        std::fs::write(folder.join("filmcraft/v1/handoff.md"), "## clip01\n```prompt\nold\n```\n").unwrap();
        std::fs::write(folder.join("_declined/filmcraft/v3/handoff.md"), "## clip09\n```prompt\ndeclined\n```\n").unwrap();
        std::fs::write(folder.join(".claude/skills/x/handoff.md"), "## clip08\n```prompt\nnot the session's\n```\n").unwrap();
        assert_eq!(find_file(folder), Some(folder.join("filmcraft/v1/handoff.md")));
        // A newer one in the next version.
        let newer = folder.join("filmcraft/v2/handoff.md");
        std::fs::write(&newer, "## clip01\n```prompt\nnew\n```\n## clip02\n```prompt\nmore\n```\n").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        std::fs::File::options().write(true).open(&newer).unwrap().set_modified(later).unwrap();
        assert_eq!(find_file(folder), Some(newer));
        assert_eq!(read(folder, None, true).unwrap().expected, 2);
    }
}
