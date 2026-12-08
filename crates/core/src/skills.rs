//! Skills: how-tos agents get in their working folder, as Claude Code skills
//! (`skills/README.md`).
//!
//! - The built-in ones are in the binary ([`BUILTIN`], from `skills/` in the repo); the user's own
//!   are read from `~/.craftcrew/skills/<name>/` ([`load`]), and one named like a built-in
//!   replaces it.
//! - Before an agent starts, the chosen ones are copied into the folder it works in, where it finds
//!   them by itself ([`install_in`]): `.claude/skills/<name>/` for Claude Code ([`SKILLS_DIR`]),
//!   `.agents/skills/<name>/` for Codex and Gemini (`agy`) ([`AGENTS_SKILLS_DIR`]). Each copy carries
//!   [`MARKER`]: CraftCrew refreshes and removes only its own copies, never a skill the user put
//!   there, and never takes a copy away from under an agent that is reading it.
//! - Codex lists the folder's skills itself, so its instructions only say where they are
//!   ([`pointer_text_in`]); Gemini is also told of each, with the path of its `SKILL.md`
//!   ([`index_text_in`]).

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

/// Where the skills go in a working folder.
pub const SKILLS_DIR: &str = ".claude/skills";

/// Where `agy` (`https://antigravity.google/docs/skills/`) and Codex look for a folder's skills.
pub const AGENTS_SKILLS_DIR: &str = ".agents/skills";

/// In every skill folder CraftCrew wrote: its own, so it may replace or remove it.
pub const MARKER: &str = ".craftcrew-managed";

/// The file that makes a folder a skill.
pub const SKILL_FILE: &str = "SKILL.md";

/// Longest name and description Claude Code accepts in the frontmatter.
pub const MAX_NAME: usize = 64;
pub const MAX_DESCRIPTION: usize = 1024;

/// Limits for the user's own skills: files per skill and bytes per file.
const MAX_FILES: usize = 64;
const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// The built-in skills: name and files (path in the skill's folder → text).
pub const BUILTIN: &[(&str, &[(&str, &str)])] = &[
    (
        "craftcrew-basics",
        &[
            ("SKILL.md", include_str!("../../../skills/craftcrew-basics/SKILL.md")),
            ("reference.md", include_str!("../../../skills/craftcrew-basics/reference.md")),
        ],
    ),
    (
        "brand-kit",
        &[("SKILL.md", include_str!("../../../skills/brand-kit/SKILL.md")), ("reference.md", include_str!("../../../skills/brand-kit/reference.md"))],
    ),
    (
        "marketing-strategy",
        &[
            ("SKILL.md", include_str!("../../../skills/marketing-strategy/SKILL.md")),
            ("positioning.md", include_str!("../../../skills/marketing-strategy/positioning.md")),
            ("diagnosis.md", include_str!("../../../skills/marketing-strategy/diagnosis.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "campaign-plan",
        &[
            ("SKILL.md", include_str!("../../../skills/campaign-plan/SKILL.md")),
            ("organic.md", include_str!("../../../skills/campaign-plan/organic.md")),
            ("paid-media.md", include_str!("../../../skills/campaign-plan/paid-media.md")),
            ("creators.md", include_str!("../../../skills/campaign-plan/creators.md")),
            ("email-pages.md", include_str!("../../../skills/campaign-plan/email-pages.md")),
            ("measurement.md", include_str!("../../../skills/campaign-plan/measurement.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "social-formats",
        &[
            ("SKILL.md", include_str!("../../../skills/social-formats/SKILL.md")),
            ("reference.md", include_str!("../../../skills/social-formats/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "creative-review",
        &[
            ("SKILL.md", include_str!("../../../skills/creative-review/SKILL.md")),
            ("reference.md", include_str!("../../../skills/creative-review/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "promo-video",
        &[
            ("SKILL.md", include_str!("../../../skills/promo-video/SKILL.md")),
            ("hooks.md", include_str!("../../../skills/promo-video/hooks.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "voice-over",
        &[
            ("SKILL.md", include_str!("../../../skills/voice-over/SKILL.md")),
            ("directing.md", include_str!("../../../skills/voice-over/directing.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "app-store-assets",
        &[
            ("SKILL.md", include_str!("../../../skills/app-store-assets/SKILL.md")),
            ("reference.md", include_str!("../../../skills/app-store-assets/reference.md")),
        ],
    ),
    (
        "ad-creative",
        &[
            ("SKILL.md", include_str!("../../../skills/ad-creative/SKILL.md")),
            ("templates.md", include_str!("../../../skills/ad-creative/templates.md")),
            ("copy.md", include_str!("../../../skills/ad-creative/copy.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "graphic-design",
        &[
            ("SKILL.md", include_str!("../../../skills/graphic-design/SKILL.md")),
            ("reference.md", include_str!("../../../skills/graphic-design/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "carousel",
        &[
            ("SKILL.md", include_str!("../../../skills/carousel/SKILL.md")),
            ("frameworks.md", include_str!("../../../skills/carousel/frameworks.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    ("ad-variants", &[("SKILL.md", include_str!("../../../skills/ad-variants/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))]),
    (
        "product-photo",
        &[
            ("SKILL.md", include_str!("../../../skills/product-photo/SKILL.md")),
            ("reference.md", include_str!("../../../skills/product-photo/reference.md")),
        ],
    ),
    ("campaign-pack", &[("SKILL.md", include_str!("../../../skills/campaign-pack/SKILL.md"))]),
    (
        "ui-design-system",
        &[
            ("SKILL.md", include_str!("../../../skills/ui-design-system/SKILL.md")),
            ("reference.md", include_str!("../../../skills/ui-design-system/reference.md")),
        ],
    ),
    (
        "ui-screens",
        &[
            ("SKILL.md", include_str!("../../../skills/ui-screens/SKILL.md")),
            ("website.md", include_str!("../../../skills/ui-screens/website.md")),
            ("web-app.md", include_str!("../../../skills/ui-screens/web-app.md")),
            ("desktop-app.md", include_str!("../../../skills/ui-screens/desktop-app.md")),
            ("mobile-app.md", include_str!("../../../skills/ui-screens/mobile-app.md")),
            ("ecommerce.md", include_str!("../../../skills/ui-screens/ecommerce.md")),
            ("productivity.md", include_str!("../../../skills/ui-screens/productivity.md")),
        ],
    ),
    (
        "ux-review",
        &[("SKILL.md", include_str!("../../../skills/ux-review/SKILL.md")), ("reference.md", include_str!("../../../skills/ux-review/reference.md"))],
    ),
    (
        "typography",
        &[
            ("SKILL.md", include_str!("../../../skills/typography/SKILL.md")),
            ("reference.md", include_str!("../../../skills/typography/reference.md")),
        ],
    ),
    (
        "music-for-video",
        &[
            ("SKILL.md", include_str!("../../../skills/music-for-video/SKILL.md")),
            ("reference.md", include_str!("../../../skills/music-for-video/reference.md")),
        ],
    ),
    (
        "pitch-deck",
        &[
            ("SKILL.md", include_str!("../../../skills/pitch-deck/SKILL.md")),
            ("reference.md", include_str!("../../../skills/pitch-deck/reference.md")),
        ],
    ),
    (
        "business-documents",
        &[
            ("SKILL.md", include_str!("../../../skills/business-documents/SKILL.md")),
            ("reference.md", include_str!("../../../skills/business-documents/reference.md")),
        ],
    ),
    (
        "data-report",
        &[
            ("SKILL.md", include_str!("../../../skills/data-report/SKILL.md")),
            ("reference.md", include_str!("../../../skills/data-report/reference.md")),
        ],
    ),
    (
        "pdf-delivery",
        &[
            ("SKILL.md", include_str!("../../../skills/pdf-delivery/SKILL.md")),
            ("reference.md", include_str!("../../../skills/pdf-delivery/reference.md")),
        ],
    ),
    (
        "product-3d",
        &[
            ("SKILL.md", include_str!("../../../skills/product-3d/SKILL.md")),
            ("reference.md", include_str!("../../../skills/product-3d/reference.md")),
        ],
    ),
    (
        "technical-drawing",
        &[
            ("SKILL.md", include_str!("../../../skills/technical-drawing/SKILL.md")),
            ("reference.md", include_str!("../../../skills/technical-drawing/reference.md")),
        ],
    ),
    (
        "delivery-handoff",
        &[
            ("SKILL.md", include_str!("../../../skills/delivery-handoff/SKILL.md")),
            ("reference.md", include_str!("../../../skills/delivery-handoff/reference.md")),
        ],
    ),
    (
        "spec-ad",
        &[
            ("SKILL.md", include_str!("../../../skills/spec-ad/SKILL.md")),
            ("reference.md", include_str!("../../../skills/spec-ad/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    ("storyboard", &[("SKILL.md", include_str!("../../../skills/storyboard/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))]),
    (
        "video-prompts",
        &[
            ("SKILL.md", include_str!("../../../skills/video-prompts/SKILL.md")),
            ("reference.md", include_str!("../../../skills/video-prompts/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "ai-commercial",
        &[
            ("SKILL.md", include_str!("../../../skills/ai-commercial/SKILL.md")),
            ("reference.md", include_str!("../../../skills/ai-commercial/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "ugc-video",
        &[
            ("SKILL.md", include_str!("../../../skills/ugc-video/SKILL.md")),
            ("reference.md", include_str!("../../../skills/ugc-video/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "product-scenes",
        &[
            ("SKILL.md", include_str!("../../../skills/product-scenes/SKILL.md")),
            ("modes.md", include_str!("../../../skills/product-scenes/modes.md")),
            ("craft.md", include_str!("../../../skills/product-scenes/craft.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "broll-cutaways",
        &[("SKILL.md", include_str!("../../../skills/broll-cutaways/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
];

/// Skills that go with another one: a visual skill points to `typography` for its fonts, so an agent
/// given the one gets the other too ([`with_companions`]).
pub const COMPANIONS: &[(&str, &[&str])] = &[
    ("social-formats", &["typography"]),
    ("ad-variants", &["typography"]),
    ("ad-creative", &["typography"]),
    ("app-store-assets", &["typography"]),
    ("product-photo", &["typography"]),
    ("promo-video", &["typography"]),
    ("campaign-pack", &["typography"]),
    ("brand-kit", &["typography"]),
    ("graphic-design", &["typography"]),
    ("carousel", &["typography"]),
    ("ui-design-system", &["typography"]),
    ("ui-screens", &["typography"]),
    ("ux-review", &["typography"]),
    ("creative-review", &["typography"]),
    ("pitch-deck", &["typography"]),
    ("business-documents", &["typography"]),
    ("data-report", &["typography"]),
    ("product-3d", &["typography"]),
    ("technical-drawing", &["typography"]),
    ("spec-ad", &["typography"]),
    ("storyboard", &["typography"]),
    ("ai-commercial", &["typography", "storyboard", "video-prompts"]),
    ("ugc-video", &["typography"]),
    ("product-scenes", &["typography"]),
    ("broll-cutaways", &["typography"]),
];

/// The companions of `name` ([`COMPANIONS`]).
pub fn companions_of(name: &str) -> &'static [&'static str] {
    COMPANIONS.iter().find(|(n, _)| *n == name).map_or(&[], |(_, c)| c)
}

/// `chosen` with the companions of each (taken from `all`, so a user's skill of that name is the
/// one given), each once and after the chosen ones. A companion in `disabled` is not added (the
/// user turned it off), nor one that does not exist. With it, which skill brought it in.
pub fn with_companions(chosen: Vec<Skill>, all: &[Skill], disabled: &[String]) -> (Vec<Skill>, Vec<(String, String)>) {
    let mut out = chosen;
    let mut added = Vec::new();
    let names: Vec<String> = out.iter().map(|s| s.name.clone()).collect();
    for name in &names {
        for companion in companions_of(name) {
            if out.iter().any(|s| s.name == *companion) || disabled.iter().any(|d| d == companion) {
                continue;
            }
            if let Some(skill) = all.iter().find(|s| s.name == *companion) {
                out.push(skill.clone());
                added.push(((*companion).to_owned(), name.clone()));
            }
        }
    }
    (out, added)
}

/// One skill, ready to be copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub description: String,
    /// From `BUILTIN` rather than `~/.craftcrew/skills`.
    pub builtin: bool,
    /// Path in the skill's folder (`SKILL.md`, `reference.md`, …) → text.
    pub files: Vec<(String, String)>,
}

/// `name` and `description` of a `SKILL.md`, checked as Claude Code wants them. A description
/// written as a folded (`>`) or block (`|`) scalar, or going on over indented lines, is read as
/// one line.
pub fn parse_frontmatter(text: &str) -> Result<(String, String), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n")).ok_or("SKILL.md does not start with a --- frontmatter line")?;
    let end = rest.lines().position(|l| l.trim_end() == "---").ok_or("the frontmatter has no closing --- line")?;
    let lines: Vec<&str> = rest.lines().take(end).collect();
    let (mut name, mut description) = (None, None);
    for (key, value) in top_level_keys(&lines) {
        match key.as_str() {
            "name" => name = Some(value),
            "description" => description = Some(value),
            _ => {}
        }
    }
    let name = name.filter(|n| !n.is_empty()).ok_or("the frontmatter has no name")?;
    let description = description.filter(|d| !d.is_empty()).ok_or("the frontmatter has no description")?;
    check_name(&name)?;
    if description.chars().count() > MAX_DESCRIPTION {
        return Err(format!("the description has more than {MAX_DESCRIPTION} characters"));
    }
    Ok((name, description))
}

/// The keys at the left edge of a frontmatter, each with its value as one line. Indented lines
/// belong to the key above them: the text of a folded (`>`) or block (`|`) scalar, the rest of a
/// plain or quoted value, or a nested map (`metadata:`), whose keys are therefore never taken for
/// the skill's own. The pieces are joined with single spaces.
fn top_level_keys(lines: &[&str]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    // Whether the last key is still open for indented lines.
    let mut open = false;
    for line in lines {
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        if line.starts_with([' ', '\t']) {
            if open && let Some((_, value)) = out.last_mut() {
                if !value.is_empty() {
                    value.push(' ');
                }
                value.push_str(text);
            }
            continue;
        }
        open = false;
        if text.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim();
        // `>`, `>-`, `|+`, `|2-` …: the text follows on the indented lines.
        let block = value.starts_with(['>', '|']) && value.len() <= 3 && value.chars().skip(1).all(|c| matches!(c, '+' | '-' | '0'..='9'));
        out.push((key.trim().to_owned(), if block { String::new() } else { value.to_owned() }));
        open = true;
    }
    out.into_iter().map(|(key, value)| (key, unquote(value.trim()))).collect()
}

fn unquote(v: &str) -> String {
    let quoted = v.len() >= 2 && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')));
    if quoted { v.get(1..v.len() - 1).unwrap_or(v).to_owned() } else { v.to_owned() }
}

/// Lowercase letters, digits and hyphens, at most [`MAX_NAME`], not starting or ending with a
/// hyphen.
pub fn check_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name.len() <= MAX_NAME
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-');
    if ok { Ok(()) } else { Err(format!("\"{name}\" is not a skill name (lowercase letters, digits and hyphens, at most {MAX_NAME})")) }
}

/// The built-in skills, by name. One that does not parse is left out with a warning (a test
/// keeps them all valid).
pub fn builtin() -> Vec<Skill> {
    let mut skills: Vec<Skill> = BUILTIN
        .iter()
        .filter_map(|(name, files)| {
            let text = files.iter().find(|(path, _)| *path == SKILL_FILE).map(|(_, t)| *t).unwrap_or_default();
            match parse_frontmatter(text) {
                Ok((n, description)) if n == *name => Some(Skill {
                    name: n,
                    description,
                    builtin: true,
                    files: files.iter().map(|(p, t)| ((*p).to_owned(), (*t).to_owned())).collect(),
                }),
                Ok((n, _)) => {
                    log::warn!("built-in skill {name}: its SKILL.md is named {n}");
                    None
                }
                Err(e) => {
                    log::warn!("built-in skill {name}: {e}");
                    None
                }
            }
        })
        .collect();
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    skills
}

/// The built-in skills and the user's from `user_dir` (`~/.craftcrew/skills`), by name; a user's
/// skill named like a built-in replaces it. Also says which of the user's folders were left out
/// and why.
pub fn load(user_dir: &Path) -> (Vec<Skill>, Vec<String>) {
    let mut skills = builtin();
    let mut problems = Vec::new();
    let Ok(entries) = std::fs::read_dir(user_dir) else { return (skills, problems) };
    // A folder whose name starts with a dot (`.trash`, `.git`) is not a skill.
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| !hidden(p)).collect();
    paths.sort();
    for dir in paths {
        if !dir.is_dir() {
            // A link to a skill that is gone would otherwise be missing without a word.
            if dir.is_symlink() {
                log::warn!("skill {}: the link leads nowhere", dir.display());
                problems.push(format!("{}: the link leads nowhere", dir.display()));
            }
            continue;
        }
        match read_user_skill(&dir) {
            Ok(skill) => {
                skills.retain(|s| s.name != skill.name);
                skills.push(skill);
            }
            Err(e) => {
                log::warn!("skill {}: {e}", dir.display());
                problems.push(format!("{}: {e}", dir.display()));
            }
        }
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    (skills, problems)
}

/// A name that starts with a dot (or is not text).
fn hidden(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()).is_none_or(|n| n.starts_with('.'))
}

fn read_user_skill(dir: &Path) -> Result<Skill, String> {
    let folder = dir.file_name().and_then(|n| n.to_str()).ok_or("the folder name is not text")?.to_owned();
    let text = std::fs::read_to_string(dir.join(SKILL_FILE)).map_err(|e| format!("{SKILL_FILE}: {e}"))?;
    let (name, description) = parse_frontmatter(&text)?;
    if name != folder {
        return Err(format!("its name is \"{name}\", but the folder is \"{folder}\""));
    }
    // Where the skill really is: its folder may itself be a link to a skill kept elsewhere, and a
    // link inside it may point only to something inside it.
    let real = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files = Vec::new();
    collect_files(&Roots { shown: dir, real: &real }, dir, false, &mut files)?;
    files.sort();
    Ok(Skill { name, description, builtin: false, files })
}

/// A skill's folder as the user names it and as it really is (links resolved).
struct Roots<'a> {
    shown: &'a Path,
    real: &'a Path,
}

/// The text files under `dir`, by their path in the skill. A link is followed when it stays in the
/// skill's own folder (one that leaves it, or leads nowhere, is an error), and only once: links
/// inside a linked folder (`linked`) are left out, so a circle of links ends.
fn collect_files(roots: &Roots<'_>, dir: &Path, linked: bool, out: &mut Vec<(String, String)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if hidden(&path) {
            continue;
        }
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            if linked {
                continue;
            }
            let target = path.canonicalize().map_err(|_| format!("{}: the link leads nowhere", path.display()))?;
            if !target.starts_with(roots.real) {
                return Err(format!("{} links to {}, outside the skill's folder", path.display(), target.display()));
            }
            if target.is_dir() {
                collect_files(roots, &path, true, out)?;
            } else if target.is_file() {
                read_file(roots, &path, out)?;
            }
        } else if kind.is_dir() {
            collect_files(roots, &path, linked, out)?;
        } else if kind.is_file() {
            read_file(roots, &path, out)?;
        }
    }
    Ok(())
}

/// One file of a skill into `out`, within the limits.
fn read_file(roots: &Roots<'_>, path: &Path, out: &mut Vec<(String, String)>) -> Result<(), String> {
    if out.len() >= MAX_FILES {
        return Err(format!("more than {MAX_FILES} files"));
    }
    // Through a link: the size of what it points to.
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size > MAX_FILE_BYTES {
        return Err(format!("{} is larger than {} KiB", path.display(), MAX_FILE_BYTES / 1024));
    }
    let rel = path.strip_prefix(roots.shown).map_err(|e| e.to_string())?;
    let rel = rel.to_str().ok_or_else(|| format!("{}: the name is not text", path.display()))?.replace('\\', "/");
    // A skill is text; anything else (images…) stays out.
    if let Ok(text) = std::fs::read_to_string(path) {
        out.push((rel, text));
    }
    Ok(())
}

/// The skills to give an agent: all of them but the `disabled` ones.
pub fn enabled(skills: Vec<Skill>, disabled: &[String]) -> Vec<Skill> {
    skills.into_iter().filter(|s| !disabled.contains(&s.name)).collect()
}

/// A path inside a skill's folder that stays inside it.
fn safe_relative(path: &str) -> Option<&Path> {
    let p = Path::new(path);
    (!path.is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)))).then_some(p)
}

/// Copy `skills` to `<dir>/.claude/skills/<name>/`, each with [`MARKER`]. CraftCrew's copies of
/// skills no longer chosen are removed; a folder without the marker (the user's own skill) is
/// left alone, also when it has the name of one of `skills`. Returns the skills the folder now
/// holds as CraftCrew's copies.
pub fn install(dir: &Path, skills: &[Skill]) -> std::io::Result<Vec<String>> {
    install_in(dir, SKILLS_DIR, skills)
}

/// [`install`] into `<dir>/<skills_dir>/` (e.g. [`AGENTS_SKILLS_DIR`]).
///
/// Other agents of the same session may be reading the folder while this runs, and another task
/// may be installing into it at the same moment, so nothing is ever taken away to be put back:
/// - a skill that is not there yet is put together beside the folder ([`STAGING`]) and moved in
///   with one rename, so it appears whole;
/// - a copy that is as it should be (the hash in its marker, its files and their sizes) is not
///   touched at all;
/// - a copy that differs is changed in place, only the files that differ, each replaced by a
///   rename, so a reader finds the old or the new text and never a missing file;
/// - the marker is the first thing a copy gets: one that was not finished has no hash in it and is
///   taken up again the next time, never taken for the user's.
///
/// Installs of this process go one after another ([`INSTALLING`]): two tasks that start together
/// with different versions of a skill would otherwise undo each other's files. Readers never wait.
///
/// A skill that cannot be copied is logged and left out of the result; the others still go.
pub fn install_in(dir: &Path, skills_dir: &str, skills: &[Skill]) -> std::io::Result<Vec<String>> {
    let _one_at_a_time = INSTALLING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let base = dir.join(skills_dir);
    std::fs::create_dir_all(&base)?;
    let staging = Staging::beside(&base);
    staging.sweep();
    let chosen: BTreeSet<&str> = skills.iter().map(|s| s.name.as_str()).collect();
    for entry in std::fs::read_dir(&base)?.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_ours(&path)
            && !chosen.contains(name.as_str())
            && let Err(e) = staging.discard(&path)
            // Gone already: another task of the folder removed it at the same moment.
            && path.exists()
        {
            log::warn!("{}: the copy of the skill {name} could not be removed: {e}", base.display());
        }
    }
    let mut copied = Vec::new();
    for skill in skills {
        if check_name(&skill.name).is_err() {
            continue;
        }
        match install_one(&base.join(&skill.name), skill, &staging) {
            Ok(true) => copied.push(skill.name.clone()),
            Ok(false) => log::info!("{}: the user's own skill {} stays", base.display(), skill.name),
            Err(e) => log::warn!("{}: the skill {} could not be copied: {e}", base.display(), skill.name),
        }
    }
    Ok(copied)
}

/// Held while skills are installed: the tasks of one daemon take turns (an install is a few
/// file checks when nothing changed).
static INSTALLING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Beside a skills folder (in `.claude/` or `.agents/`): where a copy is put together before it is
/// moved into place, and where one that goes is moved before it is deleted. The same disk as the
/// skills, so a rename is one step. It stays (empty) between tasks.
pub const STAGING: &str = ".craftcrew-skills-staging";

/// What CraftCrew writes into [`MARKER`] before the line with the hash.
const MARKER_TEXT: &str = "Copied by CraftCrew: it is refreshed when the skill changes and removed when the skill is no longer chosen. Put your own skills in ~/.craftcrew/skills.\n";

/// The line of [`MARKER`] that holds the hash of the skill's files; a copy without it was not finished.
const HASH_LINE: &str = "hash: ";

/// A copy of ours: a real folder (not a link the user made) with the marker.
fn is_ours(path: &Path) -> bool {
    !path.is_symlink() && path.join(MARKER).is_file()
}

/// [`STAGING`] of one skills folder.
struct Staging {
    dir: PathBuf,
}

impl Staging {
    fn beside(base: &Path) -> Self {
        Self { dir: base.parent().unwrap_or(base).join(STAGING) }
    }

    /// A path in the staging folder nobody else uses: this process, and a number of its own.
    fn fresh(&self, what: &str) -> std::io::Result<PathBuf> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        std::fs::create_dir_all(&self.dir)?;
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(self.dir.join(format!("{what}.{}.{n}", std::process::id())))
    }

    /// `text` as the file `file`, in one step: written beside, then renamed over what is there.
    fn write(&self, file: &Path, text: &str) -> std::io::Result<()> {
        let tmp = self.fresh("file")?;
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, file).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
    }

    /// Take the folder `path` away in one step, then delete it.
    fn discard(&self, path: &Path) -> std::io::Result<()> {
        let gone = self.fresh("gone")?;
        std::fs::rename(path, &gone)?;
        std::fs::remove_dir_all(&gone)
    }

    /// What a daemon that stopped in the middle left here an hour or more ago.
    fn sweep(&self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
        for entry in entries.filter_map(Result::ok) {
            let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() >= 3600);
            if old {
                let path = entry.path();
                let _ = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
            }
        }
    }
}

/// The files of `skill` that go into its copy: path in the folder → text.
fn copy_files(skill: &Skill) -> Vec<(&Path, &str)> {
    skill
        .files
        .iter()
        .filter_map(|(path, text)| safe_relative(path).map(|rel| (rel, text.as_str())))
        .filter(|(rel, _)| *rel != Path::new(MARKER))
        .collect()
}

/// A hash of a copy's files (FNV-1a, 64 bits: it only tells a changed skill from an unchanged one).
fn content_hash(files: &[(&Path, &str)]) -> String {
    let mut sorted: Vec<&(&Path, &str)> = files.iter().collect();
    sorted.sort();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            hash = (hash ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for (path, text) in sorted {
        feed(path.to_string_lossy().as_bytes());
        feed(&[0]);
        feed(&(text.len() as u64).to_le_bytes());
        feed(text.as_bytes());
    }
    format!("{hash:016x}")
}

/// The hash a finished copy carries in its marker.
fn marker_hash(target: &Path) -> Option<String> {
    let text = std::fs::read_to_string(target.join(MARKER)).ok()?;
    text.lines().find_map(|l| l.strip_prefix(HASH_LINE)).map(|h| h.trim().to_owned())
}

/// Put `skill` at `target`. `false`: what is there is the user's own, and stays.
fn install_one(target: &Path, skill: &Skill, staging: &Staging) -> std::io::Result<bool> {
    let files = copy_files(skill);
    let hash = content_hash(&files);
    let marker = format!("{MARKER_TEXT}{HASH_LINE}{hash}\n");
    if std::fs::symlink_metadata(target).is_err() {
        // Not there: put together beside the folder, moved in whole.
        let staged = staging.fresh(&skill.name)?;
        let moved = write_new(&staged, &files, &marker).and_then(|()| std::fs::rename(&staged, target));
        match moved {
            Ok(()) => return Ok(true),
            Err(e) => {
                let _ = std::fs::remove_dir_all(&staged);
                // Another task of the same folder put it there meanwhile: checked like any copy.
                if std::fs::symlink_metadata(target).is_err() {
                    return Err(e);
                }
            }
        }
    }
    if !is_ours(target) {
        return Ok(false);
    }
    if marker_hash(target).as_deref() == Some(hash.as_str()) && is_intact(target, &files) {
        return Ok(true);
    }
    // Ours from here on, and not finished until the hash is back in the marker.
    staging.write(&target.join(MARKER), MARKER_TEXT)?;
    for (rel, text) in &files {
        let file = target.join(rel);
        if std::fs::read(&file).is_ok_and(|on_disk| on_disk == text.as_bytes()) {
            continue;
        }
        make_room(target, rel)?;
        staging.write(&file, text)?;
    }
    remove_others(target, Path::new(""), &files);
    staging.write(&target.join(MARKER), &marker)?;
    Ok(true)
}

/// A new copy in the folder `staged`: the marker first, then the files.
fn write_new(staged: &Path, files: &[(&Path, &str)], marker: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(staged)?;
    std::fs::write(staged.join(MARKER), marker)?;
    for (rel, text) in files {
        let file = staged.join(rel);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&file, text)?;
    }
    Ok(())
}

/// Whether the copy at `target` holds exactly `files`, each with its size (their text is vouched
/// for by the hash in the marker).
fn is_intact(target: &Path, files: &[(&Path, &str)]) -> bool {
    fn count(dir: &Path) -> Option<usize> {
        let mut n = 0;
        for entry in std::fs::read_dir(dir).ok()?.filter_map(Result::ok) {
            let kind = entry.file_type().ok()?;
            if kind.is_dir() {
                n += count(&entry.path())?;
            } else if kind.is_file() {
                n += 1;
            } else {
                return None;
            }
        }
        Some(n)
    }
    let sizes =
        files.iter().all(|(rel, text)| std::fs::symlink_metadata(target.join(rel)).is_ok_and(|m| m.is_file() && m.len() == text.len() as u64));
    // The marker is the one file more.
    sizes && count(target) == Some(files.len() + 1)
}

/// Make the way free for the file `rel` in `target`: its folders exist, and nothing else stands
/// where it or one of them goes (a file where a folder is now, a folder where a file is now).
fn make_room(target: &Path, rel: &Path) -> std::io::Result<()> {
    let mut at = target.to_path_buf();
    let parts: Vec<_> = rel.components().collect();
    for (i, part) in parts.iter().enumerate() {
        at.push(part);
        let is_file = i + 1 == parts.len();
        match std::fs::symlink_metadata(&at) {
            Ok(m) if is_file && m.is_dir() => std::fs::remove_dir_all(&at)?,
            Ok(m) if !is_file && !m.is_dir() => {
                std::fs::remove_file(&at)?;
                std::fs::create_dir_all(&at)?;
            }
            Ok(_) => {}
            Err(_) if !is_file => std::fs::create_dir_all(&at)?,
            Err(_) => {}
        }
    }
    Ok(())
}

/// Remove from the copy at `target` what is not one of `files` (the marker stays), and the
/// folders left empty. `rel`: the folder being looked at, in the copy.
fn remove_others(target: &Path, rel: &Path, files: &[(&Path, &str)]) {
    let Ok(entries) = std::fs::read_dir(target.join(rel)) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let inside = rel.join(entry.file_name());
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            remove_others(target, &inside, files);
            if !files.iter().any(|(file, _)| file.starts_with(&inside)) {
                let _ = std::fs::remove_dir(&path);
            }
        } else if inside != Path::new(MARKER) && !files.iter().any(|(file, _)| *file == inside) {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// For an agent that is told of its skills rather than finding them: the list, with the path of
/// each `SKILL.md` in `dir`. Empty without skills.
pub fn index_text(dir: &Path, skills: &[Skill]) -> String {
    index_text_in(dir, SKILLS_DIR, skills)
}

/// [`index_text`] with the copies in `<dir>/<skills_dir>/`.
pub fn index_text_in(dir: &Path, skills_dir: &str, skills: &[Skill]) -> String {
    if skills.is_empty() {
        return String::new();
    }
    let base = dir.join(skills_dir);
    let mut text = format!(
        "\n## Skills\n\nHow-tos for common jobs, in `{}`. Before a job one of them fits, read its `SKILL.md` and follow it:\n\n",
        base.display()
    );
    for s in skills {
        text.push_str(&format!("- `{}` — {} (`{}`)\n", s.name, s.description, base.join(&s.name).join(SKILL_FILE).display()));
    }
    text
}

/// For an agent that loads the skills of `<dir>/<skills_dir>/` by itself (Codex): where they are
/// and how many, in one line; their names and descriptions come from the agent's own listing.
/// Empty without skills.
pub fn pointer_text_in(dir: &Path, skills_dir: &str, skills: &[Skill]) -> String {
    if skills.is_empty() {
        return String::new();
    }
    format!(
        "\n## Skills\n\n{} how-tos for common jobs are in `{}`, one folder each, and are among the skills you list. Before a job one of them fits, read its `SKILL.md` and follow it.\n",
        skills.len(),
        dir.join(skills_dir).display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str) -> Skill {
        Skill {
            name: name.into(),
            description: format!("{name} things"),
            builtin: false,
            files: vec![
                (SKILL_FILE.into(), format!("---\nname: {name}\ndescription: {name} things\n---\nBody\n")),
                ("ref/notes.md".into(), "notes".into()),
            ],
        }
    }

    #[test]
    fn the_frontmatter() {
        assert_eq!(
            parse_frontmatter("---\nname: a-b\ndescription: \"Does x. Use it for y.\"\n---\n# A"),
            Ok(("a-b".into(), "Does x. Use it for y.".into()))
        );
        assert!(parse_frontmatter("# no frontmatter").unwrap_err().contains("---"));
        assert!(parse_frontmatter("---\nname: a\n---\n").unwrap_err().contains("description"));
        assert!(parse_frontmatter("---\nname: Big Name\ndescription: d\n---\n").unwrap_err().contains("not a skill name"));
        assert!(parse_frontmatter("---\nname: a\ndescription: >-\n---\n").unwrap_err().contains("no description"));
        let long = "x".repeat(MAX_DESCRIPTION + 1);
        assert!(parse_frontmatter(&format!("---\nname: a\ndescription: {long}\n---\n")).unwrap_err().contains("1024"));
        assert!(check_name(&"a".repeat(MAX_NAME + 1)).is_err());
        assert!(check_name("-a").is_err() && check_name("a1-b").is_ok());
    }

    /// A description as people and tools write it: folded, as a block, going on over indented
    /// lines, quoted over two lines. It is read as one line; a nested key is never the skill's own.
    #[test]
    fn a_description_over_several_lines_is_one_line() {
        let parsed = |frontmatter: &str| parse_frontmatter(&format!("---\n{frontmatter}\n---\n# Body\n"));
        let want = Ok(("a-b".to_owned(), "Cuts video. Use it for a reel: or a short.".to_owned()));
        assert_eq!(parsed("name: a-b\ndescription: >\n  Cuts video.\n  Use it for a reel: or a short."), want);
        assert_eq!(parsed("name: a-b\ndescription: >-\n  Cuts video.\n\n  Use it for a reel: or a short.\nlicense: MIT"), want);
        assert_eq!(parsed("name: a-b\ndescription: |\n    Cuts video.\n    Use it for a reel: or a short.\n"), want);
        assert_eq!(parsed("description: |2-\n  Cuts video.\n  Use it for a reel: or a short.\nname: a-b"), want);
        assert_eq!(parsed("name: a-b\ndescription: Cuts video.\n  Use it for a reel: or a short."), want);
        assert_eq!(parsed("name: a-b\ndescription:\n  Cuts video.\n  Use it for a reel: or a short."), want);
        assert_eq!(parsed("name: a-b\ndescription: \"Cuts video.\n  Use it for a reel: or a short.\""), want);
        assert_eq!(parsed("name: a-b\r\ndescription: >\r\n  Cuts video.\r\n  Use it for a reel: or a short.\r"), want);
        // A map under another key: its `name` and `description` are its own.
        let nested =
            "name: a-b\ndescription: Cuts video. Use it for a reel: or a short.\nmetadata:\n  name: other\n  description: not this\n# name: no";
        assert_eq!(parsed(nested), want);
        let listed = "name: a-b\ndescription: Cuts video. Use it for a reel: or a short.\narguments:\n- name: file\n  description: the clip";
        assert_eq!(parsed(listed), want);
        // Still within the limit once joined.
        let long = format!("name: a\ndescription: >\n  {}\n  {}", "x".repeat(600), "y".repeat(600));
        assert!(parsed(&long).unwrap_err().contains("1024"));
    }

    #[test]
    fn copies_with_the_marker_and_keeps_what_is_not_ours() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join(SKILLS_DIR);
        // The user's own skill, one named like ours, and an old copy of ours.
        std::fs::create_dir_all(base.join("mine")).unwrap();
        std::fs::write(base.join("mine/SKILL.md"), "mine").unwrap();
        std::fs::create_dir_all(base.join("same")).unwrap();
        std::fs::write(base.join("same/SKILL.md"), "the user's").unwrap();
        std::fs::create_dir_all(base.join("old")).unwrap();
        std::fs::write(base.join("old").join(MARKER), "").unwrap();

        let copied = install(tmp.path(), &[skill("one"), skill("same")]).unwrap();
        assert_eq!(copied, ["one"]);
        assert!(base.join("one/SKILL.md").is_file() && base.join("one/ref/notes.md").is_file() && base.join("one").join(MARKER).is_file());
        assert_eq!(std::fs::read_to_string(base.join("same/SKILL.md")).unwrap(), "the user's");
        assert!(base.join("mine/SKILL.md").is_file());
        assert!(!base.join("old").exists(), "our copy of a skill no longer chosen goes");

        // Again with fewer: ours is refreshed or removed, the rest stays.
        std::fs::write(base.join("one/stale.md"), "x").unwrap();
        install(tmp.path(), &[skill("one")]).unwrap();
        assert!(!base.join("one/stale.md").exists(), "refreshed");
        install(tmp.path(), &[]).unwrap();
        assert!(!base.join("one").exists() && base.join("mine").exists() && base.join("same").exists());
    }

    /// Two tasks of one session install into the folder at the same moment while a third agent
    /// reads it: every `SKILL.md` is there at every moment, whole, in one of the versions being
    /// installed; nothing is left in the staging folder.
    #[test]
    fn two_installs_at_once_never_leave_a_reader_without_a_file() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        /// Counts an installer as gone, also when it panicked: the reader must not wait for ever.
        struct Gone<'a>(&'a AtomicUsize);
        impl Drop for Gone<'_> {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let version = |name: &str, text: &str| {
            let mut s = skill(name);
            s.files[0].1 = format!("---\nname: {name}\ndescription: {name} things\n---\n{text}\n");
            s
        };
        // The same skills in two versions of different length, the second without the reference file.
        let names = ["one", "two", "three"];
        let v1: Vec<Skill> = names.iter().map(|n| version(n, &"first ".repeat(2000))).collect();
        let v2: Vec<Skill> = names
            .iter()
            .map(|n| {
                let mut s = version(n, &"second version ".repeat(3000));
                s.files.truncate(1);
                s
            })
            .collect();
        let texts = |list: &[Skill]| list.iter().map(|s| s.files[0].1.clone()).collect::<Vec<_>>();
        let (first, second) = (texts(&v1), texts(&v2));
        install(dir, &v1).unwrap();

        let gone = AtomicUsize::new(0);
        let reads = std::thread::scope(|scope| {
            let installers: Vec<_> = (0..2)
                .map(|t| {
                    let (v1, v2, gone) = (&v1, &v2, &gone);
                    scope.spawn(move || {
                        let _gone = Gone(gone);
                        for i in 0..80 {
                            let list = if (i + t) % 3 == 0 { v2 } else { v1 };
                            assert_eq!(install(dir, list).unwrap(), names, "every skill is in the folder after every install");
                        }
                    })
                })
                .collect();
            let reader = scope.spawn(|| {
                let mut reads = 0_u32;
                while gone.load(Ordering::SeqCst) < 2 {
                    for (i, name) in names.iter().enumerate() {
                        let file = dir.join(SKILLS_DIR).join(name).join(SKILL_FILE);
                        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
                        assert!(text == first[i] || text == second[i], "{name}: a text of {} bytes that is neither version", text.len());
                        assert!(dir.join(SKILLS_DIR).join(name).join(MARKER).is_file(), "{name}: the marker");
                        reads += 1;
                    }
                }
                reads
            });
            for t in installers {
                t.join().unwrap();
            }
            reader.join().unwrap()
        });
        assert!(reads > 0);
        install(dir, &v1).unwrap();
        for (i, name) in names.iter().enumerate() {
            let folder = dir.join(SKILLS_DIR).join(name);
            assert_eq!(std::fs::read_to_string(folder.join(SKILL_FILE)).unwrap(), first[i]);
            assert!(folder.join("ref/notes.md").is_file());
            assert!(marker_hash(&folder).is_some());
        }
        let left: Vec<_> = std::fs::read_dir(dir.join(".claude").join(STAGING)).unwrap().filter_map(Result::ok).map(|e| e.file_name()).collect();
        assert!(left.is_empty(), "{left:?}");
    }

    /// A skill that did not change is not written again: its files keep their time. One that
    /// changed gets only the files that differ; a file it no longer has goes.
    #[test]
    fn an_unchanged_skill_keeps_its_files() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join(SKILLS_DIR).join("one");
        let mut one = skill("one");
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        // An hour ago, so a rewrite would show.
        let then = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        let files = [SKILL_FILE, "ref/notes.md", MARKER];
        for file in files {
            std::fs::File::options().write(true).open(folder.join(file)).unwrap().set_modified(then).unwrap();
        }
        let modified = |file: &str| std::fs::metadata(folder.join(file)).unwrap().modified().unwrap();

        assert_eq!(install(tmp.path(), std::slice::from_ref(&one)).unwrap(), ["one"]);
        assert_eq!(install_in(tmp.path(), SKILLS_DIR, &[one.clone(), skill("two")]).unwrap(), ["one", "two"]);
        for file in files {
            assert_eq!(modified(file), then, "{file} was written again");
        }

        // One file changed, one new, one gone: the unchanged SKILL.md is not touched.
        let hash = marker_hash(&folder).unwrap();
        one.files[1] = ("ref/notes.md".into(), "new notes".into());
        one.files.push(("more.md".into(), "more".into()));
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        assert_eq!(modified(SKILL_FILE), then);
        assert_eq!(std::fs::read_to_string(folder.join("ref/notes.md")).unwrap(), "new notes");
        assert!(folder.join("more.md").is_file() && modified("ref/notes.md") > then);
        assert_ne!(marker_hash(&folder).unwrap(), hash);
        one.files.truncate(1);
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        assert!(!folder.join("ref").exists() && !folder.join("more.md").exists());
        assert_eq!(modified(SKILL_FILE), then);

        // A file where a folder is now, and a folder where a file is now.
        one.files.push(("more.md/deep.md".into(), "deep".into()));
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        one.files.pop();
        one.files.push(("more.md".into(), "flat".into()));
        install(tmp.path(), std::slice::from_ref(&one)).unwrap();
        assert_eq!(std::fs::read_to_string(folder.join("more.md")).unwrap(), "flat");
    }

    /// The marker is the first thing a copy gets, so one that stopped midway is still ours: it is
    /// finished the next time, or removed when the skill is no longer chosen. A file someone
    /// changed or deleted in a copy comes back.
    #[test]
    fn a_copy_that_stopped_midway_is_finished_the_next_time() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join(SKILLS_DIR);
        // As a copy that stopped after its first file leaves it: the marker without a hash.
        std::fs::create_dir_all(base.join("one")).unwrap();
        std::fs::write(base.join("one").join(MARKER), MARKER_TEXT).unwrap();
        std::fs::write(base.join("one/SKILL.md"), "half").unwrap();
        std::fs::create_dir_all(base.join("gone")).unwrap();
        std::fs::write(base.join("gone").join(MARKER), MARKER_TEXT).unwrap();

        assert_eq!(install(tmp.path(), &[skill("one")]).unwrap(), ["one"]);
        let wanted = skill("one").files[0].1.clone();
        assert_eq!(std::fs::read_to_string(base.join("one/SKILL.md")).unwrap(), wanted);
        assert!(base.join("one/ref/notes.md").is_file() && marker_hash(&base.join("one")).is_some());
        assert!(!base.join("gone").exists());

        // Changed to the same length, and deleted: both come back.
        std::fs::write(base.join("one/ref/notes.md"), "NOTES").unwrap();
        install(tmp.path(), &[skill("one")]).unwrap();
        assert_eq!(std::fs::read_to_string(base.join("one/ref/notes.md")).unwrap(), "NOTES", "the same size: vouched for by the hash");
        std::fs::remove_file(base.join("one/SKILL.md")).unwrap();
        install(tmp.path(), &[skill("one")]).unwrap();
        assert_eq!(std::fs::read_to_string(base.join("one/SKILL.md")).unwrap(), wanted);
        assert_eq!(std::fs::read_to_string(base.join("one/ref/notes.md")).unwrap(), "notes", "a copy that is not whole is checked file by file");
    }

    /// A link the user made where a skill would go is theirs, whatever it points to.
    #[cfg(unix)]
    #[test]
    fn a_link_in_the_skills_folder_is_the_users() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join(AGENTS_SKILLS_DIR);
        std::fs::create_dir_all(&base).unwrap();
        // To a folder that looks like a copy of ours, and to nothing.
        let theirs = tmp.path().join("theirs");
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::write(theirs.join(MARKER), MARKER_TEXT).unwrap();
        std::fs::write(theirs.join("SKILL.md"), "theirs").unwrap();
        symlink(&theirs, base.join("one")).unwrap();
        symlink(tmp.path().join("nowhere"), base.join("two")).unwrap();
        symlink(&theirs, base.join("old")).unwrap();

        assert_eq!(install_in(tmp.path(), AGENTS_SKILLS_DIR, &[skill("one"), skill("two"), skill("three")]).unwrap(), ["three"]);
        assert_eq!(std::fs::read_to_string(theirs.join("SKILL.md")).unwrap(), "theirs");
        assert!(base.join("one").is_symlink() && base.join("two").is_symlink() && base.join("old").is_symlink());
        assert!(base.join("three/SKILL.md").is_file());
    }

    #[test]
    fn a_path_out_of_the_folder_is_not_written() {
        let tmp = tempfile::tempdir().unwrap();
        let mut s = skill("one");
        s.files.push(("../escape.md".into(), "x".into()));
        s.files.push(("/abs.md".into(), "x".into()));
        install(&tmp.path().join("w"), &[s]).unwrap();
        assert!(!tmp.path().join("w/.claude/escape.md").exists() && !tmp.path().join("escape.md").exists());
    }

    #[test]
    fn the_users_skills_replace_built_in_ones() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        std::fs::create_dir_all(dir.join("craftcrew-basics")).unwrap();
        std::fs::write(dir.join("craftcrew-basics/SKILL.md"), "---\nname: craftcrew-basics\ndescription: Mine.\n---\n").unwrap();
        std::fs::create_dir_all(dir.join("extra/more")).unwrap();
        std::fs::write(dir.join("extra/SKILL.md"), "---\nname: extra\ndescription: Extra.\n---\n").unwrap();
        std::fs::write(dir.join("extra/more/table.md"), "|a|").unwrap();
        std::fs::create_dir_all(dir.join("wrong")).unwrap();
        std::fs::write(dir.join("wrong/SKILL.md"), "---\nname: other\ndescription: d\n---\n").unwrap();
        std::fs::create_dir_all(dir.join("empty")).unwrap();

        let (skills, problems) = load(dir);
        let basics = skills.iter().find(|s| s.name == "craftcrew-basics").unwrap();
        assert!(!basics.builtin && basics.description == "Mine.");
        let extra = skills.iter().find(|s| s.name == "extra").unwrap();
        assert_eq!(extra.files.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(), ["SKILL.md", "more/table.md"]);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("folder is \"wrong\"")));
        let on: Vec<String> = enabled(skills, &["extra".into()]).into_iter().map(|s| s.name).collect();
        assert!(on.contains(&"craftcrew-basics".to_owned()) && !on.contains(&"extra".to_owned()), "{on:?}");
        // Without the folder: the built-in ones.
        assert_eq!(load(&dir.join("missing")).0, builtin());
    }

    /// What is left out is named with why: a folder that is no skill, a link that leads nowhere.
    /// A folder whose name starts with a dot is nobody's skill and no problem.
    #[test]
    fn a_folder_left_out_is_named_with_the_reason() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let write = |name: &str, text: &str| {
            std::fs::create_dir_all(dir.join(name)).unwrap();
            std::fs::write(dir.join(name).join(SKILL_FILE), text).unwrap();
        };
        write("folded", "---\nname: folded\ndescription: >\n  Makes posters.\n  Use it for posters.\n---\n");
        write("no-description", "---\nname: no-description\n---\n");
        write("no-frontmatter", "# Just text\n");
        write(".trash", "not a skill");
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        std::fs::write(dir.join("notes.txt"), "a file beside the skills").unwrap();

        let (skills, problems) = load(dir);
        let folded = skills.iter().find(|s| s.name == "folded").unwrap();
        assert_eq!(folded.description, "Makes posters. Use it for posters.");
        assert_eq!(problems.len(), 3, "{problems:?}");
        let problem = |folder: &str| {
            problems.iter().find(|p| p.starts_with(&dir.join(folder).display().to_string())).unwrap_or_else(|| panic!("{folder}: {problems:?}"))
        };
        assert!(problem("no-description").ends_with("the frontmatter has no description"));
        assert!(problem("no-frontmatter").contains("does not start with a --- frontmatter line"));
        assert!(problem("empty").contains(SKILL_FILE));
        assert!(!problems.iter().any(|p| p.contains(".trash") || p.contains("notes.txt")), "{problems:?}");
    }

    /// A link inside a skill is followed when it stays in the skill (a file, a folder, and the
    /// skill's folder being a link itself); one that leaves it, or leads nowhere, is refused with
    /// the reason; a circle of links ends.
    #[cfg(unix)]
    #[test]
    fn links_inside_a_skill_are_followed_and_none_leaves_it() {
        use std::os::unix::fs::symlink;
        let tmp = tempfile::tempdir().unwrap();
        let (dir, kept) = (tmp.path().join("skills"), tmp.path().join("kept"));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |root: &Path, name: &str| {
            std::fs::create_dir_all(root.join(name).join("references")).unwrap();
            std::fs::write(root.join(name).join(SKILL_FILE), format!("---\nname: {name}\ndescription: d\n---\n")).unwrap();
            std::fs::write(root.join(name).join("references/table.md"), "|a|").unwrap();
        };
        let paths = |s: &Skill| s.files.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();

        // A linked file, a linked folder, and a circle.
        write(&dir, "linked");
        symlink("references/table.md", dir.join("linked/table.md")).unwrap();
        symlink("references", dir.join("linked/docs")).unwrap();
        symlink("..", dir.join("linked/references/up")).unwrap();
        // The whole skill kept elsewhere.
        write(&kept, "elsewhere");
        symlink(kept.join("elsewhere"), dir.join("elsewhere")).unwrap();
        // Out of the skill, nowhere, and a skill that is gone.
        write(&dir, "escapes");
        std::fs::write(tmp.path().join("secret.md"), "not the skill's").unwrap();
        symlink(tmp.path().join("secret.md"), dir.join("escapes/secret.md")).unwrap();
        write(&dir, "dangling");
        symlink("missing.md", dir.join("dangling/notes.md")).unwrap();
        symlink(tmp.path().join("gone"), dir.join("gone")).unwrap();

        let (skills, problems) = load(&dir);
        let linked = skills.iter().find(|s| s.name == "linked").unwrap();
        assert_eq!(
            paths(linked),
            ["SKILL.md", "docs/table.md", "references/table.md", "references/up/SKILL.md", "references/up/references/table.md", "table.md"]
        );
        assert_eq!(linked.files.iter().find(|(p, _)| p == "table.md").map(|(_, t)| t.as_str()), Some("|a|"));
        let elsewhere = skills.iter().find(|s| s.name == "elsewhere").unwrap();
        assert_eq!(paths(elsewhere), ["SKILL.md", "references/table.md"]);
        assert!(!skills.iter().any(|s| ["escapes", "dangling", "gone"].contains(&s.name.as_str())));
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("escapes/secret.md links to") && p.ends_with("outside the skill's folder")), "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("dangling/notes.md: the link leads nowhere")), "{problems:?}");
        assert!(problems.iter().any(|p| p.ends_with("gone: the link leads nowhere")), "{problems:?}");
        // What was linked is copied as files.
        install(&tmp.path().join("w"), std::slice::from_ref(linked)).unwrap();
        let copy = tmp.path().join("w/.claude/skills/linked/docs/table.md");
        assert!(copy.is_file() && !copy.is_symlink() && !tmp.path().join("w/.claude/skills/linked/docs").is_symlink());
    }

    #[test]
    fn gemini_gets_them_in_its_own_folder() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(install_in(dir.path(), AGENTS_SKILLS_DIR, &[skill("one")]).unwrap(), ["one"]);
        assert!(dir.path().join(".agents/skills/one/SKILL.md").is_file() && dir.path().join(".agents/skills/one").join(MARKER).is_file());
        let text = index_text_in(Path::new("/w"), AGENTS_SKILLS_DIR, &[skill("one")]);
        assert!(text.contains("(`/w/.agents/skills/one/SKILL.md`)"), "{text}");
    }

    #[test]
    fn the_index_for_an_agent_that_is_told() {
        let text = index_text(Path::new("/w"), &[skill("one")]);
        assert!(text.starts_with("\n## Skills\n"), "{text}");
        assert!(text.contains("- `one` — one things (`/w/.claude/skills/one/SKILL.md`)"), "{text}");
        assert_eq!(index_text(Path::new("/w"), &[]), "");
    }

    /// Codex lists the folder's skills itself: one line says where they are, none names a skill.
    #[test]
    fn the_pointer_for_codex() {
        let text = pointer_text_in(Path::new("/w"), AGENTS_SKILLS_DIR, &[skill("one"), skill("two")]);
        assert!(text.starts_with("\n## Skills\n\n2 how-tos for common jobs are in `/w/.agents/skills`"), "{text}");
        assert!(!text.contains("one things") && !text.contains("`one`") && text.trim().lines().count() == 3, "{text}");
        assert_eq!(pointer_text_in(Path::new("/w"), AGENTS_SKILLS_DIR, &[]), "");
    }

    /// A visual skill brings `typography` along, once, unless it is turned off; the companion is
    /// the user's skill of that name when there is one, and nothing when there is none.
    #[test]
    fn a_visual_skill_brings_typography() {
        let all = builtin();
        let pick = |names: &[&str]| all.iter().filter(|s| names.contains(&s.name.as_str())).cloned().collect::<Vec<_>>();
        let names = |list: &[Skill]| list.iter().map(|s| s.name.clone()).collect::<Vec<_>>();

        let (given, added) = with_companions(pick(&["promo-video"]), &all, &[]);
        assert_eq!(names(&given), ["promo-video", "typography"]);
        assert_eq!(added, [("typography".to_owned(), "promo-video".to_owned())]);
        // Every visual skill.
        for (visual, _) in COMPANIONS {
            assert!(names(&with_companions(pick(&[visual]), &all, &[]).0).contains(&"typography".to_owned()), "{visual}");
        }
        // Turned off: not added.
        let (given, added) = with_companions(pick(&["promo-video"]), &all, &["typography".to_owned()]);
        assert_eq!((names(&given), added.len()), (vec!["promo-video".to_owned()], 0));
        // Chosen already, or by two skills: once.
        let (given, added) = with_companions(pick(&["typography", "promo-video", "social-formats"]), &all, &[]);
        assert_eq!(names(&given).iter().filter(|n| *n == "typography").count(), 1);
        assert!(added.is_empty());
        let (given, _) = with_companions(pick(&["promo-video", "social-formats"]), &all, &[]);
        assert_eq!(names(&given), ["promo-video", "social-formats", "typography"]);
        // Not a visual skill: nothing added.
        assert_eq!(names(&with_companions(pick(&["voice-over"]), &all, &[]).0), ["voice-over"]);
        // The user's own `typography` is the one given; without any, nothing and no error.
        let mine = Skill { name: "typography".into(), description: "mine".into(), builtin: false, files: vec![("SKILL.md".into(), "x".into())] };
        let others: Vec<Skill> = all.iter().filter(|s| s.name != "typography").cloned().chain([mine]).collect();
        let (given, _) = with_companions(pick(&["promo-video"]), &others, &[]);
        assert_eq!(given.last().map(|s| s.description.as_str()), Some("mine"));
        let none: Vec<Skill> = all.iter().filter(|s| s.name != "typography").cloned().collect();
        assert_eq!(names(&with_companions(pick(&["promo-video"]), &none, &[]).0), ["promo-video"]);
        // Codex is told about it too.
        let (given, _) = with_companions(pick(&["promo-video"]), &all, &[]);
        assert!(index_text(Path::new("/w"), &given).contains("typography"));
    }

    /// The skills for a bigger result: each has a `## Phases` table.
    const WITH_PHASES: &[&str] = &[
        "spec-ad",
        "storyboard",
        "ai-commercial",
        "ugc-video",
        "product-scenes",
        "broll-cutaways",
        "promo-video",
        "music-for-video",
        "voice-over",
        "brand-kit",
        "campaign-plan",
        "campaign-pack",
        "pitch-deck",
        "ui-screens",
        "ui-design-system",
        "product-photo",
        "product-3d",
        "carousel",
        "ad-creative",
        "business-documents",
        "data-report",
    ];

    /// A `## Phases` section, when the skill has one, holds a table with the header
    /// `| Phase | Deliverable | The user reviews | Done when |` and 3 to 6 rows, each phase a
    /// kebab-case id.
    fn check_phases(text: &str) -> Result<(), String> {
        const HEADER: &str = "| Phase | Deliverable | The user reviews | Done when |";
        let mut lines = text.lines().skip_while(|l| l.trim_end() != "## Phases");
        if lines.next().is_none() {
            return Ok(());
        }
        let section: Vec<&str> = lines.take_while(|l| !l.starts_with("## ")).collect();
        let mut table = section.iter().map(|l| l.trim()).skip_while(|l| !l.starts_with('|'));
        match table.next() {
            Some(header) if header == HEADER => {}
            other => return Err(format!("the table's header is {other:?}, not {HEADER:?}")),
        }
        if !table.next().is_some_and(|l| l.starts_with("|---")) {
            return Err("no separator row under the header".into());
        }
        let rows: Vec<&str> = table.take_while(|l| l.starts_with('|')).collect();
        if !(3..=6).contains(&rows.len()) {
            return Err(format!("{} rows; 3 to 6 phases", rows.len()));
        }
        for row in rows {
            let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
            if cells.len() != 4 || cells.iter().any(|c| c.is_empty()) {
                return Err(format!("row {row:?} needs four filled cells"));
            }
            let id = cells.first().map(|c| c.trim_matches('`')).unwrap_or_default();
            if !craftcrew_proto::phases::is_valid_id(id) {
                return Err(format!("phase {id:?} is not a kebab-case id"));
            }
        }
        if section.iter().filter(|l| l.trim() == HEADER).count() > 1 {
            return Err("more than one table".into());
        }
        Ok(())
    }

    #[test]
    fn a_phases_table_is_checked() {
        let table = |rows: usize| {
            let row = "| `a-b` | d | r | w |\n".repeat(rows);
            format!("# X\n\n## Phases\n\nIntro.\n\n| Phase | Deliverable | The user reviews | Done when |\n|---|---|---|---|\n{row}\n## Checklist\n")
        };
        assert_eq!(check_phases("# X\n\n## Steps\n"), Ok(()), "no section, nothing to check");
        assert_eq!(check_phases(&table(3)), Ok(()));
        assert_eq!(check_phases(&table(6)), Ok(()));
        assert!(check_phases(&table(2)).is_err());
        assert!(check_phases(&table(7)).is_err());
        assert!(check_phases("## Phases\n\n| Phase | Output | Review | Done |\n|---|---|---|---|\n").is_err());
        assert!(check_phases("## Phases\n\nNo table.\n\n## Next\n| Phase | Deliverable | The user reviews | Done when |\n").is_err());
        let bad_id = table(3).replace("`a-b`", "`Brief One`");
        assert!(check_phases(&bad_id).unwrap_err().contains("kebab-case"));
        let empty_cell = table(3).replacen("| r |", "|  |", 1);
        assert!(check_phases(&empty_cell).is_err());
    }

    /// Every built-in skill: its frontmatter as Claude Code wants it, named like its folder, only
    /// CraftCrew tools that exist, and a valid `## Phases` table where it has one.
    #[test]
    fn every_built_in_skill_is_valid() {
        let tools: Vec<String> = crate::hub::tool_definitions(craftcrew_proto::CraftApp::ALL)
            .iter()
            .filter_map(|t| t.get("name").and_then(serde_json::Value::as_str).map(str::to_owned))
            .collect();
        assert!(tools.contains(&"app_execute".to_owned()), "{tools:?}");
        assert_eq!(builtin().len(), BUILTIN.len(), "every built-in skill parses");
        let mut names = BTreeSet::new();
        for (skill, companions) in COMPANIONS {
            for name in std::iter::once(skill).chain(companions.iter()) {
                assert!(BUILTIN.iter().any(|(n, _)| n == name), "companions: {name} is not a built-in skill");
            }
        }
        for (name, files) in BUILTIN {
            assert!(names.insert(*name), "{name} twice");
            let text = files.iter().find(|(p, _)| *p == SKILL_FILE).map(|(_, t)| *t).unwrap_or_else(|| panic!("{name}: no SKILL.md"));
            let (n, description) = parse_frontmatter(text).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(&n, name);
            assert!(description.len() <= MAX_DESCRIPTION && n.len() <= MAX_NAME);
            if let Err(e) = check_phases(text) {
                panic!("{name}: ## Phases: {e}");
            }
            assert!(!WITH_PHASES.contains(name) || text.contains("\n## Phases\n"), "{name}: no ## Phases section");
            for (path, body) in *files {
                assert!(safe_relative(path).is_some(), "{name}: {path}");
                // `app_…` / `apps_…` in backticks must be a hub tool.
                for word in body.split('`').skip(1).step_by(2) {
                    let is_tool_like =
                        (word.starts_with("app_") || word.starts_with("apps_")) && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
                    assert!(!is_tool_like || tools.iter().any(|t| t == word), "{name}/{path}: `{word}` is not a CraftCrew tool ({tools:?})");
                }
                // Files a skill points to are in the skill.
                for link in body.split('(').skip(1).filter_map(|s| s.split(')').next()).filter(|l| l.ends_with(".md") && !l.contains("://")) {
                    assert!(files.iter().any(|(p, _)| *p == link), "{name}/{path}: ({link}) is not one of its files");
                }
            }
        }
    }
}
