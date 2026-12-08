//! Pictures from code: the Chromium browser on this computer that renders an HTML file
//! (docs/ARCHITECTURE.md › AI generation).
//!
//! Any Chromium browser does: Google Chrome, Chromium, Microsoft Edge or Brave, looked for where
//! each installs itself. `CRAFTCREW_BROWSER`, when set, is the only one considered (a path to the
//! browser's executable; tests point it at `fake-browser`): a path that is not a file means no
//! browser, never a search elsewhere.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use craftcrew_proto::capabilities::RenderTool;

/// The variable that names the browser to use instead of the installed ones.
pub const BROWSER_VAR: &str = "CRAFTCREW_BROWSER";

/// What is said when no Chromium browser is found.
pub const NO_BROWSER: &str =
    "No Chromium browser was found on this computer (Google Chrome, Chromium, Microsoft Edge or Brave): install one to render HTML into a picture.";

/// A Chromium browser on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Browser {
    /// For people: "Google Chrome", or the file's name for one given by [`BROWSER_VAR`].
    pub name: String,
    pub path: PathBuf,
}

/// The browser to render with: [`BROWSER_VAR`]'s when set, else the first installed one.
pub fn find_browser() -> Option<Browser> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    find_browser_in(std::env::var_os(BROWSER_VAR).as_deref(), &candidates(std::env::home_dir().as_deref(), &path, &|name| std::env::var_os(name)))
}

/// [`find_browser`] with the variable's value and the places to look given.
pub fn find_browser_in(named: Option<&OsStr>, candidates: &[(&'static str, PathBuf)]) -> Option<Browser> {
    if let Some(named) = named.filter(|v| !v.is_empty()) {
        let path = PathBuf::from(named);
        let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        return path.is_file().then_some(Browser { name, path });
    }
    candidates.iter().find(|(_, path)| path.is_file()).map(|(name, path)| Browser { name: (*name).to_owned(), path: path.clone() })
}

/// Where each browser installs itself on this platform, Chrome first: the applications folders on
/// macOS, the program folders on Windows, the usual command names on `PATH` elsewhere.
pub fn candidates(home: Option<&Path>, path: &OsStr, var: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Vec<(&'static str, PathBuf)> {
    let mut found = Vec::new();
    if cfg!(target_os = "macos") {
        let apps = [
            ("Google Chrome", "Google Chrome.app/Contents/MacOS/Google Chrome"),
            ("Chromium", "Chromium.app/Contents/MacOS/Chromium"),
            ("Microsoft Edge", "Microsoft Edge.app/Contents/MacOS/Microsoft Edge"),
            ("Brave", "Brave Browser.app/Contents/MacOS/Brave Browser"),
        ];
        let roots: Vec<PathBuf> = std::iter::once(PathBuf::from("/Applications")).chain(home.map(|h| h.join("Applications"))).collect();
        for (name, rel) in apps {
            found.extend(roots.iter().map(|root| (name, root.join(rel))));
        }
    } else if cfg!(windows) {
        let programs = [
            ("Google Chrome", "Google\\Chrome\\Application\\chrome.exe"),
            ("Chromium", "Chromium\\Application\\chrome.exe"),
            ("Microsoft Edge", "Microsoft\\Edge\\Application\\msedge.exe"),
            ("Brave", "BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        ];
        let roots: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"].iter().filter_map(|v| var(v)).map(PathBuf::from).collect();
        for (name, rel) in programs {
            found.extend(roots.iter().map(|root| (name, root.join(rel))));
        }
    } else {
        let commands = [
            ("Google Chrome", "google-chrome"),
            ("Google Chrome", "google-chrome-stable"),
            ("Chromium", "chromium"),
            ("Chromium", "chromium-browser"),
            ("Microsoft Edge", "microsoft-edge"),
            ("Microsoft Edge", "microsoft-edge-stable"),
            ("Brave", "brave-browser"),
        ];
        let dirs: Vec<PathBuf> = std::env::split_paths(path).chain(["/usr/bin", "/usr/local/bin", "/snap/bin"].map(PathBuf::from)).collect();
        for (name, command) in commands {
            found.extend(dirs.iter().map(|dir| (name, dir.join(command))));
        }
    }
    found
}

/// The programs that render code, found or not, for `agents.capabilities`.
pub fn tools() -> Vec<RenderTool> {
    let browser = find_browser();
    let node = craftcrew_agents::auth::locate_program("node");
    vec![
        RenderTool {
            name: "chromium".to_owned(),
            note: match &browser {
                Some(b) => format!("{}: renders an HTML file into a PNG (the render_html tool)", b.name),
                None => NO_BROWSER.to_owned(),
            },
            path: browser.map(|b| b.path.display().to_string()),
        },
        RenderTool {
            name: "node".to_owned(),
            note: if node.is_some() { "Node.js, for visuals built with JavaScript tools".to_owned() } else { "Node.js was not found".to_owned() },
            path: node.map(|p| p.display().to_string()),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_named_browser_is_the_only_one_considered() {
        let dir = tempfile::tempdir().unwrap();
        let chrome = dir.path().join("chrome");
        let fake = dir.path().join("fake-browser");
        std::fs::write(&chrome, "").unwrap();
        std::fs::write(&fake, "").unwrap();
        let installed = [("Google Chrome", dir.path().join("missing")), ("Chromium", chrome.clone())];

        assert_eq!(find_browser_in(None, &installed), Some(Browser { name: "Chromium".into(), path: chrome.clone() }));
        assert_eq!(find_browser_in(Some(OsStr::new("")), &installed).map(|b| b.path), Some(chrome));
        assert_eq!(find_browser_in(Some(fake.as_os_str()), &installed), Some(Browser { name: "fake-browser".into(), path: fake }));
        // A named browser that is not there: none, the installed one is not used instead.
        assert_eq!(find_browser_in(Some(dir.path().join("gone").as_os_str()), &installed), None);
        assert_eq!(find_browser_in(None, &[]), None);
    }

    #[test]
    fn candidates_name_every_chromium_browser() {
        let all = candidates(Some(Path::new("/home/ana")), OsStr::new("/opt/bin"), &|_| Some("C:\\Programs".into()));
        for name in ["Google Chrome", "Chromium", "Microsoft Edge", "Brave"] {
            assert!(all.iter().any(|(n, _)| *n == name), "{name}: {all:?}");
        }
        assert_eq!(all.first().map(|(n, _)| *n), Some("Google Chrome"));
    }
}
