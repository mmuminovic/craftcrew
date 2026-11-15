//! `templates.list`, `templates.get`, and what a template adds to `sessions.send`: its brief in
//! the session folder, the note in the message and its skills ([`craftcrew_core::templates`]).

use craftcrew_core::paths::Dir;
use craftcrew_core::templates::{self, Template};
use craftcrew_proto::ipc::TemplateInfo;

use crate::Daemon;

fn info(t: Template, body: bool) -> TemplateInfo {
    TemplateInfo {
        fields: t.fields(),
        body: body.then(|| t.body.clone()),
        id: t.id,
        name: t.name,
        category: t.category,
        description: t.description,
        skills: t.skills,
        plan_first: t.plan_first,
        generator: t.generator,
        builtin: t.builtin,
    }
}

/// `templates.list`: every template, built-in and the user's, in the order they are listed in
/// (without their briefs).
pub fn list(d: &Daemon) -> Vec<TemplateInfo> {
    let (all, _) = templates::load(&d.paths.dir(Dir::Templates));
    all.into_iter().map(|t| info(t, false)).collect()
}

/// `templates.get`: one template with its brief.
pub fn get(d: &Daemon, id: &str) -> Result<TemplateInfo, String> {
    find(d, id).map(|t| info(t, true))
}

/// The template `id`, or what there is.
pub fn find(d: &Daemon, id: &str) -> Result<Template, String> {
    templates::find(&d.paths.dir(Dir::Templates), id)
}

/// `templates.problems`: the user's template files that were left out, each with why.
pub fn problems(d: &Daemon) -> Vec<String> {
    templates::load(&d.paths.dir(Dir::Templates)).1
}

/// The template a task was sent with (`tasks.template`); `None`: none, or it is gone since.
pub(crate) fn of_task(d: &Daemon, task: &craftcrew_core::repo::Task) -> Option<Template> {
    let id = task.template.as_deref()?;
    find(d, id).map_err(|e| log::warn!("task {}: {e}", task.id)).ok()
}

/// What a message sent with `t` says may not be what was meant: a skill the template names that
/// does not exist (it is left out).
pub fn warnings(d: &Daemon, t: &Template) -> Vec<String> {
    let (known, _) = craftcrew_core::skills::load(&d.paths.dir(Dir::Skills));
    t.skills
        .iter()
        .filter(|name| !known.iter().any(|k| &k.name == *name))
        .map(|name| format!("the template \"{}\" names the skill \"{name}\", which does not exist; left out", t.id))
        .collect()
}

/// `given` with the skills of the template `task` was sent with: the template's skills are the
/// message's, whatever the session chose and whatever is turned off by default, and only for the
/// tasks of that message (the session's own choice stays as it is).
pub(crate) fn with_skills(
    d: &Daemon,
    task: &craftcrew_core::repo::Task,
    all: &[craftcrew_core::skills::Skill],
    mut given: Vec<craftcrew_core::skills::Skill>,
) -> Vec<craftcrew_core::skills::Skill> {
    let Some(t) = of_task(d, task) else { return given };
    for name in &t.skills {
        if !given.iter().any(|s| &s.name == name)
            && let Some(skill) = all.iter().find(|s| &s.name == name)
        {
            log::info!("task {}: skill {name} added for the template {}", task.id, t.id);
            given.push(skill.clone());
        }
    }
    given
}
