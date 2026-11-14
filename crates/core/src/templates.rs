//! Prompt templates: a ready brief for a kind of work (a one-take spot, a UGC review, a poster, a
//! whole campaign…) that a message is shaped into. The user picks one in the composer and writes
//! what they want in their own words; the agent fills the template's `{{FIELDS}}` from that
//! request and the material, and does the work as the template lays it out.
//!
//! - The built-in ones are in the binary (`templates/<NN-category>/<NN>-<id>.md` in the repo,
//!   listed by `build.rs`); the user's own are `~/.craftcrew/templates/<id>.md` ([`load`]), and
//!   one with a built-in's id replaces it.
//! - A template is Markdown with a frontmatter: `name`, `category`, `description`, `skills`
//!   (comma-separated: the skills its agent gets besides the session's) and `plan_first` (the
//!   composer turns "Plan first" on with it).
//! - Sending with a template copies it to `<session folder>/work/templates/<id>.md` ([`write_into`])
//!   and adds a short note to the message ([`shape`]): the chat shows the user's words, the agent
//!   reads the whole brief from the file.

use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/templates.rs"));

/// Where a template goes in a session's folder (under `work/`, [`crate::layout::WORK`]: only the
/// journal is at the top).
pub const FOLDER: &str = "work/templates";

/// Longest id, name and description.
pub const MAX_ID: usize = 64;
pub const MAX_NAME: usize = 80;
pub const MAX_DESCRIPTION: usize = 400;

/// The category of a template that names none.
pub const OTHER: &str = "Other";

/// Limits for the user's templates: how many and how large.
const MAX_USER_TEMPLATES: usize = 1000;
const MAX_FILE_BYTES: u64 = 256 * 1024;

/// One template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    /// The skills its agent gets besides the session's.
    pub skills: Vec<String>,
    /// The work is big enough for phases: the composer turns "Plan first" on with it.
    pub plan_first: bool,
    /// The brief, after the frontmatter.
    pub body: String,
    /// From the binary rather than `~/.craftcrew/templates`.
    pub builtin: bool,
}

impl Template {
    /// The `{{FIELDS}}` of its body, each once, in the order they first appear.
    pub fn fields(&self) -> Vec<String> {
        fields(&self.body)
    }
}

/// The `{{FIELDS}}` of `text`, each once, in order: upper-case letters, digits and `_`.
pub fn fields(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = rest.get(start + 2..).unwrap_or_default();
        let Some(end) = after.find("}}") else { break };
        let name = after.get(..end).unwrap_or_default().trim();
        let field = !name.is_empty() && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        if field && !out.iter().any(|f| f == name) {
            out.push(name.to_owned());
        }
        rest = after.get(end + 2..).unwrap_or_default();
    }
    out
}

/// Lowercase letters, digits and hyphens, at most [`MAX_ID`], not starting or ending with a hyphen.
pub fn check_id(id: &str) -> Result<(), String> {
    let ok = !id.is_empty()
        && id.len() <= MAX_ID
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.starts_with('-')
        && !id.ends_with('-');
    if ok { Ok(()) } else { Err(format!("\"{id}\" is not a template id (lowercase letters, digits and hyphens, at most {MAX_ID})")) }
}

/// A template's id from its file name: the stem without a leading `NN-` (which only orders the
/// files).
pub fn id_of(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let digits = stem.bytes().take_while(u8::is_ascii_digit).count();
    let id = match stem.get(digits..) {
        Some(rest) if digits > 0 && rest.starts_with('-') => rest.get(1..).unwrap_or_default(),
        _ => stem,
    };
    Some(id.to_owned())
}

/// A template from its text: the frontmatter, checked, and the body.
pub fn parse(id: &str, text: &str, builtin: bool) -> Result<Template, String> {
    check_id(id)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n");
    let rest = text.strip_prefix("---\n").ok_or("it does not start with a --- frontmatter line")?;
    let lines: Vec<&str> = rest.split('\n').collect();
    let end = lines.iter().position(|l| l.trim_end() == "---").ok_or("the frontmatter has no closing --- line")?;
    let (mut name, mut category, mut description, mut skills, mut plan_first) = (None, None, None, Vec::new(), false);
    for line in lines.iter().take(end) {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = unquote(value.trim());
        match key.trim() {
            "name" => name = Some(value),
            "category" => category = Some(value),
            "description" => description = Some(value),
            "skills" => skills = value.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect(),
            "plan_first" => {
                plan_first = match value.as_str() {
                    "true" => true,
                    "false" => false,
                    other => return Err(format!("plan_first is \"{other}\", not true or false")),
                }
            }
            _ => {}
        }
    }
    let name = name.filter(|n| !n.is_empty()).ok_or("the frontmatter has no name")?;
    if name.chars().count() > MAX_NAME {
        return Err(format!("the name has more than {MAX_NAME} characters"));
    }
    let description = description.unwrap_or_default();
    if description.chars().count() > MAX_DESCRIPTION {
        return Err(format!("the description has more than {MAX_DESCRIPTION} characters"));
    }
    let category = category.filter(|c| !c.is_empty()).unwrap_or_else(|| OTHER.to_owned());
    let body = lines.get(end + 1..).unwrap_or_default().join("\n").trim().to_owned();
    if body.is_empty() {
        return Err("the template has no text after the frontmatter".into());
    }
    Ok(Template { id: id.to_owned(), name, category, description, skills, plan_first, body, builtin })
}

fn unquote(v: &str) -> String {
    let quoted = v.len() >= 2 && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')));
    if quoted { v.get(1..v.len() - 1).unwrap_or(v).to_owned() } else { v.to_owned() }
}

/// The built-in templates, in the order of their files (category, then number). One that does
/// not parse is left out with a warning (a test keeps them all valid).
pub fn builtin() -> Vec<Template> {
    BUILTIN
        .iter()
        .filter_map(|(path, text)| {
            let Some(id) = id_of(Path::new(path)) else {
                log::warn!("built-in template {path}: no id in its name");
                return None;
            };
            parse(&id, text, true).map_err(|e| log::warn!("built-in template {path}: {e}")).ok()
        })
        .collect()
}

/// The built-in templates and the user's from `user_dir` (`~/.craftcrew/templates`, `*.md`,
/// sub-folders too): a user's template with a built-in's id takes its place, the others follow
/// by category and name. Also says which of the user's files were left out and why.
pub fn load(user_dir: &Path) -> (Vec<Template>, Vec<String>) {
    let mut templates = builtin();
    let mut problems = Vec::new();
    let mut files = Vec::new();
    collect(user_dir, &mut files, 0);
    files.sort();
    let mut own: Vec<Template> = Vec::new();
    for file in files.into_iter().take(MAX_USER_TEMPLATES) {
        match read_user_template(&file) {
            Ok(t) => {
                if let Some(slot) = templates.iter_mut().find(|b| b.id == t.id) {
                    *slot = t;
                } else if let Some(slot) = own.iter_mut().find(|o| o.id == t.id) {
                    log::warn!("template {}: another file has the id {}; the last one counts", file.display(), t.id);
                    *slot = t;
                } else {
                    own.push(t);
                }
            }
            Err(e) => {
                log::warn!("template {}: {e}", file.display());
                problems.push(format!("{}: {e}", file.display()));
            }
        }
    }
    own.sort_by(|a, b| a.category.cmp(&b.category).then_with(|| a.name.cmp(&b.name)));
    templates.extend(own);
    (templates, problems)
}

/// The template with `id`, or what there is.
pub fn find(user_dir: &Path, id: &str) -> Result<Template, String> {
    let id = id.trim();
    let (all, _) = load(user_dir);
    match all.into_iter().find(|t| t.id == id) {
        Some(t) => Ok(t),
        None => Err(format!("no template \"{id}\" (`craftcrew templates list` lists them)")),
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let hidden = path.file_name().and_then(|n| n.to_str()).is_none_or(|n| n.starts_with('.'));
        if hidden {
            continue;
        }
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() && depth < 3 {
            collect(&path, out, depth + 1);
        } else if kind.is_file() && path.extension().is_some_and(|e| e == "md") && path.file_name().is_some_and(|n| n != "README.md") {
            out.push(path);
        }
    }
}

fn read_user_template(path: &Path) -> Result<Template, String> {
    let id = id_of(path).ok_or("the file name is not text")?;
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size > MAX_FILE_BYTES {
        return Err(format!("larger than {} KiB", MAX_FILE_BYTES / 1024));
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse(&id, &text, false)
}

/// Copy `t` to `<dir>/work/templates/<id>.md`, where the agent reads it; returns the path.
pub fn write_into(dir: &Path, t: &Template) -> std::io::Result<PathBuf> {
    let folder = dir.join(FOLDER);
    std::fs::create_dir_all(&folder)?;
    let path = folder.join(format!("{}.md", t.id));
    let mut text = format!("# {}\n\n", t.name);
    if !t.description.is_empty() {
        text.push_str(&format!("_{}_\n\n", t.description));
    }
    text.push_str(&t.body);
    text.push('\n');
    std::fs::write(&path, text)?;
    Ok(path)
}

/// The message sent with a template: the user's `request`, then a note on how to shape it with
/// the template in the session folder ([`write_into`]).
pub fn shape(t: &Template, request: &str) -> String {
    let request = request.trim();
    let id = &t.id;
    let name = &t.name;
    format!(
        "{request}\n\n---\nTemplate: {name} (`{FOLDER}/{id}.md` in this folder)\n\
Shape the request above with this template, then do the work as the template lays it out:\n\
- Read the template first. Fill every {{{{FIELD}}}} from the request, the material and the brand \
(`brand.json` if there is one). Keep the template's structure, numbers, formats, deliveries and \
checks unless the request changes them; what the request asks for wins over the template.\n\
- A field the request leaves open gets a sensible choice; list those choices as ASSUMPTION at the \
start of your answer. Facts the work states (prices, discounts, ratings, numbers, results, quotes, \
reviews) come only from the request or the material, never invented: leave them out when they are \
missing, and say so.\n\
- Write the copy in the language of the request unless it asks for another one."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &str = "---\nname: Hero reveal (15 s)\ncategory: Spec ad\ndescription: \"A launch spot.\"\nskills: spec-ad, music-for-video\nplan_first: true\n---\n\nMake a {{PRODUCT}} spot for {{BRAND}}; {{PRODUCT}} lands at f165. {{lower}} {{ }}\n";

    #[test]
    fn parses_the_frontmatter_and_the_body() {
        let t = parse("spec-hero", ONE, true).unwrap();
        assert_eq!(t.name, "Hero reveal (15 s)");
        assert_eq!(t.category, "Spec ad");
        assert_eq!(t.description, "A launch spot.");
        assert_eq!(t.skills, ["spec-ad", "music-for-video"]);
        assert!(t.plan_first);
        assert!(t.body.starts_with("Make a"));
        assert_eq!(t.fields(), ["PRODUCT", "BRAND"]);
    }

    #[test]
    fn refuses_what_is_not_a_template() {
        assert!(parse("x", "no frontmatter", false).unwrap_err().contains("frontmatter"));
        assert!(parse("x", "---\nname: a\n", false).unwrap_err().contains("closing"));
        assert!(parse("x", "---\ncategory: a\n---\nbody", false).unwrap_err().contains("no name"));
        assert!(parse("x", "---\nname: a\n---\n\n", false).unwrap_err().contains("no text"));
        assert!(parse("x", "---\nname: a\nplan_first: yes\n---\nbody", false).unwrap_err().contains("plan_first"));
        assert!(parse("Bad Id", ONE, false).is_err());
        // No category: "Other".
        assert_eq!(parse("x", "---\nname: a\n---\nbody", false).unwrap().category, OTHER);
    }

    #[test]
    fn ids_come_from_file_names() {
        assert_eq!(id_of(Path::new("01-spec-ad/03-spec-fintech-card.md")).as_deref(), Some("spec-fintech-card"));
        assert_eq!(id_of(Path::new("my-poster.md")).as_deref(), Some("my-poster"));
        assert_eq!(id_of(Path::new("2024-sale.md")).as_deref(), Some("sale"));
        assert_eq!(id_of(Path::new("42.md")).as_deref(), Some("42"));
    }

    #[test]
    fn every_builtin_template_is_valid_and_unique() {
        let all = builtin();
        assert_eq!(all.len(), BUILTIN.len(), "a built-in template does not parse");
        // Every file of the repo's `templates/` is compiled in.
        let mut files = Vec::new();
        collect(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates"), &mut files, 0);
        assert_eq!(BUILTIN.len(), files.len());
        assert!(all.len() >= 200, "{}", all.len());
        let known: Vec<String> = crate::skills::builtin().into_iter().map(|s| s.name).collect();
        let mut ids = std::collections::BTreeSet::new();
        for t in &all {
            assert!(ids.insert(t.id.clone()), "two templates are {}", t.id);
            assert!(!t.description.is_empty(), "{} has no description", t.id);
            for s in &t.skills {
                assert!(known.contains(s), "{} names the skill {s}, which is not built in", t.id);
            }
        }
    }

    #[test]
    fn a_user_template_replaces_a_builtin_or_comes_after_them() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("mine.md"), "---\nname: Mine\ncategory: Zed\ndescription: d\n---\nDo {{X}}.").unwrap();
        std::fs::write(dir.path().join("broken.md"), "nothing").unwrap();
        std::fs::write(dir.path().join("README.md"), "not a template").unwrap();
        let builtins = builtin();
        if let Some(first) = builtins.first() {
            std::fs::write(dir.path().join(format!("{}.md", first.id)), "---\nname: Own version\n---\nbody").unwrap();
        }
        let (all, problems) = load(dir.path());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("broken.md"));
        assert_eq!(all.len(), builtins.len() + 1);
        assert_eq!(all.last().map(|t| t.id.as_str()), Some("mine"));
        if let Some(first) = builtins.first() {
            let replaced = all.iter().find(|t| t.id == first.id).unwrap();
            assert_eq!(replaced.name, "Own version");
            assert!(!replaced.builtin);
        }
        assert_eq!(find(dir.path(), " mine ").unwrap().name, "Mine");
        assert!(find(dir.path(), "nope").unwrap_err().contains("no template"));
    }

    #[test]
    fn shaping_keeps_the_request_and_points_at_the_file() {
        let t = parse("spec-hero", ONE, true).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = write_into(dir.path(), &t).unwrap();
        assert_eq!(path, dir.path().join("work/templates/spec-hero.md"));
        let text = std::fs::read_to_string(path).unwrap();
        assert!(text.starts_with("# Hero reveal (15 s)\n\n_A launch spot._\n\nMake a {{PRODUCT}}"));
        let message = shape(&t, "  A spot for my perfume Noor.  ");
        assert!(
            message.starts_with("A spot for my perfume Noor.\n\n---\nTemplate: Hero reveal (15 s) (`work/templates/spec-hero.md` in this folder)")
        );
        assert!(message.contains("Fill every {{FIELD}}"));
        assert!(message.contains("ASSUMPTION"));
    }
}
