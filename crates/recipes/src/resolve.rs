//! A step made concrete for running (or for `--dry-run`): the variables a run gets, the
//! instances of a `foreach` step, and the step's texts with the templates filled in.

use std::collections::{BTreeMap, BTreeSet};

use orkestar_proto::CraftApp;
use serde_json::Value;

use crate::model::{Foreach, Recipe, Step, StepKind};
use crate::template::{Ref, render};
use crate::validate::foreach_apps;

/// The variables of a run: the ones given, the defaults for the rest. One the recipe does not
/// have, or one without a value, is an error (Serbian).
pub fn resolve_vars(recipe: &Recipe, given: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>, String> {
    if let Some(unknown) = given.keys().find(|k| !recipe.vars.contains_key(*k)) {
        let known: Vec<&str> = recipe.vars.keys().map(String::as_str).collect();
        let known = if known.is_empty() { "nijednu".to_owned() } else { known.join(", ") };
        return Err(format!("Recept „{}“ nema promenljivu `{unknown}` (ima: {known})", recipe.name));
    }
    let mut out = BTreeMap::new();
    for (name, var) in &recipe.vars {
        match given.get(name).or(var.default.as_ref()) {
            Some(v) => {
                out.insert(name.clone(), v.clone());
            }
            None => {
                let what = var.description.as_deref().map(|d| format!(" ({d})")).unwrap_or_default();
                return Err(format!("Promenljiva `{name}`{what} nije zadata: `--var {name}=…`"));
            }
        }
    }
    Ok(out)
}

/// What a finished step passes on: its output and its files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Passed {
    pub output: String,
    pub files: Vec<String>,
}

/// What a run's templates are filled in from.
#[derive(Debug, Clone, Copy)]
pub struct Env<'a> {
    pub vars: &'a BTreeMap<String, String>,
    /// The steps that ended (done, or failed with `on_fail = "continue"`: empty).
    pub passed: &'a BTreeMap<String, Passed>,
    pub installed: &'a BTreeSet<CraftApp>,
    /// `{{workspace}}`: `~/Orkestar`, absolute.
    pub workspace: &'a str,
}

/// [`Env`] for one instance of a step.
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    pub env: Env<'a>,
    /// `{{app}}`: the app of this instance of a `foreach` over apps.
    pub app: Option<CraftApp>,
    /// `{{item}}`: the value of this instance of a `foreach` (an app's name in one over apps).
    pub item: Option<&'a str>,
}

/// One run of a step: a `foreach` step has one per app or value.
#[derive(Debug, Clone, PartialEq)]
pub struct Instance {
    /// The app of a `foreach` instance over apps.
    pub each: Option<CraftApp>,
    /// The value of a `foreach` instance (also the app's name).
    pub item: Option<String>,
    /// The apps it works in.
    pub apps: Vec<CraftApp>,
    /// [agent] The prompt.
    pub prompt: Option<String>,
    /// [agent] The file copied into the task folder.
    pub input: Option<String>,
    /// [app] The command and its params.
    pub command: Option<String>,
    pub params: serde_json::Map<String, Value>,
    /// [transfer]
    pub from: Option<CraftApp>,
    pub to: Option<CraftApp>,
    pub format: Option<String>,
}

fn fill(text: &str, ctx: &Context<'_>) -> Result<String, String> {
    render(text, |r| match r {
        Ref::Var(name) => ctx.env.vars.get(name).cloned(),
        Ref::Output(id) => ctx.env.passed.get(id).map(|p| p.output.clone()),
        Ref::Files(id) => ctx.env.passed.get(id).map(|p| p.files.join("\n")),
        Ref::App => ctx.app.map(|a| a.as_str().to_owned()),
        Ref::Item => ctx.item.map(str::to_owned),
        Ref::Workspace => Some(ctx.env.workspace.to_owned()),
    })
}

/// A parameter filled in. A value that is one template and nothing else (`scale = "{{item}}"`)
/// gives a number when it fills in to one, so a command gets `2`, not `"2"`.
fn fill_value(v: &Value, ctx: &Context<'_>) -> Result<Value, String> {
    Ok(match v {
        Value::String(s) => {
            let filled = fill(s, ctx)?;
            let whole = s.trim().starts_with("{{") && s.trim().ends_with("}}") && s.matches("{{").count() == 1;
            match filled.trim().parse::<serde_json::Number>() {
                Ok(n) if whole => Value::Number(n),
                _ => Value::String(filled),
            }
        }
        Value::Array(items) => Value::Array(items.iter().map(|i| fill_value(i, ctx)).collect::<Result<_, _>>()?),
        Value::Object(map) => Value::Object(map.iter().map(|(k, i)| Ok((k.clone(), fill_value(i, ctx)?))).collect::<Result<_, String>>()?),
        other => other.clone(),
    })
}

fn app(id: &str, text: &str, ctx: &Context<'_>) -> Result<CraftApp, String> {
    let filled = fill(text, ctx)?;
    filled.trim().parse().map_err(|_| format!("Korak `{id}`: „{filled}“ nije aplikacija"))
}

/// `step` for `ctx`, its templates filled in.
pub fn instance(step: &Step, ctx: &Context<'_>) -> Result<Instance, String> {
    let id = step.id.as_str();
    let item = ctx.item.map(str::to_owned);
    // A summary works in no app.
    if step.kind == StepKind::Summary {
        return Ok(Instance {
            each: None,
            item,
            apps: Vec::new(),
            prompt: None,
            input: None,
            command: None,
            params: serde_json::Map::new(),
            from: None,
            to: None,
            format: None,
        });
    }
    let text = |t: &Option<String>| t.as_deref().map(|t| fill(t, ctx)).transpose();
    let one = |t: &Option<String>| -> Result<Option<CraftApp>, String> {
        match t {
            Some(t) => app(id, t, ctx).map(Some),
            None => Ok(ctx.app),
        }
    };
    let mut apps: Vec<CraftApp> = step.apps.iter().map(|a| app(id, a, ctx)).collect::<Result<_, _>>()?;
    let (from, to, single) = match step.kind {
        StepKind::Agent | StepKind::Summary => (None, None, None),
        StepKind::App => (None, None, one(&step.app)?),
        StepKind::Transfer => (one(&step.from)?, one(&step.to)?, None),
    };
    if apps.is_empty() {
        apps = match step.kind {
            StepKind::Agent | StepKind::Summary => ctx.app.into_iter().collect(),
            StepKind::App => single.into_iter().collect(),
            StepKind::Transfer => from.into_iter().chain(to.filter(|t| Some(*t) != from)).collect(),
        };
    }
    if apps.is_empty() {
        return Err(format!("Korak `{id}` nema aplikaciju"));
    }
    let params = match &step.params {
        Some(p) => match fill_value(&Value::Object(p.clone()), ctx)? {
            Value::Object(map) => map,
            _ => serde_json::Map::new(),
        },
        None => serde_json::Map::new(),
    };
    Ok(Instance {
        each: ctx.app,
        item,
        apps,
        prompt: text(&step.prompt)?,
        input: text(&step.input)?,
        command: text(&step.command)?,
        params,
        from,
        to,
        format: text(&step.format)?,
    })
}

/// The values of a `foreach` over a list (`"{{vars.velicine}}"` → `1, 2`): split at commas and
/// spaces.
pub fn foreach_values(step: &Step, env: &Env<'_>) -> Result<Option<Vec<String>>, String> {
    let Some(Foreach::Values(text)) = &step.foreach else { return Ok(None) };
    let filled = fill(text, &Context { env: *env, app: None, item: None })?;
    Ok(Some(filled.split(|c: char| c == ',' || c.is_whitespace()).map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned).collect()))
}

/// Every instance of `step` on this Mac: one, one per installed app of its `foreach` over apps,
/// or one per value of its `foreach` over a list.
pub fn instances(step: &Step, env: &Env<'_>) -> Result<Vec<Instance>, String> {
    if let Some(values) = foreach_values(step, env)? {
        return values.iter().map(|v| instance(step, &Context { env: *env, app: None, item: Some(v) })).collect();
    }
    match foreach_apps(step, env.installed) {
        Some(apps) => apps.into_iter().map(|a| instance(step, &Context { env: *env, app: Some(a), item: Some(a.as_str()) })).collect(),
        None => Ok(vec![instance(step, &Context { env: *env, app: None, item: None })?]),
    }
}

/// For `--dry-run`: what each earlier step will pass on, as words.
pub fn placeholders(recipe: &Recipe) -> BTreeMap<String, Passed> {
    recipe
        .steps
        .iter()
        .map(|s| (s.id.clone(), Passed { output: format!("‹izlaz koraka {}›", s.id), files: vec![format!("‹fajlovi koraka {}›", s.id)] }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::load;

    const RECIPE: &str = r#"
name = "r"
[vars.ime]
[vars.boja]
default = "plava"
[[steps]]
id = "izvoz"
kind = "app"
foreach = ["vectorcraft", "photocraft", "filmcraft"]
command = "file.export"
params = { path = "/r/{{vars.ime}}-{{app}}.png", list = ["{{vars.boja}}"] }
[[steps]]
id = "opis"
kind = "agent"
apps = ["designcraft"]
needs = ["izvoz"]
prompt = "Fajlovi:\n{{steps.izvoz.files}}\nRekli su: {{steps.izvoz.output}}"
[[steps]]
id = "prenos"
kind = "transfer"
from = "photocraft"
to = "vectorcraft"
format = "png"
"#;

    #[test]
    fn variables_given_defaulted_or_missing() {
        let r = load(RECIPE, None).unwrap().0;
        let given = [("ime".to_owned(), "logo".to_owned())].into();
        assert_eq!(resolve_vars(&r, &given).unwrap(), [("boja".to_owned(), "plava".to_owned()), ("ime".to_owned(), "logo".to_owned())].into());
        assert_eq!(resolve_vars(&r, &BTreeMap::new()).unwrap_err(), "Promenljiva `ime` nije zadata: `--var ime=…`");
        let extra = [("ime".to_owned(), "x".to_owned()), ("nema".to_owned(), "y".to_owned())].into();
        assert_eq!(resolve_vars(&r, &extra).unwrap_err(), "Recept „r“ nema promenljivu `nema` (ima: boja, ime)");
    }

    #[test]
    fn instances_with_templates_filled_in() {
        let r = load(RECIPE, None).unwrap().0;
        let vars = [("ime".to_owned(), "logo".to_owned()), ("boja".to_owned(), "plava".to_owned())].into();
        let installed = [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::DesignCraft].into();
        let none = BTreeMap::new();
        let env = |passed| Env { vars: &vars, passed, installed: &installed, workspace: "/w" };
        // One per installed app of the `foreach`.
        let izvoz = instances(&r.steps[0], &env(&none)).unwrap();
        assert_eq!(izvoz.iter().map(|i| i.apps.clone()).collect::<Vec<_>>(), [vec![CraftApp::VectorCraft], vec![CraftApp::PhotoCraft]]);
        assert_eq!(izvoz[1].params["path"], "/r/logo-photocraft.png");
        assert_eq!(izvoz[1].params["list"][0], "plava");
        // What the step before passed on.
        let passed = [("izvoz".to_owned(), Passed { output: "OK".into(), files: vec!["/r/a.png".into(), "/r/b.png".into()] })].into();
        let opis = instances(&r.steps[1], &env(&passed)).unwrap();
        assert_eq!(opis[0].prompt.as_deref(), Some("Fajlovi:\n/r/a.png\n/r/b.png\nRekli su: OK"));
        assert!(instances(&r.steps[1], &env(&none)).unwrap_err().contains("{{steps.izvoz.files}} nema vrednost"));
        let prenos = instances(&r.steps[2], &env(&none)).unwrap();
        assert_eq!((prenos[0].from, prenos[0].to, prenos[0].apps.len()), (Some(CraftApp::PhotoCraft), Some(CraftApp::VectorCraft), 2));
        // Dry run: words in place of outputs.
        let words = placeholders(&r);
        let dry = instances(&r.steps[1], &env(&words)).unwrap();
        assert!(dry[0].prompt.as_deref().unwrap().contains("‹fajlovi koraka izvoz›"));
    }
}
