//! The folders of a session (`~/CraftCrew/sessions/<id>/`), so the user finds the files of every
//! message without searching:
//!
//! | Folder | What is in it |
//! | --- | --- |
//! | `v<N>/<app>/` | the results of message N made in that app (and its documents they are made from): `v2/photocraft/`, `v2/filmcraft/` |
//! | `assets/` | the pieces made in the apps to build results from, shared by every message |
//! | `exchange/` | files moved between apps (`transfer`) |
//! | `work/` | everything else: scripts, drafts, tests, previews |
//! | `screenshots/` | CraftCrew's screenshots |
//!
//! Only the journal (`crew.md`) is at the top. A session from before this layout keeps its files
//! at the top; new messages use the folders.
//!
//! The app folders of a message are made before its agent starts (an app may refuse to save into
//! a folder that does not exist) and the ones still empty when the message ends are removed
//! ([`tidy`]), so `v<N>/` holds a folder for each app that made something.

use std::path::{Path, PathBuf};

use craftcrew_proto::CraftApp;

/// The pieces made in the apps, shared by every message.
pub const ASSETS: &str = "assets";
/// Files moved between apps.
pub const EXCHANGE: &str = "exchange";
/// Scripts, drafts, tests, previews.
pub const WORK: &str = "work";
/// CraftCrew's screenshots.
pub const SCREENSHOTS: &str = "screenshots";

/// `v<n>`: the folder of the results of message `n`.
pub fn results_name(n: usize) -> String {
    format!("v{n}")
}

/// `<folder>/v<n>/`.
pub fn results_dir(folder: &Path, n: usize) -> PathBuf {
    folder.join(results_name(n))
}

/// `<folder>/v<n>/<app>/`: the results of message `n` made in `app`.
pub fn app_results_dir(folder: &Path, n: usize, app: CraftApp) -> PathBuf {
    results_dir(folder, n).join(app.as_str())
}

/// Makes the folders of message `n` in the session `folder`, with a results folder for each of
/// the message's `apps`.
pub fn prepare(folder: &Path, n: usize, apps: &[CraftApp]) -> std::io::Result<()> {
    for dir in [results_name(n).as_str(), ASSETS, EXCHANGE, WORK, SCREENSHOTS] {
        std::fs::create_dir_all(folder.join(dir))?;
    }
    for app in apps {
        std::fs::create_dir_all(app_results_dir(folder, n, *app))?;
    }
    Ok(())
}

/// Removes the results folders of `apps` in message `n` that are still empty: the apps that made
/// nothing in it. A folder with anything in it stays.
pub fn tidy(folder: &Path, n: usize, apps: &[CraftApp]) {
    for app in apps {
        let dir = app_results_dir(folder, n, *app);
        // `remove_dir` removes only an empty folder.
        if std::fs::remove_dir(&dir).is_ok() {
            log::info!("{}: empty, removed", dir.display());
        }
    }
}

/// Told to the agent of message `n`, which works in `apps`: where each kind of file goes.
pub fn instructions(folder: &Path, n: usize, apps: &[CraftApp]) -> String {
    let f = folder.display();
    let v = results_name(n);
    let app_dirs: Vec<String> = apps.iter().map(|a| format!("`{f}/{v}/{}` ({})", a.as_str(), a.display_name())).collect();
    let app_dirs = if app_dirs.is_empty() { format!("`{f}/{v}/<app>`") } else { app_dirs.join(", ") };
    format!(
        "All of the session's work is in one folder, `{f}`, sorted so the user finds the files of every message. Save each file \
         in its place, never directly in `{f}`:\n\n\
         - `{f}/{v}/<app>` — the results of this message, each in the folder of the app that made it: {app_dirs}. A result is \
         what the user asked for (final images, documents, videos, exports), with the app's documents it is made from \
         (`.vectorcraft`, `.psd`, `.ecproj`, …). Save nothing directly in `{f}/{v}`; an app that makes nothing in this \
         message leaves its folder empty, and the empty folders are removed when the message ends. When you change a result \
         of an earlier message, save the new version here and leave the old one in its folder.\n\
         - `{f}/{ASSETS}` — the pieces you make in the apps to build results from (elements, icons, cut-outs, backgrounds, \
         textures, voice-overs), shared by every message: reuse what is there, give new ones names that say what they are.\n\
         - `{f}/{EXCHANGE}` — files moved between apps (the `transfer` tool puts them there).\n\
         - `{f}/{WORK}` — everything else: scripts, drafts, tests, previews.\n\
         - `{f}/{SCREENSHOTS}` — CraftCrew's screenshots; `crew.md` — the journal.\n\n\
         The results of earlier messages are in `v1`, `v2`, …, by app (older messages may have them directly in `v<N>`, and a \
         session from before may have files at the top of the folder too).\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folders_of_a_message() {
        let tmp = tempfile::tempdir().unwrap();
        prepare(tmp.path(), 3, &[CraftApp::PhotoCraft, CraftApp::FilmCraft]).unwrap();
        for dir in ["v3", "v3/photocraft", "v3/filmcraft", "assets", "exchange", "work", "screenshots"] {
            assert!(tmp.path().join(dir).is_dir(), "{dir}");
        }
        assert!(!tmp.path().join("v1").exists());
        assert_eq!(results_dir(Path::new("/s"), 2), Path::new("/s/v2"));
        assert_eq!(app_results_dir(Path::new("/s"), 2, CraftApp::FilmCraft), Path::new("/s/v2/filmcraft"));

        // FilmCraft made nothing: its folder goes; PhotoCraft's has the poster and stays.
        std::fs::write(tmp.path().join("v3/photocraft/poster.png"), b"png").unwrap();
        tidy(tmp.path(), 3, &[CraftApp::PhotoCraft, CraftApp::FilmCraft, CraftApp::LightCraft]);
        assert!(tmp.path().join("v3/photocraft/poster.png").is_file());
        assert!(!tmp.path().join("v3/filmcraft").exists());
        assert!(tmp.path().join("v3").is_dir());

        let text = instructions(Path::new("/s"), 2, &[CraftApp::PhotoCraft, CraftApp::FilmCraft]);
        assert!(text.contains("`/s/v2/<app>` — the results of this message, each in the folder of the app that made it: `/s/v2/photocraft` (PhotoCraft), `/s/v2/filmcraft` (FilmCraft)."), "{text}");
        assert!(text.contains("`/s/assets`") && text.contains("`/s/exchange`") && text.contains("`/s/work`"), "{text}");
    }
}
