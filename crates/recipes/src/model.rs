//! A recipe as written in TOML: serde structures (unknown keys are refused, so a typo is an error
//! where it was made) and, through `schemars`, the JSON Schema editors complete from.
//!
//! The ArtCraft enums of `craftcrew-proto` have no `JsonSchema`; their schemas are made here from
//! their `NAMES`, so the schema always offers exactly what the parser accepts.

use std::collections::BTreeMap;

use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TransferAs};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A recipe: steps across apps, run by the daemon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "CraftCrew recipe", description = "A combination of steps across several ArtCraft apps (docs/ARCHITECTURE.md › Recipes).")]
pub struct Recipe {
    /// The recipe's name (`craftcrew recipe run <name>`).
    pub name: String,
    /// What the recipe does, in one or two sentences.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The permission mode for every step that has none of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "permission_schema")]
    pub permission: Option<PermissionMode>,
    /// Variables: `[vars.<name>]`, in templates `{{vars.<name>}}`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vars: BTreeMap<String, Var>,
    /// The steps, `[[steps]]`.
    pub steps: Vec<Step>,
}

/// A variable of the recipe, given at run time (`--var name=value`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Var {
    /// What this variable is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The value when none is given; without it the variable must be given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// What a step does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    /// An agent (Claude / Codex) in one or more apps: `apps`, `prompt`, `mode`, `agent`.
    Agent,
    /// One command of an app, without AI: `app`, `command`, `params`.
    App,
    /// A transfer between apps: `from`, `to`, `format`, `as`.
    Transfer,
    /// A summary of the steps in `needs`, without AI: `summary.md` with a table (app, state,
    /// screenshots, last screenshot, final text) in the folder of the run's first task.
    Summary,
    /// One operation on many image files, without AI, by an app's command line program:
    /// `command` (`convert`, `resize`, `develop` or `actions`) and `params` (`inputs` and the
    /// operation's own: `format`, `quality`, `long_edge`, `width`, `height`, `fit`, `enlarge`,
    /// `preset`, `settings`, `actions`, `action`, `out`). The results are new files in the
    /// step's task folder.
    Images,
}

impl StepKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::App => "app",
            Self::Transfer => "transfer",
            Self::Summary => "summary",
            Self::Images => "images",
        }
    }

    /// The step's own fields; any other kind's field is an error.
    pub const fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Agent => &["apps", "mode", "agent", "prompt", "headless", "input"],
            Self::App => &["app", "command", "params"],
            Self::Transfer => &["from", "to", "format", "as"],
            Self::Summary => &[],
            Self::Images => &["command", "params"],
        }
    }
}

/// What a failed step means for the rest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum OnFail {
    /// The steps that depend on it are skipped, and the recipe ends as failed (the default).
    #[default]
    Stop,
    /// The dependent steps run anyway (its output is empty); the recipe can succeed.
    Continue,
}

/// What a step runs for, once each: apps (`{{app}}` set to the app) or values (`{{item}}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Foreach {
    /// These apps (the ones not installed are skipped).
    Apps(Vec<CraftApp>),
    /// `"installed"`: every installed app.
    Every(Installed),
    /// A list in text, usually a variable (`"{{vars.sizes}}"` → `1, 2`): one instance per
    /// value, `{{item}}`.
    Values(String),
}

/// The word `installed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Installed {
    #[serde(rename = "installed")]
    Installed,
}

impl JsonSchema for Foreach {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Foreach".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "The step runs once for each value: a list of apps or \"installed\" (every installed app; `{{app}}`, the ones not installed are skipped), or a text of values separated by commas, usually a variable (\"{{vars.sizes}}\"; `{{item}}`).",
            "anyOf": [
                {"type": "array", "items": {"type": "string", "enum": CraftApp::NAMES}, "uniqueItems": true},
                {"const": "installed"},
                {"type": "string"},
            ],
        })
    }
}

/// One step, `[[steps]]`. Its fields depend on `kind`; templates (`{{vars.x}}`,
/// `{{steps.<id>.output}}`, `{{steps.<id>.files}}`, `{{app}}`, `{{item}}`, `{{workspace}}`) work in
/// every text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// The step's unique id (letters, digits, `_`, `-`), for `needs` and `{{steps.<id>.…}}`.
    pub id: String,
    /// `agent`, `app`, `transfer`, `summary` or `images`.
    pub kind: StepKind,
    /// [agent] The agent's apps (with `foreach` the default is `["{{app}}"]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(schema_with = "apps_schema")]
    pub apps: Vec<String>,
    /// [agent] `single` (one agent for all) or `per_app` (an agent per app).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "mode_schema")]
    pub mode: Option<RunMode>,
    /// [agent] `claude`, `codex` or `gemini` (default `default_agent`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "agent_schema")]
    pub agent: Option<AgentKind>,
    /// [agent] What the agent should do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// [agent] In headless sessions of the official CLIs (`<app>-cli mcp`), without app
    /// windows, on copies in the task folder; two such steps work in the same app at the same
    /// time. Needs an installed `<app>-cli`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub headless: bool,
    /// [agent] A file copied into the task folder, so the agent works on the copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// [app] The app (with `foreach` the default is `{{app}}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "app_schema")]
    pub app: Option<String>,
    /// [app] A command from that app's `engine.commands`, e.g. `file.new`. [images] The
    /// operation: `convert`, `resize`, `develop` or `actions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// [app] The command's parameters. [images] `inputs` (files or folders) and the operation's
    /// own parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Map<String, Value>>,
    /// [transfer] The app whose active document is exported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "app_schema")]
    pub from: Option<String>,
    /// [transfer] The app it goes to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "app_schema")]
    pub to: Option<String>,
    /// [transfer] The export format, as the source app names it (png, svg, pdf, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// [transfer] `place` (place into the document) or `open` (open as new).
    #[serde(default, rename = "as", skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "as_schema")]
    pub as_: Option<TransferAs>,
    /// Once for each of these apps, with `{{app}}`, or for each value of a text, with `{{item}}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreach: Option<Foreach>,
    /// This step's permission mode (replaces the recipe's); `dangerous` = Dangerously skip permissions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "permission_schema")]
    pub permission: Option<PermissionMode>,
    /// The steps that must finish before this one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// When this step fails: `stop` (the dependent ones are skipped) or `continue`.
    #[serde(default, skip_serializing_if = "is_stop")]
    pub on_fail: OnFail,
    /// A message to the user when this step fails (the reason follows it), e.g. "Open the logo
    /// in VectorCraft and run again".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fail_message: Option<String>,
}

fn is_stop(o: &OnFail) -> bool {
    *o == OnFail::Stop
}

impl Step {
    /// Is the field `name` (as written in TOML) set?
    pub fn has(&self, name: &str) -> bool {
        match name {
            "apps" => !self.apps.is_empty(),
            "mode" => self.mode.is_some(),
            "agent" => self.agent.is_some(),
            "prompt" => self.prompt.is_some(),
            "headless" => self.headless,
            "input" => self.input.is_some(),
            "app" => self.app.is_some(),
            "command" => self.command.is_some(),
            "params" => self.params.is_some(),
            "from" => self.from.is_some(),
            "to" => self.to.is_some(),
            "format" => self.format.is_some(),
            "as" => self.as_.is_some(),
            _ => false,
        }
    }

    /// Every text of the step that may hold templates, with the key it is under (`params.path`
    /// for a parameter).
    pub fn texts(&self) -> Vec<(String, &str)> {
        let mut out: Vec<(String, &str)> = Vec::new();
        for (key, value) in [
            ("prompt", &self.prompt),
            ("input", &self.input),
            ("app", &self.app),
            ("command", &self.command),
            ("from", &self.from),
            ("to", &self.to),
            ("format", &self.format),
        ] {
            if let Some(v) = value {
                out.push((key.to_owned(), v));
            }
        }
        for app in &self.apps {
            out.push(("apps".to_owned(), app));
        }
        if let Some(Foreach::Values(list)) = &self.foreach {
            out.push(("foreach".to_owned(), list));
        }
        if let Some(params) = &self.params {
            for (k, v) in params {
                strings(v, &format!("params.{k}"), &mut out);
            }
        }
        out
    }
}

/// The strings inside a JSON value, with their path.
fn strings<'a>(v: &'a Value, path: &str, out: &mut Vec<(String, &'a str)>) {
    match v {
        Value::String(s) => out.push((path.to_owned(), s)),
        Value::Array(items) => {
            for item in items {
                strings(item, path, out);
            }
        }
        Value::Object(map) => {
            for (k, item) in map {
                strings(item, &format!("{path}.{k}"), out);
            }
        }
        _ => {}
    }
}

// ---- schemas of the proto enums ---------------------------------------------------------------

fn named(names: &[&str], description: &str) -> Schema {
    json_schema!({"type": "string", "enum": names, "description": description})
}

fn permission_schema(_: &mut SchemaGenerator) -> Schema {
    named(
        PermissionMode::NAMES,
        "read (read only), standard, auto or dangerous (Dangerously skip permissions: everything without asking, written to the audit log).",
    )
}

fn mode_schema(_: &mut SchemaGenerator) -> Schema {
    named(RunMode::NAMES, "single: one agent for all apps; per_app: an agent per app.")
}

fn agent_schema(_: &mut SchemaGenerator) -> Schema {
    named(AgentKind::NAMES, "claude or codex.")
}

fn as_schema(_: &mut SchemaGenerator) -> Schema {
    named(TransferAs::NAMES, "place: place into the active document; open: open as a new document.")
}

/// An app, or a template giving one (`{{app}}` in a `foreach` step, `{{vars.x}}`).
fn app_value() -> Value {
    serde_json::json!({"anyOf": [{"type": "string", "enum": CraftApp::NAMES}, {"type": "string", "pattern": "\\{\\{.*\\}\\}"}]})
}

fn app_schema(_: &mut SchemaGenerator) -> Schema {
    let mut schema = json_schema!({"description": format!("{}, or a template ({{{{app}}}}).", CraftApp::NAMES.join(", "))});
    if let (Some(map), Value::Object(any)) = (schema.as_object_mut(), app_value()) {
        map.extend(any);
    }
    schema
}

fn apps_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "array", "items": app_value(), "description": "The agent's apps, or [\"{{app}}\"] with foreach."})
}
