//! `recipes.run`, `recipes.get`, `recipes.runs`, `recipes.resume`, `recipes.cancel`: recipe runs
//! (`craftcrew_recipes`), carried out with what the daemon already has.
//!
//! A run is checked (errors refuse it, warnings come back with it), stored with its steps in
//! `recipe_runs` / `recipe_steps`, and run on a thread of its own:
//!
//! - **Order**: after every change [`craftcrew_recipes::plan::next`] says which steps may start and
//!   which are skipped because a step they need failed (`on_fail = "stop"`) or was skipped. Steps
//!   that are ready start at once, each on a thread, unless one of their apps already has
//!   `concurrency.per_app` steps of this run working in it (an app's window and document are
//!   shared): then they wait.
//! - **Steps**: an `agent` step enqueues agent tasks (the queue runs them, its limits apply), an
//!   `app` step runs `app_execute` of the CraftCrew hub in an `app_command` task (the policy
//!   decides, approvals included), a `transfer` step starts a transfer task. A `foreach` step does
//!   this once per installed app of its list. Every task is in the run's batch (its id).
//! - **Tool steps**: a `tool` step calls `media_run` or `image_info` of the hub, without an app
//!   and without an agent, in one task for the whole step: every call of its `foreach` (one per
//!   value or file) runs there, one after the other, so their results are in one folder. The
//!   task may read the files and folders the run's `file` and `folder` variables name, and the
//!   step's `folders`; the policy decides each call as it does an agent's.
//! - **Conditions**: a step whose `when` does not hold is skipped, and with it the steps that
//!   need it.
//! - **Modes**: an explicit choice for the run (`PermissionArgs` of `craftcrew recipe run`) replaces
//!   every step's; otherwise a step's `permission`, then the recipe's, at the recipe-step level of
//!   `resolve_permission`, then the apps' defaults.
//! - **Passing on**: a step that ended keeps its output (the tasks' final texts) and files (what
//!   they wrote: `file_written` events, files in their folders), filled into later steps'
//!   templates when they start.
//! - **Approvals**: while a task of a step waits for one, the step and the whole run are
//!   `waiting_approval`.
//! - **Not installed**: a step whose app is not installed is skipped with the reason.
//!
//! `recipes.resume` runs a failed or cancelled run again: only its steps that did not end done
//! (failed, skipped, cancelled, never started); the done ones keep their outputs. A run the daemon
//! went down under is failed at start ("interrupted"), ready to be resumed.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::PoisonError;
use std::sync::mpsc;
use std::time::Duration;

use craftcrew_core::config::{Config, load_config};
use craftcrew_core::paths::Dir;
use craftcrew_core::permissions::{record_dangerous_run, resolve_permission};
use craftcrew_core::repo::{
    NewRun, NewTask, Task, TaskOutcome, add_step_task, finish_task, get_run, get_task, insert_run, insert_task, list_events, list_runs, list_steps,
    put_step, reset_unfinished, run_info, runs_in, set_run_state, set_step_state, set_task_folders, set_task_state,
};
use craftcrew_core::runner::{TaskSpec, task_dir};
use craftcrew_proto::ipc::{
    PreviewInstance, PreviewStep, Push, RecipeCheck, RecipeEntry, RecipePreview, RecipeProblem, RecipeRunInfo, RecipeRunRequest, RecipeRunSummary,
    RecipeStepEntry, RecipeStepInfo, RecipeStepPlan, RecipeVarInfo, TransferRequest,
};
use craftcrew_proto::{AgentEvent, CraftApp, PermissionMode, RecipeStepState, RunMode, TaskKind, TaskState, TransferAs};
use craftcrew_recipes::resolve::{Env, Instance, Passed, instances, path_vars, when_holds};
use craftcrew_recipes::{OnFail, Recipe, Step, StepKind, plan, skips};
use serde_json::{Value, json};

use crate::Daemon;

/// How often a running step's tasks are looked at.
const POLL: Duration = Duration::from_millis(150);

fn db_err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// The installed apps, from the bundles found.
pub fn installed_apps(d: &Daemon) -> BTreeSet<CraftApp> {
    let Ok(cfg) = crate::methods::manage_config(d) else { return BTreeSet::new() };
    CraftApp::ALL.iter().copied().filter(|a| craftcrew_craft::status_of(&cfg.scan, *a).installed).collect()
}

fn push_run(d: &Daemon, id: &str) {
    if let Ok(Some(run)) = d.db.with(|c| get_run(c, id)) {
        d.server.push(&Push::Recipe(run.summary));
    }
}

fn push_step(d: &Daemon, run_id: &str, step_id: &str) {
    if let Ok(steps) = d.db.with(|c| list_steps(c, run_id))
        && let Some(step) = steps.into_iter().find(|s| s.id == step_id)
    {
        d.server.push(&Push::RecipeStep { run_id: run_id.to_owned(), step });
    }
}

fn info(d: &Daemon, id: &str) -> Result<RecipeRunInfo, String> {
    let mut info = d.db.with(|c| run_info(c, id)).map_err(db_err)?.ok_or_else(|| format!("no recipe run \"{id}\""))?;
    if let Ok(Some(stored)) = d.db.with(|c| get_run(c, id)) {
        info.plan = plan_of(d, &stored.source, &stored.vars, stored.summary.permission);
    }
    Ok(info)
}

/// A step's apps as written: names or templates, `foreach` included.
fn written_apps(s: &Step) -> Vec<String> {
    let mut apps: Vec<String> = s.apps.clone();
    apps.extend([&s.app, &s.from, &s.to].into_iter().flatten().cloned());
    // An images step works with the app whose command line program does its operation.
    if s.kind == StepKind::Images
        && let Some(op) = s.command.as_deref().and_then(|c| c.trim().parse::<craftcrew_proto::images::BatchOp>().ok())
    {
        apps.push(op.app().as_str().to_owned());
    }
    match &s.foreach {
        Some(craftcrew_recipes::Foreach::Apps(list)) => apps.extend(list.iter().map(|a| a.as_str().to_owned())),
        Some(craftcrew_recipes::Foreach::Every(_)) => apps.push("all installed".into()),
        Some(craftcrew_recipes::Foreach::Values(_) | craftcrew_recipes::Foreach::Files(_)) | None => {}
    }
    apps
}

/// A tool step in a few words: `media_run caption`, `image_info`.
fn tool_name(s: &Step) -> String {
    let tool = s.tool.as_deref().unwrap_or("?");
    s.run.as_deref().map_or_else(|| tool.to_owned(), |run| format!("{tool} {run}"))
}

/// What a recipe's agent steps choose must be there: each skill of `skills` and the `template`.
/// Said before the run starts, not when the step is reached.
fn check_choices(d: &Daemon, recipe: &Recipe) -> Result<(), String> {
    for s in recipe.steps.iter().filter(|s| s.kind == StepKind::Agent) {
        if !s.skills.is_empty() {
            crate::skills::check_choice(d, s.skills.clone()).map_err(|e| format!("Step `{}`: {e}", s.id))?;
        }
        if let Some(template) = s.template.as_deref().map(str::trim) {
            crate::templates::find(d, template).map_err(|e| format!("Step `{}`: {e}", s.id))?;
        }
    }
    Ok(())
}

/// The skills the recipe step of `task` names, for an agent task of a run: they are given as a
/// session's choice is. `None`: not a recipe's task, or its step names none.
pub(crate) fn step_skills(d: &Daemon, task: &Task) -> Option<Vec<String>> {
    let run_id = task.batch_id.as_deref()?;
    let stored = d.db.with(|c| get_run(c, run_id)).ok().flatten()?;
    let steps = d.db.with(|c| list_steps(c, run_id)).ok()?;
    let step_id = &steps.iter().find(|s| s.tasks.contains(&task.id))?.id;
    let (recipe, _) = craftcrew_recipes::load(&stored.source, None).ok()?;
    let skills = &recipe.steps.iter().find(|s| &s.id == step_id)?.skills;
    (!skills.is_empty()).then(|| skills.clone())
}

/// A run's steps as its recipe writes them, for the graph: edges, what each does (variables
/// filled in), the mode it runs in.
fn plan_of(d: &Daemon, source: &str, vars: &BTreeMap<String, String>, explicit: Option<PermissionMode>) -> Vec<RecipeStepPlan> {
    let Ok((recipe, _)) = craftcrew_recipes::load(source, None) else { return Vec::new() };
    let config = load_config(&d.paths).unwrap_or_default();
    let fill = |text: &str| vars.iter().fold(text.to_owned(), |t, (k, v)| t.replace(&format!("{{{{vars.{k}}}}}"), v));
    plan::order(&recipe)
        .iter()
        .filter_map(|id| recipe.steps.iter().find(|s| &s.id == id))
        .map(|s| {
            let apps = written_apps(s);
            let known: Vec<CraftApp> = apps.iter().filter_map(|a| a.parse().ok()).collect();
            let what = match s.kind {
                StepKind::Agent => fill(s.prompt.as_deref().unwrap_or_default().lines().find(|l| !l.trim().is_empty()).unwrap_or_default().trim()),
                StepKind::App => s.command.clone().unwrap_or_default(),
                StepKind::Transfer => {
                    let name = |a: &Option<String>| a.as_deref().and_then(|a| a.parse::<CraftApp>().ok()).map_or("?", |a| a.display_name());
                    format!(
                        "{} → {}, {}, {}",
                        name(&s.from),
                        name(&s.to),
                        fill(s.format.as_deref().unwrap_or("?")),
                        s.as_.unwrap_or(TransferAs::Place).label()
                    )
                }
                StepKind::Summary => "summary of steps (without AI)".to_owned(),
                StepKind::Tool => format!("{} (without AI)", tool_name(s)),
                StepKind::Images => format!("{} images (without AI)", fill(s.command.as_deref().unwrap_or("?"))),
            };
            let mode = (s.kind != StepKind::Summary).then(|| resolve_permission(explicit, s.permission.or(recipe.permission), &known, &config));
            RecipeStepPlan {
                id: s.id.clone(),
                kind: s.kind.as_str().to_owned(),
                needs: s.needs.clone(),
                apps,
                what,
                permission: mode.map(|m| m.0),
                permission_source: mode.map(|m| m.1.label().to_owned()),
                agent: (s.kind == StepKind::Agent).then(|| s.agent.unwrap_or(config.default_agent)),
                headless: s.headless,
            }
        })
        .collect()
}

/// `recipes.run`: check, store and start it.
pub fn start(d: &Daemon, req: RecipeRunRequest) -> Result<RecipeRunInfo, String> {
    let installed = installed_apps(d);
    // Modes chosen per step are written into the run's own copy of the recipe: `resume` keeps
    // them.
    let req = RecipeRunRequest { source: craftcrew_recipes::edit::with_step_permissions(&req.source, &req.step_permissions)?, ..req };
    let checked = craftcrew_recipes::check(&req.source, Some(&installed));
    let where_ = req.path.as_deref().map(|p| format!("{p}: ")).unwrap_or_default();
    let recipe = match checked.recipe {
        Some(r) if checked.errors.is_empty() => r,
        _ => return Err(checked.errors.iter().map(|e| format!("{where_}{e}")).collect::<Vec<_>>().join("\n")),
    };
    let vars = craftcrew_recipes::resolve::resolve_vars(&recipe, &req.vars)?;
    path_vars(&recipe, &vars)?;
    check_choices(d, &recipe)?;
    let kinds: BTreeMap<&str, &str> = recipe.steps.iter().map(|s| (s.id.as_str(), s.kind.as_str())).collect();
    let steps = plan::order(&recipe).into_iter().map(|id| (id.clone(), kinds.get(id.as_str()).copied().unwrap_or("agent").to_owned())).collect();
    let new = NewRun { name: recipe.name.clone(), source: req.source, path: req.path, vars, permission: req.permission, steps };
    let run = d.db.with(|c| insert_run(c, &new)).map_err(db_err)?;
    let id = run.summary.id.clone();
    log::info!("recipe {id}: \"{}\" queued", recipe.name);
    d.server.push(&Push::Recipe(run.summary));
    crate::runner::start_job(d, crate::runner::Job::Recipe(id.clone()));
    let mut out = info(d, &id)?;
    out.warnings = checked.warnings.iter().map(ToString::to_string).collect();
    Ok(out)
}

fn problems(list: &[craftcrew_recipes::Problem]) -> Vec<RecipeProblem> {
    list.iter().map(|p| RecipeProblem { message: p.message.clone(), line: p.line, column: p.column }).collect()
}

/// `recipes.list`: the built-in recipes and the user's, checked against the apps installed here.
pub fn list_recipes(d: &Daemon) -> Result<Vec<RecipeEntry>, String> {
    let installed = installed_apps(d);
    let (entries, unreadable) = craftcrew_recipes::catalog::catalog(craftcrew_recipes::catalog::BUILTIN, &d.paths.dir(Dir::Recipes));
    for p in unreadable {
        log::warn!("recipes: {p}");
    }
    Ok(entries
        .into_iter()
        .map(|e| {
            let checked = craftcrew_recipes::check(&e.source, Some(&installed));
            let recipe = checked.recipe.as_ref();
            let apps: Vec<CraftApp> = recipe.map(|r| craftcrew_recipes::edit::apps_used(r).into_iter().collect()).unwrap_or_default();
            let missing = apps.iter().copied().filter(|a| !installed.contains(a)).collect();
            let vars = recipe
                .map(|r| {
                    r.vars
                        .iter()
                        .map(|(name, v)| RecipeVarInfo {
                            name: name.clone(),
                            description: v.description.clone(),
                            default: v.default.clone(),
                            kind: v.kind.as_str().to_owned(),
                            choices: v.choices.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let steps = recipe
                .map(|r| {
                    plan::order(r)
                        .iter()
                        .filter_map(|id| r.steps.iter().find(|s| &s.id == id))
                        .map(|s| {
                            let apps = written_apps(s);
                            RecipeStepEntry {
                                id: s.id.clone(),
                                kind: s.kind.as_str().to_owned(),
                                apps,
                                needs: s.needs.clone(),
                                permission: s.permission,
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            RecipeEntry {
                key: e.key.clone(),
                name: e.name.clone(),
                description: e.description.clone(),
                builtin: matches!(e.origin, craftcrew_recipes::catalog::Origin::Builtin(_)),
                origin: e.origin.describe(),
                permission: recipe.and_then(|r| r.permission),
                source: e.source,
                apps,
                missing,
                vars,
                steps,
                errors: problems(&checked.errors),
                warnings: problems(&checked.warnings),
            }
        })
        .collect())
}

/// `recipes.validate`: errors and warnings of a recipe's TOML, with line and column.
pub fn validate(d: &Daemon, source: &str) -> RecipeCheck {
    let checked = craftcrew_recipes::check(source, Some(&installed_apps(d)));
    RecipeCheck { errors: problems(&checked.errors), warnings: problems(&checked.warnings), saved: None }
}

/// `recipes.save {key, source}`: checked first; written to `~/.craftcrew/recipes/<key>.toml` only
/// without errors (a user's recipe named like a built-in one replaces it).
pub fn save(d: &Daemon, key: &str, source: &str) -> Result<RecipeCheck, String> {
    let key = key.trim().trim_end_matches(".toml");
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!("the file name \"{key}\" may contain only letters, digits, `-` and `_`"));
    }
    let mut check = validate(d, source);
    if !check.errors.is_empty() {
        return Ok(check);
    }
    let dir = d.paths.ensure(Dir::Recipes).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{key}.toml"));
    std::fs::write(&path, source).map_err(|e| format!("{}: {e}", path.display()))?;
    log::info!("recipe saved: {}", path.display());
    check.saved = Some(path.display().to_string());
    Ok(check)
}

/// `recipes.preview`: the steps as they would run (`craftcrew recipe run --dry-run`), nothing started.
pub fn preview(d: &Daemon, req: RecipeRunRequest) -> Result<RecipePreview, String> {
    let installed = installed_apps(d);
    let source = craftcrew_recipes::edit::with_step_permissions(&req.source, &req.step_permissions)?;
    let checked = craftcrew_recipes::check(&source, Some(&installed));
    let recipe = match checked.recipe {
        Some(r) if checked.errors.is_empty() => r,
        _ => return Err(checked.errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")),
    };
    let vars = craftcrew_recipes::resolve::resolve_vars(&recipe, &req.vars)?;
    path_vars(&recipe, &vars)?;
    check_choices(d, &recipe)?;
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let passed = craftcrew_recipes::resolve::placeholders(&recipe);
    let workspace = d.paths.workspace().display().to_string();
    let env = Env { vars: &vars, passed: &passed, installed: &installed, workspace: &workspace };
    let mut steps = Vec::new();
    for id in plan::order(&recipe) {
        let Some(s) = recipe.steps.iter().find(|s| s.id == id) else { continue };
        let mut step = PreviewStep {
            id: s.id.clone(),
            kind: s.kind.as_str().to_owned(),
            needs: s.needs.clone(),
            skipped: None,
            error: None,
            instances: Vec::new(),
        };
        if let Some(skip) = skips(s, &installed).into_iter().find(|k| k.whole) {
            step.skipped = Some(skip.message);
            steps.push(step);
            continue;
        }
        // A condition on what an earlier step will pass on is decided in the run; one on the
        // variables is known now.
        match when_holds(s, &env) {
            Ok(Some((false, made))) if !made.contains('‹') => {
                step.skipped = Some(format!("`when` does not hold ({made})"));
                steps.push(step);
                continue;
            }
            Ok(_) => {}
            Err(e) => {
                step.error = Some(e);
                steps.push(step);
                continue;
            }
        }
        match instances(s, &env) {
            Ok(list) if list.is_empty() => step.skipped = Some("`foreach` has no values".into()),
            Ok(list) => {
                for i in list {
                    let (mode, from) = resolve_permission(req.permission, s.permission.or(recipe.permission), &i.apps, &config);
                    let text = match s.kind {
                        StepKind::Agent => i.prompt.clone().unwrap_or_default(),
                        StepKind::App => format!("{} {}", i.command.as_deref().unwrap_or("?"), Value::Object(i.params.clone())),
                        StepKind::Transfer => format!(
                            "{} → {}, {}, {}",
                            i.from.map_or("?", |a| a.display_name()),
                            i.to.map_or("?", |a| a.display_name()),
                            i.format.as_deref().unwrap_or("?"),
                            s.as_.unwrap_or(TransferAs::Place).label()
                        ),
                        StepKind::Summary => format!("summary of steps {} in ‹first task folder›/summary.md (without AI)", s.needs.join(", ")),
                        StepKind::Tool => i.call_text(),
                        StepKind::Images => match crate::images::from_step(i.command.as_deref().unwrap_or_default(), &i.params) {
                            Ok(batch) => format!("{} into ‹task folder›/{}/ (without AI)", batch.summary(), batch.folder()),
                            Err(e) => format!("cannot run: {e}"),
                        },
                    };
                    let agent = (s.kind == StepKind::Agent).then(|| s.agent.unwrap_or(config.default_agent));
                    step.instances.push(PreviewInstance {
                        item: i.item.clone(),
                        apps: i.apps.clone(),
                        permission: mode,
                        permission_source: from.label().to_owned(),
                        agent,
                        text,
                    });
                }
            }
            Err(e) => step.error = Some(e),
        }
        steps.push(step);
    }
    Ok(RecipePreview { steps, warnings: checked.warnings.iter().map(ToString::to_string).collect() })
}

/// `recipes.get`.
pub fn get(d: &Daemon, id: &str) -> Result<RecipeRunInfo, String> {
    info(d, id)
}

/// `recipes.runs`: newest first.
pub fn list(d: &Daemon, limit: Option<u32>) -> Result<Vec<RecipeRunSummary>, String> {
    Ok(d.db.with(|c| list_runs(c, limit.or(Some(50)))).map_err(db_err)?.into_iter().map(|r| r.summary).collect())
}

/// `recipes.resume`: the steps that did not end done, again.
pub fn resume(d: &Daemon, id: &str) -> Result<RecipeRunInfo, String> {
    let run = d.db.with(|c| get_run(c, id)).map_err(db_err)?.ok_or_else(|| format!("no recipe run \"{id}\""))?;
    match run.summary.state {
        TaskState::Failed | TaskState::Cancelled => {}
        TaskState::Done => return Err(format!("recipe {id} finished successfully; there is nothing to resume")),
        other => return Err(format!("recipe {id} is still running ({other})")),
    }
    let again = d.db.with(|c| reset_unfinished(c, id)).map_err(db_err)?;
    d.runner.cancelled_runs.lock().unwrap_or_else(PoisonError::into_inner).remove(id);
    d.db.with(|c| set_run_state(c, id, TaskState::Queued, None)).map_err(db_err)?;
    log::info!("recipe {id}: resuming ({again} steps again)");
    push_run(d, id);
    crate::runner::start_job(d, crate::runner::Job::Recipe(id.to_owned()));
    info(d, id)
}

/// The result a step's task made: `result.*` in its folder (what headless agents are told to
/// export), else the newest file there (screenshots apart).
fn result_file(d: &Daemon, step: &RecipeStepInfo) -> Option<std::path::PathBuf> {
    let mut found: Vec<(std::time::SystemTime, bool, std::path::PathBuf)> = Vec::new();
    for t in step.tasks.iter().filter_map(|id| d.db.with(|c| get_task(c, id)).ok().flatten()) {
        let Ok(entries) = std::fs::read_dir(task_dir(&t, d.paths.workspace())) else { continue };
        for path in entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_file()) {
            let named = path.file_stem().is_some_and(|s| s == "result");
            let when = std::fs::metadata(&path).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
            found.push((when, named, path));
        }
    }
    found.into_iter().max_by_key(|(when, named, _)| (*named, *when)).map(|(_, _, p)| p)
}

/// `recipes.pick {id, step}`: the result of step `step` of a finished run, opened in its app with
/// the window (a transfer from the file, so a copy goes into `exchange/`).
pub fn pick(d: &Daemon, id: &str, step_id: &str) -> Result<craftcrew_proto::ipc::TransferStarted, String> {
    let run = d.db.with(|c| get_run(c, id)).map_err(db_err)?.ok_or_else(|| format!("no recipe run \"{id}\""))?;
    if !run.summary.state.is_terminal() {
        return Err(format!("recipe {id} is still running; pick after it ends"));
    }
    let steps = d.db.with(|c| list_steps(c, id)).map_err(db_err)?;
    let Some(step) = steps.iter().find(|s| s.id == step_id) else {
        let known: Vec<&str> = steps.iter().map(|s| s.id.as_str()).collect();
        return Err(format!("recipe {id} has no step `{step_id}` (steps: {})", known.join(", ")));
    };
    if step.state != RecipeStepState::Done {
        return Err(format!("step `{step_id}` is not done ({}), there is nothing to open", step.state.label()));
    }
    let app = *step.apps.first().ok_or_else(|| format!("step `{step_id}` has no app"))?;
    let file = result_file(d, step).ok_or_else(|| format!("step `{step_id}` left no file in its task folder"))?;
    log::info!("recipe {id}: picked step {step_id}: {}", file.display());
    let request = TransferRequest {
        from: None,
        file: Some(file.display().to_string()),
        to: app,
        format: String::new(),
        as_: TransferAs::Open,
        name: None,
        with_agent: false,
        agent: None,
        permission: None,
    };
    crate::transfer::start(d, request)
}

/// `recipes.cancel`: no new steps; the tasks of running ones are cancelled.
pub fn cancel(d: &Daemon, id: &str) -> Result<RecipeRunInfo, String> {
    let run = d.db.with(|c| get_run(c, id)).map_err(db_err)?.ok_or_else(|| format!("no recipe run \"{id}\""))?;
    if run.summary.state.is_terminal() {
        return Err(format!("recipe {id} has already ended ({})", run.summary.state));
    }
    d.runner.cancelled_runs.lock().unwrap_or_else(PoisonError::into_inner).insert(id.to_owned());
    for step in d.db.with(|c| list_steps(c, id)).map_err(db_err)? {
        if !step.state.is_terminal() {
            for task in &step.tasks {
                let _ = crate::runner::cancel(d, task);
            }
        }
    }
    log::info!("recipe {id}: cancelling");
    info(d, id)
}

fn cancelled(d: &Daemon, id: &str) -> bool {
    d.runner.cancelled_runs.lock().unwrap_or_else(PoisonError::into_inner).contains(id)
}

/// End a run that could not run at all.
pub fn fail_run(d: &Daemon, id: &str, why: &str) {
    if let Err(e) = d.db.with(|c| set_run_state(c, id, TaskState::Failed, Some(why))) {
        log::warn!("recipe {id}: {e}");
    }
    push_run(d, id);
}

/// At daemon start: runs it went down under are failed, their unfinished steps too.
pub fn recover(d: &Daemon) {
    for state in [TaskState::Queued, TaskState::Running, TaskState::WaitingApproval] {
        for run in d.db.with(|c| runs_in(c, state)).unwrap_or_default() {
            let id = &run.summary.id;
            for mut step in d.db.with(|c| list_steps(c, id)).unwrap_or_default() {
                if matches!(step.state, RecipeStepState::Running | RecipeStepState::WaitingApproval) {
                    step.state = RecipeStepState::Failed;
                    step.error = Some("interrupted: the daemon stopped".into());
                    let _ = d.db.with(|c| put_step(c, id, &step));
                }
            }
            log::warn!("recipe {id}: interrupted (the daemon stopped); `craftcrew recipe resume {id}` resumes it");
            let _ = d.db.with(|c| set_run_state(c, id, TaskState::Failed, Some("interrupted: the daemon stopped")));
        }
    }
}

/// How a step's thread ended.
#[derive(Debug, Default)]
struct StepEnd {
    state: Option<RecipeStepState>,
    output: String,
    files: Vec<String>,
    error: Option<String>,
}

/// What a step's thread needs.
struct StepWork<'a> {
    d: &'a Daemon,
    run_id: &'a str,
    step: &'a Step,
    instances: Vec<Instance>,
    explicit: Option<PermissionMode>,
    step_permission: Option<PermissionMode>,
    config: &'a Config,
    recipe_name: &'a str,
    /// The files and folders the run's `file` and `folder` variables name: a tool step may
    /// read them.
    material: &'a [String],
}

/// The outputs of the steps that ended, for templates. A step that failed with
/// `on_fail = "continue"` passes on nothing but its folder: what it did write is there.
fn passed(d: &Daemon, recipe: &Recipe, steps: &[RecipeStepInfo]) -> BTreeMap<String, Passed> {
    let folder = |s: &RecipeStepInfo| {
        let first = s.tasks.first().and_then(|id| d.db.with(|c| get_task(c, id)).ok().flatten());
        first.map(|t| task_dir(&t, d.paths.workspace()).display().to_string()).unwrap_or_default()
    };
    let mut out = BTreeMap::new();
    for s in steps {
        let continues = recipe.steps.iter().find(|r| r.id == s.id).is_some_and(|r| r.on_fail == OnFail::Continue);
        match s.state {
            RecipeStepState::Done => {
                out.insert(s.id.clone(), Passed { output: s.output.clone().unwrap_or_default(), files: s.files.clone(), folder: folder(s) });
            }
            RecipeStepState::Failed if continues => {
                out.insert(s.id.clone(), Passed { folder: folder(s), ..Passed::default() });
            }
            _ => {}
        }
    }
    out
}

fn steps_of(d: &Daemon, run_id: &str) -> Vec<RecipeStepInfo> {
    d.db.with(|c| list_steps(c, run_id)).unwrap_or_default()
}

fn write_step(d: &Daemon, run_id: &str, step: &RecipeStepInfo) {
    if let Err(e) = d.db.with(|c| put_step(c, run_id, step)) {
        log::warn!("recipe {run_id}, step {}: {e}", step.id);
    }
    push_step(d, run_id, &step.id);
}

/// End `id` of the run without running it.
fn end_unrun(d: &Daemon, run_id: &str, steps: &[RecipeStepInfo], id: &str, state: RecipeStepState, why: &str) {
    if let Some(mut s) = steps.iter().find(|s| s.id == id).cloned() {
        s.state = state;
        s.error = Some(why.to_owned());
        s.finished_at = Some(craftcrew_core::db::now_ms());
        write_step(d, run_id, &s);
    }
}

/// The run, until no step can go on.
pub fn run(d: &Daemon, run_id: &str) {
    let Ok(Some(stored)) = d.db.with(|c| get_run(c, run_id)) else {
        log::warn!("recipe {run_id}: could not be read");
        return;
    };
    let recipe = match craftcrew_recipes::load(&stored.source, None) {
        Ok((r, _)) => r,
        Err(errors) => return fail_run(d, run_id, &errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")),
    };
    let config = match load_config(&d.paths) {
        Ok(c) => c,
        Err(e) => return fail_run(d, run_id, &e.to_string()),
    };
    let installed = installed_apps(d);
    let per_app = usize::try_from(config.concurrency.per_app.max(1)).unwrap_or(1);
    let explicit = stored.summary.permission;
    // Checked when the run started; a file moved away since fails the step that reads it.
    let material = path_vars(&recipe, &stored.vars).unwrap_or_default();
    let _ = d.db.with(|c| set_run_state(c, run_id, TaskState::Running, None));
    push_run(d, run_id);
    log::info!("recipe {run_id}: \"{}\" starts", recipe.name);

    let (tx, rx) = mpsc::channel::<(String, StepEnd)>();
    std::thread::scope(|scope| {
        // Running steps and their apps.
        let mut busy: BTreeMap<String, Vec<CraftApp>> = BTreeMap::new();
        loop {
            let steps = steps_of(d, run_id);
            let states: BTreeMap<String, RecipeStepState> = steps.iter().map(|s| (s.id.clone(), s.state)).collect();
            let mut changed = false;
            if cancelled(d, run_id) {
                for s in steps.iter().filter(|s| s.state == RecipeStepState::Pending) {
                    end_unrun(d, run_id, &steps, &s.id, RecipeStepState::Cancelled, "cancelled");
                    changed = true;
                }
            } else {
                let next = plan::next(&recipe, &states);
                for (id, why) in &next.skip {
                    end_unrun(d, run_id, &steps, id, RecipeStepState::Skipped, why);
                    changed = true;
                }
                for id in &next.ready {
                    if busy.contains_key(id) {
                        continue;
                    }
                    let Some(step) = recipe.steps.iter().find(|s| &s.id == id) else { continue };
                    if let Some(skip) = skips(step, &installed).into_iter().find(|s| s.whole) {
                        end_unrun(d, run_id, &steps, id, RecipeStepState::Skipped, &skip.message);
                        changed = true;
                        continue;
                    }
                    let passed_on = passed(d, &recipe, &steps);
                    let workspace = d.paths.workspace().display().to_string();
                    let env = Env { vars: &stored.vars, passed: &passed_on, installed: &installed, workspace: &workspace };
                    match when_holds(step, &env) {
                        Ok(Some((false, made))) => {
                            end_unrun(d, run_id, &steps, id, RecipeStepState::Skipped, &format!("Skipped: `when` does not hold ({made})"));
                            changed = true;
                            continue;
                        }
                        Ok(_) => {}
                        Err(e) => {
                            end_unrun(d, run_id, &steps, id, RecipeStepState::Failed, &e);
                            changed = true;
                            continue;
                        }
                    }
                    let list = match instances(step, &env) {
                        Ok(list) if list.is_empty() => {
                            let why = format!("Step `{id}`: `foreach` has no values, so the step is skipped");
                            end_unrun(d, run_id, &steps, id, RecipeStepState::Skipped, &why);
                            changed = true;
                            continue;
                        }
                        Ok(list) => list,
                        Err(e) => {
                            end_unrun(d, run_id, &steps, id, RecipeStepState::Failed, &e);
                            changed = true;
                            continue;
                        }
                    };
                    let apps: Vec<CraftApp> = list.iter().flat_map(|i| i.apps.iter().copied()).collect::<BTreeSet<_>>().into_iter().collect();
                    let load = |app: &CraftApp| busy.values().filter(|a| a.contains(app)).count();
                    // A headless step has its own sessions: it takes up no app's window.
                    if !step.headless && apps.iter().any(|a| load(a) >= per_app) {
                        continue;
                    }
                    let holds = if step.headless { Vec::new() } else { apps.clone() };
                    if let Some(mut s) = steps.iter().find(|s| &s.id == id).cloned() {
                        s.state = RecipeStepState::Running;
                        s.apps = apps.clone();
                        s.started_at = Some(craftcrew_core::db::now_ms());
                        write_step(d, run_id, &s);
                    }
                    log::info!("recipe {run_id}: step {id} starts ({:?})", apps);
                    busy.insert(id.clone(), holds);
                    let work = StepWork {
                        d,
                        run_id,
                        step,
                        instances: list,
                        explicit,
                        step_permission: step.permission.or(recipe.permission),
                        config: &config,
                        recipe_name: &recipe.name,
                        material: &material,
                    };
                    let tx = tx.clone();
                    let id = id.clone();
                    scope.spawn(move || {
                        let end = exec(&work);
                        let _ = tx.send((id, end));
                    });
                }
            }
            if busy.is_empty() {
                if changed {
                    continue;
                }
                break;
            }
            waiting(d, run_id, &busy);
            match rx.recv_timeout(Duration::from_millis(300)) {
                Ok((id, end)) => {
                    busy.remove(&id);
                    if let Some(mut s) = steps_of(d, run_id).into_iter().find(|s| s.id == id) {
                        s.state = end.state.unwrap_or(RecipeStepState::Failed);
                        s.output = Some(end.output);
                        s.files = end.files;
                        // A step's own message first, the reason after it.
                        s.error = match (&end.error, recipe.steps.iter().find(|r| r.id == id).and_then(|r| r.fail_message.as_ref())) {
                            (Some(why), Some(message)) if s.state != RecipeStepState::Done => Some(format!("{message} ({why})")),
                            (why, _) => why.clone(),
                        };
                        s.finished_at = Some(craftcrew_core::db::now_ms());
                        log::info!("recipe {run_id}: step {id}: {}", s.state);
                        write_step(d, run_id, &s);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout | mpsc::RecvTimeoutError::Disconnected) => {}
            }
        }
    });

    let steps = steps_of(d, run_id);
    let states: BTreeMap<String, RecipeStepState> = steps.iter().map(|s| (s.id.clone(), s.state)).collect();
    let state = match plan::outcome(&recipe, &states) {
        TaskState::Running => TaskState::Failed,
        other => other,
    };
    let failed: Vec<&RecipeStepInfo> = steps.iter().filter(|s| s.state == RecipeStepState::Failed).collect();
    let error = match (state, failed.as_slice()) {
        (TaskState::Failed, []) => Some("some steps could not start".to_owned()),
        // One step: its own words (a `fail_message` says what to do).
        (TaskState::Failed, [one]) => Some(one.error.clone().unwrap_or_else(|| format!("failed: `{}`", one.id))),
        (TaskState::Failed, many) => Some(format!("failed: {}", many.iter().map(|s| format!("`{}`", s.id)).collect::<Vec<_>>().join(", "))),
        (TaskState::Cancelled, _) => Some("cancelled".to_owned()),
        _ => None,
    };
    let _ = d.db.with(|c| set_run_state(c, run_id, state, error.as_deref()));
    d.runner.cancelled_runs.lock().unwrap_or_else(PoisonError::into_inner).remove(run_id);
    push_run(d, run_id);
    log::info!("recipe {run_id}: {state}");
}

/// A step whose task waits for an approval holds the whole run in `waiting_approval`.
fn waiting(d: &Daemon, run_id: &str, busy: &BTreeMap<String, Vec<CraftApp>>) {
    let steps = steps_of(d, run_id);
    let mut any = false;
    for s in steps.iter().filter(|s| busy.contains_key(&s.id)) {
        let waits = s.tasks.iter().any(|t| d.db.with(|c| get_task(c, t)).ok().flatten().is_some_and(|t| t.state == TaskState::WaitingApproval));
        any |= waits;
        let state = if waits { RecipeStepState::WaitingApproval } else { RecipeStepState::Running };
        if s.state != state && !s.state.is_terminal() {
            let _ = d.db.with(|c| set_step_state(c, run_id, &s.id, state));
            push_step(d, run_id, &s.id);
        }
    }
    let state = if any { TaskState::WaitingApproval } else { TaskState::Running };
    if d.db.with(|c| get_run(c, run_id)).ok().flatten().is_some_and(|r| r.summary.state != state) {
        let _ = d.db.with(|c| set_run_state(c, run_id, state, None));
        push_run(d, run_id);
    }
}

/// Carry out one step (every instance of it), blocking until its tasks end.
fn exec(w: &StepWork<'_>) -> StepEnd {
    match w.step.kind {
        StepKind::Summary => return summary(w),
        StepKind::Tool => return tool(w),
        StepKind::Agent | StepKind::App | StepKind::Transfer | StepKind::Images => {}
    }
    // Every instance is started first (a `foreach` step's agents work at once, each in its app),
    // then all are waited for; one that fails does not stop the others.
    let mut started: Vec<(Option<String>, Vec<String>)> = Vec::new();
    let mut problems: Vec<String> = Vec::new();
    let label = |item: &Option<String>| item.as_ref().map(|i| format!("{i}: ")).unwrap_or_default();
    for instance in &w.instances {
        let result = match w.step.kind {
            StepKind::Agent => agent(w, instance),
            StepKind::App => app_command(w, instance),
            StepKind::Transfer => transfer(w, instance),
            StepKind::Images => images(w, instance),
            StepKind::Summary | StepKind::Tool => Ok(Vec::new()),
        };
        match result {
            Ok(ids) => started.push((instance.item.clone(), ids)),
            Err(e) => problems.push(format!("{}{e}", label(&instance.item))),
        }
    }
    let all: Vec<String> = started.iter().flat_map(|(_, ids)| ids.iter().cloned()).collect();
    let ended = wait(w.d, w.run_id, &all);
    let mut outputs: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    let mut cancelled = false;
    for (each, ids) in &started {
        for t in ended.iter().filter(|t| ids.contains(&t.id)) {
            if let Some(text) = t.final_text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                outputs.push(match each {
                    Some(item) => format!("[{item}] {text}"),
                    None => text.to_owned(),
                });
            }
            for f in written(w.d, t) {
                if !files.contains(&f) {
                    files.push(f);
                }
            }
            if t.state != TaskState::Done {
                cancelled |= t.state == TaskState::Cancelled;
                let why = t.error.clone().unwrap_or_else(|| format!("task {}: {}", t.id, t.state));
                problems.push(format!("{}{why}", label(each)));
            }
        }
    }
    let state = match (problems.is_empty(), cancelled) {
        (true, _) => RecipeStepState::Done,
        (false, true) => RecipeStepState::Cancelled,
        (false, false) => RecipeStepState::Failed,
    };
    StepEnd { state: Some(state), output: outputs.join("\n\n"), files, error: (!problems.is_empty()).then(|| problems.join("; ")) }
}

/// A table cell: one line, `|` kept as text.
fn cell(text: &str) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.is_empty() { "—".to_owned() } else { one.replace('|', "\\|") }
}

/// A `summary` step: `summary.md` in the folder of the run's first task, a table of every task of
/// the steps it needs: app, state, screenshots, the last one, the final text.
fn summary(w: &StepWork<'_>) -> StepEnd {
    let steps = steps_of(w.d, w.run_id);
    let task = |id: &String| w.d.db.with(|c| get_task(c, id)).ok().flatten();
    let mut rows: Vec<String> = Vec::new();
    for need in &w.step.needs {
        let Some(s) = steps.iter().find(|s| &s.id == need) else { continue };
        if s.tasks.is_empty() {
            let why = s.error.as_deref().unwrap_or("no tasks");
            rows.push(format!("| {} | {} | 0 | — | {} |", cell(&format!("step {}", s.id)), s.state.label(), cell(why)));
        }
        for t in s.tasks.iter().filter_map(task) {
            let apps: Vec<&str> = t.apps.iter().map(|a| a.display_name()).collect();
            let shots = screenshots(&task_dir(&t, w.d.paths.workspace()));
            let last = shots.last().map_or_else(|| "—".to_owned(), |p| format!("`{}`", p.display()));
            let text = t.final_text.clone().or_else(|| t.error.clone()).unwrap_or_default();
            rows.push(format!("| {} | {} | {} | {last} | {} |", apps.join(", "), t.state.label(), shots.len(), cell(&text)));
        }
    }
    // The folder of the run's first task (the oldest of all its steps' tasks).
    let first = steps.iter().flat_map(|s| s.tasks.iter()).filter_map(task).min_by_key(|t| (t.created_at, t.id.clone()));
    let dir = match &first {
        Some(t) => task_dir(t, w.d.paths.workspace()),
        None => w.d.paths.dir(craftcrew_core::paths::Dir::Tasks).join(w.run_id),
    };
    let text = format!(
        "# Summary: {}\n\nRun `{}`, steps: {}.\n\n| App | State | Screenshots | Last screenshot | Final text |\n|---|---|---|---|---|\n{}\n",
        w.recipe_name,
        w.run_id,
        w.step.needs.join(", "),
        rows.join("\n")
    );
    let path = dir.join("summary.md");
    let written = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, &text));
    match written {
        Ok(()) => StepEnd { state: Some(RecipeStepState::Done), output: text, files: vec![path.display().to_string()], error: None },
        Err(e) => StepEnd {
            state: Some(RecipeStepState::Failed),
            output: String::new(),
            files: Vec::new(),
            error: Some(format!("{}: {e}", path.display())),
        },
    }
}

/// The screenshots of a task folder (`screenshots/*.png`), in order.
fn screenshots(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut list: Vec<std::path::PathBuf> = std::fs::read_dir(dir.join("screenshots"))
        .map(|r| r.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect())
        .unwrap_or_default();
    list.sort();
    list
}

fn note_task(w: &StepWork<'_>, task_id: &str) {
    if let Err(e) = w.d.db.with(|c| add_step_task(c, w.run_id, &w.step.id, task_id)) {
        log::warn!("recipe {}: {e}", w.run_id);
    }
    push_step(w.d, w.run_id, &w.step.id);
}

/// A `tool` step: one task for the whole step, and in it one call of the hub's tool for each
/// instance, one after the other (a media tool takes the machine's cores for itself). The task
/// has no app and no agent; the hub decides every call by the task's mode, as it does an
/// agent's, and records what it wrote. A call that needs the user's approval asks and waits for
/// the answer, with the run named in the question. One call that fails does not stop the others.
fn tool(w: &StepWork<'_>) -> StepEnd {
    let fail = |why: String| StepEnd { state: Some(RecipeStepState::Failed), error: Some(why), ..StepEnd::default() };
    let Some(first) = w.instances.first() else { return fail("the step has nothing to run".to_owned()) };
    let (permission, source) = resolve_permission(w.explicit, w.step_permission, &[], w.config);
    let more = match w.instances.len() {
        1 => String::new(),
        n => format!(" (and {} more)", n - 1),
    };
    let new = NewTask {
        batch_id: Some(w.run_id.to_owned()),
        kind: TaskKind::AppCommand,
        mode: None,
        apps: Vec::new(),
        agent: None,
        permission,
        permission_source: Some(source.as_str().to_owned()),
        prompt: format!("{}{more}", first.call_text()).chars().take(500).collect(),
        workdir: None,
        parent_task_id: None,
    };
    // What the task may read beside its own folder and the workspace: the run's file and
    // folder variables and the step's `folders`, as far as they are there.
    let mut material: Vec<std::path::PathBuf> = Vec::new();
    for path in w.material.iter().chain(w.instances.iter().flat_map(|i| i.folders.iter())) {
        let path = std::path::PathBuf::from(path);
        let path = std::fs::canonicalize(&path).unwrap_or(path);
        if path.is_absolute() && path.exists() && !material.contains(&path) {
            material.push(path);
        }
    }
    let made = w.d.db.transaction(|tx| {
        let t = insert_task(tx, &new)?;
        set_task_state(tx, &t.id, TaskState::Running)?;
        set_task_folders(tx, &t.id, &material)?;
        add_step_task(tx, w.run_id, &w.step.id, &t.id)?;
        record_dangerous_run(tx, &t)?;
        Ok(t)
    });
    let task = match made {
        Ok(task) => task,
        Err(e) => return fail(db_err(e)),
    };
    push_step(w.d, w.run_id, &w.step.id);
    crate::runner::push_task(w.d, &task.id);
    // A path that is not whole is taken from the task's folder: it is there before the first call.
    let dir = w.d.paths.dir(Dir::Tasks).join(&task.id);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        log::warn!("task {}: {}: {e}", task.id, dir.display());
    }
    let total = w.instances.len();
    let mut outputs: Vec<String> = Vec::new();
    let mut problems: Vec<String> = Vec::new();
    let mut stopped = false;
    for (n, instance) in w.instances.iter().enumerate() {
        // Cancelled (the run, or this task from the list of tasks): the calls left do not start.
        let gone = w.d.db.with(|c| get_task(c, &task.id)).ok().flatten().is_none_or(|t| t.state.is_terminal());
        if gone || cancelled(w.d, w.run_id) {
            stopped = true;
            break;
        }
        let (name, arguments) = instance.call();
        let each = instance.item.as_deref().map(|item| std::path::Path::new(item).file_name().map_or(item, |n| n.to_str().unwrap_or(item)));
        if total > 1 {
            let text = format!("{}: {}", tool_name(w.step), each.unwrap_or_default());
            let (done, of) = (u64::try_from(n).ok(), u64::try_from(total).ok());
            crate::app_calls::record_event(w.d, &task.id, AgentEvent::Progress { text, done, total: of });
        }
        // What needs the user's approval is asked about as in any task, and the question names
        // the run: the step waits for the answer (the run shows `waiting_approval`).
        let who = format!("recipe \"{}\", step `{}`, run {}", w.recipe_name, w.step.id, w.run_id);
        let result = crate::hub::for_task(w.d, &task.id).map(|(hub, mut backend)| hub.asking_for(who).call(&mut backend, &name, &arguments));
        let label = each.map(|e| format!("{e}: ")).unwrap_or_default();
        match result {
            Ok(r) => {
                let text = r.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n");
                let text = text.trim();
                if r.is_error {
                    problems.push(format!("{label}{text}"));
                } else if !text.is_empty() {
                    outputs.push(match &instance.item {
                        Some(item) => format!("[{item}] {text}"),
                        None => text.to_owned(),
                    });
                }
            }
            Err(e) => problems.push(format!("{label}{e}")),
        }
    }
    let output = outputs.join("\n\n");
    let error = (!problems.is_empty()).then(|| problems.join("; "));
    let (state, step_state) = match (stopped, problems.is_empty()) {
        (true, _) => (TaskState::Cancelled, RecipeStepState::Cancelled),
        (false, true) => (TaskState::Done, RecipeStepState::Done),
        (false, false) => (TaskState::Failed, RecipeStepState::Failed),
    };
    // A task cancelled from outside is ended already: its state stays.
    let open = w.d.db.with(|c| get_task(c, &task.id)).ok().flatten().is_some_and(|t| !t.state.is_terminal());
    if open {
        let done = TaskOutcome { state, final_text: (!output.is_empty()).then(|| output.clone()), error: error.clone(), usage: None };
        if let Err(e) = w.d.db.with(|c| finish_task(c, &task.id, &done)) {
            log::warn!("task {}: {e}", task.id);
        }
    }
    // The task's media server goes with it.
    crate::media::end(w.d, &task.id);
    crate::runner::push_task(w.d, &task.id);
    let files = w.d.db.with(|c| get_task(c, &task.id)).ok().flatten().map(|t| written(w.d, &t)).unwrap_or_default();
    StepEnd { state: Some(step_state), output, files, error: if stopped { Some("cancelled".to_owned()) } else { error } }
}

/// A step's `model` or `effort`, as a task takes it.
fn choice(value: &Option<String>) -> Option<craftcrew_proto::ipc::AgentValue> {
    value.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(|v| craftcrew_proto::ipc::AgentValue::One(v.to_owned()))
}

/// An agent step: tasks in the queue.
fn agent(w: &StepWork<'_>, i: &Instance) -> Result<Vec<String>, String> {
    let spec = TaskSpec {
        mode: w.step.mode.unwrap_or(RunMode::Single),
        apps: i.apps.clone(),
        agent: w.step.agent.unwrap_or(w.config.default_agent),
        prompt: i.prompt.clone().unwrap_or_default(),
        permission: w.explicit,
        max_turns: None,
        model: choice(&w.step.model),
        effort: choice(&w.step.effort),
        batch_id: Some(w.run_id.to_owned()),
        parent: None,
        step_permission: w.step_permission,
        both: false,
        headless: w.step.headless,
        input: i.input.as_ref().map(std::path::PathBuf::from),
        folders: i.folders.iter().map(std::path::PathBuf::from).collect(),
    };
    // Noted on the step as they are added: what the agent is given (the step's skills, its
    // template) is read from the step when the task starts.
    let origin = craftcrew_core::runner::StepOrigin {
        run_id: w.run_id,
        step_id: &w.step.id,
        template: w.step.template.as_deref().map(str::trim).filter(|t| !t.is_empty()),
    };
    let tasks = crate::runner::submit_for(w.d, &spec, Some(&origin))?;
    push_step(w.d, w.run_id, &w.step.id);
    Ok(tasks.into_iter().map(|t| t.id).collect())
}

/// An app step: `app_execute` of the hub in an `app_command` task of its own (the policy
/// decides; an approval holds the step).
fn app_command(w: &StepWork<'_>, i: &Instance) -> Result<Vec<String>, String> {
    let app = *i.apps.first().ok_or("the step has no app")?;
    let command = i.command.clone().unwrap_or_default();
    let params = Value::Object(i.params.clone());
    // A file the command writes inside `~/CraftCrew` gets its folder (`exchange/logo/`): apps do
    // not make folders.
    for key in ["path", "output", "folder"] {
        if let Some(path) = i.params.get(key).and_then(Value::as_str).map(std::path::Path::new)
            && path.is_absolute()
            && path.starts_with(w.d.paths.workspace())
            && let Some(dir) = if key == "folder" { Some(path) } else { path.parent() }
        {
            let _ = std::fs::create_dir_all(dir);
        }
    }
    let (permission, source) = resolve_permission(w.explicit, w.step_permission, &[app], w.config);
    let new = NewTask {
        batch_id: Some(w.run_id.to_owned()),
        kind: TaskKind::AppCommand,
        mode: None,
        apps: vec![app],
        agent: None,
        permission,
        permission_source: Some(source.as_str().to_owned()),
        prompt: format!("{app}:{command} {params}").chars().take(500).collect(),
        workdir: None,
        parent_task_id: None,
    };
    let task =
        w.d.db
            .transaction(|tx| {
                let t = insert_task(tx, &new)?;
                set_task_state(tx, &t.id, TaskState::Running)?;
                record_dangerous_run(tx, &t)?;
                Ok(t)
            })
            .map_err(db_err)?;
    note_task(w, &task.id);
    crate::runner::push_task(w.d, &task.id);
    let result = crate::hub::for_task(w.d, &task.id)
        .map(|(hub, mut backend)| hub.call(&mut backend, "app_execute", &json!({"app": app, "command": command, "params": params})));
    let (state, text, error) = match result {
        Ok(r) => {
            let text = r.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n");
            if r.is_error { (TaskState::Failed, None, Some(text)) } else { (TaskState::Done, Some(text), None) }
        }
        Err(e) => (TaskState::Failed, None, Some(e)),
    };
    // What the command wrote is a file of the step: its `path`, or each of its `files` (a batch
    // export such as VectorCraft's `document.exportForScreens` answers with the list).
    let reply = text.as_deref().and_then(|t| serde_json::from_str::<Value>(t).ok());
    let one = reply.as_ref().and_then(|v| v.get("path")).and_then(Value::as_str);
    let many = reply.as_ref().and_then(|v| v.get("files")).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
    for path in one.into_iter().chain(many).filter(|p| std::path::Path::new(p).is_file()) {
        crate::app_calls::record_event(w.d, &task.id, AgentEvent::FileWritten { path: path.to_owned() });
    }
    let done = TaskOutcome { state, final_text: text, error, usage: None };
    if let Err(e) = w.d.db.with(|c| finish_task(c, &task.id, &done)) {
        log::warn!("task {}: {e}", task.id);
    }
    crate::runner::push_task(w.d, &task.id);
    Ok(vec![task.id])
}

/// An images step: one operation on many image files, as a task of its own, done by the app's
/// command line program. Nothing is made while the parameters are wrong or the program is missing.
fn images(w: &StepWork<'_>, i: &Instance) -> Result<Vec<String>, String> {
    let batch = crate::images::from_step(i.command.as_deref().unwrap_or_default(), &i.params)?;
    let permission = resolve_permission(w.explicit, w.step_permission, &[batch.op.app()], w.config);
    let (id, _) = crate::images::as_task(w.d, &batch, permission, Some(w.run_id.to_owned()), &mut |id| note_task(w, id))?;
    Ok(vec![id])
}

/// A transfer step: a transfer task (or an agent's, when it cannot be done without AI).
fn transfer(w: &StepWork<'_>, i: &Instance) -> Result<Vec<String>, String> {
    let to = i.to.ok_or("the transfer has no `to`")?;
    let request = TransferRequest {
        from: i.from,
        file: None,
        to,
        format: i.format.clone().unwrap_or_default(),
        as_: w.step.as_.unwrap_or(TransferAs::Place),
        name: None,
        with_agent: false,
        agent: w.step.agent,
        permission: w.explicit,
    };
    let origin = crate::transfer::Origin { step_permission: w.step_permission, batch_id: Some(w.run_id.to_owned()) };
    let started = crate::transfer::start_in(w.d, request, &origin)?;
    note_task(w, &started.task.id);
    Ok(vec![started.task.id])
}

/// Wait until every task of `ids` ended (a `Limited` one goes on by itself later, so it is waited
/// for); a cancelled run cancels them.
fn wait(d: &Daemon, run_id: &str, ids: &[String]) -> Vec<Task> {
    loop {
        let tasks: Vec<Task> = ids.iter().filter_map(|id| d.db.with(|c| get_task(c, id)).ok().flatten()).collect();
        let over = |t: &Task| t.state.is_terminal() && t.state != TaskState::Limited;
        if tasks.len() == ids.len() && tasks.iter().all(over) {
            return tasks;
        }
        if cancelled(d, run_id) {
            for t in tasks.iter().filter(|t| !over(t)) {
                let _ = crate::runner::cancel(d, &t.id);
            }
        }
        std::thread::sleep(POLL);
    }
}

/// The files a task wrote: its `file_written` events, then the files in its folder (screenshots
/// apart).
fn written(d: &Daemon, task: &Task) -> Vec<String> {
    let mut out: Vec<String> =
        d.db.with(|c| list_events(c, &task.id, 0, None))
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.payload.get("type").and_then(Value::as_str) == Some("file_written"))
            .filter_map(|e| e.payload.get("path").and_then(Value::as_str).map(str::to_owned))
            .collect();
    // A file written twice (over itself, once the user allowed it) is one file of the step.
    let mut seen = std::collections::HashSet::new();
    out.retain(|path| seen.insert(path.clone()));
    let dir = task_dir(task, d.paths.workspace());
    if let Ok(entries) = std::fs::read_dir(&dir) {
        let mut found: Vec<String> =
            entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_file()).map(|p| p.display().to_string()).collect();
        found.sort();
        for f in found {
            if !out.contains(&f) {
                out.push(f);
            }
        }
    }
    out
}
