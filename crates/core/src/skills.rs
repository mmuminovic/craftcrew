//! Skills: how-tos agents get in their working folder, as Claude Code skills
//! (`skills/README.md`).
//!
//! - The built-in ones are in the binary ([`BUILTIN`], from `skills/` in the repo); the user's own
//!   are read from `~/.craftcrew/skills/<name>/` ([`load`]), and one named like a built-in
//!   replaces it.
//! - Before an agent starts, the chosen ones are copied to `<working folder>/.claude/skills/<name>/`
//!   ([`install`]), where Claude Code finds them by itself. Each copy carries [`MARKER`]: CraftCrew
//!   refreshes and removes only its own copies, never a skill the user put there.
//! - Codex gets the list in its instructions ([`index_text`]) and reads `SKILL.md` itself.
//! - Gemini (`agy`) loads a workspace's skills from `.agents/skills/` ([`AGENTS_SKILLS_DIR`]): they
//!   are copied there too, by the same rules ([`install_in`]), and listed in its instructions with
//!   those paths ([`index_text_in`]).

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

/// Where the skills go in a working folder.
pub const SKILLS_DIR: &str = ".claude/skills";

/// Where `agy` looks for a workspace's skills (`https://antigravity.google/docs/skills/`).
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
    (
        "motion-direction",
        &[
            ("SKILL.md", include_str!("../../../skills/motion-direction/SKILL.md")),
            ("reference.md", include_str!("../../../skills/motion-direction/reference.md")),
            ("NOTICE.md", include_str!("../../../skills/NOTICE.md")),
        ],
    ),
    (
        "talking-head-edit",
        &[("SKILL.md", include_str!("../../../skills/talking-head-edit/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
    ("captions", &[("SKILL.md", include_str!("../../../skills/captions/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))]),
    (
        "shorts-cutdowns",
        &[("SKILL.md", include_str!("../../../skills/shorts-cutdowns/SKILL.md")), ("NOTICE.md", include_str!("../../../skills/NOTICE.md"))],
    ),
    ("youtube-package", &[("SKILL.md", include_str!("../../../skills/youtube-package/SKILL.md"))]),
];

/// Skills that go with another one: a visual skill points to `typography` for its fonts and a video
/// skill to `motion-direction` for how things move, so an agent given the one gets the other too
/// ([`with_companions`]).
pub const COMPANIONS: &[(&str, &[&str])] = &[
    ("social-formats", &["typography"]),
    ("ad-variants", &["typography"]),
    ("ad-creative", &["typography"]),
    ("app-store-assets", &["typography"]),
    ("product-photo", &["typography"]),
    ("promo-video", &["typography", "motion-direction"]),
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
    ("spec-ad", &["typography", "motion-direction"]),
    ("storyboard", &["typography"]),
    ("ai-commercial", &["typography", "storyboard", "video-prompts", "motion-direction"]),
    ("ugc-video", &["typography", "motion-direction"]),
    ("product-scenes", &["typography"]),
    ("broll-cutaways", &["typography", "motion-direction"]),
    ("talking-head-edit", &["typography", "motion-direction", "captions"]),
    ("captions", &["typography"]),
    ("shorts-cutdowns", &["typography", "motion-direction", "captions"]),
    ("youtube-package", &["typography"]),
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

/// `name` and `description` of a `SKILL.md`, checked as Claude Code wants them.
pub fn parse_frontmatter(text: &str) -> Result<(String, String), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rest = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n")).ok_or("SKILL.md does not start with a --- frontmatter line")?;
    let end = rest.lines().position(|l| l.trim_end() == "---").ok_or("the frontmatter has no closing --- line")?;
    let (mut name, mut description) = (None, None);
    for line in rest.lines().take(end) {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = unquote(value.trim());
        match key.trim() {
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
    if matches!(description.as_str(), ">" | ">-" | "|" | "|-") {
        return Err("the description must be on one line".into());
    }
    Ok((name, description))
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
    let mut dirs: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    for dir in dirs {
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

fn read_user_skill(dir: &Path) -> Result<Skill, String> {
    let folder = dir.file_name().and_then(|n| n.to_str()).ok_or("the folder name is not text")?.to_owned();
    let text = std::fs::read_to_string(dir.join(SKILL_FILE)).map_err(|e| format!("{SKILL_FILE}: {e}"))?;
    let (name, description) = parse_frontmatter(&text)?;
    if name != folder {
        return Err(format!("its name is \"{name}\", but the folder is \"{folder}\""));
    }
    let mut files = Vec::new();
    collect_files(dir, dir, &mut files)?;
    files.sort();
    Ok(Skill { name, description, builtin: false, files })
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        if file_name.starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            collect_files(root, &path, out)?;
        } else if kind.is_file() {
            if out.len() >= MAX_FILES {
                return Err(format!("more than {MAX_FILES} files"));
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if size > MAX_FILE_BYTES {
                return Err(format!("{} is larger than {} KiB", path.display(), MAX_FILE_BYTES / 1024));
            }
            let rel = path.strip_prefix(root).map_err(|e| e.to_string())?;
            let rel = rel.to_str().ok_or_else(|| format!("{}: the name is not text", path.display()))?.replace('\\', "/");
            // A skill is text; anything else (images…) stays out.
            if let Ok(text) = std::fs::read_to_string(&path) {
                out.push((rel, text));
            }
        }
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
/// left alone, also when it has the name of one of `skills`. Returns the skills copied.
pub fn install(dir: &Path, skills: &[Skill]) -> std::io::Result<Vec<String>> {
    install_in(dir, SKILLS_DIR, skills)
}

/// [`install`] into `<dir>/<skills_dir>/` (e.g. [`AGENTS_SKILLS_DIR`]).
pub fn install_in(dir: &Path, skills_dir: &str, skills: &[Skill]) -> std::io::Result<Vec<String>> {
    let base = dir.join(skills_dir);
    std::fs::create_dir_all(&base)?;
    let chosen: BTreeSet<&str> = skills.iter().map(|s| s.name.as_str()).collect();
    for entry in std::fs::read_dir(&base)?.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.join(MARKER).is_file() && !chosen.contains(name.as_str()) {
            std::fs::remove_dir_all(&path)?;
        }
    }
    let mut copied = Vec::new();
    for skill in skills {
        if check_name(&skill.name).is_err() {
            continue;
        }
        let target = base.join(&skill.name);
        if target.exists() {
            if !target.join(MARKER).is_file() {
                log::info!("{}: the user's own skill {} stays", base.display(), skill.name);
                continue;
            }
            std::fs::remove_dir_all(&target)?;
        }
        std::fs::create_dir_all(&target)?;
        for (path, text) in &skill.files {
            let Some(rel) = safe_relative(path) else { continue };
            let file = target.join(rel);
            if let Some(parent) = file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&file, text)?;
        }
        std::fs::write(target.join(MARKER), "Copied by CraftCrew; it is replaced before every task. Put your own skills in ~/.craftcrew/skills.\n")?;
        copied.push(skill.name.clone());
    }
    Ok(copied)
}

/// For Codex, which does not load skills by itself: the list, with the path of each `SKILL.md`
/// in `dir`. Empty without skills.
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
        assert!(parse_frontmatter("---\nname: a\ndescription: >-\n  folded\n---\n").unwrap_err().contains("one line"));
        let long = "x".repeat(MAX_DESCRIPTION + 1);
        assert!(parse_frontmatter(&format!("---\nname: a\ndescription: {long}\n---\n")).unwrap_err().contains("1024"));
        assert!(check_name(&"a".repeat(MAX_NAME + 1)).is_err());
        assert!(check_name("-a").is_err() && check_name("a1-b").is_ok());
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

    #[test]
    fn gemini_gets_them_in_its_own_folder() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(install_in(dir.path(), AGENTS_SKILLS_DIR, &[skill("one")]).unwrap(), ["one"]);
        assert!(dir.path().join(".agents/skills/one/SKILL.md").is_file() && dir.path().join(".agents/skills/one").join(MARKER).is_file());
        let text = index_text_in(Path::new("/w"), AGENTS_SKILLS_DIR, &[skill("one")]);
        assert!(text.contains("(`/w/.agents/skills/one/SKILL.md`)"), "{text}");
    }

    #[test]
    fn the_index_for_codex() {
        let text = index_text(Path::new("/w"), &[skill("one")]);
        assert!(text.starts_with("\n## Skills\n"), "{text}");
        assert!(text.contains("- `one` — one things (`/w/.claude/skills/one/SKILL.md`)"), "{text}");
        assert_eq!(index_text(Path::new("/w"), &[]), "");
    }

    /// A visual skill brings `typography` along, once, unless it is turned off; the companion is
    /// the user's skill of that name when there is one, and nothing when there is none.
    #[test]
    fn a_visual_skill_brings_typography() {
        let all = builtin();
        let pick = |names: &[&str]| all.iter().filter(|s| names.contains(&s.name.as_str())).cloned().collect::<Vec<_>>();
        let names = |list: &[Skill]| list.iter().map(|s| s.name.clone()).collect::<Vec<_>>();

        let (given, added) = with_companions(pick(&["graphic-design"]), &all, &[]);
        assert_eq!(names(&given), ["graphic-design", "typography"]);
        assert_eq!(added, [("typography".to_owned(), "graphic-design".to_owned())]);
        // Every visual skill.
        for (visual, _) in COMPANIONS {
            assert!(names(&with_companions(pick(&[visual]), &all, &[]).0).contains(&"typography".to_owned()), "{visual}");
        }
        // Turned off: not added.
        let (given, added) = with_companions(pick(&["graphic-design"]), &all, &["typography".to_owned()]);
        assert_eq!((names(&given), added.len()), (vec!["graphic-design".to_owned()], 0));
        // Chosen already, or by two skills: once.
        let (given, added) = with_companions(pick(&["typography", "graphic-design", "social-formats"]), &all, &[]);
        assert_eq!(names(&given).iter().filter(|n| *n == "typography").count(), 1);
        assert!(added.is_empty());
        let (given, _) = with_companions(pick(&["graphic-design", "social-formats"]), &all, &[]);
        assert_eq!(names(&given), ["graphic-design", "social-formats", "typography"]);
        // Not a visual skill: nothing added.
        assert_eq!(names(&with_companions(pick(&["voice-over"]), &all, &[]).0), ["voice-over"]);
        // The user's own `typography` is the one given; without any, nothing and no error.
        let mine = Skill { name: "typography".into(), description: "mine".into(), builtin: false, files: vec![("SKILL.md".into(), "x".into())] };
        let others: Vec<Skill> = all.iter().filter(|s| s.name != "typography").cloned().chain([mine]).collect();
        let (given, _) = with_companions(pick(&["graphic-design"]), &others, &[]);
        assert_eq!(given.last().map(|s| s.description.as_str()), Some("mine"));
        let none: Vec<Skill> = all.iter().filter(|s| s.name != "typography").cloned().collect();
        assert_eq!(names(&with_companions(pick(&["graphic-design"]), &none, &[]).0), ["graphic-design"]);
        // Codex is told about it too.
        let (given, _) = with_companions(pick(&["graphic-design"]), &all, &[]);
        assert!(index_text(Path::new("/w"), &given).contains("typography"));
    }

    /// A video skill brings `motion-direction` along (and `typography`), unless it is turned off;
    /// a skill for stills does not.
    #[test]
    fn a_video_skill_brings_motion_direction() {
        let all = builtin();
        let pick = |names: &[&str]| all.iter().filter(|s| names.contains(&s.name.as_str())).cloned().collect::<Vec<_>>();
        let names = |list: &[Skill]| list.iter().map(|s| s.name.clone()).collect::<Vec<_>>();

        for video in ["promo-video", "spec-ad", "ai-commercial", "ugc-video", "broll-cutaways", "talking-head-edit", "shorts-cutdowns"] {
            let (given, added) = with_companions(pick(&[video]), &all, &[]);
            assert!(names(&given).contains(&"motion-direction".to_owned()), "{video}: {:?}", names(&given));
            assert!(names(&given).contains(&"typography".to_owned()), "{video}");
            assert!(added.contains(&("motion-direction".to_owned(), video.to_owned())), "{video}: {added:?}");
        }
        let (given, _) = with_companions(pick(&["promo-video"]), &all, &[]);
        assert_eq!(names(&given), ["promo-video", "typography", "motion-direction"]);
        // Two video skills: once. Turned off: not added. A skill for stills: not added.
        let (given, _) = with_companions(pick(&["promo-video", "spec-ad"]), &all, &[]);
        assert_eq!(names(&given).iter().filter(|n| *n == "motion-direction").count(), 1);
        let (given, _) = with_companions(pick(&["promo-video"]), &all, &["motion-direction".to_owned()]);
        assert_eq!(names(&given), ["promo-video", "typography"]);
        assert!(!names(&with_companions(pick(&["graphic-design"]), &all, &[]).0).contains(&"motion-direction".to_owned()));
        // It points to its reference and carries the licenses of what it adapts.
        let skill = pick(&["motion-direction"]);
        let files: Vec<&str> = skill.first().map(|s| s.files.iter().map(|(p, _)| p.as_str()).collect()).unwrap_or_default();
        assert_eq!(files, ["SKILL.md", "reference.md", "NOTICE.md"]);
    }

    /// What the editing skills promise: the plan is shown before anything is cut, and the caption
    /// commands are named.
    #[test]
    fn the_editing_skills_show_the_plan_first() {
        let all = builtin();
        let text = |name: &str| all.iter().find(|s| s.name == name).and_then(|s| s.files.first()).map(|(_, t)| t.clone()).unwrap_or_default();
        let first_phase =
            |name: &str| text(name).lines().skip_while(|l| l.trim_end() != "## Phases").find(|l| l.starts_with("| `")).unwrap_or_default().to_owned();
        let row = first_phase("talking-head-edit");
        assert!(row.starts_with("| `cut-list` |") && row.contains("nothing cut"), "{row}");
        // Shorts: the candidates carry their time ranges from the transcript, and the user picks first.
        let row = first_phase("shorts-cutdowns");
        assert!(row.starts_with("| `candidates` |") && row.contains("time range from the transcript") && row.contains("nothing cut"), "{row}");
        assert!(row.contains("the user has picked"), "{row}");
        // YouTube: the checklist keeps the title cut-offs, the thumbnail's three words without a repeated
        // word, and the three rules a chapter list must pass.
        let youtube = text("youtube-package");
        let checklist = youtube.split("\n## Checklist\n").nth(1).and_then(|rest| rest.split("\n## ").next()).unwrap_or_default();
        for rule in ["**60**", "**40**", "**three words**", "**no word repeated**", "**00:00**", "**at least three**", "**at least 10 s**"] {
            assert!(checklist.contains(rule), "{rule}: {checklist}");
        }
        for command in ["transcript.createCaptions", "captions.setStyle", "captions.export"] {
            assert!(text("captions").contains(&format!("`{command}`")), "{command}");
        }
    }

    /// A video review has the never-ship list and gates that are measured, with the same numbers the
    /// video skills build to; the sound reference has the cue map and the licences of downloaded sounds.
    #[test]
    fn the_video_review_has_its_list_and_gates() {
        let all = builtin();
        let file = |skill: &str, file: &str| {
            all.iter()
                .find(|s| s.name == skill)
                .and_then(|s| s.files.iter().find(|(name, _)| name.as_str() == file))
                .map(|(_, text)| text.clone())
                .unwrap_or_default()
        };
        let reference = file("creative-review", "reference.md");
        let section =
            reference.split("\n## Video: never ship, and the gates\n").nth(1).and_then(|rest| rest.split("\n## ").next()).unwrap_or_default();
        assert!(section.contains("**Never ship.**") && section.contains("**Gates.**"), "{section}");
        for gate in ["**at most 1.4 s**", "**at most a quarter of the film**", "**words ÷ 3 + 0.5 s**"] {
            assert!(section.contains(gate), "{gate}");
        }
        assert!(file("creative-review", "SKILL.md").contains("› Video: never ship, and the gates"));
        let motion = file("motion-direction", "reference.md");
        assert!(motion.contains("words ÷ 3 + 0.5 s") && motion.contains("at most 1.4 s") && motion.contains("at most a quarter of the film"));
        assert!(file("typography", "reference.md").contains("words ÷ 3 + 0.5 s"));
        let sound = file("music-for-video", "reference.md");
        for part in ["\n## Cue map", "voice > effects > music", "\n## Downloaded sounds and their licences", "No sound files come with CraftCrew"] {
            assert!(sound.contains(part), "{part}");
        }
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
        "talking-head-edit",
        "captions",
        "shorts-cutdowns",
        "youtube-package",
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
