//! Lists the built-in prompt templates (`templates/<category>/<NN>-<id>.md` in the repo) for
//! `craftcrew_core::templates`: `$OUT_DIR/templates.rs` holds every file, by its path, through
//! `include_str!`, so a new template needs no line of code.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() -> Result<(), String> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?;
    let root = Path::new(&manifest).join("../../templates");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    if root.is_dir() {
        collect(&root, &mut files)?;
    }
    files.sort();
    let mut out = String::from("/// The built-in templates: path under `templates/` → text.\npub const BUILTIN: &[(&str, &str)] = &[\n");
    for file in &files {
        let rel = file.strip_prefix(&root).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
        let abs = file.canonicalize().map_err(|e| format!("{}: {e}", file.display()))?;
        writeln!(out, "    ({rel:?}, include_str!({:?})),", abs.display().to_string()).map_err(|e| e.to_string())?;
    }
    out.push_str("];\n");
    let dest = Path::new(&std::env::var("OUT_DIR").map_err(|e| e.to_string())?).join("templates.rs");
    std::fs::write(&dest, out).map_err(|e| format!("{}: {e}", dest.display()))
}

/// Every `.md` file under `dir`, but `README.md`.
fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "md") && path.file_name().is_some_and(|n| n != "README.md") {
            out.push(path);
        }
    }
    Ok(())
}
