//! `templates.list`, `templates.get`, and what a template adds to `sessions.send`: its brief in
//! the session folder, the note in the message and its skills ([`craftcrew_core::templates`]).

use craftcrew_core::paths::Dir;
use craftcrew_core::templates::{self, Template};
use craftcrew_proto::ipc::TemplateInfo;

use crate::Daemon;

/// `maker`: who makes pictures on this computer now ([`crate::generate::maker`]).
fn info(t: Template, body: bool, maker: Option<craftcrew_proto::AgentKind>) -> TemplateInfo {
    TemplateInfo {
        generator_note: t.generator.then(|| templates::generator_note(maker)),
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
    let maker = crate::generate::maker(d);
    all.into_iter().map(|t| info(t, false, maker)).collect()
}

/// `templates.get`: one template with its brief.
pub fn get(d: &Daemon, id: &str) -> Result<TemplateInfo, String> {
    find(d, id).map(|t| info(t, true, crate::generate::maker(d)))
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

/// What `task`'s agent is told of the template its message goes with (`who` it is): the brief
/// and how to use it on the message that took the template, that the work goes on with it on
/// every later one.
pub(crate) fn note_of(d: &Daemon, task: &craftcrew_core::repo::Task, who: craftcrew_core::templates::NoteFor) -> Option<String> {
    let t = of_task(d, task)?;
    let mine = crate::sessions::message_key_of(task);
    // An earlier message of the session worked with the same template (a plan only plans: its
    // first phase still fills the brief).
    let earlier = task.crew_session.as_deref().is_some_and(|s| {
        d.db.with(|c| craftcrew_core::repo::session_tasks(c, s)).unwrap_or_default().iter().any(|o| {
            o.created_at <= task.created_at
                && o.id != task.id
                && o.template.as_deref() == Some(t.id.as_str())
                && crate::sessions::message_key_of(o) != mine
                && !crate::phases::part_of(o).is_some_and(|p| p.kind == craftcrew_proto::ipc::PhasePartKind::Plan)
        })
    });
    // Only a brief with prompts for an AI tool is told what is made here: nothing is asked of
    // the CLIs for the others.
    let making = if t.generator { crate::generate::making(d, task) } else { craftcrew_core::templates::Making::default() };
    Some(craftcrew_core::templates::note(&t, who, !earlier, making))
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

/// The skills the template `task` was sent with names: they are the message's, whatever the
/// session chose and whatever is turned off by default, and only for the tasks of that message
/// (the session's own choice stays as it is). None without a template.
pub(crate) fn skills_of(d: &Daemon, task: &craftcrew_core::repo::Task) -> Vec<String> {
    if let Some(t) = of_task(d, task) {
        return t.skills;
    }
    // A crew's answer goes on in its coordinator's conversation and has no template of its own:
    // it keeps the skills the coordinator planned with.
    if task.crew_role.as_deref() != Some(crate::crew::MERGE) {
        return Vec::new();
    }
    let (Some(session), mine) = (task.crew_session.as_deref(), crate::sessions::message_key_of(task)) else { return Vec::new() };
    let tasks = d.db.with(|c| craftcrew_core::repo::session_tasks(c, session)).unwrap_or_default();
    tasks
        .iter()
        .filter(|o| o.template.is_some() && crate::sessions::message_key_of(o) == mine)
        .find_map(|o| of_task(d, o))
        .map(|t| t.skills)
        .unwrap_or_default()
}
