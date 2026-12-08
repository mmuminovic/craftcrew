//! Reading and checking a recipe: what is wrong is an error (the recipe does not run), what this
//! Mac lacks is a warning (an app that is not installed: its step is skipped, with a message).
//! Every problem says where it is: line and column in the TOML file, from the parser's span or,
//! for the checks of meaning, from the spans `toml_edit` keeps for every key and value.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Range;

use craftcrew_proto::CraftApp;
use toml_edit::{Document, Item, Table};

use craftcrew_proto::images::{BatchOp, ImagesBatch};

use crate::model::{Foreach, Recipe, STEP_TOOLS, Step, StepKind, VarKind};
use crate::template::{self, Ref};

/// An error or a warning, where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub message: String,
    /// 1-based, in the TOML file.
    pub line: Option<usize>,
    /// 1-based, in characters.
    pub column: Option<usize>,
    /// The step it is about.
    pub step: Option<String>,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.line, self.column) {
            (Some(line), Some(column)) => write!(f, "line {line}, column {column}: {}", self.message),
            _ => f.write_str(&self.message),
        }
    }
}

/// What checking found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Checked {
    /// When it could be read at all.
    pub recipe: Option<Recipe>,
    pub errors: Vec<Problem>,
    pub warnings: Vec<Problem>,
}

impl Checked {
    pub fn is_ok(&self) -> bool {
        self.recipe.is_some() && self.errors.is_empty()
    }
}

/// The recipe in `text`, checked: it, with the warnings; or the errors.
/// `installed`: the apps installed on this Mac (`None`: not known, not checked).
pub fn load(text: &str, installed: Option<&BTreeSet<CraftApp>>) -> Result<(Recipe, Vec<Problem>), Vec<Problem>> {
    let checked = check(text, installed);
    match checked.recipe {
        Some(recipe) if checked.errors.is_empty() => Ok((recipe, checked.warnings)),
        _ => Err(checked.errors),
    }
}

/// Check the recipe in `text` (see [`load`]).
pub fn check(text: &str, installed: Option<&BTreeSet<CraftApp>>) -> Checked {
    let at = Locator::new(text);
    let doc = match Document::parse(text.to_owned()) {
        Ok(doc) => doc,
        Err(e) => {
            let message = format!("TOML is not valid: {}", e.message().trim());
            return Checked { errors: vec![at.at_span(e.span(), message, None)], ..Checked::default() };
        }
    };
    let recipe: Recipe = match toml::from_str(text) {
        Ok(r) => r,
        Err(e) => return Checked { errors: vec![at.at_span(e.span(), serde_message(e.message()), None)], ..Checked::default() },
    };
    let at = Locator { doc: Some(doc), ..at };
    let mut c = Checker { at: &at, recipe: &recipe, errors: Vec::new(), warnings: Vec::new() };
    c.recipe_level();
    c.steps();
    c.cycles();
    c.templates();
    if let Some(installed) = installed {
        c.installed(installed);
    }
    let (errors, warnings) = (c.errors, c.warnings);
    Checked { recipe: Some(recipe), errors, warnings }
}

/// The parser's messages, in plainer words where it says the usual things.
fn serde_message(message: &str) -> String {
    let message = message.trim();
    let quoted = |rest: &str| rest.split('`').nth(1).map(str::to_owned);
    let after = |rest: &str, key: &str| rest.split_once(key).map(|(_, v)| v.trim().to_owned());
    if let Some(rest) = message.strip_prefix("unknown field") {
        let field = quoted(rest).unwrap_or_default();
        return match after(rest, "expected one of") {
            Some(allowed) => format!("unknown field `{field}`; allowed fields: {allowed}"),
            None => format!("unknown field `{field}`"),
        };
    }
    if let Some(rest) = message.strip_prefix("missing field") {
        return format!("missing field `{}`", quoted(rest).unwrap_or_default());
    }
    if let Some(rest) = message.strip_prefix("unknown variant") {
        let value = quoted(rest).unwrap_or_default();
        return match after(rest, "expected one of").or_else(|| after(rest, "expected")) {
            Some(allowed) => format!("unknown value `{value}`; allowed: {allowed}"),
            None => format!("unknown value `{value}`"),
        };
    }
    if message.contains("untagged enum Foreach") {
        return "`foreach` is a list of apps (e.g. [\"vectorcraft\", \"photocraft\"]), \"installed\", a text of values separated by commas (\"{{vars.sizes}}\") or the files of a folder ({ files = \"{{vars.folder}}/*.mp4\" })".into();
    }
    if let Some(rest) = message.strip_prefix("invalid type:") {
        return format!("wrong value type:{}", rest);
    }
    message.to_owned()
}

/// Where in the file a part of the recipe is.
#[derive(Debug, Clone, Copy)]
enum Loc<'a> {
    Key(&'a str),
    Var(&'a str),
    Step(usize),
    Field(usize, &'a str),
    Item(usize, &'a str, usize),
}

struct Locator<'t> {
    text: &'t str,
    doc: Option<Document<String>>,
}

impl<'t> Locator<'t> {
    fn new(text: &'t str) -> Self {
        Self { text, doc: None }
    }

    /// Byte offset → (line, column), both from 1.
    fn line_col(&self, offset: usize) -> (usize, usize) {
        let before = self.text.get(..offset.min(self.text.len())).unwrap_or(self.text);
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        (line, column)
    }

    fn at_span(&self, span: Option<Range<usize>>, message: String, step: Option<&str>) -> Problem {
        let (line, column) = match span {
            Some(s) => {
                let (l, c) = self.line_col(s.start);
                (Some(l), Some(c))
            }
            None => (None, None),
        };
        Problem { message, line, column, step: step.map(str::to_owned) }
    }

    fn step_table(&self, i: usize) -> Option<&Table> {
        self.doc.as_ref()?.as_table().get("steps")?.as_array_of_tables()?.get(i)
    }

    fn span(&self, loc: Loc<'_>) -> Option<Range<usize>> {
        let root = self.doc.as_ref()?.as_table();
        let field = |table: &Table, key: &str| table.get_key_value(key).and_then(|(k, item)| item.span().or_else(|| k.span()));
        match loc {
            Loc::Key(key) => field(root, key),
            Loc::Var(name) => {
                let vars = root.get("vars")?;
                let table = vars.as_table_like()?;
                table.get_key_value(name).and_then(|(k, _)| k.span()).or_else(|| vars.span())
            }
            Loc::Step(i) => {
                let t = self.step_table(i)?;
                t.span().or_else(|| field(t, "id"))
            }
            Loc::Field(i, key) => {
                let t = self.step_table(i)?;
                field(t, key).or_else(|| self.span(Loc::Step(i)))
            }
            Loc::Item(i, key, j) => {
                let t = self.step_table(i)?;
                let item = t.get(key).and_then(Item::as_array).and_then(|a| a.get(j)).and_then(|v| v.span());
                item.or_else(|| self.span(Loc::Field(i, key)))
            }
        }
    }

    fn problem(&self, loc: Loc<'_>, message: String, step: Option<&str>) -> Problem {
        self.at_span(self.span(loc), message, step)
    }

    /// The span of the `n`-th `{{` (from 0) inside the value at `loc`.
    fn template_span(&self, loc: Loc<'_>, n: usize) -> Option<Range<usize>> {
        let span = self.span(loc)?;
        let raw = self.text.get(span.clone())?;
        let at = raw.match_indices("{{").nth(n)?.0;
        Some(span.start + at..span.start + at + 2)
    }
}

struct Checker<'a> {
    at: &'a Locator<'a>,
    recipe: &'a Recipe,
    errors: Vec<Problem>,
    warnings: Vec<Problem>,
}

/// Step ids: ASCII letters, digits, `_`, `-`.
fn id_ok(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Every field a step can have, in order.
const STEP_FIELDS: &[&str] = &[
    "apps",
    "mode",
    "agent",
    "prompt",
    "headless",
    "input",
    "skills",
    "template",
    "model",
    "effort",
    "folders",
    "app",
    "command",
    "params",
    "from",
    "to",
    "format",
    "as",
    "tool",
    "run",
    "arguments",
];

impl Checker<'_> {
    fn error(&mut self, loc: Loc<'_>, message: String, step: Option<&str>) {
        let p = self.at.problem(loc, message, step);
        self.errors.push(p);
    }

    fn warn(&mut self, loc: Loc<'_>, message: String, step: Option<&str>) {
        let p = self.at.problem(loc, message, step);
        self.warnings.push(p);
    }

    fn recipe_level(&mut self) {
        let r = self.recipe;
        if r.name.trim().is_empty() {
            self.error(Loc::Key("name"), "The recipe has no name (`name`)".into(), None);
        }
        if r.steps.is_empty() {
            self.error(Loc::Key("steps"), "The recipe has no steps (`[[steps]]`)".into(), None);
        }
        for (name, var) in &r.vars {
            if !id_ok(name) {
                self.error(Loc::Var(name), format!("The variable name `{name}` may only have letters, digits, `_` and `-`"), None);
            }
            let choices = var.choices.join(", ");
            match var.kind {
                VarKind::Choice if var.choices.is_empty() => {
                    self.error(
                        Loc::Var(name),
                        format!("The variable `{name}` is a choice without `choices` (e.g. `choices = [\"shorts\", \"reels\"]`)"),
                        None,
                    );
                }
                VarKind::Choice => {
                    if let Some(default) = var.default.as_ref().filter(|d| !var.choices.contains(d)) {
                        self.error(
                            Loc::Var(name),
                            format!("The default of the variable `{name}`, \"{default}\", is not one of its choices ({choices})"),
                            None,
                        );
                    }
                }
                _ if !var.choices.is_empty() => {
                    self.error(
                        Loc::Var(name),
                        format!("The variable `{name}` has `choices`, but its type is `{}`, not `choice`", var.kind.as_str()),
                        None,
                    );
                }
                _ => {}
            }
        }
    }

    fn index(&self, id: &str) -> Option<usize> {
        self.recipe.steps.iter().position(|s| s.id == id)
    }

    fn steps(&mut self) {
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        for (i, s) in self.recipe.steps.iter().enumerate() {
            let id = s.id.as_str();
            let step = Some(id);
            if !id_ok(id) {
                self.error(Loc::Field(i, "id"), format!("The step id `{id}` may only have letters, digits, `_` and `-`"), step);
            }
            if let Some(first) = seen.get(id).copied() {
                let line = self.at.span(Loc::Step(first)).map(|s| self.at.line_col(s.start).0);
                let where_ = line.map(|l| format!(" (line {l})")).unwrap_or_default();
                self.error(Loc::Field(i, "id"), format!("Step `{id}` is already defined{where_}"), step);
            } else {
                seen.insert(id, i);
            }
            let kind = s.kind;
            for field in STEP_FIELDS {
                if s.has(field) && !kind.fields().contains(field) {
                    let belongs =
                        [StepKind::Agent, StepKind::App, StepKind::Transfer, StepKind::Tool].into_iter().find(|k| k.fields().contains(field));
                    let hint = belongs.map(|k| format!(" (it belongs to a step of kind `{}`)", k.as_str())).unwrap_or_default();
                    self.error(
                        Loc::Field(i, field),
                        format!("Field `{field}` does not apply to step `{id}` of kind `{}`{hint}", kind.as_str()),
                        step,
                    );
                }
            }
            self.required(i, s);
            self.app_names(i, s);
            for (j, need) in s.needs.iter().enumerate() {
                if need == id {
                    self.error(Loc::Item(i, "needs", j), format!("Step `{id}` depends on itself"), step);
                } else if self.index(need).is_none() {
                    self.error(Loc::Item(i, "needs", j), format!("Step `{id}` depends on a step that does not exist, `{need}`"), step);
                }
            }
            if matches!(&s.foreach, Some(Foreach::Apps(list)) if list.is_empty()) {
                self.warn(Loc::Field(i, "foreach"), format!("Step `{id}`: `foreach` is empty, so the step is skipped"), step);
            }
            if let Some(when) = &s.when
                && let Err(e) = crate::resolve::parse_when(when)
            {
                self.error(Loc::Field(i, "when"), format!("Step `{id}`: {e}"), step);
            }
        }
    }

    /// What each kind needs.
    fn required(&mut self, i: usize, s: &Step) {
        let id = s.id.as_str();
        let each = s.foreach.is_some();
        // A `foreach` over apps gives the step its app (`{{app}}`); one over values does not.
        let each_app = matches!(s.foreach, Some(Foreach::Apps(_) | Foreach::Every(_)));
        let missing: Vec<(&str, &str)> = match s.kind {
            StepKind::Agent => {
                let mut m = Vec::new();
                if s.prompt.as_deref().is_none_or(|p| p.trim().is_empty()) {
                    m.push(("prompt", "what the agent should do"));
                }
                if s.apps.is_empty() && !each_app {
                    m.push(("apps", "the agent's apps, or `foreach`"));
                }
                m
            }
            StepKind::App => {
                let mut m = Vec::new();
                if s.app.is_none() && !each_app {
                    m.push(("app", "the app, or `foreach`"));
                }
                if s.command.as_deref().is_none_or(|c| c.trim().is_empty()) {
                    m.push(("command", "the app's command, e.g. `file.new`"));
                }
                m
            }
            StepKind::Transfer => {
                let mut m = Vec::new();
                for (key, what) in [("from", "the app to export from"), ("to", "the app it goes to"), ("format", "the export format, e.g. `png`")] {
                    if !s.has(key) {
                        m.push((key, what));
                    }
                }
                m
            }
            StepKind::Images => {
                let mut m = Vec::new();
                match s.command.as_deref().map(str::trim) {
                    None | Some("") => m.push(("command", "the operation: convert, resize, develop or actions")),
                    Some(op) if !op.contains("{{") && op.parse::<BatchOp>().is_err() => self.error(
                        Loc::Field(i, "command"),
                        format!("Step `{id}`: `{op}` is not an operation on images (allowed: {})", BatchOp::NAMES.join(", ")),
                        Some(id),
                    ),
                    Some(_) => {}
                }
                let params = s.params.as_ref();
                if params.is_none_or(|p| !p.contains_key("inputs")) {
                    m.push(("params.inputs", "the files or the folder to work on, e.g. `params = { inputs = [\"{{vars.folder}}\"] }`"));
                }
                for key in params.into_iter().flat_map(|p| p.keys()).filter(|k| !ImagesBatch::FIELDS.contains(&k.as_str()) || *k == "op") {
                    self.error(
                        Loc::Field(i, "params"),
                        format!(
                            "Step `{id}`: `{key}` is not a parameter of an images step (allowed: {})",
                            ImagesBatch::FIELDS.join(", ").replace("op, ", "")
                        ),
                        Some(id),
                    );
                }
                m
            }
            StepKind::Summary => {
                if each {
                    self.error(Loc::Field(i, "foreach"), format!("Field `foreach` does not apply to step `{id}` of kind `summary`"), Some(id));
                }
                if s.needs.is_empty() { vec![("needs", "the steps to summarize")] } else { Vec::new() }
            }
            StepKind::Tool => {
                if each_app {
                    let text = format!("Step `{id}` is a tool step, which works in no app: its `foreach` is over values or files, not apps");
                    self.error(Loc::Field(i, "foreach"), text, Some(id));
                }
                let mut m = Vec::new();
                match s.tool.as_deref().map(str::trim) {
                    None | Some("") => m.push(("tool", "the tool to call: `media_run` or `image_info`")),
                    Some(tool) if !STEP_TOOLS.contains(&tool) => {
                        let text = format!("Step `{id}`: a tool step calls `media_run` or `image_info`, not `{tool}`");
                        self.error(Loc::Field(i, "tool"), text, Some(id));
                    }
                    Some("media_run") => {
                        if s.run.as_deref().is_none_or(|r| r.trim().is_empty()) {
                            m.push(("run", "the media tool, e.g. `probe`, `cut` or `export`"));
                        }
                    }
                    Some(_) => {
                        if s.has("run") {
                            let text = format!("Step `{id}`: `run` names a media tool and goes with `tool = \"media_run\"`, not with `image_info`");
                            self.error(Loc::Field(i, "run"), text, Some(id));
                        }
                        if !s.arguments.as_ref().is_some_and(|a| a.contains_key("paths")) {
                            m.push(("arguments", "`{ paths = [...] }`: the image files or folders"));
                        }
                    }
                }
                m
            }
        };
        for (key, what) in missing {
            self.error(Loc::Step(i), format!("Step `{id}` ({}) has no `{key}`: {what}", s.kind.as_str()), Some(id));
        }
    }

    /// Apps written out must be known (a template is checked when the step runs).
    fn app_names(&mut self, i: usize, s: &Step) {
        let id = s.id.as_str();
        let unknown = |name: &str| !name.contains("{{") && name.parse::<CraftApp>().is_err();
        let allowed = CraftApp::NAMES.join(", ");
        for (j, app) in s.apps.iter().enumerate() {
            if unknown(app) {
                self.error(Loc::Item(i, "apps", j), format!("Unknown app `{app}` in step `{id}` (allowed: {allowed})"), Some(id));
            }
        }
        for key in ["app", "from", "to"] {
            let value = match key {
                "app" => &s.app,
                "from" => &s.from,
                _ => &s.to,
            };
            if let Some(app) = value
                && unknown(app)
            {
                self.error(Loc::Field(i, key), format!("Unknown app `{app}` in step `{id}` (allowed: {allowed})"), Some(id));
            }
        }
    }

    /// Circles in `needs`, each once.
    fn cycles(&mut self) {
        let steps = &self.recipe.steps;
        let edges: Vec<Vec<usize>> = steps.iter().map(|s| s.needs.iter().filter(|n| **n != s.id).filter_map(|n| self.index(n)).collect()).collect();
        // 0 unseen, 1 on the path, 2 done.
        let mut color = vec![0u8; steps.len()];
        let mut found: Vec<Vec<usize>> = Vec::new();
        for start in 0..steps.len() {
            if color.get(start) == Some(&0) {
                let mut path = Vec::new();
                visit(start, &edges, &mut color, &mut path, &mut found);
            }
        }
        for circle in found {
            let names: Vec<String> = circle.iter().filter_map(|i| steps.get(*i)).map(|s| format!("`{}`", s.id)).collect();
            let Some(first) = circle.first().copied() else { continue };
            let first_id = steps.get(first).map(|s| s.id.as_str());
            let text = format!("The steps form a cycle in `needs`: {} → {}", names.join(" → "), names.first().cloned().unwrap_or_default());
            self.error(Loc::Field(first, "needs"), text, first_id);
        }
    }

    /// The steps `i` depends on, directly or not.
    fn ancestors(&self, i: usize) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        let mut todo = vec![i];
        while let Some(at) = todo.pop() {
            let Some(step) = self.recipe.steps.get(at) else { continue };
            for need in &step.needs {
                if let Some(j) = self.index(need)
                    && out.insert(j)
                {
                    todo.push(j);
                }
            }
        }
        out
    }

    fn templates(&mut self) {
        let mut used_vars = BTreeSet::new();
        for (i, s) in self.recipe.steps.iter().enumerate() {
            let id = s.id.as_str();
            let ancestors = self.ancestors(i);
            for (key, text) in s.texts() {
                let field = key.split('.').next().unwrap_or("");
                // Which value of `apps` it is, for the location.
                let loc = match field {
                    "apps" => s.apps.iter().position(|a| a.as_str() == text).map_or(Loc::Field(i, "apps"), |j| Loc::Item(i, "apps", j)),
                    _ => Loc::Field(i, field),
                };
                let refs = match template::refs(text) {
                    Ok(r) => r,
                    Err(e) => {
                        let n = text.get(..e.offset).map_or(0, |b| b.matches("{{").count());
                        let span = self.at.template_span(loc, n).or_else(|| self.at.span(loc));
                        let p = self.at.at_span(span, format!("Step `{id}`, `{key}`: {}", e.message), Some(id));
                        self.errors.push(p);
                        continue;
                    }
                };
                for (n, (r, _)) in refs.iter().enumerate() {
                    let message = match r {
                        Ref::Var(name) => {
                            used_vars.insert(name.clone());
                            (!self.recipe.vars.contains_key(name))
                                .then(|| format!("Step `{id}` uses `{}`, but the variable `{name}` is not defined in `[vars]`", r.text()))
                        }
                        Ref::Output(other) | Ref::Files(other) | Ref::Folder(other) => match self.index(other) {
                            None => Some(format!("Step `{id}` uses {} of a step that does not exist, `{other}`", r.text())),
                            Some(j) if !ancestors.contains(&j) => {
                                Some(format!("Step `{id}` uses {} of step `{other}`, but does not depend on it (add `{other}` to `needs`)", r.text()))
                            }
                            Some(_) => None,
                        },
                        // The `foreach` list itself has no instance yet.
                        Ref::App | Ref::Item | Ref::ItemName | Ref::ItemStem | Ref::Index if field == "foreach" => {
                            Some(format!("Step `{id}`: `{}` cannot be used in `foreach` itself", r.text()))
                        }
                        // A condition is decided once for the step, before its instances.
                        Ref::App | Ref::Item | Ref::ItemName | Ref::ItemStem | Ref::Index if field == "when" => {
                            Some(format!("Step `{id}`: `{}` cannot be used in `when`, which is decided once for the whole step", r.text()))
                        }
                        Ref::App => match &s.foreach {
                            None => Some(format!("Step `{id}` uses `{{{{app}}}}`, but has no `foreach`")),
                            Some(Foreach::Values(_) | Foreach::Files(_)) => {
                                Some(format!("Step `{id}` uses `{{{{app}}}}`, but its `foreach` is not over apps (the value is `{{{{item}}}}`)"))
                            }
                            Some(_) => None,
                        },
                        Ref::Item | Ref::ItemName | Ref::ItemStem | Ref::Index if s.foreach.is_none() => {
                            Some(format!("Step `{id}` uses `{}`, but has no `foreach`", r.text()))
                        }
                        Ref::Item | Ref::ItemName | Ref::ItemStem | Ref::Index | Ref::Workspace => None,
                    };
                    if let Some(message) = message {
                        let span = self.at.template_span(loc, n).or_else(|| self.at.span(loc));
                        let p = self.at.at_span(span, message, Some(id));
                        self.errors.push(p);
                    }
                }
            }
        }
        for name in self.recipe.vars.keys() {
            if !used_vars.contains(name) {
                self.warn(Loc::Var(name), format!("The variable `{name}` is not used anywhere"), None);
            }
        }
    }

    /// Apps this Mac does not have: their steps are skipped, which is said.
    fn installed(&mut self, installed: &BTreeSet<CraftApp>) {
        for (i, s) in self.recipe.steps.iter().enumerate() {
            for skip in skips(s, installed) {
                self.warn(Loc::Field(i, skip.field), skip.message, Some(&s.id));
            }
        }
    }
}

fn visit(at: usize, edges: &[Vec<usize>], color: &mut [u8], path: &mut Vec<usize>, found: &mut Vec<Vec<usize>>) {
    if let Some(c) = color.get_mut(at) {
        *c = 1;
    }
    path.push(at);
    for &next in edges.get(at).map(Vec::as_slice).unwrap_or_default() {
        match color.get(next).copied() {
            Some(0) => visit(next, edges, color, path, found),
            Some(1) => {
                if let Some(from) = path.iter().position(|p| *p == next) {
                    found.push(path.get(from..).map(<[usize]>::to_vec).unwrap_or_default());
                }
            }
            _ => {}
        }
    }
    path.pop();
    if let Some(c) = color.get_mut(at) {
        *c = 2;
    }
}

/// A step (or part of a `foreach`) that cannot run on this Mac.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip {
    /// The field that names the app.
    pub field: &'static str,
    /// The whole step is skipped (not only some apps of its `foreach`).
    pub whole: bool,
    pub message: String,
}

/// The apps a `foreach` step runs for on this Mac: the listed ones that are installed, or every
/// installed one.
pub fn foreach_apps(step: &Step, installed: &BTreeSet<CraftApp>) -> Option<Vec<CraftApp>> {
    match &step.foreach {
        None => None,
        Some(Foreach::Apps(list)) => Some(list.iter().copied().filter(|a| installed.contains(a)).collect()),
        Some(Foreach::Every(_)) => Some(installed.iter().copied().collect()),
        Some(Foreach::Values(_) | Foreach::Files(_)) => None,
    }
}

fn names(apps: &[CraftApp]) -> String {
    apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", ")
}

/// What of `step` is skipped because an app is not installed, and why (for people).
pub fn skips(step: &Step, installed: &BTreeSet<CraftApp>) -> Vec<Skip> {
    let id = &step.id;
    let mut out = Vec::new();
    match &step.foreach {
        Some(Foreach::Apps(list)) if !list.is_empty() => {
            let missing: Vec<CraftApp> = list.iter().copied().filter(|a| !installed.contains(a)).collect();
            if missing.len() == list.len() {
                out.push(Skip {
                    field: "foreach",
                    whole: true,
                    message: format!("Step `{id}`: none of the apps in `foreach` is installed ({}), so the step is skipped", names(&missing)),
                });
            } else if !missing.is_empty() {
                out.push(Skip {
                    field: "foreach",
                    whole: false,
                    message: format!("Step `{id}`: not installed ({}), so it is skipped for those apps", names(&missing)),
                });
            }
        }
        Some(Foreach::Every(_)) if installed.is_empty() => out.push(Skip {
            field: "foreach",
            whole: true,
            message: format!("Step `{id}`: `foreach = \"installed\"`, but no app is installed, so the step is skipped"),
        }),
        _ => {}
    }
    let mut named: Vec<(&'static str, &str)> = step.apps.iter().map(|a| ("apps", a.as_str())).collect();
    for (key, value) in [("app", &step.app), ("from", &step.from), ("to", &step.to)] {
        if let Some(v) = value {
            named.push((key, v));
        }
    }
    for (field, value) in named {
        if let Ok(app) = value.parse::<CraftApp>()
            && !installed.contains(&app)
        {
            out.push(Skip { field, whole: true, message: format!("Step `{id}`: {} is not installed, so the step is skipped", app.display_name()) });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_messages() {
        assert_eq!(serde_message("missing field `id`"), "missing field `id`");
        assert_eq!(serde_message("unknown field `comand`, expected one of `id`, `kind`"), "unknown field `comand`; allowed fields: `id`, `kind`");
        assert_eq!(serde_message("unknown variant `agnt`, expected one of `agent`, `app`"), "unknown value `agnt`; allowed: `agent`, `app`");
        assert_eq!(serde_message("invalid type: integer `3`, expected a string"), "wrong value type: integer `3`, expected a string");
    }

    #[test]
    fn lines_and_columns() {
        let at = Locator::new("a = 1\nb = \"šđ\" x\n");
        assert_eq!(at.line_col(0), (1, 1));
        assert_eq!(at.line_col(6), (2, 1));
        // `x` after two two-byte letters: counted in characters.
        let x = "a = 1\nb = \"šđ\" ".len();
        assert_eq!(at.line_col(x), (2, 10));
    }
}
