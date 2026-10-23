//! The folders of a session (`~/CraftCrew/sessions/<id>/`), so the user finds the files of every
//! message without searching:
//!
//! | Folder | What is in it |
//! | --- | --- |
//! | `v<N>/` | the results of message N (and the apps' documents they are made from) |
//! | `assets/` | the pieces made in the apps to build results from, shared by every message |
//! | `exchange/` | files moved between apps (`transfer`) |
//! | `work/` | everything else: scripts, drafts, tests, previews |
//! | `screenshots/` | CraftCrew's screenshots |
//!
//! Only the journal (`crew.md`) is at the top. A session from before this layout keeps its files
//! at the top; new messages use the folders.

use std::path::{Path, PathBuf};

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

/// Makes the folders of message `n` in the session `folder`.
pub fn prepare(folder: &Path, n: usize) -> std::io::Result<()> {
    for dir in [results_name(n).as_str(), ASSETS, EXCHANGE, WORK, SCREENSHOTS] {
        std::fs::create_dir_all(folder.join(dir))?;
    }
    Ok(())
}

/// Told to the agent of message `n`: where each kind of file goes.
pub fn instructions(folder: &Path, n: usize) -> String {
    let f = folder.display();
    let v = results_name(n);
    format!(
        "All of the session's work is in one folder, `{f}`, sorted so the user finds the files of every message. Save each file \
         in its place, never directly in `{f}`:\n\n\
         - `{f}/{v}` — the results of this message: what the user asked for (final images, documents, videos, exports), \
         with the apps' documents they are made from (`.vectorcraft`, `.psd`, `.ecproj`, …). When you change a result of an \
         earlier message, save the new version here and leave the old one in its folder.\n\
         - `{f}/{ASSETS}` — the pieces you make in the apps to build results from (elements, icons, cut-outs, backgrounds, \
         textures, voice-overs), shared by every message: reuse what is there, give new ones names that say what they are.\n\
         - `{f}/{EXCHANGE}` — files moved between apps (the `transfer` tool puts them there).\n\
         - `{f}/{WORK}` — everything else: scripts, drafts, tests, previews.\n\
         - `{f}/{SCREENSHOTS}` — CraftCrew's screenshots; `crew.md` — the journal.\n\n\
         The results of earlier messages are in `v1`, `v2`, … (a session from before may have files at the top of the folder too).\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folders_of_a_message() {
        let tmp = tempfile::tempdir().unwrap();
        prepare(tmp.path(), 3).unwrap();
        for dir in ["v3", "assets", "exchange", "work", "screenshots"] {
            assert!(tmp.path().join(dir).is_dir(), "{dir}");
        }
        assert!(!tmp.path().join("v1").exists());
        assert_eq!(results_dir(Path::new("/s"), 2), Path::new("/s/v2"));
        let text = instructions(Path::new("/s"), 2);
        assert!(text.contains("`/s/v2` — the results of this message"), "{text}");
        assert!(text.contains("`/s/assets`") && text.contains("`/s/exchange`") && text.contains("`/s/work`"), "{text}");
    }
}
