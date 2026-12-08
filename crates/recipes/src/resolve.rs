//! A step made concrete for running (or for `--dry-run`): the variables a run gets, the
//! instances of a `foreach` step, whether its `when` holds, and the step's texts with the
//! templates filled in.

use std::collections::{BTreeMap, BTreeSet};

use craftcrew_proto::CraftApp;
use serde_json::Value;

use crate::model::{Foreach, Recipe, Step, StepKind, VarKind};
use crate::template::{Ref, refs, render};
use crate::validate::foreach_apps;

/// The variables of a run: the ones given, the defaults for the rest. One the recipe does not
/// have, or one without a value, is an error (for people).
pub fn resolve_vars(recipe: &Recipe, given: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>, String> {
    if let Some(unknown) = given.keys().find(|k| !recipe.vars.contains_key(*k)) {
        let known: Vec<&str> = recipe.vars.keys().map(String::as_str).collect();
        let known = if known.is_empty() { "none".to_owned() } else { known.join(", ") };
        return Err(format!("The recipe \"{}\" has no variable `{unknown}` (it has: {known})", recipe.name));
    }
    let mut out = BTreeMap::new();
    for (name, var) in &recipe.vars {
        match given.get(name).or(var.default.as_ref()) {
            Some(v) => {
                if var.kind == VarKind::Choice && !var.choices.iter().any(|c| c == v.trim()) {
                    return Err(format!("The variable `{name}` is one of {}, not \"{v}\"", var.choices.join(", ")));
                }
                out.insert(name.clone(), if var.kind == VarKind::Text { v.clone() } else { v.trim().to_owned() });
            }
            None => {
                let what = var.description.as_deref().map(|d| format!(" ({d})")).unwrap_or_default();
                return Err(format!("The variable `{name}`{what} is not given: `--var {name}=…`"));
            }
        }
    }
    Ok(out)
}

/// The `file` and `folder` variables of a run, checked: each a whole path of a file (a folder)
/// that is there. One left empty (its default) is not checked: the recipe decides what that
/// means (`when`). The paths, for the daemon to let the recipe's tool steps read them.
pub fn path_vars(recipe: &Recipe, vars: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (name, var) in recipe.vars.iter().filter(|(_, v)| v.kind.is_path()) {
        let Some(value) = vars.get(name).map(|v| v.trim()).filter(|v| !v.is_empty()) else { continue };
        let path = std::path::Path::new(value);
        let what = var.kind.as_str();
        if !path.is_absolute() {
            return Err(format!("The variable `{name}` is a {what}: give its whole path, not \"{value}\""));
        }
        let there = if var.kind == VarKind::Folder { path.is_dir() } else { path.is_file() };
        if !there {
            let found = if path.exists() { format!("is not a {what}") } else { "is not there".to_owned() };
            return Err(format!("The variable `{name}` is a {what}, and {value} {found}"));
        }
        out.push(value.to_owned());
    }
    Ok(out)
}

/// What a finished step passes on: its output, its files and the folder they are in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Passed {
    pub output: String,
    pub files: Vec<String>,
    /// The folder of the step's task (of its first one, when it had several); empty when it
    /// started none.
    pub folder: String,
}

/// What a run's templates are filled in from.
#[derive(Debug, Clone, Copy)]
pub struct Env<'a> {
    pub vars: &'a BTreeMap<String, String>,
    /// The steps that ended (done, or failed with `on_fail = "continue"`: empty).
    pub passed: &'a BTreeMap<String, Passed>,
    pub installed: &'a BTreeSet<CraftApp>,
    /// `{{workspace}}`: `~/CraftCrew`, absolute.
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
    /// `{{index}}`: which instance of the `foreach` this is, from 1.
    pub index: Option<usize>,
}

/// One run of a step: a `foreach` step has one per app, value or file.
#[derive(Debug, Clone, Default, PartialEq)]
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
    /// [tool] The hub tool (`media_run`, `image_info`), the media tool it runs and the
    /// arguments.
    pub tool: Option<String>,
    pub run: Option<String>,
    pub arguments: serde_json::Map<String, Value>,
    /// [agent, tool] The material: files and folders.
    pub folders: Vec<String>,
}

impl Instance {
    /// [tool] The call as the hub takes it: the tool and its arguments (`media_run` with the
    /// media tool and that tool's arguments).
    pub fn call(&self) -> (String, Value) {
        let tool = self.tool.clone().unwrap_or_default();
        let arguments = Value::Object(self.arguments.clone());
        match &self.run {
            Some(run) => (tool, serde_json::json!({"tool": run, "arguments": arguments})),
            None => (tool, arguments),
        }
    }

    /// [tool] The call in one line, for a dry run and a task's row: `media_run cut {…}`.
    pub fn call_text(&self) -> String {
        let tool = self.tool.as_deref().unwrap_or("?");
        let arguments = Value::Object(self.arguments.clone());
        match &self.run {
            Some(run) => format!("{tool} {run} {arguments}"),
            None => format!("{tool} {arguments}"),
        }
    }
}

/// The last part of a path, and that without its extension.
fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}

fn file_stem(path: &str) -> String {
    std::path::Path::new(path).file_stem().map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}

fn fill(text: &str, ctx: &Context<'_>) -> Result<String, String> {
    render(text, |r| match r {
        Ref::Var(name) => ctx.env.vars.get(name).cloned(),
        Ref::Output(id) => ctx.env.passed.get(id).map(|p| p.output.clone()),
        Ref::Files(id) => ctx.env.passed.get(id).map(|p| p.files.join("\n")),
        Ref::Folder(id) => ctx.env.passed.get(id).map(|p| p.folder.clone()),
        Ref::App => ctx.app.map(|a| a.as_str().to_owned()),
        Ref::Item => ctx.item.map(str::to_owned),
        Ref::ItemName => ctx.item.map(file_name),
        Ref::ItemStem => ctx.item.map(file_stem),
        Ref::Index => ctx.index.map(|n| n.to_string()),
        Ref::Workspace => Some(ctx.env.workspace.to_owned()),
    })
}

/// Is `text` one template and nothing else (`"{{item}}"`)?
fn whole_template(text: &str) -> bool {
    let text = text.trim();
    text.starts_with("{{") && text.ends_with("}}") && text.matches("{{").count() == 1
}

/// A parameter filled in. A value that is one template and nothing else (`scale = "{{item}}"`)
/// gives a number when it fills in to one, so a command gets `2`, not `"2"`.
fn fill_value(v: &Value, ctx: &Context<'_>) -> Result<Value, String> {
    Ok(match v {
        Value::String(s) => {
            let filled = fill(s, ctx)?;
            match filled.trim().parse::<serde_json::Number>() {
                Ok(n) if whole_template(s) => Value::Number(n),
                _ => Value::String(filled),
            }
        }
        Value::Array(items) => Value::Array(items.iter().map(|i| fill_value(i, ctx)).collect::<Result<_, _>>()?),
        Value::Object(map) => Value::Object(map.iter().map(|(k, i)| Ok((k.clone(), fill_value(i, ctx)?))).collect::<Result<_, String>>()?),
        other => other.clone(),
    })
}

/// The arguments of a tool step filled in. One that is a single template and fills in to
/// nothing (`language = "{{vars.language}}"` with the variable left empty) is left out: a tool
/// takes "not given", not an empty text.
fn fill_arguments(arguments: &serde_json::Map<String, Value>, ctx: &Context<'_>) -> Result<serde_json::Map<String, Value>, String> {
    let mut out = serde_json::Map::new();
    for (key, value) in arguments {
        let filled = fill_value(value, ctx)?;
        let empty = matches!((value, &filled), (Value::String(written), Value::String(now)) if whole_template(written) && now.trim().is_empty());
        if !empty {
            out.insert(key.clone(), filled);
        }
    }
    Ok(out)
}

fn app(id: &str, text: &str, ctx: &Context<'_>) -> Result<CraftApp, String> {
    let filled = fill(text, ctx)?;
    filled.trim().parse().map_err(|_| format!("Step `{id}`: \"{filled}\" is not an app"))
}

/// `step` for `ctx`, its templates filled in.
pub fn instance(step: &Step, ctx: &Context<'_>) -> Result<Instance, String> {
    let id = step.id.as_str();
    let item = ctx.item.map(str::to_owned);
    // A summary works in no app.
    if step.kind == StepKind::Summary {
        return Ok(Instance { item, ..Instance::default() });
    }
    let text = |t: &Option<String>| t.as_deref().map(|t| fill(t, ctx)).transpose();
    let one = |t: &Option<String>| -> Result<Option<CraftApp>, String> {
        match t {
            Some(t) => app(id, t, ctx).map(Some),
            None => Ok(ctx.app),
        }
    };
    let mut apps: Vec<CraftApp> = step.apps.iter().map(|a| app(id, a, ctx)).collect::<Result<_, _>>()?;
    let folders = step.folders.iter().map(|f| fill(f, ctx)).collect::<Result<Vec<_>, _>>()?;
    let folders: Vec<String> = folders.into_iter().map(|f| f.trim().to_owned()).filter(|f| !f.is_empty()).collect();
    // A tool works on files, in no app.
    if step.kind == StepKind::Tool {
        let arguments = step.arguments.as_ref().map(|a| fill_arguments(a, ctx)).transpose()?.unwrap_or_default();
        return Ok(Instance { item, tool: text(&step.tool)?, run: text(&step.run)?, arguments, folders, ..Instance::default() });
    }
    let (from, to, single) = match step.kind {
        StepKind::Agent | StepKind::Summary | StepKind::Tool | StepKind::Images => (None, None, None),
        StepKind::App => (None, None, one(&step.app)?),
        StepKind::Transfer => (one(&step.from)?, one(&step.to)?, None),
    };
    if apps.is_empty() {
        apps = match step.kind {
            StepKind::Agent | StepKind::Summary | StepKind::Tool => ctx.app.into_iter().collect(),
            // The app whose command line program does the operation.
            StepKind::Images => {
                let op = text(&step.command)?.unwrap_or_default();
                let op: craftcrew_proto::images::BatchOp = op.trim().parse().map_err(|e| format!("Step `{id}`: {e}"))?;
                vec![op.app()]
            }
            StepKind::App => single.into_iter().collect(),
            StepKind::Transfer => from.into_iter().chain(to.filter(|t| Some(*t) != from)).collect(),
        };
    }
    if apps.is_empty() {
        return Err(format!("Step `{id}` has no app"));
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
        folders,
        ..Instance::default()
    })
}

/// What stands for a value a dry run does not have yet (`‹files of step cut›`).
const NOT_YET: char = '‹';

/// The values of a `foreach` over a list or over files; `None` for one over apps and for a step
/// without one.
///
/// - A list in text (`"{{vars.sizes}}"` → `1, 2`) is split at commas and spaces.
/// - What a step passed on (`"{{steps.cut.files}}"`, `"{{steps.choose.output}}"`) is one value a
///   line: a file named `My clip 1.mp4` is one value, not three.
/// - `{ files = "…" }` is one value for each file it names ([`crate::files::list`]).
pub fn foreach_values(step: &Step, env: &Env<'_>) -> Result<Option<Vec<String>>, String> {
    let ctx = Context { env: *env, app: None, item: None, index: None };
    match &step.foreach {
        Some(Foreach::Values(text)) => {
            let filled = fill(text, &ctx)?;
            let from_a_step = refs(text).is_ok_and(|list| list.iter().any(|(r, _)| r.step().is_some()));
            let values: Vec<&str> =
                if from_a_step { filled.lines().collect() } else { filled.split(|c: char| c == ',' || c.is_whitespace()).collect() };
            Ok(Some(values.into_iter().map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned).collect()))
        }
        Some(Foreach::Files(of)) => {
            let filled = fill(&of.files, &ctx)?;
            // A dry run has no files of an earlier step yet: one instance stands for them.
            if filled.contains(NOT_YET) {
                return Ok(Some(vec![format!("‹each file of {filled}›")]));
            }
            crate::files::list(&filled).map(Some).map_err(|e| format!("Step `{}`: {e}", step.id))
        }
        Some(Foreach::Apps(_) | Foreach::Every(_)) | None => Ok(None),
    }
}

/// Every instance of `step` on this Mac: one, one per installed app of its `foreach` over apps,
/// or one per value or file of its `foreach` over those.
pub fn instances(step: &Step, env: &Env<'_>) -> Result<Vec<Instance>, String> {
    if let Some(values) = foreach_values(step, env)? {
        return values
            .iter()
            .enumerate()
            .map(|(n, v)| instance(step, &Context { env: *env, app: None, item: Some(v), index: Some(n + 1) }))
            .collect();
    }
    match foreach_apps(step, env.installed) {
        Some(apps) => apps
            .into_iter()
            .enumerate()
            .map(|(n, a)| instance(step, &Context { env: *env, app: Some(a), item: Some(a.as_str()), index: Some(n + 1) }))
            .collect(),
        None => Ok(vec![instance(step, &Context { env: *env, app: None, item: None, index: None })?]),
    }
}

/// A step's `when`, read: two texts and whether they must be the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct When {
    pub left: String,
    /// `==` (else `!=`).
    pub equal: bool,
    pub right: String,
}

/// Where the first `==` or `!=` outside quotes is in `text`, and which it is.
fn comparison(text: &str) -> Option<(usize, bool)> {
    let mut quote: Option<char> = None;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '\'' || c == '"' => quote = Some(c),
            None if (c == '=' || c == '!') && chars.peek().is_some_and(|(_, next)| *next == '=') => return Some((at, c == '=')),
            None => {}
        }
    }
    None
}

/// One side of a `when`: without its quotes when it has them.
fn side(text: &str) -> String {
    let text = text.trim();
    for quote in ['\'', '"'] {
        if text.len() >= 2 && text.starts_with(quote) && text.ends_with(quote) {
            return text.get(1..text.len() - 1).unwrap_or_default().to_owned();
        }
    }
    text.to_owned()
}

/// `when` as written: `<text> == '<text>'` or `<text> != '<text>'`. Each side is a text with
/// templates, in quotes or not (`''` is the empty text).
pub fn parse_when(text: &str) -> Result<When, String> {
    let how = "write it as `<text> != '<text>'` or `<text> == '<text>'`, e.g. `{{vars.language}} != ''`";
    let Some((at, equal)) = comparison(text) else { return Err(format!("`when` has no `==` or `!=`: {how}")) };
    let (left, right) = (text.get(..at).unwrap_or_default(), text.get(at + 2..).unwrap_or_default());
    if comparison(right).is_some() {
        return Err(format!("`when` is one comparison, and this has two: {how}"));
    }
    Ok(When { left: side(left), equal, right: side(right) })
}

/// Whether the `when` of `step` holds, and the comparison as it was made (`"" != ""`), for the
/// message of a skipped step. `None`: the step has no `when`. The two sides are compared as
/// texts, the space around them left out.
pub fn when_holds(step: &Step, env: &Env<'_>) -> Result<Option<(bool, String)>, String> {
    let Some(text) = &step.when else { return Ok(None) };
    let when = parse_when(text).map_err(|e| format!("Step `{}`: {e}", step.id))?;
    let ctx = Context { env: *env, app: None, item: None, index: None };
    let (left, right) = (fill(&when.left, &ctx)?, fill(&when.right, &ctx)?);
    let (left, right) = (left.trim(), right.trim());
    let made = format!("\"{left}\" {} \"{right}\"", if when.equal { "==" } else { "!=" });
    Ok(Some(((left == right) == when.equal, made)))
}

/// For `--dry-run`: what each earlier step will pass on, as words.
pub fn placeholders(recipe: &Recipe) -> BTreeMap<String, Passed> {
    recipe
        .steps
        .iter()
        .map(|s| {
            let words = |what: &str| format!("‹{what} of step {}›", s.id);
            (s.id.clone(), Passed { output: words("output"), files: vec![words("files")], folder: words("folder") })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::load;

    const RECIPE: &str = r#"
name = "r"
[vars.name]
[vars.color]
default = "blue"
[[steps]]
id = "export"
kind = "app"
foreach = ["vectorcraft", "photocraft", "filmcraft"]
command = "file.export"
params = { path = "/r/{{vars.name}}-{{app}}.png", list = ["{{vars.color}}"] }
[[steps]]
id = "describe"
kind = "agent"
apps = ["designcraft"]
needs = ["export"]
prompt = "Files:\n{{steps.export.files}}\nThey said: {{steps.export.output}}"
[[steps]]
id = "transfer"
kind = "transfer"
from = "photocraft"
to = "vectorcraft"
format = "png"
"#;

    #[test]
    fn variables_given_defaulted_or_missing() {
        let r = load(RECIPE, None).unwrap().0;
        let given = [("name".to_owned(), "logo".to_owned())].into();
        assert_eq!(resolve_vars(&r, &given).unwrap(), [("color".to_owned(), "blue".to_owned()), ("name".to_owned(), "logo".to_owned())].into());
        assert_eq!(resolve_vars(&r, &BTreeMap::new()).unwrap_err(), "The variable `name` is not given: `--var name=…`");
        let extra = [("name".to_owned(), "x".to_owned()), ("missing".to_owned(), "y".to_owned())].into();
        assert_eq!(resolve_vars(&r, &extra).unwrap_err(), "The recipe \"r\" has no variable `missing` (it has: color, name)");
    }

    #[test]
    fn instances_with_templates_filled_in() {
        let r = load(RECIPE, None).unwrap().0;
        let vars = [("name".to_owned(), "logo".to_owned()), ("color".to_owned(), "blue".to_owned())].into();
        let installed = [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::DesignCraft].into();
        let none = BTreeMap::new();
        let env = |passed| Env { vars: &vars, passed, installed: &installed, workspace: "/w" };
        // One per installed app of the `foreach`.
        let export = instances(&r.steps[0], &env(&none)).unwrap();
        assert_eq!(export.iter().map(|i| i.apps.clone()).collect::<Vec<_>>(), [vec![CraftApp::VectorCraft], vec![CraftApp::PhotoCraft]]);
        assert_eq!(export[1].params["path"], "/r/logo-photocraft.png");
        assert_eq!(export[1].params["list"][0], "blue");
        // What the step before passed on.
        let passed =
            [("export".to_owned(), Passed { output: "OK".into(), files: vec!["/r/a.png".into(), "/r/b.png".into()], folder: "/r".into() })].into();
        let describe = instances(&r.steps[1], &env(&passed)).unwrap();
        assert_eq!(describe[0].prompt.as_deref(), Some("Files:\n/r/a.png\n/r/b.png\nThey said: OK"));
        assert!(instances(&r.steps[1], &env(&none)).unwrap_err().contains("{{steps.export.files}} has no value"));
        let transfer = instances(&r.steps[2], &env(&none)).unwrap();
        assert_eq!((transfer[0].from, transfer[0].to, transfer[0].apps.len()), (Some(CraftApp::PhotoCraft), Some(CraftApp::VectorCraft), 2));
        // Dry run: words in place of outputs.
        let words = placeholders(&r);
        let dry = instances(&r.steps[1], &env(&words)).unwrap();
        assert!(dry[0].prompt.as_deref().unwrap().contains("‹files of step export›"));
    }
}
