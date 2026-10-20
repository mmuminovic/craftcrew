//! Subscription only, never an API (docs/ARCHITECTURE.md › Hard rules, rule 2).
//!
//! - No package in the resolved dependency graph may have `anthropic`, `openai`, `gemini`, `genai`
//!   or `generativeai` in its name (Google's Gemini API clients: `google-generativeai`,
//!   `google-genai`, `gemini-rs`, …).
//! - No source file may mention the API hosts (see [`forbidden_hosts`]).
//! - Agent processes start only through `craftcrew_agents::spawn::spawn_agent_process`: no other
//!   file in `crates/agents/src` creates a `Command`, and no Rust file anywhere else creates one
//!   for the `claude`, `codex` or `agy` binary by name.
//!
//! The checks work on plain data (package names, file text) so they can be unit-tested;
//! `main.rs` feeds them `cargo metadata` and the workspace's files.

use std::path::Path;

use serde_json::Value;

/// Parts of a package name that mark an API client crate.
pub const FORBIDDEN_NAME_PARTS: &[&str] = &["anthropic", "openai", "gemini", "genai", "generativeai"];

/// Folders never scanned: build output, VCS data, tool state.
const SKIP_DIRS: &[&str] = &["target", ".git", ".stepnotch", ".claude", "node_modules"];

/// Extensions of the files that count as code or build configuration.
const CODE_EXTENSIONS: &[&str] = &["rs", "toml", "sh", "json", "yml", "yaml", "py", "js", "ts"];

/// The one file allowed to create the agent `Command`.
const SPAWN_FILE: &str = "crates/agents/src/spawn.rs";
const AGENTS_SRC: &str = "crates/agents/src/";
const AGENT_BINARIES: &[&str] = &["claude", "codex", "agy"];

/// The API hosts: Anthropic's, OpenAI's, the Gemini API's and Vertex AI's. Assembled from pieces
/// so this file does not trip its own check.
pub fn forbidden_hosts() -> [String; 4] {
    [
        ["api", "anthropic", "com"].join("."),
        ["api", "openai", "com"].join("."),
        ["generativelanguage", "googleapis", "com"].join("."),
        ["aiplatform", "googleapis", "com"].join("."),
    ]
}

/// `name version` of every package whose name contains a forbidden part (case-insensitive).
pub fn package_violations<'a>(packages: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<String> {
    let mut out: Vec<String> = packages
        .into_iter()
        .filter(|(name, _)| {
            let lower = name.to_ascii_lowercase();
            FORBIDDEN_NAME_PARTS.iter().any(|part| lower.contains(part))
        })
        .map(|(name, version)| format!("package {name} {version} is an API client (forbidden: {})", FORBIDDEN_NAME_PARTS.join(", ")))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `(name, version)` of every package in `cargo metadata --format-version 1`.
pub fn packages_from_metadata(meta: &Value) -> Result<Vec<(&str, &str)>, String> {
    let packages = meta.get("packages").and_then(Value::as_array).ok_or("cargo metadata: no `packages`")?;
    Ok(packages.iter().filter_map(|p| Some((p.get("name")?.as_str()?, p.get("version").and_then(Value::as_str).unwrap_or("?")))).collect())
}

/// Violations in one file; `rel_path` is relative to the workspace root, with `/`.
pub fn scan_source(rel_path: &str, text: &str) -> Vec<String> {
    let hosts = forbidden_hosts();
    let is_rust = rel_path.ends_with(".rs");
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let at = format!("{rel_path}:{}", i + 1);
        for host in &hosts {
            if line.contains(host.as_str()) {
                out.push(format!("{at}: mentions {host} (agents work only through the subscription, no API)"));
            }
        }
        if !is_rust || rel_path == SPAWN_FILE {
            continue;
        }
        for (pos, _) in line.match_indices("Command::new(") {
            let rest = line.get(pos..).unwrap_or_default();
            if rel_path.starts_with(AGENTS_SRC) {
                out.push(format!("{at}: agent processes start only through spawn_agent_process ({SPAWN_FILE})"));
            } else if AGENT_BINARIES.iter().any(|bin| rest.contains(&format!("\"{bin}\""))) {
                out.push(format!("{at}: claude/codex/agy start only through craftcrew_agents::spawn_agent_process"));
            }
        }
    }
    out
}

/// Every code file under `root` (see [`CODE_EXTENSIONS`], [`SKIP_DIRS`]), relative, with `/`.
pub fn code_files(root: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
            let path = entry.path();
            let file_type = entry.file_type().map_err(|e| format!("{}: {e}", path.display()))?;
            let name = entry.file_name();
            if file_type.is_dir() {
                if !SKIP_DIRS.iter().any(|s| name == *s) {
                    stack.push(path);
                }
            } else if file_type.is_file()
                && path.extension().and_then(|e| e.to_str()).is_some_and(|e| CODE_EXTENSIONS.contains(&e))
                && let Ok(rel) = path.strip_prefix(root)
            {
                let parts: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
                out.push(parts.join("/"));
            }
        }
    }
    out.sort_unstable();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_client_packages_are_found_by_name() {
        let found = package_violations([("serde", "1.0.0"), ("async-openai", "0.20.0"), ("Anthropic-SDK", "0.1.0"), ("misanthropic", "0.3.0")]);
        let google = package_violations([
            ("google-generativeai", "0.4.0"),
            ("google-genai", "0.1.0"),
            ("gemini-rs", "2.0.0"),
            ("google-cloud-auth", "0.17.0"),
        ]);
        assert_eq!(google.len(), 3, "{google:?}");
        assert_eq!(
            found,
            [
                "package Anthropic-SDK 0.1.0 is an API client (forbidden: anthropic, openai, gemini, genai, generativeai)",
                "package async-openai 0.20.0 is an API client (forbidden: anthropic, openai, gemini, genai, generativeai)",
                "package misanthropic 0.3.0 is an API client (forbidden: anthropic, openai, gemini, genai, generativeai)",
            ]
        );
        assert!(package_violations([("serde", "1"), ("rusqlite", "0.40")]).is_empty());
    }

    #[test]
    fn packages_come_from_metadata() {
        let meta = serde_json::json!({"packages": [{"name": "openai-rs", "version": "1.0.0"}, {"name": "log", "version": "0.4.0"}]});
        let packages = packages_from_metadata(&meta).unwrap();
        assert_eq!(packages, [("openai-rs", "1.0.0"), ("log", "0.4.0")]);
        assert_eq!(package_violations(packages).len(), 1);
        assert!(packages_from_metadata(&serde_json::json!({})).is_err());
    }

    #[test]
    fn api_hosts_are_found_in_any_code_file() {
        let [anthropic, openai, gemini, vertex] = forbidden_hosts();
        let rs = format!("fn main() {{\n    let url = \"https://{anthropic}/v1/messages\";\n}}\n");
        assert_eq!(
            scan_source("crates/core/src/x.rs", &rs),
            [format!("crates/core/src/x.rs:2: mentions {anthropic} (agents work only through the subscription, no API)")]
        );
        assert_eq!(scan_source("config/base.toml", &format!("url = \"{openai}\"")).len(), 1);
        assert!(scan_source("crates/core/src/x.rs", "let url = \"https://claude.ai\";").is_empty());
        assert_eq!(scan_source("crates/agents/src/gemini.rs", &format!("// https://{gemini}/v1beta/models")).len(), 1);
        assert_eq!(scan_source("scripts/x.sh", &format!("curl https://us-central1-{vertex}/v1")).len(), 1);
        assert!(scan_source("crates/agents/src/gemini.rs", "// https://antigravity.google/docs/cli/headless/").is_empty());
    }

    #[test]
    fn agents_start_only_through_spawn_agent_process() {
        let by_name = |bin: &str| format!("    let c = {}(\"{bin}\").arg(\"-p\");\n", "Command::new");
        for bin in AGENT_BINARIES {
            assert_eq!(scan_source("crates/daemon/src/run.rs", &by_name(bin)).len(), 1, "{bin}");
            assert_eq!(scan_source("crates/core/tests/run.rs", &by_name(bin)).len(), 1, "{bin} in a test");
        }
        assert!(scan_source("crates/craft/src/x.rs", &by_name("ps")).is_empty());
        assert!(scan_source(SPAWN_FILE, &by_name("claude")).is_empty());
        let any = format!("let c = {}(&bin);", "Command::new");
        assert!(scan_source(SPAWN_FILE, &any).is_empty());
        assert_eq!(scan_source("crates/agents/src/claude.rs", &any).len(), 1);
        assert!(scan_source("crates/agents/tests/x.rs", &any).is_empty());
    }

    #[test]
    fn the_walk_skips_build_output_and_non_code() {
        let dir = tempfile_dir();
        for (path, text) in [("crates/a/src/lib.rs", ""), ("target/debug/x.rs", ""), ("docs/A.md", ""), ("Cargo.toml", ""), (".git/x.toml", "")] {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        assert_eq!(code_files(&dir).unwrap(), ["Cargo.toml", "crates/a/src/lib.rs"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A fresh folder under the system temp dir (xtask has no `tempfile`).
    fn tempfile_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-no-api-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
