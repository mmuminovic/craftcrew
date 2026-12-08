//! The user's own skill libraries (`[skills] sources`, e.g. `~/.claude/skills` and
//! `~/.agents/skills`): found, described and, for the ones that are only text, given to a session
//! that chooses them or copied to `~/.craftcrew/skills`. The libraries are only read.
//!
//! A skill there is named `<source>:<name>` (`claude:promo-video`). CraftCrew's copy of one has
//! its own frontmatter, `name` and `description` only: `allowed-tools`, `hooks` and whatever else
//! the skill asked for are left out, so a skill stays what the permission modes take it for, a
//! text the agent reads.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use craftcrew_proto::skills::{FoundSkill, SkillFlag, SkillImported, SkillKind, SkillSource, SkillsFound};

use crate::skills::{MAX_FILE_BYTES, MAX_FILES, SKILL_FILE, Skill};

/// The first part of a built-in skill's full id (`builtin:promo-video`).
pub const BUILTIN: &str = "builtin";

/// What a text skill may hold, by extension.
const TEXT_EXTENSIONS: &[&str] = &["md", "json", "csv", "txt"];
/// Files without an extension that are text.
const TEXT_NAMES: &[&str] = &["LICENSE", "NOTICE", "COPYING"];
/// Folders that are never looked into: their presence alone says the skill runs programs.
const PROGRAM_FOLDERS: &[&str] = &["node_modules", "__pycache__", "venv", "target", "dist"];
/// A skill with more files than this is not walked further.
const MAX_WALKED: usize = 500;

/// One folder of skills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: String,
    pub dir: PathBuf,
}

/// `[skills] sources` as folders with their ids: `~/.claude/skills` is `claude`, `~/.agents/skills`
/// is `agents`, any other folder the name of the folder its `skills` is in (or its own), in
/// lowercase letters, digits and hyphens. Two of one name get `-2`, `-3`.
pub fn sources(configured: &[String], home: &Path) -> Vec<Source> {
    let mut out: Vec<Source> = Vec::new();
    for entry in configured.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let dir = crate::paths::expand_tilde(Path::new(entry), home);
        if out.iter().any(|s| s.dir == dir) {
            continue;
        }
        let base = source_id(&dir);
        let mut id = base.clone();
        let mut n = 2;
        while id == BUILTIN || out.iter().any(|s| s.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        out.push(Source { id, dir });
    }
    out
}

fn source_id(dir: &Path) -> String {
    let name = |p: &Path| p.file_name().and_then(|n| n.to_str()).map(str::to_owned);
    let own = name(dir).unwrap_or_default();
    let picked = if own == "skills" { dir.parent().and_then(name).unwrap_or(own) } else { own };
    let mut id = String::new();
    for c in picked.trim_start_matches('.').chars() {
        match c {
            'a'..='z' | '0'..='9' => id.push(c),
            'A'..='Z' => id.push(c.to_ascii_lowercase()),
            _ if !id.ends_with('-') && !id.is_empty() => id.push('-'),
            _ => {}
        }
    }
    let id = id.trim_end_matches('-').to_owned();
    if id.is_empty() { "library".to_owned() } else { id }
}

/// `claude:promo-video` → (`claude`, `promo-video`); a plain name has no source.
pub fn split_id(id: &str) -> Option<(&str, &str)> {
    id.split_once(':').filter(|(source, name)| !source.is_empty() && !name.is_empty())
}

/// The folder CraftCrew's copy of `<source>:<name>` gets: its name, or `<source>-<name>` when a
/// built-in skill or one of the user's CraftCrew skills (`taken`) has that name, so both stay.
pub fn installed_as(source: &str, name: &str, taken: &BTreeSet<String>) -> String {
    if taken.contains(name) { format!("{source}-{name}") } else { name.to_owned() }
}

/// What a skill's folder holds, as far as it can be told without running anything.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Scan {
    description: String,
    license: Option<String>,
    files: usize,
    kind: SkillKind,
    reason: Option<String>,
    flags: Vec<SkillFlag>,
    keys: Vec<String>,
    left_out: Vec<String>,
}

/// What a folder's files looked like when it was scanned: their number, their sizes together and
/// the newest change.
type Stamp = (usize, u64, Option<SystemTime>);

/// The scans of this process, by the skill's real folder: a library of hundreds of skills is read
/// once, and a skill again only when one of its files changed.
static SCANS: Mutex<Option<HashMap<PathBuf, (Stamp, Scan)>>> = Mutex::new(None);

/// One file of a walked skill.
struct Entry {
    rel: String,
    path: PathBuf,
    size: u64,
    text: bool,
}

struct Walk {
    entries: Vec<Entry>,
    /// Why the folder cannot be a text skill, apart from its files' kinds.
    problem: Option<String>,
    newest: Option<SystemTime>,
}

fn is_text_name(path: &Path) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => TEXT_EXTENSIONS.iter().any(|t| ext.eq_ignore_ascii_case(t)),
        None => path.file_name().and_then(|n| n.to_str()).is_some_and(|n| TEXT_NAMES.contains(&n)),
    }
}

fn hidden(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()).is_none_or(|n| n.starts_with('.'))
}

/// Every file under `dir` by name, size and time, nothing read. A link is followed when it stays
/// in the skill's folder (`real`), once.
fn walk(shown: &Path, real: &Path, dir: &Path, linked: bool, out: &mut Walk) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| !hidden(p)).collect();
    paths.sort();
    for path in paths {
        if out.entries.len() >= MAX_WALKED {
            out.problem.get_or_insert_with(|| format!("more than {MAX_WALKED} files"));
            return;
        }
        let rel = path.strip_prefix(shown).ok().and_then(Path::to_str).map(|r| r.replace('\\', "/")).unwrap_or_default();
        let link = path.is_symlink();
        if link {
            let Ok(target) = path.canonicalize() else {
                out.problem.get_or_insert_with(|| format!("the link {rel} leads nowhere"));
                continue;
            };
            if !target.starts_with(real) {
                out.problem.get_or_insert_with(|| format!("the link {rel} leaves the skill's folder"));
                continue;
            }
            if linked {
                continue;
            }
        }
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        if meta.is_dir() {
            if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| PROGRAM_FOLDERS.contains(&n)) {
                out.entries.push(Entry { rel: format!("{rel}/"), path, size: 0, text: false });
                continue;
            }
            walk(shown, real, &path, linked || link, out);
        } else if meta.is_file() {
            if let Ok(time) = meta.modified() {
                out.newest = Some(out.newest.map_or(time, |n| n.max(time)));
            }
            let text = is_text_name(&path);
            out.entries.push(Entry { rel, path, size: meta.len(), text });
        }
    }
}

/// The frontmatter of a `SKILL.md` as lines, and the text after it.
fn split_frontmatter(text: &str) -> Option<(Vec<&str>, &str)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n"))?;
    let mut lines = Vec::new();
    let mut at = 0;
    for line in rest.split_inclusive('\n') {
        at += line.len();
        if line.trim_end() == "---" {
            return Some((lines, rest.get(at..).unwrap_or_default()));
        }
        lines.push(line.trim_end_matches(['\n', '\r']));
    }
    None
}

/// Names like `ELEVENLABS_API_KEY`, `FIGMA_TOKEN`: capitals, digits and underscores ending in what
/// a secret is called.
fn key_names(text: &str, out: &mut Vec<String>) {
    const ENDINGS: &[&str] = &["_API_KEY", "_APIKEY", "_KEY", "_TOKEN", "_SECRET"];
    for word in text.split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')) {
        let named =
            word.len() > 5 && word.starts_with(|c: char| c.is_ascii_uppercase()) && ENDINGS.iter().any(|e| word.ends_with(e) && word.len() > e.len());
        if named && !out.iter().any(|k| k == word) {
            out.push(word.to_owned());
        }
    }
}

/// Words that tell an agent to sign in somewhere, and words that tell it to send usage data.
const SIGN_IN: &[&str] =
    &["sign in to", "sign-in to", "log in to", "login to", "auth login", "authenticate with", "oauth", "create an account", "sign up for"];
const TELEMETRY: &[&str] = &["telemetry", "usage beacon", "usage tracking", "anonymous usage", "analytics event", "events --skill"];

fn scan(dir: &Path, real: &Path) -> Result<Scan, String> {
    let mut walked = Walk { entries: Vec::new(), problem: None, newest: None };
    walk(dir, real, dir, false, &mut walked);
    let stamp: Stamp = (walked.entries.len(), walked.entries.iter().map(|e| e.size).sum(), walked.newest);
    if let Ok(scans) = SCANS.lock()
        && let Some((seen, scan)) = scans.as_ref().and_then(|s| s.get(real))
        && *seen == stamp
    {
        return Ok(scan.clone());
    }
    let text = std::fs::read_to_string(dir.join(SKILL_FILE)).map_err(|e| format!("{SKILL_FILE}: {e}"))?;
    let (_, description) = crate::skills::parse_frontmatter(&text)?;
    let keys_of_frontmatter = split_frontmatter(&text).map(|(lines, _)| crate::skills::top_level_keys(&lines)).unwrap_or_default();
    let value = |key: &str| keys_of_frontmatter.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    let left_out: Vec<String> = keys_of_frontmatter.iter().map(|(k, _)| k.clone()).filter(|k| k != "name" && k != "description").collect();

    // Why it is not text only: what it asks for first, then what it holds.
    let others: Vec<&str> = walked.entries.iter().filter(|e| !e.text).map(|e| e.rel.as_str()).collect();
    let texts: Vec<&Entry> = walked.entries.iter().filter(|e| e.text).collect();
    let asks_for_shell = value("allowed-tools").is_some_and(|tools| tools.split(|c: char| !c.is_ascii_alphanumeric()).any(|t| t == "Bash"));
    let mut reason = if asks_for_shell {
        Some("its frontmatter asks for Bash (allowed-tools)".to_owned())
    } else if !others.is_empty() {
        let shown: Vec<&str> = others.iter().take(3).copied().collect();
        let more = others.len().saturating_sub(shown.len());
        Some(format!("it has files that are not text: {}{}", shown.join(", "), if more > 0 { format!(" and {more} more") } else { String::new() }))
    } else if let Some(problem) = &walked.problem {
        Some(problem.clone())
    } else if texts.len() > MAX_FILES {
        Some(format!("it has more than {MAX_FILES} files"))
    } else {
        texts.iter().find(|e| e.size > MAX_FILE_BYTES).map(|e| format!("{} is larger than {} KiB", e.rel, MAX_FILE_BYTES / 1024))
    };

    // What its text says: read, never run.
    let (mut keys, mut sign_in, mut telemetry) = (Vec::new(), false, false);
    let mut license = value("license").map(str::to_owned).filter(|l| !l.is_empty());
    for entry in texts.iter().filter(|e| e.size <= MAX_FILE_BYTES).take(MAX_FILES) {
        let Ok(body) = std::fs::read_to_string(&entry.path) else {
            reason.get_or_insert_with(|| format!("{} is not text", entry.rel));
            continue;
        };
        key_names(&body, &mut keys);
        let lower = body.to_lowercase();
        sign_in |= SIGN_IN.iter().any(|w| lower.contains(w));
        telemetry |= TELEMETRY.iter().any(|w| lower.contains(w));
        let name = entry.rel.to_ascii_uppercase();
        if license.is_none() && !entry.rel.contains('/') && (name.starts_with("LICENSE") || name.starts_with("COPYING")) {
            license = body.lines().map(str::trim).find(|l| !l.is_empty()).map(|l| l.chars().take(80).collect());
        }
    }
    keys.truncate(8);
    let mut flags = Vec::new();
    if !keys.is_empty() {
        flags.push(SkillFlag::ApiKey);
    }
    if sign_in {
        flags.push(SkillFlag::SignIn);
    }
    if telemetry {
        flags.push(SkillFlag::Telemetry);
    }
    let kind = if reason.is_some() { SkillKind::NeedsPrograms } else { SkillKind::Text };
    let scan = Scan { description, license, files: walked.entries.len(), kind, reason, flags, keys, left_out };
    if let Ok(mut scans) = SCANS.lock() {
        scans.get_or_insert_with(HashMap::new).insert(real.to_owned(), (stamp, scan.clone()));
    }
    Ok(scan)
}

/// Every skill of `sources`, each once: a folder that is a link to a skill of an earlier source is
/// listed there, with its second id in `also`. `taken`: the names of the built-in skills and of
/// the user's CraftCrew skills. Nothing is changed and nothing is run.
pub fn discover(sources: &[Source], taken: &BTreeSet<String>) -> SkillsFound {
    let mut found = SkillsFound::default();
    let mut seen: HashMap<PathBuf, usize> = HashMap::new();
    for source in sources {
        let mut count = 0;
        let entries = std::fs::read_dir(&source.dir);
        let exists = entries.is_ok();
        let mut dirs: Vec<PathBuf> = entries.into_iter().flatten().filter_map(Result::ok).map(|e| e.path()).filter(|p| !hidden(p)).collect();
        dirs.sort();
        for dir in dirs {
            let Some(name) = dir.file_name().and_then(|n| n.to_str()) else { continue };
            if !dir.is_dir() {
                if dir.is_symlink() {
                    found.problems.push(format!("{}: the link leads nowhere", dir.display()));
                }
                continue;
            }
            if !dir.join(SKILL_FILE).is_file() {
                continue;
            }
            let id = format!("{}:{name}", source.id);
            if let Err(e) = crate::skills::check_name(name) {
                found.problems.push(format!("{}: {e}", dir.display()));
                continue;
            }
            let Ok(real) = dir.canonicalize() else { continue };
            if let Some(first) = seen.get(&real) {
                if let Some(skill) = found.skills.get_mut(*first) {
                    skill.also.push(id);
                }
                continue;
            }
            match scan(&dir, &real) {
                Ok(scan) => {
                    seen.insert(real, found.skills.len());
                    count += 1;
                    found.skills.push(FoundSkill {
                        id,
                        name: name.to_owned(),
                        description: scan.description,
                        source: source.id.clone(),
                        path: dir.display().to_string(),
                        license: scan.license,
                        files: scan.files,
                        kind: scan.kind,
                        reason: scan.reason,
                        flags: scan.flags,
                        keys: scan.keys,
                        left_out: scan.left_out,
                        installed_as: installed_as(&source.id, name, taken),
                        also: Vec::new(),
                    });
                }
                Err(e) => found.problems.push(format!("{}: {e}", dir.display())),
            }
        }
        found.sources.push(SkillSource { id: source.id.clone(), path: source.dir.display().to_string(), found: exists, skills: count });
    }
    found
}

/// The folder of `<source>:<name>`, when it is a skill.
fn folder(sources: &[Source], id: &str) -> Result<(String, String, PathBuf), String> {
    let (source, name) = split_id(id).ok_or_else(|| format!("no skill \"{id}\""))?;
    let Some(found) = sources.iter().find(|s| s.id == source) else {
        let known: Vec<&str> = sources.iter().map(|s| s.id.as_str()).collect();
        let hint = if known.is_empty() {
            "no skill libraries are turned on: `craftcrew config set skills.sources ~/.claude/skills,~/.agents/skills`".to_owned()
        } else {
            format!("the libraries are: {}", known.join(", "))
        };
        return Err(format!("no skill \"{id}\" ({hint})"));
    };
    crate::skills::check_name(name).map_err(|_| format!("no skill \"{id}\""))?;
    let dir = found.dir.join(name);
    if !dir.join(SKILL_FILE).is_file() {
        return Err(format!("no skill \"{id}\" (no {} in {})", SKILL_FILE, dir.display()));
    }
    Ok((source.to_owned(), name.to_owned(), dir))
}

/// Whether a session may choose `<source>:<name>`: it is there and it is only text.
pub fn check(sources: &[Source], id: &str) -> Result<(), String> {
    let (_, _, dir) = folder(sources, id)?;
    let real = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
    let scan = scan(&dir, &real).map_err(|e| format!("skill \"{id}\": {e}"))?;
    match scan.kind {
        SkillKind::Text => Ok(()),
        SkillKind::NeedsPrograms => {
            Err(format!("skill \"{id}\" needs programs ({}): agents are given only skills that are text", scan.reason.unwrap_or_default()))
        }
    }
}

/// `SKILL.md` with CraftCrew's own frontmatter: the name and the description, nothing else.
fn own_frontmatter(name: &str, description: &str, original: &str) -> String {
    let body = split_frontmatter(original).map_or(original, |(_, body)| body);
    // A JSON string is a YAML double-quoted one: whatever the description holds, it stays text.
    let quoted = serde_json::to_string(description).unwrap_or_else(|_| "\"\"".to_owned());
    format!("---\nname: {name}\ndescription: {quoted}\n---\n{body}")
}

/// `<source>:<name>` as a skill to copy, named `as_name` (else [`installed_as`]): its text files,
/// `SKILL.md` with CraftCrew's frontmatter. With what was left out of it and what its text names.
pub fn load(sources: &[Source], id: &str, as_name: Option<&str>, taken: &BTreeSet<String>) -> Result<(Skill, SkillImported), String> {
    check(sources, id)?;
    let (source, name, dir) = folder(sources, id)?;
    let real = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
    let scan = scan(&dir, &real).map_err(|e| format!("skill \"{id}\": {e}"))?;
    let installed = match as_name {
        Some(n) => {
            crate::skills::check_name(n)?;
            n.to_owned()
        }
        None => installed_as(&source, &name, taken),
    };
    let mut files = crate::skills::read_folder(&dir).map_err(|e| format!("skill \"{id}\": {e}"))?;
    for (path, text) in &mut files {
        if path == SKILL_FILE {
            *text = own_frontmatter(&installed, &scan.description, text);
        }
    }
    let imported = SkillImported { name: installed.clone(), path: dir.display().to_string(), left_out: scan.left_out, flags: scan.flags };
    Ok((Skill { name: installed, description: scan.description, builtin: false, files }, imported))
}

/// Copy the text skill `<source>:<name>` to `<own_dir>/<name>/` (`~/.craftcrew/skills`), where it
/// is the user's own from then on. A name a built-in skill or one of theirs has is refused: the
/// user gives another (`as_name`), so nothing is replaced without a word.
pub fn import(sources: &[Source], id: &str, as_name: Option<&str>, own_dir: &Path, taken: &BTreeSet<String>) -> Result<SkillImported, String> {
    let (_, name, _) = folder(sources, id)?;
    let wanted = as_name.unwrap_or(&name);
    if taken.contains(wanted) || own_dir.join(wanted).exists() {
        return Err(format!(
            "there is a skill named \"{wanted}\" already; give this one another name (`craftcrew skills import {id} --as my-{name}`)"
        ));
    }
    let (skill, mut imported) = load(sources, id, Some(wanted), taken)?;
    // Put together beside its place and moved in whole.
    let staging = own_dir.join(format!(".importing-{}", skill.name));
    let write = || -> std::io::Result<()> {
        let _ = std::fs::remove_dir_all(&staging);
        for (path, text) in &skill.files {
            let Some(rel) = crate::skills::safe_relative(path) else { continue };
            let file = staging.join(rel);
            if let Some(parent) = file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(file, text)?;
        }
        std::fs::rename(&staging, own_dir.join(&skill.name))
    };
    write().map_err(|e| {
        let _ = std::fs::remove_dir_all(&staging);
        format!("{}: {e}", own_dir.join(&skill.name).display())
    })?;
    imported.path = own_dir.join(&skill.name).display().to_string();
    Ok(imported)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn skill_md(name: &str, extra: &str) -> String {
        format!("---\nname: {name}\ndescription: Does {name} things. Use it for {name}.\n{extra}---\n# {name}\n\nSteps.\n")
    }

    fn taken() -> BTreeSet<String> {
        ["ad-creative", "promo-video"].iter().map(|s| (*s).to_owned()).collect()
    }

    /// A home with both libraries: text skills, one with scripts, one that asks for Bash, one that
    /// names a key, and a pair that is one folder linked from the other library.
    fn home() -> (tempfile::TempDir, Vec<Source>) {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().canonicalize().unwrap();
        let claude = home.join(".claude/skills");
        let agents = home.join(".agents/skills");
        write(
            &claude,
            "poster-rules/SKILL.md",
            &skill_md("poster-rules", "allowed-tools: Read, Write\nhooks:\n  PreToolUse:\n    - command: ./x.sh\nlicense: MIT\n"),
        );
        write(&claude, "poster-rules/reference.md", "Use the grid.\n");
        write(&claude, "render-kit/SKILL.md", &skill_md("render-kit", ""));
        write(&claude, "render-kit/scripts/render.py", "print('x')\n");
        write(&claude, "shell-kit/SKILL.md", &skill_md("shell-kit", "allowed-tools: Bash(git:*), Read\n"));
        write(
            &claude,
            "voice-kit/SKILL.md",
            &(skill_md("voice-kit", "") + "Set ELEVENLABS_API_KEY, then sign in to the service. It sends telemetry.\n"),
        );
        write(&claude, "ad-creative/SKILL.md", &skill_md("ad-creative", ""));
        write(&claude, "not-a-skill/readme.md", "x");
        write(&agents, "shared/SKILL.md", &skill_md("shared", ""));
        write(&agents, "shared/LICENSE", "Apache License 2.0\n\nText.\n");
        write(&agents, "only-agents/SKILL.md", &skill_md("only-agents", ""));
        #[cfg(unix)]
        std::os::unix::fs::symlink(agents.join("shared"), claude.join("shared")).unwrap();
        let sources = sources(&["~/.claude/skills".to_owned(), "~/.agents/skills".to_owned(), "~/.claude/skills".to_owned()], &home);
        (tmp, sources)
    }

    #[test]
    fn sources_are_named_after_their_folder() {
        let home = Path::new("/Users/x");
        let list =
            sources(&["~/.claude/skills".into(), " ~/.agents/skills ".into(), "/opt/My Skills".into(), "/a/.claude/skills".into(), "".into()], home);
        let ids: Vec<&str> = list.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["claude", "agents", "my-skills", "claude-2"]);
        assert_eq!(list[0].dir, Path::new("/Users/x/.claude/skills"));
        assert_eq!(sources(&["/x/builtin/skills".into()], home)[0].id, "builtin-2");
        assert_eq!(split_id("claude:x"), Some(("claude", "x")));
        assert_eq!(split_id("promo-video"), None);
        assert_eq!(split_id(":x"), None);
    }

    /// Acceptance: with both sources every skill is listed once, a linked pair once.
    #[cfg(unix)]
    #[test]
    fn every_skill_is_found_once() {
        let (_tmp, sources) = home();
        assert_eq!(sources.len(), 2, "a source named twice is one");
        let found = discover(&sources, &taken());
        let ids: Vec<&str> = found.skills.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "claude:ad-creative",
                "claude:poster-rules",
                "claude:render-kit",
                "claude:shared",
                "claude:shell-kit",
                "claude:voice-kit",
                "agents:only-agents"
            ]
        );
        let shared = &found.skills[3];
        assert_eq!(shared.also, ["agents:shared"]);
        assert_eq!(shared.license.as_deref(), Some("Apache License 2.0"));
        assert_eq!((found.sources[0].skills, found.sources[1].skills), (6, 1));
        assert!(found.sources.iter().all(|s| s.found));
        assert!(found.problems.is_empty(), "{:?}", found.problems);
        // A source that is not there is named, and nothing fails.
        let gone = [Source { id: "gone".into(), dir: PathBuf::from("/no/such/folder") }];
        let none = discover(&gone, &taken());
        assert!(none.skills.is_empty() && !none.sources[0].found);
    }

    /// Acceptance: a skill with scripts is listed as one that needs programs, with why; one that
    /// names `ELEVENLABS_API_KEY` is flagged.
    #[cfg(unix)]
    #[test]
    fn a_skill_says_what_it_is_made_of() {
        let (_tmp, sources) = home();
        let found = discover(&sources, &taken());
        let get = |id: &str| found.skills.iter().find(|s| s.id == id).unwrap();

        let text = get("claude:poster-rules");
        assert_eq!((text.kind, text.files, text.reason.as_deref()), (SkillKind::Text, 2, None));
        assert_eq!(text.left_out, ["allowed-tools", "hooks", "license"]);
        assert_eq!(text.license.as_deref(), Some("MIT"));
        assert_eq!(text.installed_as, "poster-rules");
        assert!(text.flags.is_empty());

        let scripts = get("claude:render-kit");
        assert_eq!(scripts.kind, SkillKind::NeedsPrograms);
        assert_eq!(scripts.reason.as_deref(), Some("it has files that are not text: scripts/render.py"));
        let shell = get("claude:shell-kit");
        assert_eq!((shell.kind, shell.reason.as_deref()), (SkillKind::NeedsPrograms, Some("its frontmatter asks for Bash (allowed-tools)")));

        let voice = get("claude:voice-kit");
        assert_eq!(voice.kind, SkillKind::Text);
        assert_eq!(voice.flags, [SkillFlag::ApiKey, SkillFlag::SignIn, SkillFlag::Telemetry]);
        assert_eq!(voice.keys, ["ELEVENLABS_API_KEY"]);
        // Named like a built-in: its copy gets the source in its name, so both are kept.
        assert_eq!(get("claude:ad-creative").installed_as, "claude-ad-creative");
    }

    /// Acceptance: the copy has no `allowed-tools` and no `hooks`; the source stays as it is.
    #[cfg(unix)]
    #[test]
    fn a_copy_has_only_craftcrews_frontmatter() {
        let (tmp, sources) = home();
        let before = std::fs::read_to_string(tmp.path().join(".claude/skills/poster-rules/SKILL.md")).unwrap();
        let (skill, imported) = load(&sources, "claude:poster-rules", None, &taken()).unwrap();
        assert_eq!((skill.name.as_str(), skill.builtin), ("poster-rules", false));
        let text = &skill.files.iter().find(|(p, _)| p == "SKILL.md").unwrap().1;
        assert_eq!(
            text,
            "---\nname: poster-rules\ndescription: \"Does poster-rules things. Use it for poster-rules.\"\n---\n# poster-rules\n\nSteps.\n"
        );
        assert!(!text.contains("allowed-tools") && !text.contains("hooks") && !text.contains("x.sh"));
        assert_eq!(crate::skills::parse_frontmatter(text).unwrap().0, "poster-rules");
        assert!(skill.files.iter().any(|(p, t)| p == "reference.md" && t == "Use the grid.\n"));
        assert_eq!(imported.left_out, ["allowed-tools", "hooks", "license"]);
        assert_eq!(std::fs::read_to_string(tmp.path().join(".claude/skills/poster-rules/SKILL.md")).unwrap(), before);

        // The clash: named after its source, in the folder and in the frontmatter.
        let (clash, _) = load(&sources, "claude:ad-creative", None, &taken()).unwrap();
        assert_eq!(clash.name, "claude-ad-creative");
        assert!(clash.files[0].1.starts_with("---\nname: claude-ad-creative\n"));
        // The second id of a linked pair is the same skill.
        assert_eq!(load(&sources, "agents:shared", None, &taken()).unwrap().0.name, "shared");

        // What cannot be given says why.
        let e = load(&sources, "claude:render-kit", None, &taken()).unwrap_err();
        assert_eq!(
            e,
            "skill \"claude:render-kit\" needs programs (it has files that are not text: scripts/render.py): agents are given only skills that are text"
        );
        assert!(load(&sources, "claude:no-such", None, &taken()).unwrap_err().starts_with("no skill \"claude:no-such\""));
        assert_eq!(load(&sources, "codex:x", None, &taken()).unwrap_err(), "no skill \"codex:x\" (the libraries are: claude, agents)");
        assert!(load(&[], "claude:x", None, &taken()).unwrap_err().contains("skills.sources"));
        assert!(load(&sources, "claude:../agents", None, &taken()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn an_import_is_a_copy_in_the_users_folder() {
        let (tmp, sources) = home();
        let own = tmp.path().join("craftcrew/skills");
        std::fs::create_dir_all(&own).unwrap();
        let imported = import(&sources, "claude:poster-rules", None, &own, &taken()).unwrap();
        assert_eq!(imported.name, "poster-rules");
        assert!(own.join("poster-rules/reference.md").is_file());
        // It loads as the user's own skill.
        let (all, problems) = crate::skills::load(&own);
        assert!(problems.is_empty(), "{problems:?}");
        assert!(all.iter().any(|s| s.name == "poster-rules" && !s.builtin));
        // Twice, or under a built-in's name: refused, with the way out.
        let again = import(&sources, "claude:poster-rules", None, &own, &taken()).unwrap_err();
        assert!(again.contains("--as my-poster-rules"), "{again}");
        assert!(import(&sources, "claude:ad-creative", None, &own, &taken()).is_err());
        assert_eq!(import(&sources, "claude:ad-creative", Some("my-ads"), &own, &taken()).unwrap().name, "my-ads");
        assert!(std::fs::read_to_string(own.join("my-ads/SKILL.md")).unwrap().starts_with("---\nname: my-ads\n"));
        assert!(import(&sources, "claude:render-kit", None, &own, &taken()).is_err());
        assert!(!own.join("render-kit").exists() && !own.join(".importing-render-kit").exists());
    }

    /// A skill is read again only when one of its files changed.
    #[cfg(unix)]
    #[test]
    fn a_changed_skill_is_scanned_again() {
        let (tmp, sources) = home();
        let first = discover(&sources, &taken());
        assert_eq!(first.skills.iter().find(|s| s.id == "agents:only-agents").unwrap().kind, SkillKind::Text);
        write(&tmp.path().join(".agents/skills"), "only-agents/run.sh", "echo x\n");
        let second = discover(&sources, &taken());
        assert_eq!(second.skills.iter().find(|s| s.id == "agents:only-agents").unwrap().kind, SkillKind::NeedsPrograms);
    }

    #[test]
    fn key_names_are_found_in_text() {
        let mut keys = Vec::new();
        key_names("export FAL_KEY=… and `GEMINI_API_KEY`, FIGMA_TOKEN; not KEY, _KEY, A_KEY or lower_key.", &mut keys);
        assert_eq!(keys, ["FAL_KEY", "GEMINI_API_KEY", "FIGMA_TOKEN"]);
    }
}
