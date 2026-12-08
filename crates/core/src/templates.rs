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
//!   and keeps its id with the message's task: the prompt stays the user's own words (the chat,
//!   the journal and "Retry" show and send those), and every agent that works on the message — a
//!   crew's coordinator and each of its steps, the planner and each phase — is told of the brief
//!   when it runs ([`note`]) and reads it from the file.
//! - `generator`: the brief has prompts for an AI image or video tool, which CraftCrew is not.
//!   The picker marks such a template, and the agent is told to hand those prompts to the user.

use std::path::{Path, PathBuf};

use craftcrew_proto::AgentKind;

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
    /// It has prompts for an AI image or video tool the user runs themselves (CraftCrew makes no
    /// picture or video from a prompt): the frontmatter's `generator`, else whether the brief has
    /// an "AI generator prompt" section.
    pub generator: bool,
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

/// A template's id from its file name: the stem without a leading `NN-` (one to three digits,
/// which only order the files: `2024-sale` keeps its year), in lower case, with spaces and
/// underscores as hyphens, so `My poster.md` is `my-poster`.
pub fn id_of(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let digits = stem.bytes().take_while(u8::is_ascii_digit).count();
    let id = match stem.get(digits..) {
        Some(rest) if (1..=3).contains(&digits) && rest.starts_with('-') && rest.len() > 1 => rest.get(1..).unwrap_or_default(),
        _ => stem,
    };
    let mut out = String::new();
    for c in id.trim().chars() {
        match c {
            ' ' | '_' => out.push('-'),
            c => out.extend(c.to_lowercase()),
        }
    }
    Some(out)
}

/// `true` / `false` as people write them in a frontmatter.
fn flag(key: &str, value: &str) -> Result<bool, String> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" => Ok(true),
        "false" | "no" | "off" | "" => Ok(false),
        other => Err(format!("{key} is \"{other}\", not true or false")),
    }
}

/// The section of a brief that holds prompts for an AI image or video tool.
const GENERATOR_SECTION: &str = "ai generator prompt";

/// A template from its text: the frontmatter, checked, and the body.
pub fn parse(id: &str, text: &str, builtin: bool) -> Result<Template, String> {
    check_id(id)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n");
    let (first, rest) = text.split_once('\n').ok_or("it does not start with a --- frontmatter line")?;
    if first.trim_end() != "---" {
        return Err("it does not start with a --- frontmatter line".into());
    }
    let lines: Vec<&str> = rest.split('\n').collect();
    let end = lines.iter().position(|l| l.trim_end() == "---").ok_or("the frontmatter has no closing --- line")?;
    let (mut name, mut category, mut description, mut skills, mut plan_first, mut generator) = (None, None, None, Vec::new(), false, None);
    for line in lines.iter().take(end) {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = unquote(value.trim());
        match key.trim() {
            "name" => name = Some(value),
            "category" => category = Some(value),
            "description" => description = Some(value),
            // `a, b` or, as YAML writes a list on one line, `[a, b]`.
            "skills" => {
                skills =
                    value.trim_start_matches('[').trim_end_matches(']').split(',').map(|s| unquote(s.trim())).filter(|s| !s.is_empty()).collect();
            }
            "plan_first" => plan_first = flag("plan_first", &value)?,
            "generator" => generator = Some(flag("generator", &value)?),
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
    if category.chars().count() > MAX_NAME {
        return Err(format!("the category has more than {MAX_NAME} characters"));
    }
    let body = lines.get(end + 1..).unwrap_or_default().join("\n").trim().to_owned();
    if body.is_empty() {
        return Err("the template has no text after the frontmatter".into());
    }
    let generator = generator.unwrap_or_else(|| body.lines().any(|l| l.starts_with('#') && l.to_ascii_lowercase().contains(GENERATOR_SECTION)));
    Ok(Template { id: id.to_owned(), name, category, description, skills, plan_first, generator, body, builtin })
}

fn unquote(v: &str) -> String {
    let quoted = v.len() >= 2 && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')));
    if quoted { v.get(1..v.len() - 1).unwrap_or(v).to_owned() } else { v.to_owned() }
}

/// The built-in templates, in the order of their files (category, then number), read once. One
/// that does not parse is left out with a warning (a test keeps them all valid).
pub fn builtin() -> Vec<Template> {
    static PARSED: std::sync::OnceLock<Vec<Template>> = std::sync::OnceLock::new();
    PARSED
        .get_or_init(|| {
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
        })
        .clone()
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
    if files.len() > MAX_USER_TEMPLATES {
        problems.push(format!("{}: more than {MAX_USER_TEMPLATES} templates; the rest are left out", user_dir.display()));
    }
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
    // Each category's templates together, the categories in the order they first appear: a user's
    // template that takes a built-in's place with another category goes to that category.
    let mut order: Vec<String> = Vec::new();
    for t in &templates {
        if !order.contains(&t.category) {
            order.push(t.category.clone());
        }
    }
    templates.sort_by_key(|t| order.iter().position(|c| *c == t.category));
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

/// Every template as its file is written, for a check of the text itself: `(id, file, text)`.
/// The built-in ones are `templates/<path>` (left out when the user has one of that id), the
/// user's their paths.
pub fn sources(user_dir: &Path) -> Vec<(String, String, String)> {
    let mut files = Vec::new();
    collect(user_dir, &mut files, 0);
    files.sort();
    let own: Vec<(String, String, String)> = files
        .into_iter()
        .take(MAX_USER_TEMPLATES)
        .filter_map(|path| {
            let id = id_of(&path)?;
            let small = std::fs::metadata(&path).is_ok_and(|m| m.len() <= MAX_FILE_BYTES);
            let text = small.then(|| std::fs::read_to_string(&path).ok()).flatten()?;
            Some((id, path.display().to_string(), text))
        })
        .collect();
    let mut out: Vec<(String, String, String)> = BUILTIN
        .iter()
        .filter_map(|(path, text)| Some((id_of(Path::new(path))?, format!("templates/{path}"), (*text).to_owned())))
        .filter(|(id, _, _)| !own.iter().any(|(theirs, _, _)| theirs == id))
        .collect();
    out.extend(own);
    out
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

/// Who is told of a template ([`note`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteFor {
    /// An agent that does the work: the message's own, a crew's step, a phase.
    Agent,
    /// A crew's coordinator: it plans the steps from the brief.
    Coordinator,
    /// The planner of work in phases: it plans the phases from the brief.
    Planner,
}

/// What CraftCrew itself can make from a prompt for the message a note is written for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Making {
    /// Stills, through the hub's `generate_image`: an agent CLI with an image tool is installed
    /// and signed in, the user has not turned generating off, and the task may write. `None`:
    /// every picture is handed over, like the clips.
    pub pictures: Option<Pictures>,
}

/// How pictures are made ([`Making`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pictures {
    /// The CLI whose image tool makes them.
    pub by: AgentKind,
    /// How many one message may make before the user is asked.
    pub per_message: u32,
}

/// What people are told of a template whose brief has prompts for an AI tool (the picker, `craftcrew
/// templates`): with a picture generator (`by`) only the clips and the music are theirs to make.
pub fn generator_note(by: Option<AgentKind>) -> String {
    match by {
        Some(agent) => format!(
            "Its pictures are made here, with {}'s own image tool on your subscription (a set number per message). Video clips and music \
             need your own AI tool: CraftCrew writes those prompts and builds the rest in the apps.",
            crate::generate::generator_name(agent)
        ),
        None => NO_GENERATOR_NOTE.to_owned(),
    }
}

/// [`generator_note`] without a picture generator.
pub const NO_GENERATOR_NOTE: &str =
    "Needs your AI image or video tool: CraftCrew writes the prompts and builds the rest in the apps, it makes no picture or video from a prompt.";

/// What an agent is told of the template its message was sent with, under the message
/// (`crate::runner::session_note`): where the brief is ([`write_into`]) and how to use it.
/// `first`: the message the session took the template with; later ones go on with that work.
/// `making`: whether the stills of a `generator` brief are made with `generate_image` or handed
/// over with the clips.
pub fn note(t: &Template, who: NoteFor, first: bool, making: Making) -> String {
    let id = &t.id;
    let name = &t.name;
    let mut text = if first {
        format!("- The user sent this message with the template \"{name}\": `{FOLDER}/{id}.md` in the session folder. Read it first. ")
    } else {
        format!(
            "- The session's work goes with the template \"{name}\" (`{FOLDER}/{id}.md` in the session folder), chosen with an earlier \
             message, and this message goes on with that work: the brief, the fields as the work filled them (`brief.md` if it wrote \
             one), its formats, file names, rules and checks still hold. Do what this message asks within them; do not start the brief \
             over. "
        )
    };
    text.push_str(match who {
        NoteFor::Agent if !first => "What the user asks for now wins over the template.\n",
        NoteFor::Agent => "It is a brief with {{FIELDS}}: fill every field from the user's words, the material and the brand (`brand.json` if there is one), and do the work as the brief lays it out. What the user asks for wins over the template.\n",
        NoteFor::Coordinator => "It is a brief with {{FIELDS}}, and the message is work: plan the steps from it. Every step's agent is told of the brief too and reads it itself, so a step's prompt says which part of the brief is that step's, not the brief again.\n",
        NoteFor::Planner => "It is a brief with {{FIELDS}}, and the message is a job: plan the phases from the brief's own phases or parts, merging neighbours when it has more than a plan may have. You only plan: every phase's agent is told of the brief and does its part of it.\n",
    });
    text.push_str(
        "- Everything of one job in the brief (product, brand, market, language, occasion, copy, file names) is a field: fill it for this \
         job, and treat any concrete example you find as an example, never as content. Its structure, sizes, formats, deliveries, order \
         of work and checks hold unless the user's words change them.\n\
         - A field the user leaves open gets a sensible choice: list those as ASSUMPTION at the start of your answer. Never invent what \
         can be checked in the real world (prices, discounts, ratings, numbers, results, quotes, reviews, dates, deadlines, addresses, \
         phone numbers, web addresses, people's names): it comes from the user's words or the material, or it is left out, and you say \
         so.\n\
         - Where the brief says to stop and wait for the user, ask only if this message may ask; otherwise go on with the best choice and \
         say what you assumed. Parts that speak to the user (tips, \"going further\", follow-up messages to send) are not work for you.\n",
    );
    if t.generator {
        match making.pictures {
            Some(Pictures { by, per_message }) => text.push_str(&format!(
                "- The brief has prompts for an AI image or video tool. **Stills are made here**: the hub's `generate_image` has one picture \
                 made from your prompt by {by}'s own image tool, on the user's subscription (read the skill `image-generation` before the \
                 first one). Where the brief says the user generates a still, a key frame or a picture in their own tool, make it yourself: \
                 the brief's image prompt, filled for this job, is the picture's prompt, and the user's material goes in as references. \
                 This message may make {per_message} pictures before each further one asks the user, so list the ones the brief needs \
                 first and make no spare tries. Never text, a logo or the user's real product in a generated picture. Write every prompt \
                 into the brief's prompts file all the same. When `generate_image` answers that it cannot, hand that still over like a \
                 clip.\n\
                 - **Video clips, music and voices are never made from a prompt here.** Write those prompts to a file for the user, build \
                 in the apps everything that can be built there, and say plainly in your answer what the user still has to generate, with \
                 which prompt, and where to put the result.\n",
                by = crate::generate::generator_name(by)
            )),
            None => text.push_str(
                "- The brief has prompts for an AI image or video tool. CraftCrew makes no picture or video from a prompt here (no picture \
                 generator is installed and signed in on this computer, generating is turned off for this work, or the message is read \
                 only): write those prompts to a file for the user, build in the apps everything that can be built there, and say plainly \
                 in your answer what the user still has to generate, with which prompt, and where to put the result.\n",
            ),
        }
        text.push_str(
            "- What the user has to generate goes into `handoff.md`, one section per clip or still: a heading that starts with the name \
             its file gets (`## clip01 — <what it shows>`), a line with the tool's settings and the start frame, and the whole prompt in \
             a fenced block marked `prompt`, exactly as it is to be pasted. The user puts the results in `assets/takes/` in the session's \
             folder, named as their section (`clip01.mp4`, `clip01_takeB.mp4`): say so at the top of `handoff.md` and in your answer. \
             Where the brief names `takes/`, it is that folder. CraftCrew counts the files there against the sections and offers the \
             user to continue once they are in; never write into `assets/takes/` yourself.\n",
        );
    }
    text.push_str("- Write the copy in the language of the user's words unless they ask for another one.\n");
    text
}

/// The user's `request` with the template's note under it: one text, for where there is no task
/// to keep the template with.
pub fn shape(t: &Template, request: &str) -> String {
    format!("{}\n\n---\n{}", request.trim(), note(t, NoteFor::Agent, true, Making::default()).trim_end())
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
        assert!(t.plan_first && !t.generator);
        assert!(t.body.starts_with("Make a"));
        assert_eq!(t.fields(), ["PRODUCT", "BRAND"]);
    }

    #[test]
    fn refuses_what_is_not_a_template() {
        assert!(parse("x", "no frontmatter", false).unwrap_err().contains("frontmatter"));
        assert!(parse("x", "---\nname: a\n", false).unwrap_err().contains("closing"));
        assert!(parse("x", "---\ncategory: a\n---\nbody", false).unwrap_err().contains("no name"));
        assert!(parse("x", "---\nname: a\n---\n\n", false).unwrap_err().contains("no text"));
        assert!(parse("x", "---\nname: a\nplan_first: maybe\n---\nbody", false).unwrap_err().contains("plan_first"));
        // What people write in a frontmatter is read: yes, True, a YAML list, a space after ---.
        let loose = parse("x", "--- \nname: a\nplan_first: Yes\nskills: [\"spec-ad\", typography]\n---\nbody", false).unwrap();
        assert!(loose.plan_first);
        assert_eq!(loose.skills, ["spec-ad", "typography"]);
        // Prompts for an AI tool: by the brief's section, or as the frontmatter says.
        assert!(parse("x", "---\nname: a\n---\nDo it.\n\n### AI generator prompt\n\nA jar on a table.", false).unwrap().generator);
        assert!(!parse("x", "---\nname: a\ngenerator: false\n---\n### AI generator prompt\n\nA jar.", false).unwrap().generator);
        assert!(parse("x", "---\nname: a\ngenerator: true\n---\nPrompts for your video model.", false).unwrap().generator);
        assert!(parse("Bad Id", ONE, false).is_err());
        // No category: "Other".
        assert_eq!(parse("x", "---\nname: a\n---\nbody", false).unwrap().category, OTHER);
    }

    #[test]
    fn ids_come_from_file_names() {
        assert_eq!(id_of(Path::new("01-spec-ad/03-spec-fintech-card.md")).as_deref(), Some("spec-fintech-card"));
        assert_eq!(id_of(Path::new("my-poster.md")).as_deref(), Some("my-poster"));
        // Only a short number orders files: a year is part of the name. Any name becomes an id.
        assert_eq!(id_of(Path::new("2024-sale.md")).as_deref(), Some("2024-sale"));
        assert_eq!(id_of(Path::new("42.md")).as_deref(), Some("42"));
        assert_eq!(id_of(Path::new("My Poster_v2.md")).as_deref(), Some("my-poster-v2"));
        assert!(check_id(&id_of(Path::new("My Poster_v2.md")).unwrap()).is_ok());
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
    fn a_builtin_that_hands_prompts_to_an_ai_tool_says_so() {
        // CraftCrew makes no picture, video or music from a prompt. A brief that gives the user
        // prompts for a tool of their own is marked, so the picker and the agent say it plainly.
        let hands_over = ["### ai generator prompt", "prompts.md", "image tool", "video model", "music prompt", "in their own tool"];
        let all = builtin();
        for t in &all {
            let body = t.body.to_lowercase();
            if let Some(why) = hands_over.iter().find(|w| body.contains(**w)) {
                assert!(t.generator, "{} has \"{why}\" in its brief but is not marked `generator: true`", t.id);
            }
        }
        // Voice-overs are spoken by CraftCrew's own narrator: no tool of the user's is needed.
        assert!(all.iter().filter(|t| t.id.starts_with("voice-")).all(|t| !t.generator));
        // The list says so too: the description names the AI tool the user generates with.
        for t in all.iter().filter(|t| t.generator) {
            assert!(t.description.contains("AI"), "{} hands prompts to an AI tool but its description does not say so", t.id);
        }
        assert!(all.iter().any(|t| t.generator) && all.iter().any(|t| !t.generator));
        // Work made for phases fits a plan.
        assert!(all.iter().any(|t| t.plan_first));
    }

    /// The `## ` headings of a brief, in order.
    fn headings(body: &str) -> Vec<&str> {
        body.lines().filter_map(|l| l.strip_prefix("## ")).map(str::trim).collect()
    }

    /// Whether `word` is in `text` as a whole word (lowercase ASCII).
    fn has_word(text: &str, word: &str) -> bool {
        text.match_indices(word).any(|(i, _)| {
            let before = text[..i].chars().next_back().is_none_or(|c| !c.is_ascii_alphabetic());
            let after = text[i + word.len()..].chars().next().is_none_or(|c| !c.is_ascii_alphabetic());
            before && after
        })
    }

    #[test]
    fn every_builtin_template_is_generic_and_follows_the_shape() {
        // templates/README.md › Writing a template.
        const ORDER: [&[&str]; 5] = [&["Inputs"], &["Deliverables"], &["Work plan", "Phases"], &["Craft rules"], &["Checks"]];
        // One job's content, found in the library before: occasions, places, example products.
        const FIXED: [&str; 30] = [
            "ramadan",
            "ramazan",
            "eid",
            "bajram",
            "iftar",
            "suhoor",
            "mevlud",
            "jamaat",
            "sadaqa",
            "vaktija",
            "quran",
            "adhan",
            "christmas",
            "easter",
            "diwali",
            "hanukkah",
            "halloween",
            "valentine",
            "black friday",
            "cyber monday",
            "sarajevo",
            "bosnia",
            "bosnian",
            "km",
            "slusalice",
            "krema",
            "osnivac",
            "tegla",
            "ciscenje",
            "mnamaz",
        ];
        let mut problems = Vec::new();
        for t in builtin() {
            let id = &t.id;
            // Fields: UPPER_SNAKE only, no hints inside the braces.
            let mut rest = t.body.as_str();
            while let Some(start) = rest.find("{{") {
                let Some(len) = rest[start..].find("}}") else {
                    problems.push(format!("{id}: an unclosed {{{{"));
                    break;
                };
                let name = &rest[start + 2..start + len];
                if name.is_empty() || !name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_') {
                    problems.push(format!("{id}: the field {{{{{name}}}}} is not UPPER_SNAKE"));
                }
                rest = &rest[start + len + 2..];
            }
            // The sections, in order; nothing addressed to the user.
            let heads = headings(&t.body);
            let mut last = 0;
            for want in ORDER {
                match heads.iter().position(|h| want.contains(h)) {
                    Some(i) if i >= last => last = i,
                    Some(_) => problems.push(format!("{id}: ## {} is out of order", want[0])),
                    None => problems.push(format!("{id}: no ## {}", want.join(" / "))),
                }
            }
            for h in &heads {
                if ["going further", "follow-up messages", "tips"].contains(&h.to_lowercase().as_str()) {
                    problems.push(format!("{id}: ## {h} speaks to the user"));
                }
            }
            // Work made for phases fits a plan; other work has no phases.
            let phases = t.body.split("\n## Phases").nth(1).map(|s| s.split("\n## ").next().unwrap_or_default());
            match (t.plan_first, phases) {
                (true, Some(s)) => {
                    let n = s.lines().filter(|l| l.split_once(". **").is_some_and(|(n, _)| n.parse::<u32>().is_ok())).count();
                    if !(2..=craftcrew_proto::phases::MAX_PHASES).contains(&n) {
                        problems.push(format!("{id}: {n} phases (2 to {})", craftcrew_proto::phases::MAX_PHASES));
                    }
                }
                (true, None) => problems.push(format!("{id}: plan_first without ## Phases")),
                (false, Some(_)) => problems.push(format!("{id}: ## Phases without plan_first")),
                (false, None) => {}
            }
            // Generic, in English, self-contained.
            let all = format!("{}\n{}\n{}", t.name, t.description, t.body).to_lowercase();
            for w in FIXED {
                if has_word(&all, w) {
                    problems.push(format!("{id}: \"{w}\" is one job's content"));
                }
            }
            if let Some(c) = all.chars().find(|c| c.is_alphabetic() && !c.is_ascii()) {
                problems.push(format!("{id}: the letter {c:?} is not English"));
            }
            for (i, _) in all.match_indices("prompt ").chain(all.match_indices("template ")) {
                let after = &all[i..].split_once(' ').map(|(_, a)| a).unwrap_or_default();
                if after.starts_with(|c: char| c.is_ascii_digit()) {
                    problems.push(format!("{id}: refers to another template or prompt by number"));
                }
            }
            if t.generator && !t.body.contains("handoff.md") {
                problems.push(format!("{id}: hands prompts over without a handoff.md"));
            }
        }
        assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
    }

    /// A brief that exports a video or a sound file and speaks of its loudness names the step
    /// that reads it, in its checks: the hub's `media_run` with the media tools `probe` and
    /// `check`. The apps measure nothing of a finished file, so "measured loudness" alone is a
    /// check nobody can do (templates/README.md › Writing a template).
    #[test]
    fn a_builtin_that_asks_for_measured_sound_names_the_check() {
        let section = |body: &str, name: &str| -> String {
            let from = format!("\n## {name}\n");
            body.split_once(&from).map(|(_, rest)| rest.split("\n## ").next().unwrap_or_default().to_owned()).unwrap_or_default()
        };
        let mut problems = Vec::new();
        let mut named = 0;
        for t in builtin() {
            // Files this job writes; takes the user brings back are not its exports.
            let exports = section(&t.body, "Deliverables")
                .lines()
                .filter(|l| !l.contains("handoff.md") && !l.contains("takes/"))
                .any(|l| [".mp4", ".mov", ".webm", ".wav"].iter().any(|ending| l.contains(ending)));
            let all = format!("{}\n{}", t.description, t.body);
            if !exports || !(all.contains("LUFS") || all.to_lowercase().contains("loudness")) {
                continue;
            }
            let checks = section(&t.body, "Checks");
            match ["`media_run`", "`probe`", "`check`"].iter().find(|word| !checks.contains(**word)) {
                Some(word) => problems.push(format!("{}: its checks do not name {word}", t.id)),
                None => named += 1,
            }
        }
        assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
        assert!(named >= 100, "{named} briefs name the check");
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
        // Every category's templates are together, whatever a user's file did to one.
        let mut seen: Vec<&str> = Vec::new();
        for t in &all {
            if seen.last() != Some(&t.category.as_str()) {
                assert!(!seen.contains(&t.category.as_str()), "{} is listed twice", t.category);
                seen.push(&t.category);
            }
        }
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
        let later = note(&t, NoteFor::Agent, false, Making::default());
        assert!(
            later.contains("chosen with an earlier message") && later.contains("do not start the brief over") && !later.contains("Read it first"),
            "{later}"
        );
        let message = shape(&t, "  A spot for my perfume Noor.  ");
        assert!(
            message.starts_with(
                "A spot for my perfume Noor.\n\n---\n- The user sent this message with the template \"Hero reveal (15 s)\": `work/templates/spec-hero.md` in the session folder."
            ),
            "{message}"
        );
        assert!(message.contains("fill every field") && message.contains("ASSUMPTION") && message.contains("web addresses"), "{message}");
        assert!(message.contains("never as content") && !message.contains("AI image or video tool"), "{message}");
        // Each who works on the message is told its own part; prompts for an AI tool are handed over.
        let none = Making::default();
        assert!(
            note(&t, NoteFor::Coordinator, true, none).contains("plan the steps from it")
                && note(&t, NoteFor::Planner, true, none).contains("You only plan")
        );
        let generated = Template { generator: true, ..t.clone() };
        assert!(note(&generated, NoteFor::Agent, true, none).contains("CraftCrew makes no picture or video from a prompt"));
    }

    /// A `generator` brief with and without a picture generator: with one the stills are made
    /// through `generate_image` and only the clips are handed over; without one everything is.
    #[test]
    fn the_note_of_a_generator_brief_says_what_is_made_here() {
        let t = Template { generator: true, ..parse("spec-hero", ONE, true).unwrap() };
        let with = Making { pictures: Some(Pictures { by: AgentKind::Codex, per_message: 8 }) };
        for who in [NoteFor::Agent, NoteFor::Coordinator, NoteFor::Planner] {
            let made = note(&t, who, true, with);
            assert!(
                made.contains("**Stills are made here**") && made.contains("`generate_image`") && made.contains("Codex's own image tool"),
                "{made}"
            );
            assert!(made.contains("the skill `image-generation`") && made.contains("may make 8 pictures"), "{made}");
            assert!(made.contains("Never text, a logo or the user's real product in a generated picture"), "{made}");
            // It never says CraftCrew cannot make a picture, and the clips still go to the user.
            assert!(
                !made.contains("makes no picture") && made.contains("**Video clips, music and voices are never made from a prompt here.**"),
                "{made}"
            );
            assert!(made.contains("`handoff.md`") && made.contains("`assets/takes/`"), "{made}");

            let handed = note(&t, who, true, Making::default());
            assert!(handed.contains("CraftCrew makes no picture or video from a prompt here (no picture generator is installed"), "{handed}");
            assert!(!handed.contains("generate_image") && !handed.contains("Stills are made here"), "{handed}");
            assert!(handed.contains("`handoff.md`") && handed.contains("`assets/takes/`"), "{handed}");
        }
        // A later message of the same work is told the same.
        assert!(note(&t, NoteFor::Agent, false, with).contains("**Stills are made here**"));
        // A brief without such prompts says nothing of either.
        let plain = parse("spec-hero", ONE, true).unwrap();
        assert!(!note(&plain, NoteFor::Agent, true, with).contains("generate_image"));

        // What people read in the picker and in `craftcrew templates`.
        assert_eq!(generator_note(None), NO_GENERATOR_NOTE);
        let here = generator_note(Some(AgentKind::Codex));
        assert!(here.starts_with("Its pictures are made here, with Codex's own image tool on your subscription"), "{here}");
        assert!(here.contains("Video clips and music need your own AI tool") && !here.contains("makes no picture"), "{here}");
    }
}
