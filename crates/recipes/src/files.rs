//! The files a `foreach = { files = "…" }` runs for.
//!
//! The text names a folder (every file in it) or a folder and a pattern for the file names:
//! `*` (any run of characters), `?` (one character) and `{mp4,mov}` (one of these); letter case
//! is not told apart, so `*.mp4` takes `CLIP.MP4` too. Only the last part of the path is a
//! pattern: folders inside are not opened. Hidden files (a name that starts with a dot) are left
//! out. The files come in the order of their names, numbers by value (`clip 2` before
//! `clip 10`). A space in a name is a character like any other: `My clip 1.mp4` is one file.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

/// The characters that make a part of a path a pattern.
const WILD: &[char] = &['*', '?', '{', '}'];

/// The names `pattern` stands for, its `{a,b}` groups written out (`*.{mp4,mov}` → `*.mp4`,
/// `*.mov`). A brace that is not closed is a character like any other.
fn alternatives(pattern: &str) -> Vec<String> {
    let Some(open) = pattern.find('{') else { return vec![pattern.to_owned()] };
    let Some(len) = pattern.get(open..).and_then(|rest| rest.find('}')) else { return vec![pattern.to_owned()] };
    let (before, inner, after) = (
        pattern.get(..open).unwrap_or_default(),
        pattern.get(open + 1..open + len).unwrap_or_default(),
        pattern.get(open + len + 1..).unwrap_or_default(),
    );
    let tails = alternatives(after);
    inner.split(',').flat_map(|one| tails.iter().map(move |tail| format!("{before}{}{tail}", one.trim()))).collect()
}

/// Does `name` fit `pattern` (`*`, `?`; both in lowercase)?
fn fits(pattern: &[char], name: &[char]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        Some(('*', rest)) => (0..=name.len()).any(|skip| fits(rest, name.get(skip..).unwrap_or_default())),
        Some(('?', rest)) => name.split_first().is_some_and(|(_, tail)| fits(rest, tail)),
        Some((c, rest)) => name.split_first().is_some_and(|(n, tail)| n == c && fits(rest, tail)),
    }
}

/// Does the file name `name` fit `pattern` (one of its `{a,b}` alternatives)?
pub fn matches(pattern: &str, name: &str) -> bool {
    let name: Vec<char> = name.to_lowercase().chars().collect();
    alternatives(pattern).iter().any(|one| fits(&one.to_lowercase().chars().collect::<Vec<_>>(), &name))
}

/// A name cut into text and numbers, so `clip 2` sorts before `clip 10`.
fn natural(a: &str, b: &str) -> Ordering {
    let parts = |s: &str| -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = Vec::new();
        for c in s.to_lowercase().chars() {
            match out.last_mut() {
                Some((digits, run)) if *digits == c.is_ascii_digit() => run.push(c),
                _ => out.push((c.is_ascii_digit(), c.to_string())),
            }
        }
        out
    };
    let (left, right) = (parts(a), parts(b));
    for (x, y) in left.iter().zip(&right) {
        let order = match (x.0, y.0) {
            (true, true) => {
                let (m, n) = (x.1.trim_start_matches('0'), y.1.trim_start_matches('0'));
                m.len().cmp(&n.len()).then_with(|| m.cmp(n))
            }
            _ => x.1.cmp(&y.1),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    left.len().cmp(&right.len()).then_with(|| a.cmp(b))
}

/// The folder and the pattern for the names in it that `text` gives.
fn split(text: &str) -> Result<(PathBuf, Option<String>), String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("`files` is empty: give a folder, or a folder and a pattern (`/Users/me/clips/*.mp4`)".into());
    }
    let path = Path::new(text);
    if !path.is_absolute() {
        return Err(format!("`files` needs a whole path, and \"{text}\" is not one (`/Users/me/clips/*.mp4`)"));
    }
    let last = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let folder = path.parent().unwrap_or(path);
    if folder.to_string_lossy().contains(WILD) {
        return Err(format!("\"{text}\": only the file name may be a pattern (`*`, `?`, `{{a,b}}`), not the folders before it"));
    }
    if last.contains(WILD) { Ok((folder.to_owned(), Some(last.to_owned()))) } else { Ok((path.to_owned(), None)) }
}

/// The files `text` names, whole paths, in the order of their names. A folder that is not there
/// is an error; a folder with no file that fits gives none.
pub fn list(text: &str) -> Result<Vec<String>, String> {
    let (folder, pattern) = split(text)?;
    // A path without a pattern that is a file: that file.
    if pattern.is_none() && folder.is_file() {
        return Ok(vec![folder.display().to_string()]);
    }
    let entries = std::fs::read_dir(&folder).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => format!("{}: there is no such folder", folder.display()),
        std::io::ErrorKind::NotADirectory => format!("{}: not a folder", folder.display()),
        _ => format!("{}: {e}", folder.display()),
    })?;
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .filter(|name| pattern.as_deref().is_none_or(|p| matches(p, name)))
        .collect();
    names.sort_by(|a, b| natural(a, b));
    Ok(names.into_iter().map(|name| folder.join(name).display().to_string()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_for_file_names() {
        assert!(matches("*.mp4", "My clip 1.mp4") && matches("*.mp4", "CLIP.MP4") && !matches("*.mp4", "clip.mp4.txt"));
        assert!(matches("*.{mp4, mov}", "a.MOV") && matches("*.{mp4,mov}", "a.mp4") && !matches("*.{mp4,mov}", "a.mkv"));
        assert!(matches("clip ?.mp4", "clip 1.mp4") && !matches("clip ?.mp4", "clip 10.mp4"));
        assert!(matches("short_*_{a,b}.*", "short_1_b.png") && matches("*", "anything at all"));
        // A brace that is not closed is a character.
        assert!(matches("a{b", "a{b") && !matches("a{b", "ab"));
        assert_eq!(alternatives("{a,b}{1,2}"), ["a1", "a2", "b1", "b2"]);
    }

    #[test]
    fn one_item_for_each_file_whatever_its_name() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("My clips");
        std::fs::create_dir_all(dir.join("inner")).unwrap();
        for name in ["My clip 10.mp4", "My clip 1.mp4", "my clip 2.MP4", "notes.txt", ".hidden.mp4", "inner/deep.mp4"] {
            std::fs::write(dir.join(name), "x").unwrap();
        }
        let names = |pattern: &str| -> Vec<String> {
            list(&format!("{}/{pattern}", dir.display())).unwrap().iter().map(|p| p.rsplit('/').next().unwrap().to_owned()).collect()
        };
        // One for each file, the space in its name kept, numbers in order, folders not opened.
        assert_eq!(names("*.mp4"), ["My clip 1.mp4", "my clip 2.MP4", "My clip 10.mp4"]);
        assert_eq!(names("*.{txt,mov}"), ["notes.txt"]);
        assert_eq!(names("*.mov"), Vec::<String>::new());
        // A folder: every file in it; a file: that file.
        let all = list(&dir.display().to_string()).unwrap();
        assert_eq!(all.len(), 4);
        assert!(all.iter().all(|p| p.starts_with(&dir.display().to_string())));
        assert_eq!(list(&dir.join("notes.txt").display().to_string()).unwrap(), [dir.join("notes.txt").display().to_string()]);
        // What cannot be listed says why.
        assert!(list(&tmp.path().join("gone/*.mp4").display().to_string()).unwrap_err().contains("there is no such folder"));
        assert!(list("clips/*.mp4").unwrap_err().contains("needs a whole path"));
        assert!(list(&format!("{}/*/x.mp4", tmp.path().display())).unwrap_err().contains("only the file name may be a pattern"));
        assert!(list("  ").unwrap_err().contains("is empty"));
    }
}
