//! The folders of a session (`~/CraftCrew/sessions/<id>/`), so the user finds the files of every
//! app without searching:
//!
//! | Folder | What is in it |
//! | --- | --- |
//! | `<app>/v<K>/` | the results made in that app, one version per message that made something in it: `photocraft/v1/`, `photocraft/v2/`, `filmcraft/v1/`; the highest `v` is the app's latest work |
//! | `assets/` | the pieces made in the apps to build results from, shared by every message |
//! | `assets/generated/` | pictures made from a prompt by an agent CLI's image tool (`generate_image`), with `GENERATED.md`, the log of who made each from which prompt ([`crate::generate`]) |
//! | `assets/takes/` | the inbox of a hand-off: clips, stills and sounds the user made in a tool of their own from the session's prompts ([`crate::handoff`]) |
//! | `exchange/` | files moved between apps (`transfer`) |
//! | `work/` | everything else: scripts, drafts, tests, previews |
//! | `screenshots/` | CraftCrew's screenshots |
//!
//! Only the journal (`crew.md`) is at the top. A session from before this layout keeps its files
//! where they are (at the top, or in `v<N>/<app>/` by message); new messages use the folders.
//!
//! An app's version for a message is chosen when the message's folders are made ([`prepare`],
//! before its agent starts: an app may refuse to save into a folder that does not exist): the
//! next after the app's highest. Which message has which version is kept in
//! `.craftcrew/versions/<app>.json` (hidden; one file per app, so the agents of several apps
//! working at once never write the same one), so every part of a message (a crew's steps too)
//! finds the same folder. A version still empty when the message ends is removed with its entry
//! ([`tidy`]), so the next message in that app takes its number and the versions have no gaps.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use craftcrew_proto::CraftApp;
use craftcrew_proto::results::FileRole;

/// The pieces made in the apps, shared by every message.
pub const ASSETS: &str = "assets";
/// In [`ASSETS`]: what the user made in a tool of their own from the session's prompts and
/// brought back (the inbox of a hand-off, [`crate::handoff`]).
pub const TAKES: &str = "takes";
/// In [`ASSETS`]: the pictures `generate_image` made, and their log ([`crate::generate`]).
pub const GENERATED: &str = "generated";
/// Files moved between apps.
pub const EXCHANGE: &str = "exchange";
/// Scripts, drafts, tests, previews.
pub const WORK: &str = "work";
/// CraftCrew's screenshots.
pub const SCREENSHOTS: &str = "screenshots";
/// CraftCrew's own bookkeeping in the session folder (hidden).
const STATE: &str = ".craftcrew";
/// Where declined work goes, nothing deleted: `_declined/<app>/v<K>/`, `_declined/plan-v<K>.md`.
pub const DECLINED: &str = "_declined";

/// `<folder>/.craftcrew/`: CraftCrew's own bookkeeping in a session folder (the versions each
/// message has, what each message made).
pub fn state_dir(folder: &Path) -> PathBuf {
    folder.join(STATE)
}

/// What the place of a file in the session folder says of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// The app whose version folder it is in (`<app>/v<K>/…`), and `K`.
    pub app: Option<CraftApp>,
    pub version: Option<u32>,
    pub role: FileRole,
}

/// Where `path` (relative to the session folder, `/` between its parts) is: a result in an app's
/// version folder, a piece in `assets/`, a draft in `work/`, or anywhere else (`exchange/`, the
/// top, a declined version, a session from before the folders).
pub fn place(path: &str) -> Place {
    let mut parts = path.split('/');
    let (first, second, more) = (parts.next().unwrap_or_default(), parts.next(), parts.next());
    let other = |role| Place { app: None, version: None, role };
    // A file is in a folder only with something after the folder's name.
    match (first, second, more) {
        (ASSETS, Some(_), _) => other(FileRole::Asset),
        (WORK, Some(_), _) => other(FileRole::Work),
        (app, Some(v), Some(_)) => match (app.parse::<CraftApp>(), v.strip_prefix('v').and_then(|k| k.parse::<u32>().ok())) {
            (Ok(app), Some(k)) => Place { app: Some(app), version: Some(k), role: FileRole::Result },
            _ => other(FileRole::Other),
        },
        _ => other(FileRole::Other),
    }
}

/// `v<k>`: the folder of an app's version `k`.
pub fn version_name(k: usize) -> String {
    format!("v{k}")
}

/// `<folder>/assets/takes/`: where the user puts the clips a hand-off asks for.
pub fn takes_dir(folder: &Path) -> PathBuf {
    folder.join(ASSETS).join(TAKES)
}

/// `<assets>/generated/`: where `generate_image` saves, in a session's or a task's assets folder.
pub fn generated_dir(assets: &Path) -> PathBuf {
    assets.join(GENERATED)
}

/// `<folder>/<app>/`: every version of `app`'s results.
pub fn app_dir(folder: &Path, app: CraftApp) -> PathBuf {
    folder.join(app.as_str())
}

/// Where the message → version map of `app` is kept.
fn map_file(folder: &Path, app: CraftApp) -> PathBuf {
    folder.join(STATE).join("versions").join(format!("{}.json", app.as_str()))
}

/// Message number → version of `app` (an unreadable map counts as empty).
fn read_map(folder: &Path, app: CraftApp) -> BTreeMap<usize, usize> {
    std::fs::read_to_string(map_file(folder, app)).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

fn write_map(folder: &Path, app: CraftApp, map: &BTreeMap<usize, usize>) -> std::io::Result<()> {
    let file = map_file(folder, app);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, serde_json::to_string_pretty(map).map_err(std::io::Error::other)?)
}

/// The versions of `app` there are folders for (`<app>/v<K>/`, and the declined ones in
/// `_declined/<app>/v<K>/`, whose numbers stay taken).
fn versions_on_disk(folder: &Path, app: CraftApp) -> Vec<usize> {
    let mut out = versions_in(&app_dir(folder, app));
    out.extend(versions_in(&declined_app_dir(folder, app)));
    out
}

/// `<folder>/_declined/<app>/`.
fn declined_app_dir(folder: &Path, app: CraftApp) -> PathBuf {
    folder.join(DECLINED).join(app.as_str())
}

fn versions_in(dir: &Path) -> Vec<usize> {
    let Ok(read) = std::fs::read_dir(dir) else { return Vec::new() };
    read.filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_prefix('v')).and_then(|k| k.parse().ok()))
        .collect()
}

/// The version of `app` that message `n` has, or the one it would get: the next after the
/// highest there is (in the map or on disk).
pub fn version(folder: &Path, n: usize, app: CraftApp) -> usize {
    let map = read_map(folder, app);
    if let Some(k) = map.get(&n) {
        return *k;
    }
    let highest = map.values().copied().chain(versions_on_disk(folder, app)).max().unwrap_or(0);
    highest + 1
}

/// `<folder>/<app>/v<K>/`: the results of message `n` made in `app`.
pub fn app_results_dir(folder: &Path, n: usize, app: CraftApp) -> PathBuf {
    app_dir(folder, app).join(version_name(version(folder, n, app)))
}

/// `photocraft/v3`: [`app_results_dir`] relative to the session folder.
pub fn app_results_name(folder: &Path, n: usize, app: CraftApp) -> String {
    format!("{}/{}", app.as_str(), version_name(version(folder, n, app)))
}

/// Makes the folders of message `n` in the session `folder`: the shared ones, and for each of
/// the message's `apps` its version (chosen now, if the message has none yet).
pub fn prepare(folder: &Path, n: usize, apps: &[CraftApp]) -> std::io::Result<()> {
    for dir in [ASSETS, EXCHANGE, WORK, SCREENSHOTS] {
        std::fs::create_dir_all(folder.join(dir))?;
    }
    for app in apps {
        let k = version(folder, n, *app);
        let mut map = read_map(folder, *app);
        if map.insert(n, k) != Some(k) {
            write_map(folder, *app, &map)?;
        }
        std::fs::create_dir_all(app_dir(folder, *app).join(version_name(k)))?;
    }
    Ok(())
}

/// Removes the versions of `apps` that message `n` left empty: the apps that made nothing in it
/// (and an app's folder with no version left). A folder with anything in it stays.
pub fn tidy(folder: &Path, n: usize, apps: &[CraftApp]) {
    for app in apps {
        let mut map = read_map(folder, *app);
        let Some(k) = map.get(&n).copied() else { continue };
        let dir = app_dir(folder, *app).join(version_name(k));
        // A declined version keeps its number: it is in `_declined/`, not gone.
        if declined_app_dir(folder, *app).join(version_name(k)).exists() {
            continue;
        }
        // `remove_dir` removes only an empty folder.
        if std::fs::remove_dir(&dir).is_ok() || !dir.exists() {
            log::info!("{}: empty, removed", dir.display());
            map.remove(&n);
            if let Err(e) = write_map(folder, *app, &map) {
                log::warn!("{}: {e}", map_file(folder, *app).display());
            }
            let _ = std::fs::remove_dir(app_dir(folder, *app));
        }
    }
}

/// The versions message `n` has, of every app: `(app, k)`, in the apps' order.
pub fn versions_of(folder: &Path, n: usize) -> Vec<(CraftApp, usize)> {
    CraftApp::ALL.iter().filter_map(|app| read_map(folder, *app).get(&n).map(|k| (*app, *k))).collect()
}

/// Moves the versions of message `n` to `_declined/<app>/v<K>/` (nothing is deleted); they stay
/// in the map, so their numbers stay taken and the next message gets the one after. Returns the
/// folders moved, relative to `folder` (`_declined/photocraft/v2`).
pub fn decline(folder: &Path, n: usize) -> std::io::Result<Vec<String>> {
    let mut moved = Vec::new();
    for (app, k) in versions_of(folder, n) {
        let from = app_dir(folder, app).join(version_name(k));
        if !from.exists() {
            continue;
        }
        let to_dir = declined_app_dir(folder, app);
        std::fs::create_dir_all(&to_dir)?;
        let mut to = to_dir.join(version_name(k));
        // A folder of that name from before (should not happen): a free name beside it.
        let mut extra = 2;
        while to.exists() {
            to = to_dir.join(format!("{}-{extra}", version_name(k)));
            extra += 1;
        }
        std::fs::rename(&from, &to)?;
        let _ = std::fs::remove_dir(app_dir(folder, app));
        moved.push(to.strip_prefix(folder).map_or_else(|_| to.display().to_string(), |p| p.to_string_lossy().replace('\\', "/")));
    }
    Ok(moved)
}

/// Told to the agent of a session: where each kind of file goes. Which folders are a message's own
/// is told with the message ([`crate::runner::session_note`]): a conversation keeps the
/// instructions it started with, so nothing here is about one message.
pub fn instructions(folder: &Path) -> String {
    let f = folder.display();
    format!(
        "All of the session's work is in one folder, `{f}`, sorted so the user finds the files of every app. Save each file \
         in its place, never directly in `{f}`:\n\n\
         - `{f}/<app>/v<K>` — the results, by the app that made them and by version: each message that makes something in \
         an app is that app's next version, so the highest `v` is the app's latest work. CraftCrew makes a message's \
         folders before you start and names them in its note on the message: save that message's results there. A \
         result is what the user asked for (final images, documents, videos, exports), with the app's documents it is made \
         from (`.vectorcraft`, `.psd`, `.ecproj`, …). An app that makes nothing in a message leaves its folder empty, and \
         the empty folders are removed when the message ends. When you change a result of an earlier message, save the new \
         version in this message's folder and leave the old one in its own.\n\
         - `{f}/{ASSETS}` — the pieces you make in the apps to build results from (elements, icons, cut-outs, backgrounds, \
         textures, voice-overs), shared by every message: reuse what is there, give new ones names that say what they are.\n\
         - `{f}/{ASSETS}/{GENERATED}` — the pictures `generate_image` makes, with `GENERATED.md`, the log of the prompt each \
         came from. Place them into the apps from there; a picture you change is saved as a new file.\n\
         - `{f}/{ASSETS}/{TAKES}` — the inbox for what the user makes in a tool of their own from your prompts (clips, stills, \
         sounds): `handoff.md` tells them to put the files there, named as its sections. Read what is there; never write, \
         rename or delete in it.\n\
         - `{f}/{EXCHANGE}` — files moved between apps (the `transfer` tool puts them there).\n\
         - `{f}/{WORK}` — everything else: scripts, drafts, tests, previews.\n\
         - `{f}/{SCREENSHOTS}` — CraftCrew's screenshots; `crew.md` — the journal.\n\n\
         The results of earlier messages are in `<app>/v1`, `<app>/v2`, … (older messages may have them in `v<N>/<app>` by \
         message, and a session from before may have files at the top of the folder too).\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_app_counts_its_own_versions() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path();
        prepare(f, 1, &[CraftApp::PhotoCraft, CraftApp::FilmCraft]).unwrap();
        for dir in ["photocraft/v1", "filmcraft/v1", "assets", "exchange", "work", "screenshots"] {
            assert!(f.join(dir).is_dir(), "{dir}");
        }
        assert!(!f.join("v1").exists());
        std::fs::write(f.join("photocraft/v1/poster.png"), b"png").unwrap();
        std::fs::write(f.join("filmcraft/v1/cut.mp4"), b"mp4").unwrap();
        tidy(f, 1, &[CraftApp::PhotoCraft, CraftApp::FilmCraft]);

        // Message 2 in PhotoCraft only: its v2; FilmCraft stays at v1.
        prepare(f, 2, &[CraftApp::PhotoCraft]).unwrap();
        assert_eq!(app_results_dir(f, 2, CraftApp::PhotoCraft), f.join("photocraft/v2"));
        // Every part of the message finds the same folder; prepared again, nothing moves.
        prepare(f, 2, &[CraftApp::PhotoCraft]).unwrap();
        assert_eq!(app_results_name(f, 2, CraftApp::PhotoCraft), "photocraft/v2");
        assert!(!f.join("photocraft/v3").exists());
        std::fs::write(f.join("photocraft/v2/poster.png"), b"png").unwrap();
        tidy(f, 2, &[CraftApp::PhotoCraft]);

        // Message 3 makes nothing in FilmCraft: its v2 goes, and message 4 takes the number.
        prepare(f, 3, &[CraftApp::FilmCraft, CraftApp::LightCraft]).unwrap();
        assert!(f.join("filmcraft/v2").is_dir() && f.join("lightcraft/v1").is_dir());
        tidy(f, 3, &[CraftApp::FilmCraft, CraftApp::LightCraft]);
        assert!(!f.join("filmcraft/v2").exists());
        assert!(!f.join("lightcraft").exists(), "an app with no version left has no folder");
        assert!(f.join("filmcraft/v1/cut.mp4").is_file());
        assert_eq!(app_results_name(f, 4, CraftApp::FilmCraft), "filmcraft/v2");
        assert_eq!(app_results_name(f, 4, CraftApp::PhotoCraft), "photocraft/v3");
        // The earlier messages keep theirs.
        assert_eq!(app_results_name(f, 1, CraftApp::PhotoCraft), "photocraft/v1");

        // Nothing in the instructions is about one message: a conversation keeps them.
        let text = instructions(f);
        let d = f.display();
        assert!(text.contains("names them in its note on the message") && !text.contains("photocraft/v2"), "{text}");
        assert!(text.contains(&format!("`{d}/assets`")) && text.contains(&format!("`{d}/exchange`")), "{text}");
    }

    #[test]
    fn a_declined_version_keeps_its_number() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path();
        prepare(f, 1, &[CraftApp::PhotoCraft]).unwrap();
        std::fs::write(f.join("photocraft/v1/poster.png"), b"png").unwrap();
        tidy(f, 1, &[CraftApp::PhotoCraft]);
        prepare(f, 2, &[CraftApp::PhotoCraft, CraftApp::FilmCraft]).unwrap();
        std::fs::write(f.join("photocraft/v2/poster.png"), b"png2").unwrap();
        std::fs::write(f.join("filmcraft/v1/cut.mp4"), b"mp4").unwrap();
        tidy(f, 2, &[CraftApp::PhotoCraft, CraftApp::FilmCraft]);
        assert_eq!(versions_of(f, 2), [(CraftApp::PhotoCraft, 2), (CraftApp::FilmCraft, 1)]);

        let moved = decline(f, 2).unwrap();
        assert_eq!(moved, ["_declined/photocraft/v2", "_declined/filmcraft/v1"]);
        assert!(f.join("_declined/photocraft/v2/poster.png").is_file() && f.join("_declined/filmcraft/v1/cut.mp4").is_file());
        assert!(!f.join("photocraft/v2").exists() && !f.join("filmcraft").exists());
        assert!(f.join("photocraft/v1/poster.png").is_file(), "the earlier version stays");
        // Tidied again (another part of the message ends), the moved versions stay in the map.
        tidy(f, 2, &[CraftApp::PhotoCraft, CraftApp::FilmCraft]);
        assert_eq!(versions_of(f, 2).len(), 2);
        // The next message takes the next numbers: no folder collides with the declined ones.
        assert_eq!(app_results_name(f, 3, CraftApp::PhotoCraft), "photocraft/v3");
        assert_eq!(app_results_name(f, 3, CraftApp::FilmCraft), "filmcraft/v2");
        // Even with the map gone, the declined folders count.
        std::fs::remove_dir_all(f.join(".craftcrew")).unwrap();
        assert_eq!(app_results_name(f, 3, CraftApp::FilmCraft), "filmcraft/v2");
        assert_eq!(decline(f, 9).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn the_place_of_a_file_says_what_it_is_for() {
        let at = |path| place(path);
        assert_eq!(at("filmcraft/v1/cut.mp4"), Place { app: Some(CraftApp::FilmCraft), version: Some(1), role: FileRole::Result });
        assert_eq!(at("photocraft/v12/layers/sky.png").version, Some(12));
        assert_eq!(at("assets/frames/0001.png").role, FileRole::Asset);
        assert_eq!(at("work/render.py").role, FileRole::Work);
        // Not in a version folder: a file beside the versions, a declined version, the old layout, the top.
        for path in [
            "photocraft/notes.txt",
            "photocraft/latest/poster.png",
            "_declined/photocraft/v2/poster.png",
            "v3/photocraft/poster.png",
            "exchange/logo.svg",
            "poster.png",
            "assets",
            "plan.md",
        ] {
            assert_eq!(at(path), Place { app: None, version: None, role: FileRole::Other }, "{path}");
        }
        assert_eq!(state_dir(Path::new("/s")), Path::new("/s/.craftcrew"));
    }

    #[test]
    fn a_new_folder_starts_at_v1() {
        let s = Path::new("/nowhere/s");
        assert_eq!(app_results_dir(s, 5, CraftApp::FilmCraft), Path::new("/nowhere/s/filmcraft/v1"));
        assert!(instructions(s).contains("`/nowhere/s/<app>/v<K>` — the results"));
    }
}
