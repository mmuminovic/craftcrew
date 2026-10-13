//! `ork recipe`: recipes from the terminal.
//!
//! - `list`: the built-in recipes and the user's (`~/.orkestar/recipes/*.toml`; one named like a
//!   built-in replaces it).
//! - `show <ime|fajl>`: what a recipe is: variables, steps, what checking says.
//! - `run <ime|fajl> [--var k=v]… [IZBOR REŽIMA] [--dry-run] [--detach]`: the daemon runs it; the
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
use orkestar_core::config::load_config;
use orkestar_core::paths::{Dir, Paths};
use orkestar_core::permissions::resolve_permission;
use orkestar_ipc::Client;
use orkestar_proto::ipc::{AppStatus, Push, RecipeRunInfo, RecipeRunRequest, RecipeRunSummary, RecipeStepInfo};
use orkestar_proto::{CraftApp, PermissionMode, RecipeStepState, RunMode, TaskState};
use orkestar_recipes::catalog::{BUILTIN, Entry, catalog, find};
use orkestar_recipes::resolve::{Env, instances, placeholders, resolve_vars};
use orkestar_recipes::{Foreach, Recipe, StepKind, check, skips};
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
        eprintln!("upozorenje: {p}");
    }
    Ok(list)
}

/// `--var ime=vrednost`, each.
pub fn parse_vars(list: &[String]) -> Result<BTreeMap<String, String>, String> {
    list.iter()
        .map(|kv| match kv.split_once('=') {
            Some((k, v)) if !k.trim().is_empty() => Ok((k.trim().to_owned(), v.to_owned())),
            _ => Err(format!("--var „{kv}“: piše se ime=vrednost")),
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
        outln!("Nema recepata. Svoje stavi u ~/.orkestar/recipes/<ime>.toml (šema: recipes/schema.json).");
        return Ok(());
    }
    let mut rows = vec![["ime", "naziv", "koraci", "izvor", "opis"].map(str::to_owned)];
    for e in &all {
        let c = check(&e.source, None);
        let steps = match (&c.recipe, c.errors.first()) {
            (Some(r), None) => r.steps.len().to_string(),
            (_, Some(err)) => format!("neispravan ({err})"),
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

fn kind_sr(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Agent => "agent",
        StepKind::App => "komanda aplikacije",
        StepKind::Transfer => "prenos",
        StepKind::Summary => "rezime",
    }
}

/// The recipe of `query`, read and checked: its errors refuse it.
fn load(query: &str) -> Result<(Entry, Recipe, Vec<String>), String> {
    let entry = find(&entries()?, query)?;
    let c = check(&entry.source, None);
    match c.recipe {
        Some(r) if c.errors.is_empty() => Ok((entry, r, c.warnings.iter().map(ToString::to_string).collect())),
        _ => Err(format!(
            "recept „{}“ ({}) nije ispravan:\n{}",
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
        outln!("režim recepta: {} ({p})", p.label_sr());
    }
    if !recipe.vars.is_empty() {
        outln!("\nPromenljive:");
        for (name, var) in &recipe.vars {
            let value = var.default.as_deref().map_or_else(|| "obavezna".to_owned(), |d| format!("podrazumevano „{d}“"));
            let what = var.description.as_deref().map(|d| format!(" — {d}")).unwrap_or_default();
            outln!("  {name}: {value}{what}");
        }
    }
    outln!("\nKoraci:");
    for (n, id) in orkestar_recipes::plan::order(&recipe).iter().enumerate() {
        let Some(s) = recipe.steps.iter().find(|s| &s.id == id) else { continue };
        let mut head = format!("{}. {} · {}", n + 1, s.id, kind_sr(s.kind));
        let apps: Vec<String> = match s.kind {
            StepKind::Agent => s.apps.clone(),
            StepKind::App => s.app.clone().into_iter().collect(),
            StepKind::Transfer => vec![format!("{} → {}", s.from.as_deref().unwrap_or("?"), s.to.as_deref().unwrap_or("?"))],
            StepKind::Summary => Vec::new(),
        };
        if !apps.is_empty() {
            head.push_str(&format!(" · {}", apps.join(", ")));
        }
        match &s.foreach {
            Some(Foreach::Apps(list)) => head.push_str(&format!(" · za svaku: {}", list.iter().map(|a| a.as_str()).collect::<Vec<_>>().join(", "))),
            Some(Foreach::Every(_)) => head.push_str(" · za svaku instaliranu"),
            Some(Foreach::Values(list)) => head.push_str(&format!(" · za svaku vrednost: {list}")),
            None => {}
        }
        if let Some(p) = s.permission {
            head.push_str(&format!(" · režim {}", p.label_sr()));
        }
        out(if s.permission.is_some_and(PermissionMode::is_dangerous) { RED } else { BOLD }, &head);
        if !s.needs.is_empty() {
            outln!("   zavisi od: {}", s.needs.join(", "));
        }
        if let Some(p) = &s.prompt {
            outln!("   prompt: {}", p.replace('\n', "\n           "));
        }
        if let Some(c) = &s.command {
            let params = s.params.as_ref().map(|p| serde_json::Value::Object(p.clone()).to_string()).unwrap_or_default();
            outln!("   komanda: {c} {params}");
        }
        if let Some(f) = &s.format {
            outln!("   format: {f}, {}", s.as_.map_or("place", |a| a.as_str()));
        }
        if s.on_fail == orkestar_recipes::OnFail::Continue {
            outln!("   kad ne uspe: nastavi");
        }
        if let Some(m) = &s.fail_message {
            outln!("   poruka kad ne uspe: {m}");
        }
    }
    for w in warnings {
        out(YELLOW, &format!("upozorenje: {w}"));
    }
    Ok(())
}

/// What `ork recipe run` was asked.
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
    let given = parse_vars(&a.vars)?;
    let vars = resolve_vars(&recipe, &given)?;
    if a.dry_run {
        return dry_run(client, &entry, &recipe, &vars, a.permission);
    }
    let pushes = if a.detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let path = match &entry.origin {
        orkestar_recipes::catalog::Origin::File(p) => Some(p.display().to_string()),
        orkestar_recipes::catalog::Origin::Builtin(f) => Some(format!("ugrađen: {f}")),
    };
    let req = RecipeRunRequest { source: entry.source.clone(), path, vars: given, permission: a.permission, step_permissions: Default::default() };
    let info: RecipeRunInfo = client.call("recipes.run", &req).map_err(|e| e.to_string())?;
    for w in &info.warnings {
        out(YELLOW, &format!("upozorenje: {w}"));
    }
    if a.permission.is_some_and(PermissionMode::is_dangerous) || recipe.steps.iter().any(|s| s.permission.is_some_and(PermissionMode::is_dangerous)) {
        out(RED, "Dangerously skip permissions: koraci u tom režimu rade bez ikakvih pitanja i upisuju se u audit.");
    }
    let id = info.summary.id.clone();
    if a.detach {
        outln!("recept „{}“ pokrenut: {id}", recipe.name);
        outln!("Prati: `ork recipe runs`; nastavak posle neuspeha: `ork recipe resume {id}`.");
        return Ok(());
    }
    out(DIM, &format!("recept „{}“: pokretanje {id}", recipe.name));
    follow(client, &pushes.ok_or("nema push veze")?, &id)
}

/// `--dry-run`: the steps as they would run, nothing started.
fn dry_run(client: &Client, entry: &Entry, recipe: &Recipe, vars: &BTreeMap<String, String>, explicit: Option<PermissionMode>) -> Result<(), String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    let config = load_config(&paths).map_err(|e| e.to_string())?;
    let installed = installed(client)?;
    out(BOLD, &format!("Recept „{}“ ({}): probno pokretanje, ništa se ne pokreće", recipe.name, entry.origin.describe()));
    if !vars.is_empty() {
        outln!("promenljive: {}", vars.iter().map(|(k, v)| format!("{k} = „{v}“")).collect::<Vec<_>>().join(", "));
    }
    if let Some(p) = explicit {
        outln!("režim za sve korake: {} (izabrano za ovo pokretanje)", p.label_sr());
    }
    let c = check(&entry.source, Some(&installed));
    for w in &c.warnings {
        out(YELLOW, &format!("upozorenje: {w}"));
    }
    let passed = placeholders(recipe);
    let workspace = paths.workspace().display().to_string();
    let env = Env { vars, passed: &passed, installed: &installed, workspace: &workspace };
    for (n, id) in orkestar_recipes::plan::order(recipe).iter().enumerate() {
        let Some(s) = recipe.steps.iter().find(|s| &s.id == id) else { continue };
        outln!();
        let needs = if s.needs.is_empty() { String::new() } else { format!(" (posle: {})", s.needs.join(", ")) };
        out(BOLD, &format!("{}. {} · {}{needs}", n + 1, s.id, kind_sr(s.kind)));
        if let Some(skip) = skips(s, &installed).into_iter().find(|k| k.whole) {
            out(YELLOW, &format!("   preskače se: {}", skip.message));
            continue;
        }
        if s.kind == StepKind::Summary {
            outln!("   rezime koraka {}: tabela (aplikacija, stanje, snimci, poslednji snimak, završni tekst)", s.needs.join(", "));
            outln!("   fajl: ‹folder prvog zadatka›/rezime.md (bez AI)");
            continue;
        }
        let list = match instances(s, &env) {
            Ok(list) if list.is_empty() => {
                out(YELLOW, "   preskače se: `foreach` nema nijednu vrednost");
                continue;
            }
            Ok(list) => list,
            Err(e) => {
                out(RED, &format!("   ne može: {e}"));
                continue;
            }
        };
        for i in &list {
            let apps: Vec<&str> = i.apps.iter().map(|a| a.display_name()).collect();
            let (mode, source) = resolve_permission(explicit, s.permission.or(recipe.permission), &i.apps, &config);
            let mode_text = format!("režim: {} ({})", mode.label_sr(), source.label_sr());
            let each = i.item.as_ref().map(|v| format!("[{v}] ")).unwrap_or_default();
            outln!("   {each}aplikacije: {}", apps.join(", "));
            out(if mode.is_dangerous() { RED } else { DIM }, &format!("   {mode_text}"));
            match s.kind {
                StepKind::Agent => {
                    let agent = s.agent.unwrap_or(config.default_agent);
                    let how = match s.mode.unwrap_or(RunMode::Single) {
                        RunMode::Single => "jedan agent za sve",
                        RunMode::PerApp => "agent po aplikaciji",
                    };
                    outln!("   agent: {agent} ({how})");
                    outln!("   prompt:");
                    for line in i.prompt.as_deref().unwrap_or_default().lines() {
                        outln!("     {line}");
                    }
                }
                StepKind::App => {
                    outln!("   komanda: {} {}", i.command.as_deref().unwrap_or("?"), serde_json::Value::Object(i.params.clone()));
                }
                StepKind::Transfer => {
                    let from = i.from.map_or("?", |a| a.display_name());
                    let to = i.to.map_or("?", |a| a.display_name());
                    let how = s.as_.unwrap_or(orkestar_proto::TransferAs::Place).label_sr();
                    outln!("   prenos: {from} → {to}, {}, {how}", i.format.as_deref().unwrap_or("?"));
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
                eprintln!("odobrenja: {e}");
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
                out(DIM, &format!("{p} počinje ({})", apps.join(", ")));
            }
            RecipeStepState::WaitingApproval => out(YELLOW, &format!("{p} čeka odobrenje")),
            RecipeStepState::Done => out(BOLD, &format!("{p} gotovo")),
            RecipeStepState::Failed => out(RED, &format!("{p} neuspeh: {}", step.error.as_deref().unwrap_or("?"))),
            RecipeStepState::Skipped => out(YELLOW, &format!("{p} preskočen: {}", step.error.as_deref().unwrap_or("?"))),
            RecipeStepState::Cancelled => out(YELLOW, &format!("{p} otkazan")),
            RecipeStepState::Pending => {}
        }
    };
    loop {
        if stop_rx.try_recv().is_ok() && !cancelling {
            cancelling = true;
            out(YELLOW, "Ctrl+C: otkazujem recept (još jednom za izlaz odmah)…");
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
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("veza sa daemon-om je prekinuta".into()),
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
        out(BOLD, &format!("Sudija predlaže: {winner}"));
        for r in reasons {
            outln!("  - {r}");
        }
        outln!("Izaberi rezultat (otvara se u aplikaciji): `ork recipe pick {run_id} <korak>`, npr. `ork recipe pick {run_id} {winner}`.");
    }
    let s = &info.summary;
    match s.state {
        TaskState::Done => {
            out(BOLD, &format!("Recept „{}“ je gotov ({}).", s.name, s.id));
            Ok(())
        }
        state => {
            let why = s.error.clone().unwrap_or_else(|| state.label_sr().to_owned());
            Err(format!("recept „{}“: {} ({why}); nastavak: `ork recipe resume {}`", s.name, state.label_sr(), s.id))
        }
    }
}

/// A judge's `{"winner": …, "reasons": […]}` in a step's output (text around it is allowed).
pub fn verdict(output: &str) -> Option<(String, Vec<String>)> {
    let (start, end) = (output.find('{')?, output.rfind('}')?);
    let v: serde_json::Value = serde_json::from_str(output.get(start..=end)?).ok()?;
    let winner = v.get("winner")?.as_str()?.to_owned();
    let reasons = match v.get("reasons") {
        Some(serde_json::Value::Array(list)) => list.iter().map(|r| r.as_str().map_or_else(|| r.to_string(), str::to_owned)).collect(),
        Some(serde_json::Value::String(s)) => vec![s.clone()],
        _ => Vec::new(),
    };
    Some((winner, reasons))
}

/// `ork recipe pick <run> <korak>`: that step's result opened in its app, with the window.
pub fn pick(client: &Client, id: &str, step: &str) -> Result<(), String> {
    let pushes = client.subscribe().map_err(|e| e.to_string())?;
    let started: orkestar_proto::ipc::TransferStarted = client.call("recipes.pick", &json!({"id": id, "step": step})).map_err(|e| e.to_string())?;
    let to = started.task.apps.last().map_or("aplikaciji", |a| a.display_name());
    out(DIM, &format!("izabran korak `{step}`: otvaram njegov rezultat u {to}"));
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
    let mut rows = vec![["korak", "vrsta", "stanje", "aplikacije", "zadaci", "trajanje", "napomena"].map(str::to_owned)];
    for s in steps {
        let apps: Vec<&str> = s.apps.iter().map(|a| a.display_name()).collect();
        rows.push([
            s.id.clone(),
            s.kind.clone(),
            s.state.label_sr().to_owned(),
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
        outln!("Nijedan recept još nije pokrenut (`ork recipe run <ime>`).");
        return Ok(());
    }
    let mut rows = vec![["id", "recept", "stanje", "režim", "pokrenut", "trajanje", "napomena"].map(str::to_owned)];
    for r in &runs {
        rows.push([
            r.id.clone(),
            r.name.clone(),
            r.state.label_sr().to_owned(),
            r.permission.map_or_else(|| "po koracima".to_owned(), |p| p.label_sr().to_owned()),
            orkestar_core::time::utc_minute(r.created_at),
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
    outln!("recept „{}“ ({id}): ponovo {}", info.summary.name, if again.is_empty() { "—".to_owned() } else { again.join(", ") });
    if detach {
        return Ok(());
    }
    follow(client, &pushes.ok_or("nema push veze")?, id)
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
        assert!(parse_vars(&["bez".into()]).is_err());
        assert!(parse_vars(&["=1".into()]).is_err());
        let t = table(&[["a".to_owned(), "bb".to_owned()], ["ccc".to_owned(), "d".to_owned()]]);
        assert_eq!(t, "a    bb\nccc  d");
        assert_eq!(
            verdict("Evo:\n{\"winner\": \"b\", \"reasons\": [\"čistije\", \"tačnije\"]}\n"),
            Some(("b".into(), vec!["čistije".into(), "tačnije".into()]))
        );
        assert_eq!(verdict("{\"winner\": \"a\", \"reasons\": \"jedan\"}"), Some(("a".into(), vec!["jedan".into()])));
        assert_eq!(verdict("bez JSON-a"), None);
    }
}
