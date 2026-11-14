//! `templates.list`, `templates.get`, and what a template adds to `sessions.send`: its brief in
//! the session folder, the note in the message and its skills ([`craftcrew_core::templates`]).

use craftcrew_core::config::Config;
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

/// The skills a message with `t` gets: `chosen` (the message's or the session's list; `None`: the
/// enabled ones) with the template's added. `None` while that changes nothing. A skill the
/// template names that does not exist is left out with a warning.
pub fn skills(d: &Daemon, config: &Config, chosen: Option<Vec<String>>, t: &Template, warnings: &mut Vec<String>) -> Option<Vec<String>> {
    let (known, _) = craftcrew_core::skills::load(&d.paths.dir(Dir::Skills));
    let mut wanted = Vec::new();
    for name in &t.skills {
        if known.iter().any(|k| &k.name == name) {
            wanted.push(name.clone());
        } else {
            warnings.push(format!("the template \"{}\" names the skill \"{name}\", which does not exist; left out", t.id));
        }
    }
    let had = chosen.is_some();
    let mut list = chosen.unwrap_or_else(|| known.iter().filter(|k| !config.skills.disabled.contains(&k.name)).map(|k| k.name.clone()).collect());
    let mut added = false;
    for name in wanted {
        if !list.contains(&name) {
            list.push(name);
            added = true;
        }
    }
    (had || added).then_some(list)
}
