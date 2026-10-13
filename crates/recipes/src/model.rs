//! A recipe as written in TOML: serde structures (unknown keys are refused, so a typo is an error
//! where it was made) and, through `schemars`, the JSON Schema editors complete from.
//!
//! The ArtCraft enums of `orkestar-proto` have no `JsonSchema`; their schemas are made here from
//! their `NAMES`, so the schema always offers exactly what the parser accepts.

use std::collections::BTreeMap;

use orkestar_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TransferAs};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A recipe: steps across apps, run by the daemon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Orkestar recept", description = "Kombinacija koraka kroz više ArtCraft aplikacija (docs/ARHITEKTURA.md › Recepti).")]
pub struct Recipe {
    /// Ime recepta (`ork recipe run <ime>`).
    pub name: String,
    /// Šta recept radi, jednom ili dve rečenice.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Režim dozvola za sve korake koji nemaju svoj.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "permission_schema")]
    pub permission: Option<PermissionMode>,
    /// Promenljive: `[vars.<ime>]`, u šablonima `{{vars.<ime>}}`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vars: BTreeMap<String, Var>,
    /// Koraci, `[[steps]]`.
    pub steps: Vec<Step>,
}

/// A variable of the recipe, given at run time (`--var ime=vrednost`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Var {
    /// Šta je ova promenljiva.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Vrednost kad nije zadata; bez nje promenljiva se mora zadati.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// What a step does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    /// Agent (Claude / Codex) u jednoj ili više aplikacija: `apps`, `prompt`, `mode`, `agent`.
    Agent,
    /// Jedna komanda aplikacije, bez AI: `app`, `command`, `params`.
    App,
    /// Prenos između aplikacija: `from`, `to`, `format`, `as`.
    Transfer,
    /// Rezime koraka iz `needs`, bez AI: `rezime.md` sa tabelom (aplikacija, stanje, snimci,
    /// poslednji snimak, završni tekst) u folderu prvog zadatka pokretanja.
    Summary,
}

impl StepKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::App => "app",
            Self::Transfer => "transfer",
            Self::Summary => "summary",
        }
    }

    /// The step's own fields; any other kind's field is an error.
    pub const fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Agent => &["apps", "mode", "agent", "prompt", "headless", "input"],
            Self::App => &["app", "command", "params"],
            Self::Transfer => &["from", "to", "format", "as"],
            Self::Summary => &[],
        }
    }
}

/// What a failed step means for the rest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum OnFail {
    /// Koraci koji zavise od njega se preskaču, a recept završava kao neuspeh (podrazumevano).
    #[default]
    Stop,
    /// Zavisni koraci ipak rade (njegov izlaz je prazan); recept može da uspe.
    Continue,
}

/// The apps a step runs for, once each, with `{{app}}` set to the app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Foreach {
    /// These apps (the ones not installed are skipped).
    Apps(Vec<CraftApp>),
    /// `"installed"`: every installed app.
    Every(Installed),
    /// A list in text, usually a variable (`"{{vars.velicine}}"` → `1, 2`): one instance per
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
            "description": "Korak se izvršava jednom za svaku vrednost: lista aplikacija ili \"installed\" (sve instalirane; `{{app}}`, neinstalirane se preskaču), ili tekst sa vrednostima odvojenim zarezom, obično promenljiva (\"{{vars.velicine}}\"; `{{item}}`).",
            "anyOf": [
                {"type": "array", "items": {"type": "string", "enum": CraftApp::NAMES}, "uniqueItems": true},
                {"const": "installed"},
                {"type": "string"},
            ],
        })
    }
}

/// One step, `[[steps]]`. Its fields depend on `kind`; templates (`{{vars.x}}`,
/// `{{steps.<id>.output}}`, `{{steps.<id>.files}}`, `{{app}}`) work in every text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Jedinstveni id koraka (slova, cifre, `_`, `-`), za `needs` i `{{steps.<id>.…}}`.
    pub id: String,
    /// `agent`, `app`, `transfer` ili `summary`.
    pub kind: StepKind,
    /// [agent] Aplikacije agenta (uz `foreach` podrazumevano `["{{app}}"]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(schema_with = "apps_schema")]
    pub apps: Vec<String>,
    /// [agent] `single` (jedan agent za sve) ili `per_app` (agent po aplikaciji).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "mode_schema")]
    pub mode: Option<RunMode>,
    /// [agent] `claude` ili `codex` (podrazumevano `default_agent`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "agent_schema")]
    pub agent: Option<AgentKind>,
    /// [agent] Šta agent treba da uradi.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// [agent] U headless sesijama zvaničnih CLI-jeva (`<app>-cli mcp`), bez prozora
    /// aplikacija, nad kopijama u folderu zadatka; dva takva koraka rade u istoj aplikaciji
    /// istovremeno. Traži instaliran `<app>-cli`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub headless: bool,
    /// [agent] Fajl koji se kopira u folder zadatka, da agent radi nad kopijom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// [app] Aplikacija (uz `foreach` podrazumevano `{{app}}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "app_schema")]
    pub app: Option<String>,
    /// [app] Komanda iz `engine.commands` te aplikacije, npr. `file.new`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// [app] Parametri komande.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Map<String, Value>>,
    /// [transfer] Aplikacija iz koje se izvozi aktivni dokument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "app_schema")]
    pub from: Option<String>,
    /// [transfer] Aplikacija u koju ide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "app_schema")]
    pub to: Option<String>,
    /// [transfer] Format izvoza, kako ga izvorna aplikacija zove (png, svg, pdf, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// [transfer] `place` (postavi u dokument) ili `open` (otvori kao novi).
    #[serde(default, rename = "as", skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "as_schema")]
    pub as_: Option<TransferAs>,
    /// Jednom za svaku od ovih aplikacija, sa `{{app}}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreach: Option<Foreach>,
    /// Režim dozvola ovog koraka (zamenjuje režim recepta); `dangerous` = Dangerously skip permissions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "permission_schema")]
    pub permission: Option<PermissionMode>,
    /// Koraci koji moraju da se završe pre ovog.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// Kad ovaj korak ne uspe: `stop` (zavisni se preskaču) ili `continue`.
    #[serde(default, skip_serializing_if = "is_stop")]
    pub on_fail: OnFail,
    /// Poruka korisniku kad ovaj korak ne uspe (razlog ide iza nje), npr. „Otvori logo u
    /// VectorCraft-u pa pokreni ponovo“.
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
        "read (samo čitanje), standard, auto ili dangerous (Dangerously skip permissions: sve bez pitanja, upisuje se u audit).",
    )
}

fn mode_schema(_: &mut SchemaGenerator) -> Schema {
    named(RunMode::NAMES, "single: jedan agent za sve aplikacije; per_app: agent po aplikaciji.")
}

fn agent_schema(_: &mut SchemaGenerator) -> Schema {
    named(AgentKind::NAMES, "claude ili codex.")
}

fn as_schema(_: &mut SchemaGenerator) -> Schema {
    named(TransferAs::NAMES, "place: postavi u aktivni dokument; open: otvori kao novi dokument.")
}

/// An app, or a template giving one (`{{app}}` in a `foreach` step, `{{vars.x}}`).
fn app_value() -> Value {
    serde_json::json!({"anyOf": [{"type": "string", "enum": CraftApp::NAMES}, {"type": "string", "pattern": "\\{\\{.*\\}\\}"}]})
}

fn app_schema(_: &mut SchemaGenerator) -> Schema {
    let mut schema = json_schema!({"description": "vectorcraft, photocraft, lightcraft, designcraft, effectcraft, filmcraft, ili šablon ({{app}})."});
    if let (Some(map), Value::Object(any)) = (schema.as_object_mut(), app_value()) {
        map.extend(any);
    }
    schema
}

fn apps_schema(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "array", "items": app_value(), "description": "Aplikacije agenta, ili [\"{{app}}\"] uz foreach."})
}
