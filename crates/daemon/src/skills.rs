//! The skills of a task, the user's own skill libraries and the preview of a choice
//! (`skills.discover`, `skills.import`, `skills.preview`). Which skills fit is decided in
//! `craftcrew_core::skills::choose`; a library skill a session chose is added here.

use std::collections::BTreeSet;

use craftcrew_core::config::{Config, load_config};
use craftcrew_core::paths::{Dir, user_home};
use craftcrew_core::skill_sources::{self, Source};
use craftcrew_core::skills::{self, Chosen, Request, Skill};
use craftcrew_proto::CraftApp;
use craftcrew_proto::skills::{PreviewSkill, SkillImported, SkillWhy, SkillsFound, SkillsPreview};
use serde::Deserialize;

use crate::Daemon;

/// `[skills] sources` as folders; none when the user's home is not known.
pub(crate) fn sources(config: &Config) -> Vec<Source> {
    match user_home() {
        Ok(home) => skill_sources::sources(&config.skills.sources, &home),
        Err(_) => Vec::new(),
    }
}

/// The names a library skill may not take for its copy: the built-in ones and the user's own.
fn taken(all: &[Skill]) -> BTreeSet<String> {
    all.iter().map(|s| s.name.clone()).collect()
}

/// What a task is given, and what of a session's choice could not be.
pub(crate) struct Picked {
    pub chosen: Chosen,
    /// How many skills there were to choose from.
    pub of: usize,
    /// Library skills of the session's choice that are gone or no longer text, each with why.
    pub left_out: Vec<String>,
}

/// What a choice is made for.
pub(crate) struct Ask<'a> {
    /// The session's choice (`None`: the default ones): names, `builtin:<name>` and library ids.
    pub session: Option<&'a [String]>,
    pub template: &'a [String],
    pub wanted: &'a [String],
    pub apps: &'a [CraftApp],
    pub prompt: &'a str,
}

/// The skills for `ask`: the ones `skills::choose` gives for the plain names of the session's
/// choice, then the library skills it names (`claude:x`), each as CraftCrew's own copy of it. A
/// library skill names no companions: its text is the user's, and a word in backticks there is
/// not a pointer to one of CraftCrew's skills.
pub(crate) fn pick(d: &Daemon, config: &Config, ask: &Ask<'_>) -> Picked {
    let (mut all, _) = skills::load(&d.paths.dir(Dir::Skills));
    let taken = taken(&all);
    let (mut names, mut library) = (Vec::new(), Vec::new());
    for entry in ask.session.unwrap_or_default() {
        match skill_sources::split_id(entry) {
            // The built-in one by its full id, also when the user has their own of that name.
            Some((skill_sources::BUILTIN, name)) => {
                if let Some(builtin) = skills::builtin().into_iter().find(|s| s.name == name) {
                    all.retain(|s| s.name != name);
                    all.push(builtin);
                }
                names.push(name.to_owned());
            }
            Some(_) => library.push(entry.as_str()),
            None => names.push(entry.clone()),
        }
    }
    let request = Request {
        session: ask.session.map(|_| names.as_slice()),
        template: ask.template,
        wanted: ask.wanted,
        apps: ask.apps,
        prompt: ask.prompt,
        disabled: &config.skills.disabled,
    };
    let mut chosen = skills::choose(&all, &request);
    let mut left_out = Vec::new();
    if !library.is_empty() {
        let sources = sources(config);
        for id in library {
            match skill_sources::load(&sources, id, None, &taken) {
                Ok((skill, _)) if chosen.skills.iter().any(|s| s.name == skill.name) => {
                    left_out.push(format!("{id}: a skill named {} is given already", skill.name))
                }
                Ok((skill, _)) => chosen.skills.push(skill),
                Err(e) => left_out.push(e),
            }
        }
    }
    Picked { chosen, of: all.len(), left_out }
}

/// `skills.discover`: the skills of the user's libraries, read only.
pub fn discover(d: &Daemon) -> Result<SkillsFound, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let (all, _) = skills::load(&d.paths.dir(Dir::Skills));
    Ok(skill_sources::discover(&sources(&config), &taken(&all)))
}

/// `skills.import {id, name?}`: a text skill of a library copied to `~/.craftcrew/skills`.
pub fn import(d: &Daemon, id: &str, name: Option<&str>) -> Result<SkillImported, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let own = d.paths.dir(Dir::Skills);
    std::fs::create_dir_all(&own).map_err(|e| format!("{}: {e}", own.display()))?;
    let (all, _) = skills::load(&own);
    let imported = skill_sources::import(&sources(&config), id.trim(), name.map(str::trim).filter(|n| !n.is_empty()), &own, &taken(&all))?;
    log::info!("skill {id} imported as {} ({})", imported.name, imported.path);
    Ok(imported)
}

/// A session's choice as it is kept: without repeats, each a skill there is — a name, the full id
/// of a built-in one (`builtin:<name>`, kept as its name unless the user has their own of that
/// name) or a text skill of a library (`claude:<name>`).
pub(crate) fn check_choice(d: &Daemon, list: Vec<String>) -> Result<Vec<String>, String> {
    let (known, _) = skills::load(&d.paths.dir(Dir::Skills));
    let mut library: Option<Vec<Source>> = None;
    let mut out: Vec<String> = Vec::new();
    for entry in list.into_iter().map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()) {
        let kept = match skill_sources::split_id(&entry) {
            Some((skill_sources::BUILTIN, name)) => {
                if !skills::builtin().iter().any(|s| s.name == name) {
                    return Err(format!("no built-in skill \"{name}\" (`craftcrew skills list`)"));
                }
                if known.iter().any(|k| k.name == name && !k.builtin) { entry } else { name.to_owned() }
            }
            Some(_) => {
                if library.is_none() {
                    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
                    library = Some(sources(&config));
                }
                skill_sources::check(library.as_deref().unwrap_or_default(), &entry)?;
                entry
            }
            None => {
                if !known.iter().any(|k| k.name == entry) {
                    let names: Vec<&str> = known.iter().map(|k| k.name.as_str()).collect();
                    return Err(format!("no skill \"{entry}\"; there are: {}", names.join(", ")));
                }
                entry
            }
        };
        if !out.contains(&kept) {
            out.push(kept);
        }
    }
    Ok(out)
}

/// `skills.preview`.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PreviewParams {
    /// The apps the message may use.
    pub apps: Vec<CraftApp>,
    /// Its words.
    pub prompt: String,
    /// Its template.
    pub template: Option<String>,
    /// A session: its choice of skills and its narrator count, unless `skills` says otherwise.
    pub session: Option<String>,
    /// A choice to try (as `sessions.set_skills` takes it); with `default`, no choice.
    pub skills: Option<Vec<String>>,
    /// Try the default ones, whatever the session chose.
    pub default: bool,
}

/// `skills.preview`: the skills a message with these apps, words and template would be given, each
/// with why, as the runner would choose them (`pick`). Nothing is copied.
pub fn preview(d: &Daemon, p: &PreviewParams) -> Result<SkillsPreview, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let session = match p.session.as_deref() {
        Some(id) => Some(crate::sessions::session(d, id)?),
        None => None,
    };
    let choice: Option<Vec<String>> = match (&p.skills, p.default) {
        (_, true) => None,
        (Some(list), _) => Some(check_choice(d, list.clone())?),
        (None, _) => session.as_ref().and_then(|s| s.skills.clone()),
    };
    let template = match p.template.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        Some(id) => crate::templates::find(d, id)?.skills,
        None => Vec::new(),
    };
    let wanted: Vec<String> = session.as_ref().and_then(|s| s.narrator.as_ref()).map(|_| "voice-over".to_owned()).into_iter().collect();
    let picked = pick(d, &config, &Ask { session: choice.as_deref(), template: &template, wanted: &wanted, apps: &p.apps, prompt: &p.prompt });
    let names: Vec<&str> = choice
        .iter()
        .flatten()
        .map(|n| skill_sources::split_id(n).filter(|(s, _)| *s == skill_sources::BUILTIN).map_or(n.as_str(), |(_, name)| name))
        .collect();
    let library: Vec<&String> =
        choice.iter().flatten().filter(|n| skill_sources::split_id(n).is_some_and(|(s, _)| s != skill_sources::BUILTIN)).collect();
    let taken = taken(&skills::load(&d.paths.dir(Dir::Skills)).0);
    let why = |skill: &Skill| -> SkillWhy {
        let name = skill.name.as_str();
        if let Some((_, by)) = picked.chosen.added.iter().find(|(n, _)| n == name) {
            SkillWhy::Companion { by: by.clone() }
        } else if names.contains(&name)
            || library.iter().any(|id| skill_sources::split_id(id).is_some_and(|(s, n)| skill_sources::installed_as(s, n, &taken) == name))
        {
            SkillWhy::Session
        } else if template.iter().any(|t| t == name) {
            SkillWhy::Template
        } else if skills::CORE.contains(&name) {
            SkillWhy::Core
        } else if wanted.iter().any(|w| w == name) {
            SkillWhy::Narrator
        } else if !skill.builtin {
            SkillWhy::Own
        } else {
            SkillWhy::Fits
        }
    };
    Ok(SkillsPreview {
        skills: picked.chosen.skills.iter().map(|s| PreviewSkill { name: s.name.clone(), description: s.description.clone(), why: why(s) }).collect(),
        chars: skills::listing(&picked.chosen.skills),
        budget: skills::LISTING_BUDGET,
        of: picked.of,
        left_out: picked.left_out,
    })
}
