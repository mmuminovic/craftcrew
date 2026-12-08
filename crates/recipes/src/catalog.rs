//! The recipes `craftcrew recipe` knows: the built-in ones (`recipes/*.toml`, in the binary with
//! `include_str!`) and the user's (`~/.craftcrew/recipes/*.toml`). A user's recipe with the same
//! file name or the same `name` as a built-in one replaces it.

use std::path::{Path, PathBuf};

/// The built-in recipes: `(file name, TOML)`. The ready-made recipes add themselves here.
pub const BUILTIN: &[(&str, &str)] = &[
    ("same-prompt-everywhere.toml", include_str!("../../../recipes/same-prompt-everywhere.toml")),
    ("raw-to-pdf.toml", include_str!("../../../recipes/raw-to-pdf.toml")),
    ("logo-everywhere.toml", include_str!("../../../recipes/logo-everywhere.toml")),
    ("better-of-two.toml", include_str!("../../../recipes/better-of-two.toml")),
    ("resize-for-platforms.toml", include_str!("../../../recipes/resize-for-platforms.toml")),
    ("creative-audit.toml", include_str!("../../../recipes/creative-audit.toml")),
    ("pitch-deck.toml", include_str!("../../../recipes/pitch-deck.toml")),
    ("report-pack.toml", include_str!("../../../recipes/report-pack.toml")),
    ("proposal-pdf.toml", include_str!("../../../recipes/proposal-pdf.toml")),
    ("product-render.toml", include_str!("../../../recipes/product-render.toml")),
    ("captions-and-loudness.toml", include_str!("../../../recipes/captions-and-loudness.toml")),
    ("folder-to-contact-sheet.toml", include_str!("../../../recipes/folder-to-contact-sheet.toml")),
    ("video-to-shorts.toml", include_str!("../../../recipes/video-to-shorts.toml")),
    ("convert-folder.toml", include_str!("../../../recipes/convert-folder.toml")),
    ("resize-folder.toml", include_str!("../../../recipes/resize-folder.toml")),
];

/// Where a recipe comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// In the binary (`recipes/<file>`).
    Builtin(String),
    /// A file of the user's.
    File(PathBuf),
}

impl Origin {
    /// For people: `built-in` or the path.
    pub fn describe(&self) -> String {
        match self {
            Origin::Builtin(_) => "built-in".to_owned(),
            Origin::File(path) => path.display().to_string(),
        }
    }
}

/// One recipe of the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The file name without `.toml`: what `craftcrew recipe run <name>` takes.
    pub key: String,
    /// Its `name` (the key when it cannot be read).
    pub name: String,
    pub description: String,
    pub origin: Origin,
    pub source: String,
}

fn entry(key: String, origin: Origin, source: String) -> Entry {
    #[derive(serde::Deserialize)]
    struct Head {
        name: Option<String>,
        description: Option<String>,
    }
    // Just the name and description: a broken recipe is still listed (and refused when run).
    let head: Option<Head> = toml::from_str::<toml::Table>(&source).ok().and_then(|t| toml::Value::Table(t).try_into().ok());
    let name = head.as_ref().and_then(|h| h.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| key.clone());
    let description = head.and_then(|h| h.description).unwrap_or_default();
    Entry { key, name, description, origin, source }
}

fn same(a: &Entry, b: &Entry) -> bool {
    a.key.eq_ignore_ascii_case(&b.key) || a.name.eq_ignore_ascii_case(&b.name)
}

/// The built-in recipes `builtin` and the `*.toml` files of `user_dir`, by name; the user's
/// replace built-in ones of the same file name or `name`. A file that cannot be read is left out
/// (with why).
pub fn catalog(builtin: &[(&str, &str)], user_dir: &Path) -> (Vec<Entry>, Vec<String>) {
    let mut problems = Vec::new();
    let mut user: Vec<Entry> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(user_dir) {
        let mut paths: Vec<PathBuf> =
            entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
        paths.sort();
        for path in paths {
            let key = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
            match std::fs::read_to_string(&path) {
                Ok(source) => user.push(entry(key, Origin::File(path), source)),
                Err(e) => problems.push(format!("{}: {e}", path.display())),
            }
        }
    }
    let mut out: Vec<Entry> = builtin
        .iter()
        .map(|(file, source)| {
            let key = file.trim_end_matches(".toml").to_owned();
            entry(key, Origin::Builtin((*file).to_owned()), (*source).to_owned())
        })
        .filter(|b| !user.iter().any(|u| same(u, b)))
        .collect();
    out.extend(user);
    out.sort_by_key(|e| e.name.to_lowercase());
    (out, problems)
}

/// The recipe `query` names: a file (a path that exists), or a catalog entry by file name or
/// `name` (any case).
pub fn find(entries: &[Entry], query: &str) -> Result<Entry, String> {
    let path = Path::new(query);
    if (query.contains('/') || query.ends_with(".toml")) && path.is_file() {
        let source = std::fs::read_to_string(path).map_err(|e| format!("{query}: {e}"))?;
        let key = path.file_stem().and_then(|s| s.to_str()).unwrap_or(query).to_owned();
        return Ok(entry(key, Origin::File(path.to_owned()), source));
    }
    let q = query.trim().trim_end_matches(".toml");
    entries.iter().find(|e| e.key.eq_ignore_ascii_case(q) || e.name.eq_ignore_ascii_case(q)).cloned().ok_or_else(|| {
        let known: Vec<&str> = entries.iter().map(|e| e.key.as_str()).collect();
        let known = if known.is_empty() { "none".to_owned() } else { known.join(", ") };
        format!("no recipe \"{query}\" (there are: {known}); a path to a .toml file works too")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIMPLE: &str = "name = \"Logo in every format\"\ndescription = \"Export.\"\nsteps = []\n";

    #[test]
    fn user_recipes_replace_built_in_ones() {
        let tmp = tempfile::tempdir().unwrap();
        let builtin = [("logo-formats.toml", SIMPLE), ("same-prompt.toml", "name = \"Same prompt\"\nsteps = []\n")];
        let (all, problems) = catalog(&builtin, &tmp.path().join("missing"));
        assert!(problems.is_empty());
        assert_eq!(
            all.iter().map(|e| (e.key.as_str(), e.origin.describe())).collect::<Vec<_>>(),
            [("logo-formats", "built-in".to_owned()), ("same-prompt", "built-in".to_owned())]
        );
        // The same file name, or the same `name`, replaces; a new one is added; a broken one is
        // listed by its file name.
        std::fs::write(tmp.path().join("logo-formats.toml"), "name = \"My logo\"\nsteps = []\n").unwrap();
        std::fs::write(tmp.path().join("other.toml"), "name = \"Same prompt\"\nsteps = []\n").unwrap();
        std::fs::write(tmp.path().join("broken.toml"), "name = [\n").unwrap();
        std::fs::write(tmp.path().join("note.txt"), "x").unwrap();
        let (all, _) = catalog(&builtin, tmp.path());
        let keys: Vec<(&str, &str, bool)> = all.iter().map(|e| (e.key.as_str(), e.name.as_str(), matches!(e.origin, Origin::File(_)))).collect();
        assert_eq!(keys, [("broken", "broken", true), ("logo-formats", "My logo", true), ("other", "Same prompt", true)]);

        assert_eq!(find(&all, "My logo").unwrap().key, "logo-formats");
        assert_eq!(find(&all, "OTHER").unwrap().name, "Same prompt");
        assert!(find(&all, "missing").unwrap_err().contains("there are: broken, logo-formats, other"));
        let file = tmp.path().join("broken.toml");
        assert_eq!(find(&[], file.to_str().unwrap()).unwrap().origin, Origin::File(file));
    }
}
