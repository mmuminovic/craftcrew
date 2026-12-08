//! What models and efforts each agent CLI offers, read from the CLI itself (docs/ARCHITECTURE.md ›
//! Models and effort).
//!
//! - Codex: `codex debug models` prints JSON, `{"models": [{slug, display_name, visibility,
//!   priority, default_reasoning_level, supported_reasoning_levels: [{effort, …}]}]}`; the models
//!   with `visibility: "list"` are the ones its picker shows, in `priority` order ([`codex_catalog`]).
//! - Claude Code has no list: `claude --help` names the aliases in its `--model` description
//!   ("e.g. 'fable', 'opus', or 'sonnet'"), `haiku` is added, and the efforts are in its `--effort`
//!   description ("(low, medium, high, xhigh, max)") ([`claude_catalog`]). Text it does not
//!   recognize gives [`CLAUDE_ALIASES`] / [`CLAUDE_EFFORTS`] with `source: builtin`.
//! - Gemini: `agy models` prints one model per line, `<slug>\t<name>` ("Fetching available
//!   models..." goes to stderr), and `agy --help` names the efforts in its `--effort` description
//!   ("(low|medium|high|xhigh|max)", on stderr) ([`gemini_catalog`]). A slug that ends in an effort
//!   (`gemini-3.8-flash-high`) has it in its name: such a model gets no efforts.
//!
//! The questions go through [`crate::auth`]'s, with the agent's cleaned environment and a 20 s
//! limit; none spends the subscription. A CLI that is not found or fails gives its built-in
//! efforts and an `error`, never a panic. Keeping the result is the daemon's job.

use std::path::Path;

use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{AgentModel, AgentModels, CatalogSource};
use serde_json::Value;

use crate::auth::{ask, bin_name, locate, parse_version};

/// Efforts from the lowest; one a CLI names that is not here comes after them, in its order.
pub const EFFORT_ORDER: &[&str] = &["none", "minimal", "low", "medium", "high", "xhigh", "max", "ultra"];

/// Claude Code's aliases when `claude --help` does not name them.
pub const CLAUDE_ALIASES: &[&str] = &["fable", "opus", "sonnet", "haiku"];
/// Claude Code's efforts when `claude --help` does not name them.
pub const CLAUDE_EFFORTS: &[&str] = &["low", "medium", "high", "xhigh", "max"];
/// Codex's efforts when `codex debug models` cannot be read.
pub const CODEX_EFFORTS: &[&str] = &["low", "medium", "high", "xhigh"];
/// `agy`'s efforts when `agy --help` does not name them (its docs: `low|medium|high`).
pub const GEMINI_EFFORTS: &[&str] = &["low", "medium", "high"];

/// A slug ending in one of these has its effort in its name (`gemini-3.8-flash-high`).
const EFFORT_SUFFIXES: &[&str] = &["-low", "-medium", "-high"];

/// Whether `agy`'s model `slug` names its effort (`gemini-3.8-flash-high`): it takes no `--effort`.
pub fn effort_in_name(slug: &str) -> bool {
    EFFORT_SUFFIXES.iter().any(|s| slug.ends_with(s))
}

/// Whether `model` and `effort` (as a task will start with them) are something `catalog`'s CLI
/// offers. `Err`: an effort the model does not take, with the ones it does. `Ok`: what may still
/// not be what was meant — a Codex or Gemini model the list does not name (the CLI knows hidden
/// ones too), an effort a model with its effort in its name will not get. Any full Claude model
/// name is fine.
pub fn check(catalog: &AgentModels, model: Option<&str>, effort: Option<&str>) -> Result<Vec<String>, String> {
    let mut warnings = Vec::new();
    let known = model.and_then(|m| catalog.models.iter().find(|x| x.id == m));
    if let (Some(m), None) = (model, known)
        && catalog.agent != AgentKind::Claude
        && !catalog.models.is_empty()
    {
        warnings.push(format!(
            "{} does not list the model {m} (`craftcrew agents models {}`); it is sent as given",
            bin_name(catalog.agent),
            catalog.agent
        ));
    }
    let Some(effort) = effort else { return Ok(warnings) };
    match known {
        Some(m) if m.efforts.is_empty() => {
            warnings.push(format!("{} has its effort in its name, so effort {effort} is not sent", m.id));
            Ok(warnings)
        }
        Some(m) if !m.efforts.iter().any(|e| e == effort) => {
            Err(format!("{} does not support effort {effort}; choose one of: {}", m.id, m.efforts.join(", ")))
        }
        Some(_) => Ok(warnings),
        None if !catalog.efforts.is_empty() && !catalog.efforts.iter().any(|e| e == effort) => {
            let who = model.map_or_else(|| bin_name(catalog.agent).to_owned(), str::to_owned);
            Err(format!("{who} does not support effort {effort}; choose one of: {}", catalog.efforts.join(", ")))
        }
        None => Ok(warnings),
    }
}

fn strings(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| (*x).to_owned()).collect()
}

/// The efforts CraftCrew assumes for `agent` when its CLI says nothing.
pub fn builtin_efforts(agent: AgentKind) -> Vec<String> {
    strings(match agent {
        AgentKind::Claude => CLAUDE_EFFORTS,
        AgentKind::Codex => CODEX_EFFORTS,
        AgentKind::Gemini => GEMINI_EFFORTS,
    })
}

/// `efforts` once each, from the lowest ([`EFFORT_ORDER`]); unknown ones after, as they came.
pub fn sort_efforts(efforts: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in efforts {
        if !e.is_empty() && !out.contains(&e) {
            out.push(e);
        }
    }
    let rank = |e: &String| EFFORT_ORDER.iter().position(|o| o == e).unwrap_or(EFFORT_ORDER.len());
    out.sort_by_key(rank);
    out
}

/// The catalog when the CLI could not be read: no models, the built-in efforts and why.
pub fn builtin(agent: AgentKind, cli_version: Option<String>, error: Option<String>) -> AgentModels {
    let models = match agent {
        AgentKind::Claude => CLAUDE_ALIASES.iter().map(|a| alias_model(a, CLAUDE_EFFORTS)).collect(),
        AgentKind::Codex | AgentKind::Gemini => Vec::new(),
    };
    AgentModels { agent, models, efforts: builtin_efforts(agent), default_effort: None, source: CatalogSource::Builtin, cli_version, error }
}

fn alias_model(alias: &str, efforts: &[&str]) -> AgentModel {
    AgentModel { id: alias.to_owned(), name: capitalized(alias), efforts: strings(efforts), default_effort: None }
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// `codex debug models` → the listed models in `priority` order, each with its own efforts.
pub fn codex_catalog(json: &str) -> Result<AgentModels, String> {
    let v: Value = serde_json::from_str(json.trim()).map_err(|e| format!("`codex debug models` did not print JSON: {e}"))?;
    let all = v.get("models").and_then(Value::as_array).ok_or("`codex debug models` has no `models` list")?;
    let text = |m: &Value, key: &str| m.get(key).and_then(Value::as_str).map(str::to_owned);
    let mut listed: Vec<(i64, AgentModel)> = all
        .iter()
        .filter(|m| m.get("visibility").and_then(Value::as_str) == Some("list"))
        .filter_map(|m| {
            let id = text(m, "slug")?;
            let efforts = m
                .get("supported_reasoning_levels")
                .and_then(Value::as_array)
                .map(|levels| levels.iter().filter_map(|l| text(l, "effort")).collect::<Vec<_>>())
                .unwrap_or_default();
            let model = AgentModel {
                name: text(m, "display_name").unwrap_or_else(|| id.clone()),
                id,
                efforts: sort_efforts(efforts),
                default_effort: text(m, "default_reasoning_level"),
            };
            Some((m.get("priority").and_then(Value::as_i64).unwrap_or(i64::MAX), model))
        })
        .collect();
    if listed.is_empty() {
        return Err("`codex debug models` lists no model".to_owned());
    }
    // Stable: models of the same priority keep the CLI's order.
    listed.sort_by_key(|(priority, _)| *priority);
    let models: Vec<AgentModel> = listed.into_iter().map(|(_, m)| m).collect();
    let efforts = sort_efforts(models.iter().flat_map(|m| m.efforts.iter().cloned()));
    let default_effort = models.first().and_then(|m| m.default_effort.clone());
    Ok(AgentModels { agent: AgentKind::Codex, models, efforts, default_effort, source: CatalogSource::Cli, cli_version: None, error: None })
}

/// Whether a line of a help text starts like an option: `-p`, `--print` (not a list item `- …`).
fn starts_like_an_option(trimmed: &str) -> bool {
    let name = trimmed.trim_start_matches('-');
    let dashes = trimmed.len() - name.len();
    (1..=2).contains(&dashes) && name.starts_with(|c: char| c.is_ascii_alphanumeric())
}

/// The options of a `--help` text: each one's names (`-p`, `--print`) and its description, with
/// the lines it is wrapped over joined.
///
/// An option starts a line at the options' own indent: the least indent of a line that starts
/// like one, or four columns further for an option with a long name only (clap sets `--enable`
/// under the `--config` of `-c, --config`). A deeper line that starts with a dash is a wrapped
/// description that happens to mention an option (`claude --help`: "…continues that" /
/// "--resume <session-id>, …"), and stays with the option it describes.
pub fn help_options(help: &str) -> Vec<(Vec<String>, String)> {
    let indent_of = |line: &str| line.len() - line.trim_start().len();
    let own = help.lines().filter(|l| starts_like_an_option(l.trim_start())).map(indent_of).min().unwrap_or(0);
    let mut out: Vec<(Vec<String>, String, usize)> = Vec::new();
    for line in help.lines() {
        let trimmed = line.trim_start();
        let indent = indent_of(line);
        if starts_like_an_option(trimmed) && (indent == own || (indent == own + 4 && trimmed.starts_with("--"))) {
            let (head, description) = match trimmed.find("  ") {
                Some(i) => (trimmed.get(..i).unwrap_or_default(), trimmed.get(i..).unwrap_or_default().trim()),
                None => (trimmed, ""),
            };
            let names = head.split([',', ' ']).filter(|w| w.starts_with('-')).map(str::to_owned).collect();
            out.push((names, description.to_owned(), indent));
        } else if !trimmed.is_empty()
            && let Some((_, description, option_indent)) = out.last_mut()
            && indent > *option_indent
        {
            if !description.is_empty() {
                description.push(' ');
            }
            description.push_str(trimmed);
        }
    }
    out.into_iter().map(|(names, description, _)| (names, description)).collect()
}

/// The description of `flag` in a `--help` text.
fn option_description(help: &str, flag: &str) -> Option<String> {
    help_options(help).into_iter().find(|(names, _)| names.iter().any(|n| n == flag)).map(|(_, d)| d)
}

/// The values in the last parentheses of an option's description: `(low, medium, high)` or
/// `(low|medium|high)`.
pub fn listed_values(description: &str) -> Vec<String> {
    let Some(open) = description.rfind('(') else { return Vec::new() };
    let inside = description.get(open + 1..).unwrap_or_default();
    let inside = inside.split(')').next().unwrap_or_default();
    let values: Vec<String> = inside.split([',', '|']).map(|v| v.trim().to_owned()).collect();
    if values.iter().all(|v| is_word(v)) { values } else { Vec::new() }
}

/// A slug, alias or effort: lowercase letters, digits, `.`, `-`, `_`.
fn is_word(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_'))
}

/// `claude --help` → its aliases (and `haiku`), each with every effort.
pub fn claude_catalog(help: &str) -> AgentModels {
    let aliases: Vec<String> = option_description(help, "--model")
        .map(|d| d.split('\'').skip(1).step_by(2).filter(|w| is_word(w)).map(str::to_owned).collect())
        .unwrap_or_default();
    let efforts = option_description(help, "--effort").map(|d| listed_values(&d)).unwrap_or_default();
    if aliases.is_empty() || efforts.is_empty() {
        return builtin(AgentKind::Claude, None, None);
    }
    let mut aliases = aliases;
    // `haiku` is an alias the help does not show among its examples.
    if !aliases.iter().any(|a| a == "haiku") {
        aliases.push("haiku".to_owned());
    }
    let efforts = sort_efforts(efforts);
    let models = aliases.iter().map(|a| AgentModel { id: a.clone(), name: capitalized(a), efforts: efforts.clone(), default_effort: None }).collect();
    AgentModels { agent: AgentKind::Claude, models, efforts, default_effort: None, source: CatalogSource::Cli, cli_version: None, error: None }
}

/// `agy models` → `(slug, name)` per model: `<slug>\t<name>` lines (or `<slug>  <name>`, or a bare
/// slug), or a JSON list of slugs or `{id|slug, name|display_name}`. Headers and other lines are
/// skipped.
pub fn agy_model_list(text: &str) -> Vec<(String, String)> {
    let trimmed = text.trim();
    if trimmed.starts_with('[') || trimmed.starts_with('{') {
        let Ok(v) = serde_json::from_str::<Value>(trimmed) else { return Vec::new() };
        let items = v.as_array().cloned().or_else(|| v.get("models").and_then(Value::as_array).cloned()).unwrap_or_default();
        return items
            .iter()
            .filter_map(|item| match item {
                Value::String(s) => Some((s.clone(), s.clone())),
                Value::Object(_) => {
                    let get = |k: &str| item.get(k).and_then(Value::as_str).map(str::to_owned);
                    let id = get("id").or_else(|| get("slug"))?;
                    Some((id.clone(), get("display_name").or_else(|| get("name")).unwrap_or(id)))
                }
                _ => None,
            })
            .filter(|(id, _)| is_word(id))
            .collect();
    }
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            let (slug, rest) = match line.split_once('\t').or_else(|| line.split_once("  ")) {
                Some((slug, rest)) => (slug.trim(), rest.trim()),
                None => (line, ""),
            };
            is_word(slug).then(|| (slug.to_owned(), if rest.is_empty() { slug.to_owned() } else { rest.to_owned() }))
        })
        .collect()
}

/// `agy models` and `agy --help` (either may be missing) → the models, each with the efforts
/// unless its slug already names one.
pub fn gemini_catalog(models: &str, help: Option<&str>) -> AgentModels {
    let from_help = help.and_then(|h| option_description(h, "--effort")).map(|d| listed_values(&d)).unwrap_or_default();
    let efforts = if from_help.is_empty() { builtin_efforts(AgentKind::Gemini) } else { sort_efforts(from_help) };
    let models: Vec<AgentModel> = agy_model_list(models)
        .into_iter()
        .map(|(id, name)| {
            let efforts = if effort_in_name(&id) { Vec::new() } else { efforts.clone() };
            AgentModel { id, name, efforts, default_effort: None }
        })
        .collect();
    let source = if models.is_empty() { CatalogSource::Builtin } else { CatalogSource::Cli };
    AgentModels { agent: AgentKind::Gemini, models, efforts, default_effort: None, source, cli_version: None, error: None }
}

/// The CLI's version (`--version`), found by [`locate`].
pub fn cli_version(agent: AgentKind) -> Option<String> {
    version_at(&locate(agent)?, &[])
}

/// `bin --version`, parsed.
pub fn version_at(bin: &Path, extra_env: &[(String, String)]) -> Option<String> {
    ask(bin, &["--version"], extra_env).ok().filter(|a| a.success).and_then(|a| parse_version(&a.stdout))
}

/// `agent`'s catalog from the CLI found by [`locate`].
pub fn read(agent: AgentKind) -> AgentModels {
    read_at(agent, locate(agent).as_deref(), &[])
}

/// `agent`'s catalog from the CLI at `bin` (`None`: not found); `extra_env` is laid over the
/// cleaned environment, as for an agent.
pub fn read_at(agent: AgentKind, bin: Option<&Path>, extra_env: &[(String, String)]) -> AgentModels {
    let Some(bin) = bin else {
        return builtin(agent, None, Some(format!("{} is not installed", bin_name(agent))));
    };
    let version = version_at(bin, extra_env);
    let failed = |what: &str, why: String| builtin(agent, version.clone(), Some(format!("`{} {what}` failed: {why}", bin_name(agent))));
    let run = |args: &[&str]| -> Result<String, String> {
        let answer = ask(bin, args, extra_env)?;
        if answer.success && args == ["--help"] {
            // `agy --help` (Go's flag package) prints on stderr.
            Ok(format!("{}\n{}", answer.stdout, answer.stderr))
        } else if answer.success {
            Ok(answer.stdout)
        } else {
            let said = format!("{} {}", answer.stderr.trim(), answer.stdout.trim());
            Err(said.trim().chars().take(300).collect())
        }
    };
    let mut catalog = match agent {
        AgentKind::Codex => match run(&["debug", "models"]) {
            Ok(json) => codex_catalog(&json).unwrap_or_else(|e| builtin(agent, None, Some(e))),
            Err(e) => return failed("debug models", e),
        },
        AgentKind::Claude => match run(&["--help"]) {
            Ok(help) => claude_catalog(&help),
            Err(e) => return failed("--help", e),
        },
        AgentKind::Gemini => match run(&["models"]) {
            Ok(list) => {
                let help = run(&["--help"]).ok();
                let catalog = gemini_catalog(&list, help.as_deref());
                if catalog.models.is_empty() { builtin(agent, None, Some("`agy models` lists no model".to_owned())) } else { catalog }
            }
            Err(e) => return failed("models", e),
        },
    };
    catalog.cli_version = version;
    catalog
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testkit/fixtures/models").join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn ids(c: &AgentModels) -> Vec<&str> {
        c.models.iter().map(|m| m.id.as_str()).collect()
    }

    #[test]
    fn efforts_from_the_lowest() {
        let e = sort_efforts(strings(&["ultra", "low", "max", "custom", "medium", "low", "xhigh", "high"]));
        assert_eq!(e, ["low", "medium", "high", "xhigh", "max", "ultra", "custom"]);
    }

    #[test]
    fn codex_lists_only_its_picker_models_by_priority() {
        let c = codex_catalog(&fixture("codex-debug-models.json")).unwrap();
        assert_eq!(c.source, CatalogSource::Cli);
        assert_eq!(ids(&c), ["gpt-6.1-sol", "gpt-6-sol", "gpt-5.6-luna"], "no `hide` models, by priority");
        let sol = &c.models[0];
        assert_eq!(sol.name, "GPT-6.1-Sol");
        assert_eq!(sol.efforts, ["low", "medium", "high", "xhigh", "max", "ultra"]);
        assert_eq!(sol.default_effort.as_deref(), Some("low"));
        assert_eq!(c.models[2].efforts, ["low", "medium", "high", "xhigh", "max"]);
        assert_eq!(c.models[2].default_effort.as_deref(), Some("medium"));
        assert_eq!(c.efforts, ["low", "medium", "high", "xhigh", "max", "ultra"], "the union");
        assert_eq!(c.default_effort.as_deref(), Some("low"));
        assert!(codex_catalog("not json").is_err());
        assert!(codex_catalog(r#"{"models": [{"slug": "x", "visibility": "hide"}]}"#).is_err());
    }

    #[test]
    fn claude_from_its_help_and_built_in_otherwise() {
        let c = claude_catalog(&fixture("claude-help.txt"));
        assert_eq!(c.source, CatalogSource::Cli);
        assert_eq!(ids(&c), ["fable", "opus", "sonnet", "haiku"]);
        assert_eq!(c.efforts, ["low", "medium", "high", "xhigh", "max"]);
        assert!(c.models.iter().all(|m| m.efforts == c.efforts));
        assert_eq!(c.models[1].name, "Opus");
        // A help it does not recognize: the built-in list.
        let b = claude_catalog("Usage: claude [options]\n  --model <model>  Model to use\n");
        assert_eq!(b.source, CatalogSource::Builtin);
        assert_eq!(ids(&b), CLAUDE_ALIASES);
        assert_eq!(b.efforts, CLAUDE_EFFORTS);
    }

    /// `claude --help` of 2.1.339 wraps descriptions at column 40, and a wrapped line may start
    /// with an option it mentions; clap puts an option without a short name four columns in.
    #[test]
    fn a_wrapped_line_that_mentions_an_option_is_not_an_option() {
        let help = "Options:\n  \
            --bg                                  Start the session in the background. With\n                                        \
            --resume <session-id>, continues that\n                                        \
            session.\n  \
            --effort <level>                      Effort level (only works with\n                                        \
            --print) (low, medium, high)\n  \
            -r, --resume [value]                  Resume a conversation by session ID\n  \
            - a list item, not an option\n";
        let opts = help_options(help);
        let names: Vec<&[String]> = opts.iter().map(|(names, _)| names.as_slice()).collect();
        assert_eq!(names, [&["--bg".to_owned()][..], &["--effort".to_owned()], &["-r".to_owned(), "--resume".to_owned()]]);
        assert_eq!(opts[0].1, "Start the session in the background. With --resume <session-id>, continues that session.");
        // The first `--resume` is the option, not the mention in the description of `--bg`.
        assert_eq!(option_description(help, "--resume").as_deref(), Some("Resume a conversation by session ID"));
        // The values are still the last parentheses, across the wrapped line.
        assert_eq!(listed_values(&opts[1].1), ["low", "medium", "high"]);

        let clap = "Options:\n  -c, --config <key=value>\n          Override a value: use\n          --config a=b twice\n      --enable <FEATURE>\n          Enable a feature\n  -m, --model <MODEL>\n          - on-request: ask\n";
        let opts = help_options(clap);
        assert_eq!(opts.iter().map(|(n, _)| n.join(" ")).collect::<Vec<_>>(), ["-c --config", "--enable", "-m --model"]);
        assert_eq!(opts[0].1, "Override a value: use --config a=b twice");
        assert_eq!(opts[2].1, "- on-request: ask");
    }

    #[test]
    fn wrapped_help_lines_are_joined() {
        let help = "Options:\n  --effort <level>     Effort level for the\n                       current session (low, medium,\n                       high)\n  -p, --print          Print\n";
        let opts = help_options(help);
        assert_eq!(opts[0], (strings(&["--effort"]), "Effort level for the current session (low, medium, high)".to_owned()));
        assert_eq!(opts[1].0, ["-p", "--print"]);
        assert_eq!(listed_values("Reasoning effort (low|medium|high|xhigh|max)"), ["low", "medium", "high", "xhigh", "max"]);
        assert!(listed_values("Model (e.g. Something Else)").is_empty());
    }

    #[test]
    fn gemini_models_and_efforts() {
        let c = gemini_catalog(&fixture("agy-models.txt"), Some(&fixture("agy-help.txt")));
        assert_eq!(c.source, CatalogSource::Cli);
        assert_eq!(ids(&c)[..3], ["gemini-3.8-flash-high", "gemini-3.8-flash-medium", "gemini-3.8-flash-low"]);
        assert_eq!(c.models[0].name, "Gemini 3.8 Flash (High)");
        assert_eq!(c.efforts, ["low", "medium", "high", "xhigh", "max"], "from agy --help");
        // The effort in the slug: none to choose; otherwise every effort.
        assert!(c.models[0].efforts.is_empty());
        let sonnet = c.models.iter().find(|m| m.id == "claude-sonnet-4-6").unwrap();
        assert_eq!(sonnet.efforts, c.efforts);
        // Without its help: the built-in efforts.
        assert_eq!(gemini_catalog("gemini-x\n", None).efforts, GEMINI_EFFORTS);
        // Other shapes of `agy models`.
        assert_eq!(
            agy_model_list("Fetching available models...\nNAME  DESCRIPTION\ngemini-a  Gemini A\n\ngemini-b\n"),
            [("gemini-a".to_owned(), "Gemini A".to_owned()), ("gemini-b".to_owned(), "gemini-b".to_owned())]
        );
        assert_eq!(agy_model_list(r#"[{"id": "gemini-a", "display_name": "A"}, "gemini-b"]"#).len(), 2);
        assert_eq!(gemini_catalog("", None).source, CatalogSource::Builtin);
    }

    #[test]
    fn choices_are_checked_against_the_catalog() {
        let codex = codex_catalog(&fixture("codex-debug-models.json")).unwrap();
        assert_eq!(check(&codex, Some("gpt-6.1-sol"), Some("ultra")), Ok(vec![]));
        assert_eq!(
            check(&codex, Some("gpt-5.6-luna"), Some("ultra")),
            Err("gpt-5.6-luna does not support effort ultra; choose one of: low, medium, high, xhigh, max".into())
        );
        // No model: the efforts of any model.
        assert_eq!(check(&codex, None, Some("max")), Ok(vec![]));
        assert!(check(&codex, None, Some("enormous")).unwrap_err().starts_with("codex does not support effort enormous; choose one of: low"));
        // A model the list does not name: a warning, not an error (hidden ones work too).
        let w = check(&codex, Some("gpt-reserve"), Some("high")).unwrap();
        assert_eq!(w, ["codex does not list the model gpt-reserve (`craftcrew agents models codex`); it is sent as given"]);
        // Claude: any full name is fine, its effort checked against Claude's efforts.
        let claude = claude_catalog(&fixture("claude-help.txt"));
        assert_eq!(check(&claude, Some("claude-opus-4-6-20260101"), Some("xhigh")), Ok(vec![]));
        assert!(check(&claude, Some("opus"), Some("ultra")).unwrap_err().contains("choose one of: low, medium, high, xhigh, max"));
        // Gemini: the effort in the slug.
        let gemini = gemini_catalog(&fixture("agy-models.txt"), Some(&fixture("agy-help.txt")));
        assert_eq!(
            check(&gemini, Some("gemini-3.8-flash-high"), Some("low")).unwrap(),
            ["gemini-3.8-flash-high has its effort in its name, so effort low is not sent"]
        );
        assert_eq!(check(&gemini, Some("claude-sonnet-4-6"), Some("max")), Ok(vec![]));
        assert!(effort_in_name("gpt-oss-120b-medium") && !effort_in_name("claude-sonnet-4-6"));
    }

    #[test]
    fn a_missing_cli_is_an_error_not_a_panic() {
        for agent in AgentKind::ALL {
            let c = read_at(*agent, None, &[]);
            assert_eq!(c.source, CatalogSource::Builtin);
            assert_eq!(c.error, Some(format!("{} is not installed", bin_name(*agent))));
            assert_eq!(c.efforts, builtin_efforts(*agent));
        }
    }
}
