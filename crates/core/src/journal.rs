//! `crew.md`: the journal of a session, in its folder. After every message (whatever way it
//! ended) the daemon appends one entry: who did what, with which files, how it ended. The daemon
//! is its only writer and only ever appends; agents read it (the ones that do not remember a
//! message are given its newest entries), and the user may add notes of their own between the
//! entries, which stay.
//!
//! An entry:
//!
//! ```markdown
//! <!-- craftcrew task fjepfc -->
//! ## Message 3 · 14.10. 16:01 · Claude · EffectCraft · done
//!
//! **Asked:** Make a vertical promo video in EffectCraft …
//!
//! **Result:** …
//!
//! **Files:** `promo-v2.mp4`, `promo-v2-poster.png`
//! ```
//!
//! It starts at its marker line and ends with its last `**Files:**` line before the next marker;
//! what is after that, up to the next marker, is the user's.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::time::UNIX_EPOCH;

use craftcrew_proto::AgentKind;

use crate::repo::Task;

/// The journal's name in the session's folder.
pub const FILE: &str = "crew.md";
/// The characters of the journal an agent is given.
pub const TAIL_MAX: usize = 6000;
/// The files an entry names, at most.
pub const FILES_MAX: usize = 30;
/// The characters kept of what was asked.
const ASKED_MAX: usize = 600;
/// The characters kept of the result: its beginning and its end (where the conclusion, the paths
/// and a question to the user usually are).
const RESULT_MAX: usize = 1600;
/// The characters kept of an error.
const ERROR_MAX: usize = 300;
/// The folder of the task's screenshots, left out of an entry's files.
const SCREENSHOTS: &str = "screenshots";
/// How deep [`changed_files`] looks, and how many paths it looks at.
const WALK_DEPTH: usize = 8;
const WALK_MAX: usize = 20_000;

const MARKER_START: &str = "<!-- craftcrew task ";
const MARKER_END: &str = " -->";
const FILES_LINE: &str = "**Files:**";
const HEADER: &str = "# Session journal\n\nWritten by CraftCrew after every message. Agents read it; edit it only to add notes of your own.\n";

/// The entry for message `n` of a session, `task`, that ended (`when`: local time, `files`: the
/// files it made or changed, relative to the session's folder, sorted).
pub fn entry(n: usize, task: &Task, when: &str, files: &[String]) -> String {
    entry_labeled(&format!("Message {n}"), task, when, files)
}

/// [`entry`] under another name than "Message N": a phase's run (`Phase 02 voice (v1)`) or a plan
/// (`Plan (v1)`) of work in phases.
pub fn entry_labeled(label: &str, task: &Task, when: &str, files: &[String]) -> String {
    let agent = match task.agent {
        Some(AgentKind::Claude) => "Claude",
        Some(AgentKind::Codex) => "Codex",
        Some(AgentKind::Gemini) => "Gemini",
        None => "no agent",
    };
    let apps: Vec<&str> = task.apps.iter().map(|a| a.display_name()).collect();
    let apps = if apps.is_empty() { "no app".to_owned() } else { apps.join(", ") };
    let asked = one_line(&cut(&task.prompt, ASKED_MAX));
    let result = match (&task.final_text, &task.error) {
        (Some(text), _) if !text.trim().is_empty() => cut_middle(text, RESULT_MAX),
        (_, Some(error)) => format!("did not finish: {}", one_line(&cut(error, ERROR_MAX))),
        _ => format!("(no answer; {})", task.state.label()),
    };
    let mut named: Vec<String> = files.iter().take(FILES_MAX).map(|f| format!("`{f}`")).collect();
    if files.len() > FILES_MAX {
        named.push(format!("… and {} more", files.len() - FILES_MAX));
    }
    let files = if named.is_empty() { "none".to_owned() } else { named.join(", ") };
    // A message done by a crew: its plan, each step, its answer.
    let heading = match (task.crew_role.as_deref(), task.crew_step.as_deref()) {
        (Some("step"), Some(step)) => format!("Step {step} of {} · {when} · {agent} · {apps}", lower_first(label)),
        (Some("coordinator"), _) => format!("{label} · {when} · {agent} · the plan"),
        (Some("merge"), _) => format!("{label} · {when} · {agent} · the answer"),
        _ => format!("{label} · {when} · {agent} · {apps}"),
    };
    format!(
        "{MARKER_START}{id}{MARKER_END}\n## {heading} · {state}\n\n**Asked:** {asked}\n\n**Result:** {result}\n\n{FILES_LINE} {files}\n",
        id = task.id,
        state = task.state,
    )
}

/// "Message 3" → "message 3" (a step's heading names its message in the middle of a line).
fn lower_first(label: &str) -> String {
    let mut chars = label.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A decision on a plan or a phase of work in phases (`decision`: "approved by the user",
/// "approved automatically (Auto-accept)"), as an entry of the journal under the decided task's
/// marker: `## Phase 01 brief (v1) · <when> · <decision>` with what was said and done.
pub fn decision_entry(task_id: &str, label: &str, decision: &str, when: &str, comment: Option<&str>, files: &[String]) -> String {
    let said =
        comment.map(str::trim).filter(|c| !c.is_empty()).map_or_else(String::new, |c| format!("\n\n**Comment:** {}", one_line(&cut(c, ASKED_MAX))));
    let mut named: Vec<String> = files.iter().take(FILES_MAX).map(|f| format!("`{f}`")).collect();
    if files.len() > FILES_MAX {
        named.push(format!("… and {} more", files.len() - FILES_MAX));
    }
    let files = if named.is_empty() { "none".to_owned() } else { named.join(", ") };
    format!("{MARKER_START}{task_id}{MARKER_END}\n## {label} · {when} · {decision}{said}\n\n{FILES_LINE} {files}\n")
}

/// Append `entry` to `<folder>/crew.md`, with the journal's header first when there is no journal
/// yet. Nothing already there is changed.
pub fn append(folder: &Path, entry: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(folder.join(FILE))?;
    let mut text = String::new();
    if file.metadata()?.len() == 0 {
        text.push_str(HEADER);
    }
    text.push('\n');
    text.push_str(entry);
    file.write_all(text.as_bytes())
}

/// The entries of a journal, oldest first: (task id, the entry's text). The user's own text
/// between entries is not part of any.
pub fn entries(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let starts: Vec<(usize, &str)> = lines.iter().enumerate().filter_map(|(i, l)| marker(l).map(|id| (i, id))).collect();
    let mut out = Vec::new();
    for (k, (start, id)) in starts.iter().enumerate() {
        let next = starts.get(k + 1).map_or(lines.len(), |(i, _)| *i);
        let body = lines.get(*start..next).unwrap_or_default();
        let end = body.iter().rposition(|l| l.starts_with(FILES_LINE)).map_or(body.len(), |i| i + 1);
        let entry = body.get(..end).unwrap_or_default().join("\n");
        out.push(((*id).to_owned(), entry.trim_end().to_owned()));
    }
    out
}

/// The task id of a marker line.
fn marker(line: &str) -> Option<&str> {
    let id = line.trim().strip_prefix(MARKER_START)?.strip_suffix(MARKER_END)?.trim();
    (!id.is_empty() && !id.contains(char::is_whitespace)).then_some(id)
}

/// The newest entries of a journal whose task is not in `skip`, oldest first, in at most
/// `max_chars` characters (with "(N older entries left out)" first when some are); `None` when
/// there is no such entry.
pub fn tail(text: &str, skip: &BTreeSet<String>, max_chars: usize) -> Option<String> {
    let all: Vec<String> = entries(text).into_iter().filter(|(id, _)| !skip.contains(id)).map(|(_, e)| e).collect();
    if all.is_empty() {
        return None;
    }
    const SEPARATOR: &str = "\n\n";
    let len = |e: &String| e.chars().count() + SEPARATOR.len();
    // Newest first, as many as fit.
    let mut picked = 0;
    let mut used = 0;
    for e in all.iter().rev() {
        if used + len(e) > max_chars {
            break;
        }
        used += len(e);
        picked += 1;
    }
    let note = |left: usize| if left == 0 { String::new() } else { format!("({left} older entries left out){SEPARATOR}") };
    // The note takes room too: the oldest picked make way for it.
    while picked > 0 && used + note(all.len() - picked).chars().count() > max_chars {
        used -= all.get(all.len() - picked).map_or(0, len);
        picked -= 1;
    }
    let mut out = note(all.len() - picked.max(1));
    if picked == 0 {
        // Not even the newest fits: its beginning.
        let newest = all.last()?;
        let room = max_chars.saturating_sub(out.chars().count() + 1);
        out.push_str(&newest.chars().take(room).collect::<String>());
        out.push('…');
        return Some(out);
    }
    let kept: Vec<&str> = all.iter().skip(all.len() - picked).map(String::as_str).collect();
    out.push_str(&kept.join(SEPARATOR));
    Some(out)
}

/// The files under `folder` changed at or after `since_ms` (unix ms), relative to it and sorted:
/// not in folders starting with a dot (`.claude`, …), not the journal, not `screenshots/`.
pub fn changed_files(folder: &Path, since_ms: i64) -> Vec<String> {
    changed_files_between(folder, since_ms, i64::MAX)
}

/// [`changed_files`] changed at or before `until_ms` too (what one task of several made).
pub fn changed_files_between(folder: &Path, since_ms: i64, until_ms: i64) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = 0;
    let mut stack = vec![(folder.to_path_buf(), String::new(), 0)];
    while let Some((dir, prefix, depth)) = stack.pop() {
        let Ok(read) = std::fs::read_dir(&dir) else { continue };
        for item in read.filter_map(Result::ok) {
            seen += 1;
            if seen > WALK_MAX {
                break;
            }
            let name = item.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let relative = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
            let Ok(kind) = item.file_type() else { continue };
            if kind.is_dir() {
                if !(prefix.is_empty() && name == SCREENSHOTS) && depth < WALK_DEPTH {
                    stack.push((item.path(), relative, depth + 1));
                }
                continue;
            }
            if prefix.is_empty() && name == FILE {
                continue;
            }
            let changed = item.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
            let changed_ms = changed.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
            if (since_ms..=until_ms).contains(&changed_ms) {
                out.push(relative);
            }
        }
    }
    out.sort();
    out
}

/// At most `max` characters of `text`, trimmed, marked when cut.
fn cut(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max { text.to_owned() } else { format!("{}…", text.chars().take(max).collect::<String>()) }
}

/// At most about `max` characters of `text`: its beginning and its end, with what was left out
/// between them marked.
fn cut_middle(text: &str, max: usize) -> String {
    let text = text.trim();
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_owned();
    }
    let head = max * 6 / 10;
    let tail = max - head;
    let first: String = chars.iter().take(head).collect();
    let last: String = chars.iter().skip(chars.len() - tail).collect();
    format!("{}\n[… {} characters left out …]\n{}", first.trim_end(), chars.len() - max, last.trim_start())
}

/// The text on one line.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::{CraftApp, PermissionMode, TaskKind, TaskState};

    use super::*;

    fn task(id: &str, state: TaskState) -> Task {
        Task {
            id: id.into(),
            batch_id: None,
            kind: TaskKind::Agent,
            mode: None,
            apps: vec![CraftApp::EffectCraft],
            agent: Some(AgentKind::Claude),
            permission: PermissionMode::Standard,
            permission_source: None,
            prompt: "Make a vertical\npromo video".into(),
            state,
            session_id: None,
            workdir: None,
            parent_task_id: None,
            created_at: 0,
            started_at: None,
            finished_at: None,
            final_text: None,
            error: None,
            usage: None,
            model: None,
            effort: None,
            max_turns: None,
            headless: false,
            folders: Vec::new(),
            crew_session: Some("s1".into()),
            fresh_reason: None,
            crew_role: None,
            crew_step: None,
            crew_json: None,
            lane: None,
            intent: None,
            phase: None,
            template: None,
        }
    }

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn an_entry() {
        let mut t = task("fjepfc", TaskState::Done);
        t.final_text = Some("The video is in promo-v2.mp4.".into());
        assert_eq!(
            entry(3, &t, "14.10. 16:01", &files(&["promo-v2-poster.png", "promo-v2.mp4"])),
            "<!-- craftcrew task fjepfc -->\n## Message 3 · 14.10. 16:01 · Claude · EffectCraft · done\n\n\
             **Asked:** Make a vertical promo video\n\n**Result:** The video is in promo-v2.mp4.\n\n\
             **Files:** `promo-v2-poster.png`, `promo-v2.mp4`\n"
        );
        // A failure says why; long text is cut; at most 30 files.
        let mut failed = task("b2", TaskState::Failed);
        failed.prompt = "x".repeat(700);
        failed.error = Some("the agent\nstopped".into());
        let many: Vec<String> = (0..32).map(|i| format!("f{i:02}.png")).collect();
        let e = entry(1, &failed, "now", &many);
        assert!(e.contains("· failed\n") && e.contains("**Result:** did not finish: the agent stopped"), "{e}");
        assert!(e.contains(&format!("**Asked:** {}…\n", "x".repeat(600))), "{e}");
        // A long answer keeps its beginning and its end: the conclusion and a question are there.
        let mut long = task("b3", TaskState::Done);
        long.final_text = Some(format!("Start. {} Shall I start?", "middle ".repeat(400)));
        let kept = entry(2, &long, "now", &[]);
        assert!(
            kept.contains("**Result:** Start. middle") && kept.contains("characters left out …]") && kept.contains(" Shall I start?\n"),
            "{kept}"
        );
        assert!(e.contains("`f29.png`, … and 2 more\n") && !e.contains("f30"), "{e}");
        let mut step = task("s4", TaskState::Done);
        step.crew_role = Some("step".into());
        step.crew_step = Some("logo".into());
        assert!(entry(3, &step, "now", &[]).contains("\n## Step logo of message 3 · now · Claude · EffectCraft · done\n"));
        step.crew_role = Some("merge".into());
        assert!(entry(3, &step, "now", &[]).contains("\n## Message 3 · now · Claude · the answer · done\n"));
        let cancelled = entry(2, &task("c3", TaskState::Cancelled), "now", &[]);
        assert!(cancelled.contains("· cancelled\n") && cancelled.contains("**Files:** none"), "{cancelled}");
    }

    #[test]
    fn a_phase_and_a_decision() {
        let t = task("ph1", TaskState::Done);
        let e = entry_labeled("Phase 02 voice (v1)", &t, "now", &[]);
        assert!(e.starts_with("<!-- craftcrew task ph1 -->\n## Phase 02 voice (v1) · now · Claude · EffectCraft · done\n"), "{e}");
        let mut step = task("s5", TaskState::Done);
        step.crew_role = Some("step".into());
        step.crew_step = Some("cut".into());
        assert!(entry_labeled("Phase 02 voice (v1)", &step, "now", &[]).contains("## Step cut of phase 02 voice (v1) · now"));
        let d = decision_entry("ph1", "Phase 02 voice (v1)", "improve by the user", "now", Some("Slower,\nplease"), &[]);
        assert_eq!(
            d,
            "<!-- craftcrew task ph1 -->\n## Phase 02 voice (v1) · now · improve by the user\n\n**Comment:** Slower, please\n\n**Files:** none\n"
        );
        // Both are entries of the task.
        let journal = format!("{HEADER}\n{e}\n{d}");
        assert_eq!(entries(&journal).iter().filter(|(id, _)| id == "ph1").count(), 2);
    }

    #[test]
    fn appended_with_the_header_once_and_the_users_notes_stay() {
        let dir = tempfile::tempdir().unwrap();
        let mut first = task("a1", TaskState::Done);
        first.final_text = Some("## Done\n\nA fox.".into());
        append(dir.path(), &entry(1, &first, "now", &files(&["fox.svg"]))).unwrap();
        // The user writes a note of their own.
        let path = dir.path().join(FILE);
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str("\nMy note: keep the orange.\n");
        std::fs::write(&path, &text).unwrap();
        append(dir.path(), &entry(2, &task("b2", TaskState::Limited), "now", &[])).unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("# Session journal\n\nWritten by CraftCrew after every message."), "{text}");
        assert_eq!(text.matches("# Session journal").count(), 1);
        assert!(text.contains("My note: keep the orange."), "{text}");
        let all = entries(&text);
        let ids: Vec<&str> = all.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["a1", "b2"]);
        let (_, one) = &all[0];
        assert!(one.starts_with("<!-- craftcrew task a1 -->") && one.ends_with("**Files:** `fox.svg`"), "{one}");
        assert!(one.contains("## Done\n\nA fox."), "the result as it was: {one}");
        assert!(!all.iter().any(|(_, e)| e.contains("My note")), "the user's text is in no entry");
        assert!(all[1].1.contains("· limited"));
    }

    #[test]
    fn markers_need_their_own_line_and_an_id() {
        let text = "<!-- craftcrew task -->\nsee <!-- craftcrew task x1 --> here\n<!-- craftcrew task y2 -->\n## Message 1\n";
        let all = entries(text);
        assert_eq!(all, [("y2".to_owned(), "<!-- craftcrew task y2 -->\n## Message 1".to_owned())]);
    }

    #[test]
    fn the_tail_is_the_newest_that_fit() {
        let mut text = HEADER.to_owned();
        for i in 1..=5 {
            let mut t = task(&format!("t{i}"), TaskState::Done);
            t.final_text = Some("y".repeat(200));
            text.push('\n');
            text.push_str(&entry(i, &t, "now", &[]));
        }
        let none = BTreeSet::new();
        let all = tail(&text, &none, TAIL_MAX).unwrap();
        assert!(!all.contains("left out") && all.matches("<!-- craftcrew task").count() == 5, "{all}");
        // What the agent remembers is left out.
        let skip: BTreeSet<String> = ["t4".to_owned(), "t5".to_owned()].into();
        let rest = tail(&text, &skip, TAIL_MAX).unwrap();
        assert!(rest.contains("task t3") && !rest.contains("task t4") && !rest.contains("task t5"), "{rest}");
        // Short of room: the newest, with how many older ones are left out.
        let one = entries(&text)[0].1.chars().count();
        let short = tail(&text, &none, 2 * one + 40).unwrap();
        assert!(short.starts_with("(3 older entries left out)\n\n"), "{short}");
        assert!(short.contains("task t4") && short.contains("task t5") && !short.contains("task t3"), "{short}");
        assert!(short.chars().count() <= 2 * one + 40);
        // Not even one fits: its beginning, within the limit.
        let tiny = tail(&text, &none, 100).unwrap();
        assert!(tiny.starts_with("(4 older entries left out)") && tiny.ends_with('…') && tiny.chars().count() <= 100, "{tiny}");
        // Nothing to tell.
        let everything: BTreeSet<String> = (1..=5).map(|i| format!("t{i}")).collect();
        assert_eq!(tail(&text, &everything, TAIL_MAX), None);
        assert_eq!(tail("# Session journal\n\nonly notes\n", &none, TAIL_MAX), None);
    }

    #[test]
    fn the_files_of_a_message() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for path in [".claude/skills/x/SKILL.md", ".background/a.png", "screenshots/01.png", "crew.md", "old.svg"] {
            let p = root.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "x").unwrap();
        }
        // Files written before the message started are not its own.
        let old = std::fs::File::options().write(true).open(root.join("old.svg")).unwrap();
        old.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(500)).unwrap();
        let since = 1_000_000;
        for path in ["promo.mp4", "exports/poster.png", "exports/screenshots/kept.png"] {
            let p = root.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "x").unwrap();
        }
        assert_eq!(changed_files(root, since), ["exports/poster.png", "exports/screenshots/kept.png", "promo.mp4"]);
        assert!(changed_files(&root.join("missing"), 0).is_empty());
    }
}
