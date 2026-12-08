//! What each message of a session made, as data: `.craftcrew/results/<n>.json` in the session
//! folder ([`craftcrew_proto::results::ResultsManifest`]), written when each of the message's
//! tasks ends ([`record`]). The journal's `**Files:**` line ([`files_line`]), what a crew's steps
//! and its coordinator are told was made ([`overview`]) and `sessions.results` all read it.
//!
//! Which files are a task's: the ones under the folder changed since it started ([`scan`]) — but
//! in an app's folder (`<app>/…`) only when the task works in that app, so two steps of a crew
//! working at once (each in its own app) never claim each other's version folders — and a file
//! another task of the message recorded and nobody changed since stays that task's. What a file is
//! for comes from where it is ([`crate::layout::place`]) and from what the agent called it (a
//! phase report's `files` and `previews`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use craftcrew_proto::CraftApp;
use craftcrew_proto::results::{FileKind, FileRole, ResultFile, ResultsManifest};

/// The manifest format written.
pub const SCHEMA: u32 = 1;
/// The files a line or a list names one by one, at most; the rest are counted by folder.
pub const NAMED_MAX: usize = 30;
/// A folder's files are named one by one up to this many; more are counted.
const FOLDER_NAMED_MAX: usize = 4;
/// How deep [`scan`] looks, and how many paths it looks at.
const WALK_DEPTH: usize = 8;
const WALK_MAX: usize = 20_000;

/// The files under `folder` changed at or after `since_ms` and at or before `until_ms` (unix
/// ms), sorted by path: not in folders starting with a dot (`.claude`, `.craftcrew`), not the
/// journal, not `screenshots/`. Each with its size, its time and what its place says of it.
pub fn scan(folder: &Path, since_ms: i64, until_ms: i64) -> Vec<ResultFile> {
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
                if !(prefix.is_empty() && name == crate::layout::SCREENSHOTS) && depth < WALK_DEPTH {
                    stack.push((item.path(), relative, depth + 1));
                }
                continue;
            }
            if prefix.is_empty() && name == crate::journal::FILE {
                continue;
            }
            let Ok(meta) = item.metadata() else { continue };
            let mtime = mtime_ms(&meta);
            if (since_ms..=until_ms).contains(&mtime) {
                out.push(file_at(relative, meta.len(), mtime));
            }
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

fn mtime_ms(meta: &std::fs::Metadata) -> i64 {
    let changed = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    changed.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The entry of the file at `path` (relative to the session folder), by its place and extension.
fn file_at(path: String, bytes: u64, mtime: i64) -> ResultFile {
    let place = crate::layout::place(&path);
    ResultFile { kind: FileKind::of(&path), bytes, mtime, app: place.app, version: place.version, role: place.role, path, ..ResultFile::default() }
}

/// The entry of `path` as it is on disk now; `None`: there is no such file.
fn stat(folder: &Path, path: &str) -> Option<ResultFile> {
    let meta = std::fs::metadata(folder.join(path)).ok().filter(std::fs::Metadata::is_file)?;
    Some(file_at(path.to_owned(), meta.len(), mtime_ms(&meta)))
}

/// What one task that ended adds to the manifest of its message.
#[derive(Debug, Clone, Copy)]
pub struct Made<'a> {
    /// The session's id.
    pub session: &'a str,
    /// The message's number in the session.
    pub message: usize,
    pub task: &'a str,
    /// The apps the task works in: only their folders can hold files of its own.
    pub apps: &'a [CraftApp],
    /// When it started (unix ms); `None`: it never did, and made nothing.
    pub since_ms: Option<i64>,
    /// Work in phases: the phase's number and the run.
    pub phase: Option<(u32, u32)>,
    /// What the agent's report names as results and as previews (paths in the session folder).
    pub named_files: &'a [String],
    pub named_previews: &'a [String],
}

/// `<folder>/.craftcrew/results/`.
pub fn dir(folder: &Path) -> PathBuf {
    crate::layout::state_dir(folder).join("results")
}

/// `<folder>/.craftcrew/results/<n>.json`: the manifest of message `n`.
pub fn file(folder: &Path, n: usize) -> PathBuf {
    dir(folder).join(format!("{n}.json"))
}

/// The manifest of message `n` as written; `None`: it has none (or one that cannot be read).
pub fn read(folder: &Path, n: usize) -> Option<ResultsManifest> {
    serde_json::from_str(&std::fs::read_to_string(file(folder, n)).ok()?).ok()
}

/// Every manifest of the session, by message number.
pub fn read_all(folder: &Path) -> Vec<ResultsManifest> {
    let Ok(read_dir) = std::fs::read_dir(dir(folder)) else { return Vec::new() };
    let mut numbers: Vec<usize> = read_dir
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".json")).and_then(|n| n.parse().ok()))
        .collect();
    numbers.sort_unstable();
    numbers.into_iter().filter_map(|n| read(folder, n)).collect()
}

/// `manifest` with only the files that are still there, each as it is on disk now (its size and
/// time), so nothing is shown that was deleted or declined since.
pub fn present(folder: &Path, mut manifest: ResultsManifest) -> ResultsManifest {
    manifest.files = manifest
        .files
        .into_iter()
        .filter_map(|f| {
            let meta = std::fs::metadata(folder.join(&f.path)).ok().filter(std::fs::Metadata::is_file)?;
            Some(ResultFile { bytes: meta.len(), mtime: mtime_ms(&meta), ..f })
        })
        .collect();
    manifest
}

/// A task of message `made.message` ended: its files go into the message's manifest, which is
/// written; returned are the files that are this task's. Call it for one session at a time (the
/// manifest is read, changed and written).
pub fn record(folder: &Path, made: &Made<'_>) -> std::io::Result<Vec<ResultFile>> {
    let mut manifest = read(folder, made.message).unwrap_or_default();
    manifest.schema = SCHEMA;
    made.session.clone_into(&mut manifest.session);
    manifest.message = u32::try_from(made.message).unwrap_or(u32::MAX);
    if !manifest.tasks.iter().any(|t| t == made.task) {
        manifest.tasks.push(made.task.to_owned());
    }
    // What is gone since (an empty version removed, a declined one moved) is no result any more.
    let mut files: BTreeMap<String, ResultFile> =
        manifest.files.drain(..).filter(|f| folder.join(&f.path).is_file()).map(|f| (f.path.clone(), f)).collect();
    let mine = |f: &mut ResultFile| {
        f.task = Some(made.task.to_owned());
        f.phase = made.phase.map(|(n, _)| n);
        f.run = made.phase.map(|(_, run)| run);
    };
    let changed = made.since_ms.map(|since| scan(folder, since, i64::MAX)).unwrap_or_default();
    for mut f in changed {
        // Another app's folder is another task's (a step of the same crew, working now).
        if f.app.is_some_and(|app| !made.apps.contains(&app)) {
            continue;
        }
        match files.get_mut(&f.path) {
            // Recorded by another task of the message and not changed since: still that task's.
            Some(known) if known.mtime == f.mtime && known.task.as_deref().is_some_and(|t| t != made.task) => known.bytes = f.bytes,
            Some(known) => {
                // What it was called before stays, unless this task's report says otherwise.
                (f.role, f.named) = (known.role, known.named);
                mine(&mut f);
                *known = f;
            }
            None => {
                mine(&mut f);
                files.insert(f.path.clone(), f);
            }
        }
    }
    // What the agent called a result or a preview, wherever it is (made now or before).
    for (names, role) in [(made.named_files, FileRole::Result), (made.named_previews, FileRole::Preview)] {
        for name in names {
            let Some(path) = relative(folder, name) else { continue };
            if !files.contains_key(&path) {
                let Some(mut f) = stat(folder, &path) else { continue };
                mine(&mut f);
                files.insert(path.clone(), f);
            }
            if let Some(f) = files.get_mut(&path) {
                f.role = role;
                f.named = true;
            }
        }
    }
    manifest.files = files.into_values().collect();
    manifest.updated_at = crate::db::now_ms();
    write(folder, made.message, &manifest)?;
    Ok(manifest.files.into_iter().filter(|f| f.task.as_deref() == Some(made.task)).collect())
}

/// A path an agent named, as the manifest has paths: relative to the session folder, `/` between
/// its parts. `None`: it is outside the folder, or not a path.
fn relative(folder: &Path, name: &str) -> Option<String> {
    let name = name.trim().trim_matches('`');
    let path = Path::new(name);
    let inside = if path.is_absolute() {
        let canonical = std::fs::canonicalize(folder).ok();
        path.strip_prefix(folder).ok().or_else(|| canonical.as_deref().and_then(|c| path.strip_prefix(c).ok()))?.to_path_buf()
    } else {
        path.to_path_buf()
    };
    let mut parts = Vec::new();
    for part in inside.components() {
        match part {
            std::path::Component::Normal(p) => parts.push(p.to_string_lossy().into_owned()),
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Written whole beside its place and moved there, so a reader never finds half a manifest.
fn write(folder: &Path, n: usize, manifest: &ResultsManifest) -> std::io::Result<()> {
    let target = file(folder, n);
    std::fs::create_dir_all(dir(folder))?;
    let text = serde_json::to_string_pretty(manifest).map_err(std::io::Error::other)?;
    let tmp = target.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &target)
}

/// What the agent calls a result or shows first, before the pieces and the drafts.
fn is_result(f: &ResultFile) -> bool {
    matches!(f.role, FileRole::Result | FileRole::Preview)
}

/// The folder a file is in, as it is written: `assets/`, `filmcraft/v1/`; at the top: empty.
fn folder_of(path: &str) -> &str {
    path.rfind('/').and_then(|i| path.get(..=i)).unwrap_or("")
}

fn counted(count: usize, dir: &str, more: bool) -> String {
    let files = match (count, more) {
        (1, false) => "1 file".to_owned(),
        (1, true) => "1 more file".to_owned(),
        (n, false) => format!("{n} files"),
        (n, true) => format!("{n} more files"),
    };
    if dir.is_empty() { format!("{files} at the top of the folder") } else { format!("{files} in `{dir}`") }
}

/// `files` as the parts of one line or list: the results first, each by name (the first
/// `max_named`; the rest counted by folder), then everything else by folder — named when a
/// folder has only a few, counted otherwise ("300 files in `assets/`"). Nothing is left out
/// without being counted.
pub fn summary(files: &[ResultFile], max_named: usize) -> Vec<String> {
    let (results, rest): (Vec<&ResultFile>, Vec<&ResultFile>) = files.iter().partition(|f| is_result(f));
    let mut out: Vec<String> = results.iter().take(max_named).map(|f| format!("`{}`", f.path)).collect();
    let mut named = out.len();
    let mut more: BTreeMap<&str, usize> = BTreeMap::new();
    for f in results.iter().skip(max_named) {
        *more.entry(folder_of(&f.path)).or_default() += 1;
    }
    out.extend(more.into_iter().map(|(dir, count)| counted(count, dir, true)));
    // The folders in the order their first file comes in `files` (by path, or the newest first).
    let mut folders: Vec<(&str, Vec<&ResultFile>)> = Vec::new();
    for f in rest {
        let dir = folder_of(&f.path);
        match folders.iter_mut().find(|(d, _)| *d == dir) {
            Some((_, list)) => list.push(f),
            None => folders.push((dir, vec![f])),
        }
    }
    for (dir, list) in folders {
        if list.len() <= FOLDER_NAMED_MAX && named + list.len() <= max_named {
            named += list.len();
            out.extend(list.iter().map(|f| format!("`{}`", f.path)));
        } else {
            out.push(counted(list.len(), dir, false));
        }
    }
    out
}

/// The journal's `**Files:**` of a task: [`summary`] in one line, or "none".
pub fn files_line(files: &[ResultFile]) -> String {
    let parts = summary(files, NAMED_MAX);
    if parts.is_empty() { "none".to_owned() } else { parts.join(", ") }
}

/// What is in the session folder now, for an agent that plans or answers: the results newest
/// first (the newest `max_named` by name), then the rest by folder; `None`: nothing is there.
pub fn overview(folder: &Path, max_named: usize) -> Option<String> {
    let mut files = scan(folder, 0, i64::MAX);
    if files.is_empty() {
        return None;
    }
    // Newest first; among files of one moment, by path.
    files.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.path.cmp(&b.path)));
    let lines: Vec<String> = summary(&files, max_named).into_iter().map(|part| format!("- {part}")).collect();
    Some(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_file(folder: &Path, path: &str, bytes: usize) {
        let file = folder.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, vec![7u8; bytes]).unwrap();
    }

    fn made<'a>(task: &'a str, apps: &'a [CraftApp]) -> Made<'a> {
        Made { session: "s1", message: 1, task, apps, since_ms: Some(0), phase: None, named_files: &[], named_previews: &[] }
    }

    fn paths(files: &[ResultFile]) -> Vec<&str> {
        files.iter().map(|f| f.path.as_str()).collect()
    }

    #[test]
    fn three_hundred_frames_and_one_cut() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path();
        for i in 0..300 {
            write_file(f, &format!("assets/frame-{i:04}.png"), 10);
        }
        write_file(f, "filmcraft/v1/cut.mp4", 5000);
        // Not results: the journal, CraftCrew's screenshots and bookkeeping, an agent's own folder.
        for other in ["crew.md", "screenshots/shot.png", ".craftcrew/versions/filmcraft.json", ".claude/settings.json"] {
            write_file(f, other, 3);
        }
        let mine = record(f, &made("t1", &[CraftApp::FilmCraft])).unwrap();
        assert_eq!(mine.len(), 301);
        let m = read(f, 1).unwrap();
        assert_eq!(
            (m.schema, m.session.as_str(), m.message, m.tasks.as_slice(), m.files.len()),
            (SCHEMA, "s1", 1, ["t1".to_owned()].as_slice(), 301)
        );
        let cut = m.files.iter().find(|x| x.path == "filmcraft/v1/cut.mp4").unwrap();
        assert_eq!(
            (cut.kind, cut.role, cut.app, cut.version, cut.bytes, cut.task.as_deref()),
            (FileKind::Video, FileRole::Result, Some(CraftApp::FilmCraft), Some(1), 5000, Some("t1"))
        );
        assert!(cut.mtime > 0);
        let frames: Vec<&ResultFile> = m.files.iter().filter(|x| x.path.starts_with("assets/")).collect();
        assert_eq!(frames.len(), 300);
        assert!(frames.iter().all(|x| (x.kind, x.role, x.app, x.bytes) == (FileKind::Image, FileRole::Asset, None, 10)));
        // The line names the result and counts the pieces: nothing is lost behind "and N more".
        assert_eq!(files_line(&mine), "`filmcraft/v1/cut.mp4`, 300 files in `assets/`");
        assert_eq!(files_line(&[]), "none");
        assert_eq!(read_all(f).len(), 1);
        assert_eq!(read(f, 2), None);
    }

    #[test]
    fn only_what_changed_since_and_is_not_craftcrews_own() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for path in [".claude/skills/x/SKILL.md", ".background/a.png", "screenshots/01.png", "crew.md", "old.svg"] {
            write_file(root, path, 1);
        }
        // Files written before the message started are not its own.
        let old = std::fs::File::options().write(true).open(root.join("old.svg")).unwrap();
        old.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(500)).unwrap();
        let since = 1_000_000;
        for path in ["promo.mp4", "exports/poster.png", "exports/screenshots/kept.png"] {
            write_file(root, path, 1);
        }
        assert_eq!(paths(&scan(root, since, i64::MAX)), ["exports/poster.png", "exports/screenshots/kept.png", "promo.mp4"]);
        assert_eq!(paths(&scan(root, 0, 600_000)), ["old.svg"], "up to a moment too");
        assert!(scan(&root.join("missing"), 0, i64::MAX).is_empty());
    }

    #[test]
    fn steps_working_at_once_keep_to_their_own_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path();
        write_file(f, "vectorcraft/v1/logo.svg", 10);
        write_file(f, "photocraft/v1/photo.jpg", 20);
        write_file(f, "assets/texture.png", 30);
        // Both steps started before any of it was written; the logo step ends first.
        let logo = record(f, &made("logo", &[CraftApp::VectorCraft])).unwrap();
        assert_eq!(paths(&logo), ["assets/texture.png", "vectorcraft/v1/logo.svg"]);
        let photo = record(f, &made("photo", &[CraftApp::PhotoCraft])).unwrap();
        assert_eq!(paths(&photo), ["photocraft/v1/photo.jpg"], "not the other step's folder, nor what it recorded and nobody changed");
        // The answer, with no app, claims nothing of theirs.
        assert_eq!(record(f, &made("answer", &[])).unwrap(), []);
        let m = read(f, 1).unwrap();
        assert_eq!(m.tasks, ["logo", "photo", "answer"]);
        assert_eq!(
            m.files.iter().map(|x| (x.path.as_str(), x.task.as_deref())).collect::<Vec<_>>(),
            [("assets/texture.png", Some("logo")), ("photocraft/v1/photo.jpg", Some("photo")), ("vectorcraft/v1/logo.svg", Some("logo")),]
        );
        // A file a later task changes is that task's from then on.
        std::thread::sleep(std::time::Duration::from_millis(20));
        write_file(f, "assets/texture.png", 31);
        let again = record(f, &made("photo", &[CraftApp::PhotoCraft])).unwrap();
        assert_eq!(paths(&again), ["assets/texture.png", "photocraft/v1/photo.jpg"]);
        // What is gone is no result any more, in the manifest and for a reader.
        std::fs::remove_file(f.join("vectorcraft/v1/logo.svg")).unwrap();
        assert_eq!(present(f, read(f, 1).unwrap()).files.len(), 2);
        record(f, &made("answer", &[])).unwrap();
        assert_eq!(read(f, 1).unwrap().files.len(), 2);
    }

    #[test]
    fn a_report_says_what_is_a_result_and_what_a_preview() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path();
        write_file(f, "assets/brief.md", 10);
        write_file(f, "work/poster-small.png", 20);
        write_file(f, "work/notes.txt", 5);
        let files = ["assets/brief.md".to_owned(), "nowhere/else.md".to_owned(), "../outside.md".to_owned()];
        let previews = [format!("`{}`", f.join("work/poster-small.png").display())];
        let phase = Made { phase: Some((2, 3)), named_files: &files, named_previews: &previews, ..made("t1", &[]) };
        let mine = record(f, &phase).unwrap();
        let of = |path: &str| mine.iter().find(|x| x.path == path).map(|x| (x.role, x.named, x.phase, x.run));
        assert_eq!(of("assets/brief.md"), Some((FileRole::Result, true, Some(2), Some(3))));
        assert_eq!(of("work/poster-small.png"), Some((FileRole::Preview, true, Some(2), Some(3))));
        assert_eq!(of("work/notes.txt"), Some((FileRole::Work, false, Some(2), Some(3))));
        assert_eq!(mine.len(), 3, "a named file that is not there, or is outside, is not listed");
        // Named results come first in the line; a folder's few files are named too.
        assert_eq!(files_line(&mine), "`assets/brief.md`, `work/poster-small.png`, `work/notes.txt`");
        // A named file from before the task (made by an earlier run) is listed with it.
        write_file(f, "assets/old.png", 4);
        let old = ["assets/old.png".to_owned()];
        let later = Made { since_ms: Some(i64::MAX), named_files: &old, ..made("t2", &[]) };
        assert_eq!(paths(&record(f, &later).unwrap()), ["assets/old.png"]);
        // A task that never started made nothing.
        assert_eq!(record(f, &Made { since_ms: None, ..made("t3", &[]) }).unwrap(), []);
    }

    #[test]
    fn a_long_list_is_counted_by_folder() {
        let file = |path: String, role| ResultFile { path, role, ..ResultFile::default() };
        let mut files: Vec<ResultFile> = (0..35).map(|i| file(format!("photocraft/v2/variant-{i:02}.png"), FileRole::Result)).collect();
        files.extend((0..5).map(|i| file(format!("work/draft-{i}.txt"), FileRole::Work)));
        files.push(file("exchange/logo.svg".into(), FileRole::Other));
        files.push(file("top.txt".into(), FileRole::Other));
        let parts = summary(&files, 30);
        assert_eq!(parts.len(), 30 + 4);
        assert_eq!(parts.first().map(String::as_str), Some("`photocraft/v2/variant-00.png`"));
        // The 30 named are all that is named: the rest is counted, folder by folder, in the files' order.
        assert_eq!(
            parts.get(30..).unwrap(),
            ["5 more files in `photocraft/v2/`", "5 files in `work/`", "1 file in `exchange/`", "1 file at the top of the folder"]
        );
        let few = [file("exports/logo.png".into(), FileRole::Other), file("logo.svg".into(), FileRole::Other)];
        assert_eq!(files_line(&few), "`exports/logo.png`, `logo.svg`");
    }

    #[test]
    fn the_overview_names_the_newest_results_first() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path();
        assert_eq!(overview(f, 40), None);
        for i in 0..70 {
            write_file(f, &format!("assets/frame-{i:02}.png"), 1);
        }
        write_file(f, "photocraft/v1/poster.png", 1);
        std::thread::sleep(std::time::Duration::from_millis(30));
        write_file(f, "photocraft/v2/poster.png", 1);
        let text = overview(f, 40).unwrap();
        assert_eq!(text, "- `photocraft/v2/poster.png`\n- `photocraft/v1/poster.png`\n- 70 files in `assets/`");
    }
}
