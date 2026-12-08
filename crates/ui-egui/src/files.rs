//! What a session's or a task's folder holds, as the window lists it: the files a message made
//! (from the daemon's manifests, `sessions.results`) and whatever else is in the folder (read by
//! [`scan`]). Reading a folder touches the disk, and a session's folder can hold thousands of
//! frames, so [`scan`] is only ever called from the link's threads ([`crate::link`]) and its
//! answer comes back as an event: the window's own thread never reads a folder.

use std::collections::HashMap;
use std::path::Path;

pub use craftcrew_proto::results::{FileKind, FileRole};
use craftcrew_proto::results::{ResultFile, ResultsManifest};

/// The most files one folder is listed with; the rest are only counted.
pub const MAX_FILES: usize = 2_000;
/// How deep below the folder files are looked for.
const MAX_DEPTH: usize = 8;
/// Where counting what was left out stops.
const MAX_SEEN: usize = 100_000;
/// The folder of an agent's screenshots, shown apart from the files.
const SHOTS: &str = "screenshots";

/// A file in a session's or a task's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    /// The whole path, as the system writes it.
    pub path: String,
    /// The folder it is in, from the session's (or the task's) folder, with `/` between its
    /// parts; empty at the top.
    pub folder: String,
    pub size: u64,
    pub kind: FileKind,
    pub role: FileRole,
}

impl FileEntry {
    /// The file at `rel` (with `/` between its parts) below `root`.
    pub fn new(root: &str, rel: &str, size: u64, role: FileRole) -> Self {
        let rel = rel.trim_matches('/');
        let (folder, name) = rel.rsplit_once('/').unwrap_or(("", rel));
        Self {
            name: name.to_owned(),
            path: Path::new(root).join(rel).display().to_string(),
            folder: folder.to_owned(),
            size,
            kind: FileKind::of(name),
            role,
        }
    }

    /// `folder/name`: what a manifest calls it.
    pub fn rel(&self) -> String {
        if self.folder.is_empty() { self.name.clone() } else { format!("{}/{}", self.folder, self.name) }
    }

    /// A picture the window can draw ([`crate::thumbs`]); an `.svg` or a `.heic` is a picture too,
    /// but only its name is shown.
    pub fn is_picture(&self) -> bool {
        crate::thumbs::is_image(&self.name)
    }
}

/// What [`scan`] found in a folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    /// The files (no folders, nothing hidden, no screenshots), by folder and name.
    pub files: Vec<FileEntry>,
    /// The pictures in `screenshots/`, in order.
    pub shots: Vec<String>,
    /// How many more files there are than [`MAX_FILES`].
    pub more: usize,
}

/// Read `dir` and what is below it. Slow on a big folder: never call it on the window's thread.
pub fn scan(dir: &Path) -> Scan {
    let root = dir.display().to_string();
    let mut found = Scan::default();
    let mut seen = 0;
    walk(dir, "", 0, &root, &mut found, &mut seen);
    found.files.sort_by(|a, b| (a.folder.as_str(), a.name.as_str()).cmp(&(b.folder.as_str(), b.name.as_str())));
    found.shots = shots(&dir.join(SHOTS));
    found
}

fn walk(dir: &Path, folder: &str, depth: usize, root: &str, found: &mut Scan, seen: &mut usize) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    let mut below = Vec::new();
    for entry in read.filter_map(Result::ok) {
        if *seen >= MAX_SEEN {
            return;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue };
        if name.starts_with('.') || (depth == 0 && name == SHOTS) {
            continue;
        }
        // A link is not followed: it may lead back up, or out of the folder.
        let Ok(kind) = entry.file_type() else { continue };
        let rel = if folder.is_empty() { name.clone() } else { format!("{folder}/{name}") };
        if kind.is_dir() {
            if depth < MAX_DEPTH {
                below.push((entry.path(), rel));
            }
            continue;
        }
        if !kind.is_file() {
            continue;
        }
        *seen += 1;
        if found.files.len() >= MAX_FILES {
            found.more += 1;
            continue;
        }
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        found.files.push(FileEntry::new(root, &rel, size, role_of(&rel)));
    }
    below.sort();
    for (path, rel) in below {
        walk(&path, &rel, depth + 1, root, found, seen);
    }
}

fn shots(dir: &Path) -> Vec<String> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut shots: Vec<String> = read.filter_map(Result::ok).map(|e| e.path().display().to_string()).filter(|p| crate::thumbs::is_image(p)).collect();
    shots.sort();
    shots
}

/// What a file is for, by where it is (as the daemon places them): a file no manifest names
/// (the user's own, or of a session from before the manifests) is sorted by this.
pub fn role_of(rel: &str) -> FileRole {
    let mut parts = rel.split('/');
    let (Some(first), Some(second)) = (parts.next(), parts.next()) else { return FileRole::Other };
    match first {
        "assets" => FileRole::Asset,
        "work" => FileRole::Work,
        // An app's version folder: `photocraft/v2/poster.png`.
        _ if parts.next().is_some() && second.strip_prefix('v').is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit())) => {
            FileRole::Result
        }
        _ => FileRole::Other,
    }
}

/// Results first, what only helped make them last.
const fn rank(role: FileRole) -> u8 {
    match role {
        FileRole::Result => 0,
        FileRole::Preview => 1,
        FileRole::Asset => 2,
        FileRole::Other => 3,
        FileRole::Work => 4,
    }
}

/// The files of a session's folder for the Files panel and for its answers' cards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listing {
    /// Every file of the folder: the results' folders first, then the rest by folder and name.
    pub files: Vec<FileEntry>,
    /// How many more files the folder has than are listed.
    pub more: usize,
    /// What each message with a manifest made, the best to look at first.
    made: Vec<Vec<FileEntry>>,
    /// A message's tasks, each to its place in `made`.
    by_task: HashMap<String, usize>,
}

impl Listing {
    /// The session folder `root` with what its messages made (`manifests`, oldest first) and what
    /// else is in it (`folder`).
    pub fn new(root: &str, manifests: &[ResultsManifest], folder: Scan) -> Self {
        let mut listing = Self { more: folder.more, ..Self::default() };
        // A file made by two messages is the later one's in the panel.
        let mut named: HashMap<String, FileEntry> = HashMap::new();
        for m in manifests {
            let mut files: Vec<(&ResultFile, FileEntry)> = m.files.iter().map(|f| (f, FileEntry::new(root, &f.path, f.bytes, f.role))).collect();
            // Results, then what the agent named to look at, then the rest; by name within.
            files.sort_by_cached_key(|(f, entry)| (rank(f.role), !f.named, entry.rel()));
            let files: Vec<FileEntry> = files.into_iter().map(|(_, e)| e).collect();
            for f in &files {
                named.insert(f.rel(), f.clone());
            }
            for task in &m.tasks {
                listing.by_task.insert(task.clone(), listing.made.len());
            }
            listing.made.push(files);
        }
        // The folder as it is now; a manifest says more about a file than where it is does.
        let mut files: Vec<FileEntry> = folder.files;
        for f in &mut files {
            if let Some(known) = named.remove(&f.rel()) {
                f.role = known.role;
            }
        }
        // What the folder's reading left out (it was cut short, or has not answered yet).
        files.extend(named.into_values());
        // A folder stands where its best file does: `photocraft/v2` before `work`.
        let mut best: HashMap<String, u8> = HashMap::new();
        for f in &files {
            let at = best.entry(f.folder.clone()).or_insert(u8::MAX);
            *at = (*at).min(rank(f.role));
        }
        let place = |f: &FileEntry| best.get(&f.folder).copied().unwrap_or(u8::MAX);
        files.sort_by(|a, b| (place(a), a.folder.as_str(), a.name.as_str()).cmp(&(place(b), b.folder.as_str(), b.name.as_str())));
        listing.files = files;
        listing
    }

    /// What the message `task` belongs to made, the best to look at first; `None`: the daemon
    /// kept no manifest for it.
    pub fn made_by(&self, task: &str) -> Option<&[FileEntry]> {
        self.by_task.get(task).and_then(|at| self.made.get(*at)).map(Vec::as_slice)
    }

    /// How many files there are, with the ones not listed.
    pub fn count(&self) -> usize {
        self.files.len() + self.more
    }
}

/// The files of task `task` (in the folder `root`) for the Tasks screen: what its message's
/// manifest says it made or changed last, else what is in its folder. Reads the folder: never
/// call it on the window's thread.
pub fn of_task(task: &str, root: &str, manifest: Option<&ResultsManifest>) -> Scan {
    let Some(m) = manifest else { return scan(Path::new(root)) };
    let mut files: Vec<FileEntry> =
        m.files.iter().filter(|f| f.task.as_deref() == Some(task)).map(|f| FileEntry::new(root, &f.path, f.bytes, f.role)).collect();
    files.sort_by_cached_key(|f| (rank(f.role), f.rel()));
    Scan { files, shots: shots(&Path::new(root).join(SHOTS)), more: 0 }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn names(files: &[FileEntry]) -> Vec<String> {
        files.iter().map(FileEntry::rel).collect()
    }

    #[test]
    fn a_folder_is_read_with_what_is_below_it() {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["screenshots", "photocraft/v2", "work/previews", ".craftcrew/results"] {
            std::fs::create_dir_all(dir.path().join(folder)).unwrap();
        }
        for (file, text) in [
            ("screenshots/02-vectorcraft.png", "x"),
            ("screenshots/01-vectorcraft.png", "x"),
            ("screenshots/03-photocraft.JPG", "x"),
            ("screenshots/notes.txt", "x"),
            ("logo.svg", "<svg/>"),
            (".DS_Store", ""),
            (".craftcrew/results/1.json", "{}"),
            ("photocraft/v2/poster.png", "png"),
            ("work/previews/frame.png", "p"),
            ("work/screenshots", "a file, not the folder of screenshots"),
        ] {
            std::fs::write(dir.path().join(file), text).unwrap();
        }
        let found = scan(dir.path());
        assert_eq!(names(&found.files), ["logo.svg", "photocraft/v2/poster.png", "work/screenshots", "work/previews/frame.png"]);
        let poster = &found.files[1];
        assert_eq!(
            (poster.name.as_str(), poster.folder.as_str(), poster.size, poster.kind, poster.role),
            ("poster.png", "photocraft/v2", 3, FileKind::Image, FileRole::Result)
        );
        assert_eq!(Path::new(&poster.path), dir.path().join("photocraft/v2/poster.png"));
        assert!(poster.is_picture() && !found.files[0].is_picture(), "an svg is shown by its name");
        assert_eq!(found.shots.len(), 3, "{:?}", found.shots);
        assert!(found.shots[0].ends_with("01-vectorcraft.png") && found.shots[2].ends_with("03-photocraft.JPG"));
        assert_eq!(found.more, 0);
        // A folder that is not there is empty, not an error.
        assert_eq!(scan(&dir.path().join("none")), Scan::default());
    }

    #[test]
    fn a_big_folder_is_cut_and_counted() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("work")).unwrap();
        for n in 0..MAX_FILES + 7 {
            std::fs::write(dir.path().join(format!("work/frame-{n:05}.txt")), "").unwrap();
        }
        let found = scan(dir.path());
        assert_eq!((found.files.len(), found.more), (MAX_FILES, 7));
    }

    #[test]
    fn where_a_file_is_says_what_it_is_for() {
        for (rel, role) in [
            ("photocraft/v2/poster.png", FileRole::Result),
            ("filmcraft/v12/cuts/a.mp4", FileRole::Result),
            ("photocraft/versions/poster.png", FileRole::Other),
            ("v2/poster.png", FileRole::Other),
            ("assets/voice.wav", FileRole::Asset),
            ("work/render.py", FileRole::Work),
            ("exchange/a.png", FileRole::Other),
            ("crew.md", FileRole::Other),
            ("assets", FileRole::Other),
        ] {
            assert_eq!(role_of(rel), role, "{rel}");
        }
    }

    fn manifest(message: u32, tasks: &[&str], files: &[(&str, FileRole, bool)]) -> ResultsManifest {
        ResultsManifest {
            schema: 1,
            session: "s1".into(),
            message,
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            updated_at: 0,
            files: files
                .iter()
                .map(|(path, role, named)| ResultFile {
                    path: (*path).into(),
                    kind: FileKind::of(path),
                    bytes: 10,
                    role: *role,
                    named: *named,
                    ..ResultFile::default()
                })
                .collect(),
        }
    }

    #[test]
    fn a_message_s_files_are_its_manifest_s_results_first() {
        let one = manifest(
            1,
            &["t1"],
            &[
                ("assets/voice.wav", FileRole::Asset, false),
                ("work/draft.png", FileRole::Work, false),
                ("work/check.png", FileRole::Preview, true),
                ("photocraft/v1/poster.png", FileRole::Result, false),
                ("photocraft/v1/poster.psd", FileRole::Result, true),
            ],
        );
        let two = manifest(2, &["t2", "t3"], &[("photocraft/v2/poster.png", FileRole::Result, false), ("work/draft.png", FileRole::Work, false)]);
        let folder = Scan {
            files: vec![
                FileEntry::new("/s", "brief.md", 5, FileRole::Other),
                FileEntry::new("/s", "photocraft/v1/poster.png", 99, FileRole::Other),
                FileEntry::new("/s", "work/draft.png", 7, FileRole::Work),
            ],
            shots: Vec::new(),
            more: 3,
        };
        let listing = Listing::new("/s", &[one, two], folder);
        assert_eq!(
            names(listing.made_by("t1").unwrap()),
            ["photocraft/v1/poster.psd", "photocraft/v1/poster.png", "work/check.png", "assets/voice.wav", "work/draft.png"]
        );
        assert_eq!(names(listing.made_by("t3").unwrap()), ["photocraft/v2/poster.png", "work/draft.png"]);
        assert!(listing.made_by("t9").is_none());
        // The panel: the results' folders, then the pieces, the top of the folder, the work; a
        // file the folder's reading has is there once, with the folder's size and the manifest's role.
        assert_eq!(
            names(&listing.files),
            [
                "photocraft/v1/poster.png",
                "photocraft/v1/poster.psd",
                "photocraft/v2/poster.png",
                "work/check.png",
                "work/draft.png",
                "assets/voice.wav",
                "brief.md"
            ]
        );
        let poster = &listing.files[0];
        assert_eq!((poster.size, poster.role), (99, FileRole::Result));
        assert_eq!(listing.count(), 10);
    }

    /// The window's thread never reads a folder: outside this file no source of the crate reads
    /// one (tests apart), and what does here ([`scan`], [`of_task`]) is called only by the
    /// link, whose calls run on threads of their own.
    #[test]
    fn only_the_link_reads_folders() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let (mut found, mut files, mut link_reads) = (Vec::new(), 0, 0);
        for entry in std::fs::read_dir(&src).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            if !name.ends_with(".rs") || name == "files.rs" {
                continue;
            }
            files += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            // The code that ships: what is before the file's tests, without the comments.
            let shipped = text.split("#[cfg(test)]").next().unwrap_or_default();
            for (n, line) in shipped.lines().enumerate() {
                let code = line.split("//").next().unwrap_or_default();
                let reads = code.contains("files::scan(") || code.contains("files::of_task(");
                if name == "link.rs" {
                    link_reads += usize::from(reads);
                } else if reads || code.contains("read_dir") || code.contains("walkdir") {
                    found.push(format!("{name}:{}: {}", n + 1, line.trim()));
                }
            }
        }
        assert!(files > 20, "the sources were read: {files}");
        assert!(link_reads >= 2, "the link reads the session's and the task's folder: {link_reads}");
        assert!(found.is_empty(), "a folder is read outside files.rs and the link:\n{}", found.join("\n"));
        // And in the link every reading is inside a thread it started: the two readings above,
        // the task's with the task, and the newest screenshot of each app after connecting (the
        // link's one `read_dir` of its own).
        let link = std::fs::read_to_string(src.join("link.rs")).unwrap();
        let link = link.split("#[cfg(test)]").next().unwrap();
        let body = |function: &str, end: &str| -> String {
            let after = link.split(function).nth(1).unwrap_or_else(|| panic!("link.rs has `{function}`"));
            after.split(end).next().unwrap().to_owned()
        };
        for (function, end, read) in [
            ("pub fn scan_task", "\n    }\n", "task_files("),
            ("pub fn scan_session", "\n    }\n", "files::scan("),
            ("pub fn load_task", "\n    }\n", "task_files("),
            ("fn find_shots", "\n}\n", "newest_shot("),
        ] {
            let body = body(function, end);
            assert!(
                matches!((body.find("std::thread::spawn"), body.find(read)), (Some(s), Some(r)) if s < r),
                "`{function}` reads the folder on a thread of its own: {body}"
            );
        }
        assert_eq!(link.matches("read_dir").count(), 1, "the link's own reading is the newest screenshot's");
        assert!(body("pub fn newest_shot", "\n}\n").contains("read_dir"));
    }

    #[test]
    fn a_task_s_files_are_the_ones_it_made() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("screenshots")).unwrap();
        std::fs::write(dir.path().join("screenshots/01-photocraft.png"), "x").unwrap();
        std::fs::write(dir.path().join("brief.md"), "x").unwrap();
        let root = dir.path().display().to_string();
        let mut m = manifest(
            1,
            &["t1", "t2"],
            &[("vectorcraft/v1/logo.svg", FileRole::Result, false), ("photocraft/v1/poster.png", FileRole::Result, false)],
        );
        m.files[0].task = Some("t1".into());
        m.files[1].task = Some("t2".into());
        let made = of_task("t2", &root, Some(&m));
        assert_eq!((names(&made.files), made.shots.len()), (vec!["photocraft/v1/poster.png".to_owned()], 1));
        // No manifest: what is in its folder.
        let found = of_task("t2", &root, None);
        assert_eq!((names(&found.files), found.shots.len()), (vec!["brief.md".to_owned()], 1));
    }
}
