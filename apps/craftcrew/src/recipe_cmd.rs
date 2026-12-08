//! `craftcrew recipe`: recipes from the terminal.
//!
//! - `list`: the built-in recipes and the user's (`~/.craftcrew/recipes/*.toml`; one named like a
//!   built-in replaces it).
//! - `show <name|file>`: what a recipe is: variables, steps, what checking says.
//! - `run <name|file> [--var k=v]… [MODE CHOICE] [--dry-run] [--detach]`: the daemon runs it; the
//!   output comes live, grouped by step. `--dry-run` only prints the steps as they would run:
//!   apps, prompts (templates filled in, earlier outputs as placeholders) and modes. A mode chosen
//!   here replaces every step's.
//! - `runs`: the runs, newest first; `resume <id>`: a failed or cancelled run again, only its
//!   steps that did not end done.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::IsTerminal;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anstyle::{AnsiColor, Style};
use craftcrew_core::config::load_config;
use craftcrew_core::paths::{Dir, Paths};
use craftcrew_core::permissions::resolve_permission;
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{AppStatus, Push, RecipeRunInfo, RecipeRunRequest, RecipeRunSummary, RecipeStepInfo};
use craftcrew_proto::{CraftApp, PermissionMode, RecipeStepState, RunMode, TaskState};
use craftcrew_recipes::catalog::{BUILTIN, Entry, catalog, find};
use craftcrew_recipes::resolve::{Env, instances, path_vars, placeholders, resolve_vars, when_holds};
use craftcrew_recipes::{Foreach, Recipe, StepKind, check, skips};
use serde_json::json;

const RED: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Red))).bold();
const YELLOW: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Yellow)));
const DIM: Style = Style::new().dimmed();
const BOLD: Style = Style::new().bold();

fn out(style: Style, text: &str) {
    if std::io::stdout().is_terminal() {
        outln!("{style}{text}{style:#}");
    } else {
        outln!("{text}");
    }
}

fn entries() -> Result<Vec<Entry>, String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    let (list, problems) = catalog(BUILTIN, &paths.dir(Dir::Recipes));
    for p in problems {
        eprintln!("warning: {p}");
    }
    Ok(list)
}

/// `--var name=value`, each.
pub fn parse_vars(list: &[String]) -> Result<BTreeMap<String, String>, String> {
    list.iter()
        .map(|kv| match kv.split_once('=') {
            Some((k, v)) if !k.trim().is_empty() => Ok((k.trim().to_owned(), v.to_owned())),
            _ => Err(format!("--var \"{kv}\": write it as name=value")),
        })
        .collect()
}

pub fn list(json: bool) -> Result<(), String> {
    let all = entries()?;
    if json {
        let rows: Vec<serde_json::Value> = all
            .iter()
            .map(|e| {
                let c = check(&e.source, None);
                json!({"key": e.key, "name": e.name, "description": e.description, "origin": e.origin.describe(),
                    "steps": c.recipe.as_ref().map(|r| r.steps.len()), "valid": c.is_ok()})
            })
            .collect();
        outln!("{}", serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if all.is_empty() {
        outln!("No recipes. Put your own in ~/.craftcrew/recipes/<name>.toml (schema: recipes/schema.json).");
        return Ok(());
    }
    let mut rows = vec![["key", "name", "steps", "origin", "description"].map(str::to_owned)];
    for e in &all {
        let c = check(&e.source, None);
        let steps = match (&c.recipe, c.errors.first()) {
            (Some(r), None) => r.steps.len().to_string(),
            (_, Some(err)) => format!("invalid ({err})"),
            (None, None) => "?".into(),
        };
        rows.push([e.key.clone(), e.name.clone(), steps, e.origin.describe(), e.description.clone()]);
    }
    outln!("{}", table(&rows));
    Ok(())
}

/// Columns padded to their widest cell.
fn table<const N: usize>(rows: &[[String; N]]) -> String {
    let widths: Vec<usize> = (0..N).map(|i| rows.iter().map(|r| r.get(i).map_or(0, |c| c.chars().count())).max().unwrap_or(0)).collect();
    rows.iter()
        .map(|r| {
            r.iter()
                .enumerate()
                .map(|(i, c)| format!("{c:<w$}", w = widths.get(i).copied().unwrap_or(0)))
                .collect::<Vec<_>>()
                .join("  ")
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn kind_label(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Agent => "agent",
        StepKind::App => "app command",
        StepKind::Transfer => "transfer",
        StepKind::Summary => "summary",
        StepKind::Tool => "tool",
        StepKind::Images => "images",
    }
}

/// The values of `given` for the recipe's `file` and `folder` variables as whole paths: one
/// written from the folder the command runs in (`--var folder=clips`) or from the home folder
/// (`~/clips`) is made whole here, since the daemon does not know either.
fn whole_paths(recipe: &Recipe, mut given: BTreeMap<String, String>) -> BTreeMap<String, String> {
    for name in recipe.vars.iter().filter(|(_, v)| v.kind.is_path()).map(|(name, _)| name) {
        let Some(value) = given.get_mut(name) else { continue };
        let written = value.trim();
        if written.is_empty() {
            continue;
        }
        let path = match written.strip_prefix("~/") {
            Some(rest) => std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(rest)),
            None if std::path::Path::new(written).is_absolute() => None,
            None => std::env::current_dir().ok().map(|dir| dir.join(written)),
        };
        if let Some(path) = path {
            *value = path.display().to_string();
        }
    }
    given
}

/// The recipe of `query`, read and checked: its errors refuse it.
fn load(query: &str) -> Result<(Entry, Recipe, Vec<String>), String> {
    let entry = find(&entries()?, query)?;
    let c = check(&entry.source, None);
    match c.recipe {
        Some(r) if c.errors.is_empty() => Ok((entry, r, c.warnings.iter().map(ToString::to_string).collect())),
        _ => Err(format!(
            "recipe \"{}\" ({}) is not valid:\n{}",
            entry.name,
            entry.origin.describe(),
            c.errors.iter().map(|e| format!("  {e}")).collect::<Vec<_>>().join("\n")
        )),
    }
}

pub fn show(query: &str) -> Result<(), String> {
    let (entry, recipe, warnings) = load(query)?;
    out(BOLD, &format!("{} ({})", recipe.name, entry.origin.describe()));
    if !recipe.description.is_empty() {
        outln!("{}", recipe.description);
    }
    if let Some(p) = recipe.permission {
        outln!("recipe mode: {} ({p})", p.label());
    }
    if !recipe.vars.is_empty() {
        outln!("\nVariables:");
        for (name, var) in &recipe.vars {
            let value = var.default.as_deref().map_or_else(|| "required".to_owned(), |d| format!("default \"{d}\""));
            let what = var.description.as_deref().map(|d| format!(" — {d}")).unwrap_or_default();
            let kind = match var.kind {
                craftcrew_recipes::VarKind::Text => String::new(),
                craftcrew_recipes::VarKind::Choice => format!(" (one of: {})", var.choices.join(", ")),
                other => format!(" ({})", other.as_str()),
            };
            outln!("  {name}{kind}: {value}{what}");
        }
    }
    outln!("\nSteps:");
    for (n, id) in craftcrew_recipes::plan::order(&recipe).iter().enumerate() {
        let Some(s) = recipe.steps.iter().find(|s| &s.id == id) else { continue };
        let mut head = format!("{}. {} · {}", n + 1, s.id, kind_label(s.kind));
        let apps: Vec<String> = match s.kind {
            StepKind::Agent => s.apps.clone(),
            StepKind::App => s.app.clone().into_iter().collect(),
            StepKind::Transfer => vec![format!("{} → {}", s.from.as_deref().unwrap_or("?"), s.to.as_deref().unwrap_or("?"))],
            StepKind::Summary | StepKind::Tool => Vec::new(),
            StepKind::Images => s.command.clone().into_iter().collect(),
        };
        if !apps.is_empty() {
            head.push_str(&format!(" · {}", apps.join(", ")));
        }
        match &s.foreach {
            Some(Foreach::Apps(list)) => head.push_str(&format!(" · for each: {}", list.iter().map(|a| a.as_str()).collect::<Vec<_>>().join(", "))),
            Some(Foreach::Every(_)) => head.push_str(" · for each installed"),
            Some(Foreach::Values(list)) => head.push_str(&format!(" · for each value: {list}")),
            Some(Foreach::Files(of)) => head.push_str(&format!(" · for each file: {}", of.files)),
            None => {}
        }
        if let Some(p) = s.permission {
            head.push_str(&format!(" · mode {}", p.label()));
        }
        out(if s.permission.is_some_and(PermissionMode::is_dangerous) { RED } else { BOLD }, &head);
        if !s.needs.is_empty() {
            outln!("   depends on: {}", s.needs.join(", "));
        }
        if let Some(when) = &s.when {
            outln!("   only when: {when}");
        }
        if let Some(tool) = &s.tool {
            let run = s.run.as_deref().map(|r| format!(" {r}")).unwrap_or_default();
            let arguments = s.arguments.as_ref().map(|a| serde_json::Value::Object(a.clone()).to_string()).unwrap_or_default();
            outln!("   tool: {tool}{run} {arguments}");
        }
        let chosen: Vec<String> = [
            (!s.skills.is_empty()).then(|| format!("skills {}", s.skills.join(", "))),
            s.template.as_ref().map(|t| format!("template {t}")),
            s.model.as_ref().map(|m| format!("model {m}")),
            s.effort.as_ref().map(|e| format!("effort {e}")),
            (!s.folders.is_empty()).then(|| format!("material {}", s.folders.join(", "))),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !chosen.is_empty() {
            outln!("   with: {}", chosen.join(" · "));
        }
        if let Some(p) = &s.prompt {
            outln!("   prompt: {}", p.replace('\n', "\n           "));
        }
        if let Some(c) = &s.command {
            let params = s.params.as_ref().map(|p| serde_json::Value::Object(p.clone()).to_string()).unwrap_or_default();
            outln!("   command: {c} {params}");
        }
        if let Some(f) = &s.format {
            outln!("   format: {f}, {}", s.as_.map_or("place", |a| a.as_str()));
        }
        if s.on_fail == craftcrew_recipes::OnFail::Continue {
            outln!("   on failure: continue");
        }
        if let Some(m) = &s.fail_message {
            outln!("   message on failure: {m}");
        }
    }
    for w in warnings {
        out(YELLOW, &format!("warning: {w}"));
    }
    Ok(())
}

/// What `craftcrew recipe run` was asked.
pub struct RunArgs {
    pub query: String,
    pub vars: Vec<String>,
    pub permission: Option<PermissionMode>,
    pub dry_run: bool,
    pub detach: bool,
}

fn installed(client: &Client) -> Result<BTreeSet<CraftApp>, String> {
    let apps: Vec<AppStatus> = client.call("apps.list", &json!(null)).map_err(|e| e.to_string())?;
    Ok(apps.into_iter().filter(|a| a.installed).map(|a| a.app).collect())
}

pub fn run(client: &Client, a: &RunArgs) -> Result<(), String> {
    let (entry, recipe, _) = load(&a.query)?;
    let given = whole_paths(&recipe, parse_vars(&a.vars)?);
    let vars = resolve_vars(&recipe, &given)?;
    path_vars(&recipe, &vars)?;
    if a.dry_run {
        return dry_run(client, &entry, &recipe, &vars, a.permission);
    }
    let pushes = if a.detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let path = match &entry.origin {
        craftcrew_recipes::catalog::Origin::File(p) => Some(p.display().to_string()),
        craftcrew_recipes::catalog::Origin::Builtin(f) => Some(format!("built-in: {f}")),
    };
    let req = RecipeRunRequest { source: entry.source.clone(), path, vars: given, permission: a.permission, step_permissions: Default::default() };
    let info: RecipeRunInfo = client.call("recipes.run", &req).map_err(|e| e.to_string())?;
    for w in &info.warnings {
        out(YELLOW, &format!("warning: {w}"));
    }
    if a.permission.is_some_and(PermissionMode::is_dangerous) || recipe.steps.iter().any(|s| s.permission.is_some_and(PermissionMode::is_dangerous)) {
        out(RED, "Dangerously skip permissions: steps in that mode run without asking anything and are written to the audit.");
    }
    let id = info.summary.id.clone();
    if a.detach {
        outln!("recipe \"{}\" started: {id}", recipe.name);
        outln!("Follow: `craftcrew recipe runs`; resume after a failure: `craftcrew recipe resume {id}`.");
        return Ok(());
    }
    out(DIM, &format!("recipe \"{}\": run {id}", recipe.name));
    follow(client, &pushes.ok_or("no push connection")?, &id)
}

/// `--dry-run`: the steps as they would run, nothing started.
fn dry_run(client: &Client, entry: &Entry, recipe: &Recipe, vars: &BTreeMap<String, String>, explicit: Option<PermissionMode>) -> Result<(), String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    let config = load_config(&paths).map_err(|e| e.to_string())?;
    let installed = installed(client)?;
    out(BOLD, &format!("Recipe \"{}\" ({}): dry run, nothing is started", recipe.name, entry.origin.describe()));
    if !vars.is_empty() {
        outln!("variables: {}", vars.iter().map(|(k, v)| format!("{k} = \"{v}\"")).collect::<Vec<_>>().join(", "));
    }
    if let Some(p) = explicit {
        outln!("mode for all steps: {} (chosen for this run)", p.label());
    }
    let c = check(&entry.source, Some(&installed));
    for w in &c.warnings {
        out(YELLOW, &format!("warning: {w}"));
    }
    let passed = placeholders(recipe);
    let workspace = paths.workspace().display().to_string();
    let env = Env { vars, passed: &passed, installed: &installed, workspace: &workspace };
    for (n, id) in craftcrew_recipes::plan::order(recipe).iter().enumerate() {
        let Some(s) = recipe.steps.iter().find(|s| &s.id == id) else { continue };
        outln!();
        let needs = if s.needs.is_empty() { String::new() } else { format!(" (after: {})", s.needs.join(", ")) };
        out(BOLD, &format!("{}. {} · {}{needs}", n + 1, s.id, kind_label(s.kind)));
        if let Some(skip) = skips(s, &installed).into_iter().find(|k| k.whole) {
            out(YELLOW, &format!("   skipped: {}", skip.message));
            continue;
        }
        if s.kind == StepKind::Summary {
            outln!("   summary of steps {}: table (app, state, screenshots, last screenshot, final text)", s.needs.join(", "));
            outln!("   file: ‹first task's folder›/summary.md (without AI)");
            continue;
        }
        // A condition on the variables is known now; one on an earlier step's output is not.
        match when_holds(s, &env) {
            Ok(Some((false, made))) if !made.contains('‹') => {
                out(YELLOW, &format!("   skipped: `when` does not hold ({made})"));
                continue;
            }
            Ok(Some(_)) => outln!("   only when: {}", s.when.as_deref().unwrap_or_default()),
            Ok(None) => {}
            Err(e) => {
                out(RED, &format!("   cannot run: {e}"));
                continue;
            }
        }
        let list = match instances(s, &env) {
            Ok(list) if list.is_empty() => {
                out(YELLOW, "   skipped: `foreach` has no values");
                continue;
            }
            Ok(list) => list,
            Err(e) => {
                out(RED, &format!("   cannot run: {e}"));
                continue;
            }
        };
        for i in &list {
            let apps: Vec<&str> = i.apps.iter().map(|a| a.display_name()).collect();
            let (mode, source) = resolve_permission(explicit, s.permission.or(recipe.permission), &i.apps, &config);
            let mode_text = format!("mode: {} ({})", mode.label(), source.label());
            let each = i.item.as_ref().map(|v| format!("[{v}] ")).unwrap_or_default();
            if s.kind == StepKind::Tool {
                outln!("   {each}no app, no AI");
            } else {
                outln!("   {each}apps: {}", apps.join(", "));
            }
            out(if mode.is_dangerous() { RED } else { DIM }, &format!("   {mode_text}"));
            match s.kind {
                StepKind::Agent => {
                    let agent = s.agent.unwrap_or(config.default_agent);
                    let how = match s.mode.unwrap_or(RunMode::Single) {
                        RunMode::Single => "one agent for all",
                        RunMode::PerApp => "agent per app",
                    };
                    outln!("   agent: {agent} ({how})");
                    let chosen: Vec<String> = [
                        (!s.skills.is_empty()).then(|| format!("skills {}", s.skills.join(", "))),
                        s.template.as_ref().map(|t| format!("template {t}")),
                        s.model.as_ref().map(|m| format!("model {m}")),
                        s.effort.as_ref().map(|e| format!("effort {e}")),
                        (!i.folders.is_empty()).then(|| format!("material {}", i.folders.join(", "))),
                    ]
                    .into_iter()
                    .flatten()
                    .collect();
                    if !chosen.is_empty() {
                        outln!("   with: {}", chosen.join(" · "));
                    }
                    outln!("   prompt:");
                    for line in i.prompt.as_deref().unwrap_or_default().lines() {
                        outln!("     {line}");
                    }
                }
                StepKind::App => {
                    outln!("   command: {} {}", i.command.as_deref().unwrap_or("?"), serde_json::Value::Object(i.params.clone()));
                }
                StepKind::Transfer => {
                    let from = i.from.map_or("?", |a| a.display_name());
                    let to = i.to.map_or("?", |a| a.display_name());
                    let how = s.as_.unwrap_or(craftcrew_proto::TransferAs::Place).label();
                    outln!("   transfer: {from} → {to}, {}, {how}", i.format.as_deref().unwrap_or("?"));
                }
                StepKind::Tool => outln!("   tool: {}", i.call_text()),
                StepKind::Images => {
                    outln!("   images: {} {} (without AI)", i.command.as_deref().unwrap_or("?"), serde_json::Value::Object(i.params.clone()));
                }
                StepKind::Summary => {}
            }
        }
    }
    Ok(())
}

/// The run, live, grouped by step, until it ends; then its steps as a table.
pub fn follow(client: &Client, pushes: &mpsc::Receiver<Push>, run_id: &str) -> Result<(), String> {
    let interactive = std::io::stdin().is_terminal();
    if interactive {
        // Approvals of its steps' tasks are asked here, on a connection of their own.
        std::thread::spawn(move || {
            if let Ok(paths) = Paths::from_env()
                && let Ok((c, _, _)) = crate::daemon_client::connect_or_start(&paths)
                && let Err(e) = crate::approval_prompt::watch(&c, None)
            {
                eprintln!("approvals: {e}");
            }
        });
    }
    // Ctrl+C: cancel the run; a second one leaves at once.
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let presses = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
    {
        let presses = std::sync::Arc::clone(&presses);
        let _ = ctrlc::set_handler(move || {
            if presses.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 1 {
                std::process::exit(130);
            }
            let _ = stop_tx.send(());
        });
    }
    let mut task_step: HashMap<String, String> = HashMap::new();
    let mut shown: HashMap<String, RecipeStepState> = HashMap::new();
    let mut last_poll = Instant::now();
    let mut cancelling = false;
    let mut show_step = |step: &RecipeStepInfo, task_step: &mut HashMap<String, String>| {
        for t in &step.tasks {
            task_step.insert(t.clone(), step.id.clone());
        }
        if shown.insert(step.id.clone(), step.state) == Some(step.state) {
            return;
        }
        let p = format!("[{}]", step.id);
        match step.state {
            RecipeStepState::Running => {
                let apps: Vec<&str> = step.apps.iter().map(|a| a.display_name()).collect();
                out(DIM, &format!("{p} starting ({})", apps.join(", ")));
            }
            RecipeStepState::WaitingApproval => out(YELLOW, &format!("{p} waiting for approval")),
            RecipeStepState::Done => out(BOLD, &format!("{p} done")),
            RecipeStepState::Failed => out(RED, &format!("{p} failed: {}", step.error.as_deref().unwrap_or("?"))),
            RecipeStepState::Skipped => out(YELLOW, &format!("{p} skipped: {}", step.error.as_deref().unwrap_or("?"))),
            RecipeStepState::Cancelled => out(YELLOW, &format!("{p} cancelled")),
            RecipeStepState::Pending => {}
        }
    };
    loop {
        if stop_rx.try_recv().is_ok() && !cancelling {
            cancelling = true;
            out(YELLOW, "Ctrl+C: cancelling the recipe (once more to leave at once)…");
            let _ = client.call::<_, RecipeRunInfo>("recipes.cancel", &json!({"id": run_id}));
        }
        match pushes.recv_timeout(Duration::from_millis(250)) {
            Ok(Push::RecipeStep { run_id: id, step }) if id == run_id => show_step(&step, &mut task_step),
            Ok(Push::Event { task_id, event }) => {
                if let Some(step) = task_step.get(&task_id) {
                    crate::run::show_event_as(&format!("[{step}]"), &event, interactive);
                }
            }
            Ok(Push::Recipe(summary)) if summary.id == run_id && summary.state.is_terminal() => break,
            Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("the connection to the daemon was lost".into()),
        }
        // A push may be missed: the run is asked for now and then.
        if last_poll.elapsed() > Duration::from_secs(2) {
            last_poll = Instant::now();
            if let Ok(info) = client.call::<_, RecipeRunInfo>("recipes.get", &json!({"id": run_id})) {
                for step in &info.steps {
                    show_step(step, &mut task_step);
                }
                if info.summary.state.is_terminal() {
                    break;
                }
            }
        }
    }
    let info: RecipeRunInfo = client.call("recipes.get", &json!({"id": run_id})).map_err(|e| e.to_string())?;
    outln!();
    outln!("{}", steps_table(&info.steps));
    if let Some((winner, reasons)) = info.steps.iter().rev().filter(|s| s.state == RecipeStepState::Done).find_map(|s| verdict(s.output.as_deref()?))
    {
        out(BOLD, &format!("The judge suggests: {winner}"));
        for r in reasons {
            outln!("  - {r}");
        }
        outln!("Pick a result (it opens in the app): `craftcrew recipe pick {run_id} <step>`, e.g. `craftcrew recipe pick {run_id} {winner}`.");
    }
    let s = &info.summary;
    match s.state {
        TaskState::Done => {
            out(BOLD, &format!("Recipe \"{}\" is done ({}).", s.name, s.id));
            Ok(())
        }
        state => {
            let why = s.error.clone().unwrap_or_else(|| state.label().to_owned());
            let failed = format!("recipe \"{}\": {} ({why}); resume: `craftcrew recipe resume {}`", s.name, state.label(), s.id);
            Err(crate::exit::with(crate::exit::Exit::TaskFailed, failed))
        }
    }
}

/// A judge's `{"winner": …, "reasons": […]}` in a step's output (text around it is allowed).
pub fn verdict(output: &str) -> Option<(String, Vec<String>)> {
    craftcrew_proto::ipc::RecipeVerdict::parse(output).map(|v| (v.winner, v.reasons))
}

/// `craftcrew recipe pick <run> <step>`: that step's result opened in its app, with the window.
pub fn pick(client: &Client, id: &str, step: &str) -> Result<(), String> {
    let pushes = client.subscribe().map_err(|e| e.to_string())?;
    let started: craftcrew_proto::ipc::TransferStarted = client.call("recipes.pick", &json!({"id": id, "step": step})).map_err(|e| e.to_string())?;
    let to = started.task.apps.last().map_or("the app", |a| a.display_name());
    out(DIM, &format!("picked step `{step}`: opening its result in {to}"));
    crate::run::follow(client, &pushes, std::slice::from_ref(&started.task))
}

fn took(start: Option<i64>, end: Option<i64>) -> String {
    match (start, end) {
        (Some(a), Some(b)) => crate::run::duration(b - a),
        _ => "—".into(),
    }
}

/// The steps of a run: state, apps, tasks, duration, why.
pub fn steps_table(steps: &[RecipeStepInfo]) -> String {
    let mut rows = vec![["step", "kind", "state", "apps", "tasks", "duration", "note"].map(str::to_owned)];
    for s in steps {
        let apps: Vec<&str> = s.apps.iter().map(|a| a.display_name()).collect();
        rows.push([
            s.id.clone(),
            s.kind.clone(),
            s.state.label().to_owned(),
            if apps.is_empty() { "—".into() } else { apps.join(", ") },
            if s.tasks.is_empty() { "—".into() } else { s.tasks.join(", ") },
            took(s.started_at, s.finished_at),
            s.error.clone().unwrap_or_default().lines().next().unwrap_or_default().chars().take(80).collect(),
        ]);
    }
    table(&rows)
}

pub fn runs(client: &Client, limit: u32, json_out: bool) -> Result<(), String> {
    let runs: Vec<RecipeRunSummary> = client.call("recipes.runs", &json!({"limit": limit})).map_err(|e| e.to_string())?;
    if json_out {
        outln!("{}", serde_json::to_string_pretty(&runs).map_err(|e| e.to_string())?);
        return Ok(());
    }
    if runs.is_empty() {
        outln!("No recipe has been run yet (`craftcrew recipe run <name>`).");
        return Ok(());
    }
    let mut rows = vec![["id", "recipe", "state", "mode", "started", "duration", "note"].map(str::to_owned)];
    for r in &runs {
        rows.push([
            r.id.clone(),
            r.name.clone(),
            r.state.label().to_owned(),
            r.permission.map_or_else(|| "per step".to_owned(), |p| p.label().to_owned()),
            craftcrew_core::time::utc_minute(r.created_at),
            took(r.started_at, r.finished_at),
            r.error.clone().unwrap_or_default(),
        ]);
    }
    outln!("{}", table(&rows));
    Ok(())
}

pub fn resume(client: &Client, id: &str, detach: bool) -> Result<(), String> {
    let pushes = if detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let info: RecipeRunInfo = client.call("recipes.resume", &json!({"id": id})).map_err(|e| e.to_string())?;
    let again: Vec<&str> = info.steps.iter().filter(|s| s.state == RecipeStepState::Pending).map(|s| s.id.as_str()).collect();
    outln!("recipe \"{}\" ({id}): again {}", info.summary.name, if again.is_empty() { "—".to_owned() } else { again.join(", ") });
    if detach {
        return Ok(());
    }
    follow(client, &pushes.ok_or("no push connection")?, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vars_and_tables() {
        assert_eq!(
            parse_vars(&["a=1".into(), "b=x=y".into()]).unwrap(),
            [("a".to_owned(), "1".to_owned()), ("b".to_owned(), "x=y".to_owned())].into()
        );
        assert!(parse_vars(&["none".into()]).is_err());
        assert!(parse_vars(&["=1".into()]).is_err());
        let t = table(&[["a".to_owned(), "bb".to_owned()], ["ccc".to_owned(), "d".to_owned()]]);
        assert_eq!(t, "a    bb\nccc  d");
        assert_eq!(
            verdict("Here:\n{\"winner\": \"b\", \"reasons\": [\"cleaner\", \"more accurate\"]}\n"),
            Some(("b".into(), vec!["cleaner".into(), "more accurate".into()]))
        );
        assert_eq!(verdict("{\"winner\": \"a\", \"reasons\": \"one\"}"), Some(("a".into(), vec!["one".into()])));
        assert_eq!(verdict("no JSON"), None);
    }
}
