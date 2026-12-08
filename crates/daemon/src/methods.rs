//! The methods every daemon answers. Later tasks add theirs to the same [`Registry`].

use craftcrew_core::config::{self, Config};
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::{Dir, expand_tilde, user_home};
use craftcrew_core::permissions::resolve_permission;
use craftcrew_core::repo::{AppRecord, delete_app, list_audit, upsert_app};
use craftcrew_craft::manage::{self, CHANNEL_TIMEOUT, ManageConfig, STOP_TIMEOUT};
use craftcrew_craft::{AppSettings, ScanConfig};
use craftcrew_proto::ipc::{
    AppPermission, AppStatus, AuditRecord, DaemonStatus, HELLO, Hello, HelloReply, PROTOCOL_VERSION, Push, ResolvedPermission,
};
use craftcrew_proto::{CraftApp, InstallAction, PermissionMode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::{Daemon, Registry, VERSION};

/// Each agent's model and effort of `spec` against its CLI's catalog (`agents.models`). One value
/// for "Both" is left to `enqueue`, which refuses it with what to do.
fn check_choices(d: &Daemon, config: &Config, spec: &craftcrew_core::runner::TaskSpec) -> Result<Vec<String>, String> {
    use craftcrew_proto::ipc::AgentValue;
    let one_for_both = |v: &Option<AgentValue>| spec.both && matches!(v, Some(AgentValue::One(_)));
    if one_for_both(&spec.model) || one_for_both(&spec.effort) {
        return Ok(Vec::new());
    }
    let agents = if spec.both { vec![craftcrew_proto::AgentKind::Claude, craftcrew_proto::AgentKind::Codex] } else { vec![spec.agent] };
    let mut warnings = Vec::new();
    for agent in agents {
        let model = spec.model.as_ref().and_then(|m| m.for_agent(agent));
        let effort = spec.effort.as_ref().and_then(|e| e.for_agent(agent));
        warnings.extend(crate::agent_models::check_choice(d, config, agent, model, effort)?);
    }
    Ok(warnings)
}

/// Typed params; `null` counts as `{}`.
fn params<T: DeserializeOwned>(method: &str, params: Value) -> Result<T, String> {
    let params = if params.is_null() { json!({}) } else { params };
    serde_json::from_value(params).map_err(|e| format!("invalid params for {method}: {e}"))
}

#[derive(Deserialize)]
struct Key {
    key: String,
}

#[derive(Deserialize, Default)]
struct WhatsNewParams {
    /// Every installed app when not given.
    #[serde(default)]
    app: Option<CraftApp>,
}

#[derive(Deserialize)]
struct AppParams {
    app: CraftApp,
    #[serde(default)]
    force: bool,
    #[serde(default)]
    confirmed: bool,
    #[serde(default = "yes")]
    on: bool,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct CallParams {
    app: CraftApp,
    method: String,
    #[serde(default)]
    params: Value,
    #[serde(default)]
    read: bool,
    task_id: Option<String>,
}

#[derive(Deserialize)]
struct InstallParams {
    app: CraftApp,
    action: InstallAction,
    from_version: Option<String>,
    to_version: Option<String>,
    /// A build's tag (`craftcrew build --ref`).
    #[serde(default)]
    git_ref: Option<String>,
}

#[derive(Deserialize, Default)]
struct UpdatesParams {
    #[serde(default)]
    refresh: bool,
}

#[derive(Deserialize)]
struct CommandsParams {
    app: CraftApp,
    version: Option<String>,
    filter: Option<String>,
    #[serde(default)]
    refresh: bool,
    /// Read the list now from the installed `<app>-cli`, headless (never the window).
    #[serde(default)]
    headless: bool,
}

#[derive(Deserialize)]
struct DiffParams {
    app: CraftApp,
    old: String,
    new: String,
}

#[derive(Deserialize)]
struct ScreenshotParams {
    app: CraftApp,
    out: Option<std::path::PathBuf>,
    #[serde(default)]
    focus: bool,
    task_id: Option<String>,
}

#[derive(Deserialize)]
struct HubParams {
    task_id: String,
    name: Option<String>,
    #[serde(default)]
    arguments: Value,
}

#[derive(Deserialize)]
struct EnqueueParams {
    mode: Option<craftcrew_proto::RunMode>,
    apps: Vec<CraftApp>,
    agent: Option<craftcrew_proto::AgentKind>,
    prompt: String,
    permission: Option<PermissionMode>,
    max_turns: Option<u32>,
    /// One model, or one per agent (`{"claude": "opus", "codex": "gpt-6-sol"}`).
    model: Option<craftcrew_proto::ipc::AgentValue>,
    /// As `model`.
    effort: Option<craftcrew_proto::ipc::AgentValue>,
    batch_id: Option<String>,
    parent: Option<String>,
    /// "Both": Claude and Codex, each in headless sessions.
    #[serde(default)]
    both: bool,
    #[serde(default)]
    headless: bool,
    /// A file copied into each task's folder.
    input: Option<std::path::PathBuf>,
    /// Files and folders with the material to work from.
    #[serde(default)]
    folders: Vec<std::path::PathBuf>,
    /// Pictures to show the agent with the prompt (PNG, JPEG, WebP): checked, then material like
    /// any attached file (`crate::attachments`).
    #[serde(default)]
    images: Vec<std::path::PathBuf>,
}

/// `agents.install` / `agents.sign_in`: one agent.
#[derive(Deserialize)]
struct AgentParams {
    agent: craftcrew_proto::AgentKind,
}

/// `agents.models` / `agents.capabilities`: one agent (or all), read anew with `refresh`.
#[derive(Deserialize, Default)]
struct ModelsParams {
    agent: Option<craftcrew_proto::AgentKind>,
    #[serde(default)]
    refresh: bool,
}

/// `tts.voices` / `tts.languages`.
#[derive(Deserialize, Default)]
struct TtsListParams {
    provider: Option<craftcrew_proto::TtsProvider>,
    language: Option<String>,
    #[serde(default)]
    refresh: bool,
}

/// `tts.say`: what to speak, the folder (default `~/CraftCrew/narration`) and the file name.
#[derive(Deserialize)]
struct SayParams {
    #[serde(flatten)]
    request: craftcrew_proto::ipc::SayRequest,
    out: Option<std::path::PathBuf>,
    name: Option<String>,
}

/// `tts.preview`.
#[derive(Deserialize, Default)]
struct PreviewParams {
    provider: Option<craftcrew_proto::TtsProvider>,
    voice: Option<String>,
    language: Option<String>,
    text: Option<String>,
}

#[derive(Deserialize)]
struct TaskParams {
    id: String,
}

#[derive(Deserialize)]
struct TemplateParams {
    id: String,
}

#[derive(Deserialize)]
struct SkillImportParams {
    id: String,
    /// The name of the copy, when the skill's own is taken.
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize, Default)]
struct SessionParams {
    id: Option<String>,
    title: Option<String>,
}

/// `sessions.answer {id, task}`: `task` missing for the session's last message.
#[derive(Deserialize)]
struct SessionAnswerParams {
    id: String,
    #[serde(default)]
    task: Option<String>,
}

/// `sessions.results {id, message}`: `message` (its number, or the id of one of its tasks) missing
/// for every message of the session.
#[derive(Deserialize)]
struct SessionResultsParams {
    id: String,
    #[serde(default)]
    message: Option<crate::sessions::MessageRef>,
}

/// `sessions.set_mode {id, mode}`.
#[derive(Deserialize)]
struct SessionModeParams {
    id: String,
    mode: craftcrew_proto::SessionMode,
}

/// `sessions.set_skills {id, skills}`: `skills` null or missing for the default ones.
#[derive(Deserialize)]
struct SessionSkillsParams {
    id: String,
    #[serde(default)]
    skills: Option<Vec<String>>,
}

/// `sessions.set_narrator {id, narrator}`: `narrator` null or missing for the settings' one.
#[derive(Deserialize)]
struct SessionNarratorParams {
    id: String,
    #[serde(default)]
    narrator: Option<craftcrew_proto::Narrator>,
}

/// `phases.get` / `phases.start_next` / `phases.cancel {session}`.
#[derive(Deserialize)]
struct PhasesParams {
    session: String,
}

/// `phases.decide {session, target, decision, comment}`: `target` is `"plan"` or a phase's number.
#[derive(Deserialize)]
struct PhasesDecideParams {
    session: String,
    target: Value,
    decision: craftcrew_proto::PhaseDecision,
    #[serde(default)]
    comment: Option<String>,
}

/// `phases.set_auto {session, auto_accept, auto_next}`: a missing one stays as it is.
#[derive(Deserialize)]
struct PhasesAutoParams {
    session: String,
    #[serde(default)]
    auto_accept: Option<bool>,
    #[serde(default)]
    auto_next: Option<bool>,
}

/// Most tasks `tasks.list` answers with, whatever `limit` asks for.
const TASKS_LIST_MAX: u32 = 10_000;

#[derive(Deserialize, Default)]
struct ListParams {
    state: Option<craftcrew_proto::TaskState>,
    app: Option<CraftApp>,
    /// A batch id or its prefix.
    batch: Option<String>,
    /// Continuations of this task.
    parent: Option<String>,
    limit: Option<u32>,
}

#[derive(Deserialize, Default)]
struct HistoryParams {
    app: Option<CraftApp>,
    agent: Option<craftcrew_proto::AgentKind>,
    state: Option<craftcrew_proto::TaskState>,
    permission: Option<PermissionMode>,
    /// The first local day (`2026-10-01`).
    from: Option<String>,
    /// The last local day, included.
    to: Option<String>,
    /// The last `days` local days, today included (instead of `from`).
    days: Option<u32>,
    /// In the prompt.
    query: Option<String>,
    #[serde(default)]
    offset: u32,
    #[serde(default)]
    limit: u32,
}

/// The start of local day `day` (`2026-10-12`), or of the day after it, in unix ms.
fn day_start(day: &str, after: bool) -> Result<i64, String> {
    let date: jiff::civil::Date = day.trim().parse().map_err(|_| format!("\"{day}\" is not a date (YYYY-MM-DD)"))?;
    let date = if after { date.tomorrow().map_err(|e| e.to_string())? } else { date };
    Ok(date.to_zoned(jiff::tz::TimeZone::system()).map_err(|e| e.to_string())?.timestamp().as_millisecond())
}

/// The start of the local day `days - 1` days ago (`days` = 1: today), in unix ms.
fn days_back(days: u32) -> Result<i64, String> {
    let today = jiff::Zoned::now().start_of_day().map_err(|e| e.to_string())?;
    let back = jiff::Span::new().days(i64::from(days.max(1)) - 1);
    Ok(today.checked_sub(back).map_err(|e| e.to_string())?.timestamp().as_millisecond())
}

/// `12.10. 20:34` for unix ms, local time.
pub(crate) fn local_time(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%d.%m. %H:%M").to_string()).unwrap_or_default()
}

/// The start of today, local time, in unix ms.
fn today_start() -> Result<i64, String> {
    Ok(jiff::Zoned::now().start_of_day().map_err(|e| e.to_string())?.timestamp().as_millisecond())
}

#[derive(Deserialize)]
struct EventsParams {
    id: String,
    /// Only the events after this id (0: all).
    #[serde(default)]
    after: i64,
    limit: Option<u32>,
}

#[derive(Deserialize)]
struct ContinueParams {
    id: String,
    prompt: String,
    /// Another model / effort from here on; `None`: the parent's.
    model: Option<String>,
    effort: Option<String>,
}

#[derive(Deserialize, Default)]
struct ApprovalsParams {
    #[serde(default)]
    all: bool,
    task_id: Option<String>,
    id: Option<i64>,
    decision: Option<craftcrew_proto::ApprovalDecision>,
    /// With `approved`: the request's commands waiting for review become edits for good.
    #[serde(default)]
    always_command: bool,
}

#[derive(Deserialize, Default)]
struct AuditParams {
    /// Only this action (`dangerous_run`, `install`, …).
    action: Option<String>,
    limit: Option<u32>,
}

#[derive(Deserialize, Default)]
struct ResolveParams {
    explicit: Option<PermissionMode>,
    #[serde(default)]
    apps: Vec<CraftApp>,
}

/// `doctor` params: the names (never values) of the client's environment variables.
#[derive(Deserialize, Default)]
struct DoctorParams {
    #[serde(default)]
    env: Vec<String>,
}

/// `deps.check` params: the rows to detect again (all when empty); `deep` also runs the slower checks.
/// `deps.prepare` and `deps.install` take `ids` only.
#[derive(Deserialize, Default)]
struct DepsParams {
    #[serde(default)]
    ids: Vec<craftcrew_proto::deps::DepId>,
    #[serde(default)]
    deep: bool,
}

#[derive(Deserialize)]
struct RunId {
    id: String,
}

#[derive(Deserialize)]
struct SourceParams {
    source: String,
}

#[derive(Deserialize)]
struct SaveParams {
    key: String,
    source: String,
}

#[derive(Deserialize)]
struct PickParams {
    id: String,
    step: String,
}

#[derive(Deserialize, Default)]
struct RunsParams {
    limit: Option<u32>,
}

#[derive(Deserialize)]
struct AppOnly {
    app: CraftApp,
}

#[derive(Deserialize)]
struct CleanParams {
    older_than_days: u32,
    #[serde(default)]
    dry_run: bool,
}

#[derive(Deserialize)]
struct KeyValue {
    key: String,
    value: String,
}

/// What `config.set` and `config.unset` tell a task's own client instead.
const SETTINGS_ARE_THE_USER_S: &str = "The user changes them, in the window or with `craftcrew config set`.";

/// `hello`, `status`, `config.*`, `shutdown`, `doctor`, `audit.list|verify`, `permissions.resolve`, `apps.list`, `apps.status|start|stop|restart|always_on`.
pub fn builtin() -> Registry {
    let mut r = Registry::new();
    // Never refused over the version: the reply says which protocol the daemon speaks and the
    // client compares. A connection that said another one is then answered only `status` and
    // `shutdown` (`Service::handle`).
    r.add(HELLO, |d, ctx, p| {
        let hello: Hello = params(HELLO, p)?;
        // The server keeps the name (`craftcrew 0.9.0` is `craftcrew`) and the task for the
        // connection once this is answered: who did something, in the audit.
        if hello.client.trim().is_empty() {
            return Err("hello: `client` must say who this is (`craftcrew`, `craftcrew-app`, …)".into());
        }
        ctx.protocol = Some(hello.protocol);
        if hello.protocol == PROTOCOL_VERSION {
            log::debug!("connection {}: {}", ctx.connection, hello.client);
        } else {
            log::warn!(
                "connection {}: \"{}\" speaks protocol {}, the daemon {PROTOCOL_VERSION}; it may only ask for `status` and `shutdown`",
                ctx.connection,
                hello.client,
                hello.protocol
            );
        }
        to_value(HelloReply {
            protocol: PROTOCOL_VERSION,
            version: VERSION.to_owned(),
            pid: std::process::id(),
            build: crate::build_id(),
            methods: d.methods().to_vec(),
        })
    });
    r.add("status", |d, _, _| status(d));
    r.add("config.path", |d, _, _| {
        let path = config::init(&d.paths).map_err(|e| e.to_string())?;
        Ok(json!({"path": path}))
    });
    r.add("config.get", |d, _, p| {
        let Key { key } = params("config.get", p)?;
        let value = config::get(&d.paths, &key).map_err(|e| e.to_string())?;
        Ok(json!({"value": value}))
    });
    r.add("config.all", |d, _, _| {
        let path = config::init(&d.paths).map_err(|e| e.to_string())?;
        let config = config::load_config(&d.paths).map_err(|e| e.to_string())?;
        Ok(json!({"path": path, "config": serde_json::to_value(&config).map_err(|e| e.to_string())?}))
    });
    r.add("config.unset", |d, ctx, p| {
        let Key { key } = params("config.unset", p)?;
        crate::origin::not_a_task_s_own(d, ctx, "change CraftCrew's settings", SETTINGS_ARE_THE_USER_S)?;
        let _guard = d.config_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let before = config::get(&d.paths, &key).ok().flatten();
        config::unset(&d.paths, &key).map_err(|e| e.to_string())?;
        log::info!("config.unset {key} (by {})", crate::origin::who(ctx));
        let shown = config::get(&d.paths, &key).map_err(|e| e.to_string())?;
        crate::origin::audit_setting(d, ctx, &key, before.as_deref(), shown.as_deref());
        Ok(json!({"value": shown}))
    });
    r.add("apps.new_token", |d, _, p| {
        let AppParams { app, .. } = params("apps.new_token", p)?;
        let cfg = manage_config(d)?;
        if craftcrew_craft::catalog::entry(app).token.is_some_and(|s| !s.craftcrew_makes()) {
            return Err(format!("{} makes a new token itself every time it starts: restart it for a new one", app.display_name()));
        }
        let file = cfg.scan.token_file(app).ok_or_else(|| format!("{} has no control channel token", app.display_name()))?;
        manage::new_token(&file).map_err(|e| e.to_string())?;
        let running = craftcrew_craft::status_of(&cfg.scan, app).running;
        d.db.with(|c| craftcrew_core::repo::insert_audit(c, "token", None, &json!({"app": app, "path": file}))).map_err(|e| e.to_string())?;
        log::info!("{app}: new token in {}", file.display());
        Ok(json!({"app": app, "path": file, "running": running}))
    });
    r.add("agents.limits", |d, _, _| Ok(crate::runner::limits(d)));
    r.add("agents.models", |d, _, p| {
        let ModelsParams { agent, refresh } = params("agents.models", p)?;
        to_value(crate::agent_models::models(d, agent, refresh))
    });
    r.add("agents.capabilities", |d, _, p| {
        let ModelsParams { agent, refresh } = params("agents.capabilities", p)?;
        to_value(crate::agent_models::capabilities(d, agent, refresh))
    });
    r.add("agents.install", |d, _, p| {
        let AgentParams { agent } = params("agents.install", p)?;
        to_value(crate::agent_install::install(d, agent)?)
    });
    r.add("agents.sign_in", |_, _, p| {
        let AgentParams { agent } = params("agents.sign_in", p)?;
        to_value(crate::agent_install::sign_in(agent)?)
    });
    r.add("config.set", |d, ctx, p| {
        let KeyValue { key, value } = params("config.set", p)?;
        crate::origin::not_a_task_s_own(d, ctx, "change CraftCrew's settings", SETTINGS_ARE_THE_USER_S)?;
        let _guard = d.config_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let before = config::get(&d.paths, &key).ok().flatten();
        config::set(&d.paths, &key, &value).map_err(|e| e.to_string())?;
        // A port, a path or a token file may have changed: the apps are looked at anew.
        crate::app_calls::forget_status(d, None);
        let shown = config::get(&d.paths, &key).map_err(|e| e.to_string())?;
        log::info!("config.set {key} = {} (by {})", shown.as_deref().unwrap_or(""), crate::origin::who(ctx));
        // A setting that decides what agents may do without asking: who changed it, from what.
        crate::origin::audit_setting(d, ctx, &key, before.as_deref(), shown.as_deref());
        // What else is in the file: a setting typed wrong by hand is said here too.
        Ok(json!({"value": shown, "unknown": config::unknown_settings(&d.paths).unwrap_or_default()}))
    });
    r.add("apps.list", |d, _, _| apps_list(d));
    r.add("audit.verify", |d, _, _| to_value(d.db.with(craftcrew_core::repo::verify_audit).map_err(|e| e.to_string())?));
    r.add("audit.list", |d, _, p| {
        let AuditParams { action, limit } = if p.is_null() { AuditParams::default() } else { params("audit.list", p)? };
        let entries = d.db.with(|c| list_audit(c, action.as_deref(), limit)).map_err(|e| e.to_string())?;
        let records: Vec<AuditRecord> =
            entries.into_iter().map(|e| AuditRecord { id: e.id, ts: e.ts, action: e.action, task_id: e.task_id, details: e.details }).collect();
        to_value(records)
    });
    r.add("permissions.resolve", |d, ctx, p| {
        crate::origin::not_a_task_s_own(d, ctx, "ask which mode other work would get", "Its own mode is the one named here.")?;
        let ResolveParams { explicit, apps } = if p.is_null() { ResolveParams::default() } else { params("permissions.resolve", p)? };
        let config = config::load_config(&d.paths).map_err(|e| e.to_string())?;
        let (mode, source) = resolve_permission(explicit, None, &apps, &config);
        let apps = apps
            .iter()
            .map(|app| {
                let (mode, source) = resolve_permission(explicit, None, &[*app], &config);
                AppPermission { app: *app, mode, source }
            })
            .collect();
        to_value(ResolvedPermission { mode, source, apps })
    });
    r.add("hub.list", |d, _, p| {
        let HubParams { task_id, .. } = params("hub.list", p)?;
        crate::hub::list(d, &task_id)
    });
    r.add("hub.call", |d, _, p| {
        let HubParams { task_id, name, arguments } = params("hub.call", p)?;
        crate::hub::call(d, &task_id, &name.ok_or("hub.call: missing `name`")?, &arguments)
    });
    r.add("deps.list", |d, _, _| to_value(crate::deps::list(d)));
    r.add("deps.check", |d, _, p| {
        let DepsParams { ids, deep } = if p.is_null() { DepsParams::default() } else { params("deps.check", p)? };
        to_value(crate::deps::check(d, &ids, deep))
    });
    r.add("deps.prepare", |d, _, p| {
        let DepsParams { ids, .. } = params("deps.prepare", p)?;
        to_value(crate::deps::prepare(d, &ids))
    });
    r.add("deps.install", |d, _, p| {
        let DepsParams { ids, .. } = params("deps.install", p)?;
        to_value(crate::deps::install(d, &ids)?)
    });
    r.add("doctor", |d, _, p| {
        let DoctorParams { env } = if p.is_null() { DoctorParams::default() } else { params("doctor", p)? };
        to_value(crate::doctor::report(d, &env)?)
    });
    r.add("app.call", |d, _, p| {
        let CallParams { app, method, params: call_params, read, task_id } = params("app.call", p)?;
        let call_params = if call_params.is_null() { json!({}) } else { call_params };
        crate::app_calls::call(d, app, &method, call_params, read, task_id)
    });
    r.add("app.inspect", |d, _, p| {
        let CallParams { app, task_id, .. } = params("app.inspect", with_method(p))?;
        crate::app_calls::inspect(d, app, task_id)
    });
    r.add("updates.list", |d, _, p| {
        let UpdatesParams { refresh } = if p.is_null() { UpdatesParams::default() } else { params("updates.list", p)? };
        to_value(crate::updates::list(d, refresh)?)
    });
    r.add("updates.prepare", |d, _, p| {
        let InstallParams { app, action, git_ref, .. } = params("updates.prepare", p)?;
        to_value(crate::install::prepare(d, app, action, git_ref.as_deref())?)
    });
    r.add("updates.self", |d, _, p| {
        let UpdatesParams { refresh } = if p.is_null() { UpdatesParams::default() } else { params("updates.self", p)? };
        to_value(crate::self_update::status(d, refresh)?)
    });
    r.add("updates.self_apply", |d, _, _| to_value(crate::self_update::apply(d)?));
    r.add("updates.apply", |d, _, p| {
        let InstallParams { app, action, from_version, to_version, .. } = params("updates.apply", p)?;
        let to = to_version.ok_or("updates.apply: missing `to_version`")?;
        let done = crate::install::apply(d, app, action, from_version, &to);
        push_app(d, app);
        to_value(done?)
    });
    r.add("app.commands", |d, _, p| {
        let CommandsParams { app, version, filter, refresh, headless } = params("app.commands", p)?;
        if headless {
            return to_value(crate::commands::commands_headless(d, app, version, filter.as_deref())?);
        }
        to_value(crate::commands::commands(d, app, version, refresh, filter.as_deref())?)
    });
    r.add("app.whats_new", |d, _, p| {
        let WhatsNewParams { app } = params("app.whats_new", p)?;
        to_value(crate::reviews::whats_new(d, app)?)
    });
    r.add("app.read_commands", |d, _, p| {
        let AppParams { app, .. } = params("app.read_commands", p)?;
        let news = crate::commands::read_from_app(d, app);
        push_app(d, app);
        to_value(news?)
    });
    r.add("app.review", |d, ctx, p| {
        let craftcrew_proto::ipc::ReviewParams { app, command, verdict } = params("app.review", p)?;
        crate::origin::not_a_task_s_own(d, ctx, "review an app's commands", "The user reviews them, in the window or with `craftcrew app review`.")?;
        crate::reviews::review(d, app, &command, verdict, crate::origin::who(ctx))?;
        to_value(crate::reviews::whats_new(d, Some(app))?)
    });
    r.add("app.diff", |d, _, p| {
        let DiffParams { app, old, new } = params("app.diff", p)?;
        to_value(crate::commands::diff_versions(d, app, &old, &new)?)
    });
    r.add("app.screenshot", |d, _, p| {
        let ScreenshotParams { app, out, focus, task_id } = params("app.screenshot", p)?;
        crate::app_calls::screenshot(d, app, out, focus, task_id)
    });
    r.add("apps.status", |d, _, p| {
        let AppParams { app, .. } = params("apps.status", p)?;
        to_value(app_status(d, &manage_config(d)?, app))
    });
    r.add("apps.start", |d, _, p| {
        let AppParams { app, .. } = params("apps.start", p)?;
        to_value(start_app(d, app)?)
    });
    r.add("apps.stop", |d, _, p| {
        let AppParams { app, force, .. } = params("apps.stop", p)?;
        let _busy = d.apps_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let stopped = manage::stop(&manage_config(d)?, app, force).map_err(|e| e.to_string());
        crate::app_calls::forget_status(d, Some(app));
        if stopped.is_ok() {
            crate::started::forget(d, app);
        }
        push_app(d, app);
        let stopped = stopped?;
        log::info!("{app}: stopped ({:?})", stopped.how);
        to_value(stopped)
    });
    r.add("apps.stop_started", |d, _, p| {
        #[derive(Deserialize)]
        struct Force {
            #[serde(default)]
            force: bool,
        }
        let Force { force } = params("apps.stop_started", p)?;
        to_value(crate::started::stop_started(d, force)?)
    });
    r.add("apps.restart", |d, _, p| {
        let AppParams { app, force, confirmed, .. } = params("apps.restart", p)?;
        to_value(restart(d, app, confirmed, force)?)
    });
    r.add("tasks.enqueue", |d, _, p| {
        let EnqueueParams {
            mode,
            apps,
            agent,
            prompt,
            permission,
            max_turns,
            model,
            effort,
            batch_id,
            parent,
            both,
            headless,
            input,
            mut folders,
            images,
        } = params("tasks.enqueue", p)?;
        crate::attachments::into_material(&images, &mut folders)?;
        let config = config::load_config(&d.paths).map_err(|e| e.to_string())?;
        let spec = craftcrew_core::runner::TaskSpec {
            mode: mode.unwrap_or(config.default_mode),
            apps,
            agent: agent.unwrap_or(config.default_agent),
            prompt,
            permission,
            max_turns,
            model,
            effort,
            batch_id,
            parent,
            step_permission: None,
            both,
            headless,
            input,
            folders,
        };
        let warnings = check_choices(d, &config, &spec)?;
        to_value(craftcrew_proto::ipc::Enqueued { tasks: crate::runner::submit(d, &spec)?, warnings })
    });
    r.add("transfer", |d, _, p| to_value(crate::transfer::start(d, params("transfer", p)?)?));
    r.add("recipes.run", |d, _, p| to_value(crate::recipes::start(d, params("recipes.run", p)?)?));
    r.add("recipes.get", |d, _, p| {
        let RunId { id } = params("recipes.get", p)?;
        to_value(crate::recipes::get(d, &id)?)
    });
    r.add("recipes.runs", |d, _, p| {
        let RunsParams { limit } = params("recipes.runs", p)?;
        to_value(crate::recipes::list(d, limit)?)
    });
    r.add("recipes.resume", |d, _, p| {
        let RunId { id } = params("recipes.resume", p)?;
        to_value(crate::recipes::resume(d, &id)?)
    });
    r.add("recipes.list", |d, _, _| to_value(crate::recipes::list_recipes(d)?));
    r.add("recipes.validate", |d, _, p| {
        let SourceParams { source } = params("recipes.validate", p)?;
        to_value(crate::recipes::validate(d, &source))
    });
    r.add("recipes.save", |d, _, p| {
        let SaveParams { key, source } = params("recipes.save", p)?;
        to_value(crate::recipes::save(d, &key, &source)?)
    });
    r.add("recipes.preview", |d, _, p| to_value(crate::recipes::preview(d, params("recipes.preview", p)?)?));
    r.add("recipes.pick", |d, _, p| {
        let PickParams { id, step } = params("recipes.pick", p)?;
        to_value(crate::recipes::pick(d, &id, &step)?)
    });
    r.add("recipes.cancel", |d, _, p| {
        let RunId { id } = params("recipes.cancel", p)?;
        to_value(crate::recipes::cancel(d, &id)?)
    });
    r.add("transfer.options", |d, _, p| {
        let AppOnly { app } = params("transfer.options", p)?;
        to_value(crate::transfer::options(d, app)?)
    });
    r.add("exchange.clean", |d, _, p| {
        let CleanParams { older_than_days, dry_run } = params("exchange.clean", p)?;
        to_value(crate::transfer::clean(d, older_than_days, dry_run)?)
    });
    r.add("sessions.create", |d, _, p| {
        let SessionParams { title, .. } = params("sessions.create", p)?;
        to_value(crate::sessions::create(d, title.as_deref())?)
    });
    r.add("sessions.list", |d, _, _| to_value(crate::sessions::list(d)?));
    r.add("sessions.get", |d, _, p| {
        let SessionParams { id, .. } = params("sessions.get", p)?;
        to_value(crate::sessions::get(d, &id.ok_or("sessions.get: missing `id`")?)?)
    });
    r.add("sessions.handoff", |d, _, p| {
        let SessionParams { id, .. } = params("sessions.handoff", p)?;
        to_value(crate::sessions::handoff(d, &id.ok_or("sessions.handoff: missing `id`")?)?)
    });
    r.add("sessions.send", |d, _, p| to_value(crate::sessions::send(d, params("sessions.send", p)?)?));
    r.add("sessions.results", |d, _, p| {
        let SessionResultsParams { id, message } = params("sessions.results", p)?;
        to_value(crate::sessions::results(d, &id, message)?)
    });
    r.add("sessions.answer", |d, _, p| {
        let SessionAnswerParams { id, task } = params("sessions.answer", p)?;
        to_value(crate::sessions::answer(d, &id, task.as_deref())?)
    });
    r.add("phases.get", |d, _, p| {
        let PhasesParams { session } = params("phases.get", p)?;
        to_value(crate::phases::get(d, &session)?)
    });
    r.add("phases.decide", |d, _, p| {
        let PhasesDecideParams { session, target, decision, comment } = params("phases.decide", p)?;
        let target = crate::phases::Target::from_value(&target)?;
        to_value(crate::phases::decide(d, &session, target, decision, comment.as_deref())?)
    });
    r.add("phases.start_next", |d, _, p| {
        let PhasesParams { session } = params("phases.start_next", p)?;
        to_value(crate::phases::start_next(d, &session)?)
    });
    r.add("phases.set_auto", |d, _, p| {
        let PhasesAutoParams { session, auto_accept, auto_next } = params("phases.set_auto", p)?;
        to_value(crate::phases::set_auto(d, &session, auto_accept, auto_next)?)
    });
    r.add("phases.cancel", |d, _, p| {
        let PhasesParams { session } = params("phases.cancel", p)?;
        to_value(crate::phases::cancel(d, &session)?)
    });
    r.add("sessions.rename", |d, _, p| {
        let SessionParams { id, title } = params("sessions.rename", p)?;
        to_value(crate::sessions::rename(d, &id.ok_or("sessions.rename: missing `id`")?, &title.ok_or("sessions.rename: missing `title`")?)?)
    });
    r.add("sessions.delete", |d, _, p| {
        let SessionParams { id, .. } = params("sessions.delete", p)?;
        to_value(crate::sessions::delete(d, &id.ok_or("sessions.delete: missing `id`")?)?)
    });
    r.add("sessions.set_mode", |d, _, p| {
        let SessionModeParams { id, mode } = params("sessions.set_mode", p)?;
        to_value(crate::sessions::set_mode(d, &id, mode)?)
    });
    r.add("sessions.set_skills", |d, _, p| {
        let SessionSkillsParams { id, skills } = params("sessions.set_skills", p)?;
        to_value(crate::sessions::set_skills(d, &id, skills)?)
    });
    r.add("sessions.set_narrator", |d, _, p| {
        let SessionNarratorParams { id, narrator } = params("sessions.set_narrator", p)?;
        to_value(crate::sessions::set_narrator(d, &id, narrator)?)
    });
    r.add("skills.list", |d, _, _| to_value(crate::runner::skills_list(d)?));
    r.add("skills.problems", |d, _, _| to_value(crate::runner::skills_problems(d)));
    r.add("skills.discover", |d, _, _| to_value(crate::skills::discover(d)?));
    r.add("skills.import", |d, _, p| {
        let SkillImportParams { id, name } = params("skills.import", p)?;
        to_value(crate::skills::import(d, &id, name.as_deref())?)
    });
    r.add("skills.check", |d, _, p| {
        #[derive(Default, Deserialize)]
        struct Params {
            #[serde(default)]
            only: Vec<String>,
        }
        let Params { only } = if p.is_null() { Params::default() } else { params("skills.check", p)? };
        to_value(crate::skills::check(d, &only)?)
    });
    r.add("skills.preview", |d, _, p| {
        let p: crate::skills::PreviewParams = if p.is_null() { Default::default() } else { params("skills.preview", p)? };
        to_value(crate::skills::preview(d, &p)?)
    });
    r.add("templates.list", |d, _, _| to_value(crate::templates::list(d)));
    r.add("templates.problems", |d, _, _| to_value(crate::templates::problems(d)));
    r.add("templates.get", |d, _, p| {
        let TemplateParams { id } = params("templates.get", p)?;
        to_value(crate::templates::get(d, &id)?)
    });
    r.add("tasks.get", |d, _, p| {
        let TaskParams { id } = params("tasks.get", p)?;
        let id = crate::runner::resolve(d, &id)?;
        let task = d.db.with(|c| craftcrew_core::repo::get_task(c, &id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{id}\""))?;
        to_value(crate::runner::info(d, &task))
    });
    r.add("tasks.list", |d, _, p| {
        let ListParams { state, app, batch, parent, limit } = if p.is_null() { ListParams::default() } else { params("tasks.list", p)? };
        let parent = parent.map(|p| crate::runner::resolve(d, &p)).transpose()?;
        // Every filter and the limit are in the one query: the list reads as many rows as it shows.
        let filter = craftcrew_core::repo::TaskFilter {
            state,
            parent_task_id: parent,
            app,
            batch_prefix: batch,
            limit: Some(limit.unwrap_or(100).min(TASKS_LIST_MAX)),
            ..Default::default()
        };
        let tasks = d.db.with(|c| craftcrew_core::repo::list_tasks(c, &filter)).map_err(|e| e.to_string())?;
        to_value(tasks.iter().map(crate::runner::summary).collect::<Vec<_>>())
    });
    r.add("history.prune", |d, _, p| {
        let request: craftcrew_proto::history::PruneRequest = params("history.prune", p)?;
        to_value(crate::history::prune(d, request)?)
    });
    r.add("tasks.history", |d, _, p| {
        let h: HistoryParams = if p.is_null() { HistoryParams::default() } else { params("tasks.history", p)? };
        let query = craftcrew_core::repo::TaskQuery {
            app: h.app,
            agent: h.agent,
            state: h.state,
            permission: h.permission,
            since: match (h.days, h.from.as_deref()) {
                (Some(days), _) => Some(days_back(days)?),
                (None, Some(day)) => Some(day_start(day, false)?),
                (None, None) => None,
            },
            until: h.to.as_deref().map(|day| day_start(day, true)).transpose()?,
            text: h.query,
            offset: h.offset,
            limit: h.limit,
        };
        let (total, tasks) = d.db.with(|c| craftcrew_core::repo::search_tasks(c, &query)).map_err(|e| e.to_string())?;
        let rows: Vec<craftcrew_proto::ipc::HistoryRow> = tasks
            .iter()
            .map(|t| craftcrew_proto::ipc::HistoryRow {
                summary: crate::runner::summary(t),
                // Only the counts the CLI reported; a money amount is never kept or shown.
                usage: t.usage.as_ref().map(|u| craftcrew_proto::ipc::TaskUsage {
                    input_tokens: u.get("input_tokens").and_then(Value::as_u64),
                    output_tokens: u.get("output_tokens").and_then(Value::as_u64),
                    turns: u.get("turns").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()),
                    cache_read_tokens: u.get("cache_read_tokens").and_then(Value::as_u64),
                    cache_write_tokens: u.get("cache_write_tokens").and_then(Value::as_u64),
                    context_tokens: u.get("context_tokens").and_then(Value::as_u64),
                }),
                when: local_time(t.created_at),
            })
            .collect();
        to_value(craftcrew_proto::ipc::HistoryPage { total, offset: h.offset, tasks: rows })
    });
    r.add("tasks.stats", |d, _, p| {
        let from = p.get("from").and_then(Value::as_str).map(str::to_owned);
        let since = match from {
            Some(day) => day_start(&day, false)?,
            None => today_start()?,
        };
        to_value(d.db.with(|c| craftcrew_core::repo::task_stats(c, since)).map_err(|e| e.to_string())?)
    });
    r.add("tasks.events", |d, _, p| {
        let EventsParams { id, after, limit } = params("tasks.events", p)?;
        let id = crate::runner::resolve(d, &id)?;
        let events = d.db.with(|c| craftcrew_core::repo::list_events(c, &id, after, limit)).map_err(|e| e.to_string())?;
        // An event this version cannot read (written by a newer one) is left out.
        let events: Vec<craftcrew_proto::ipc::TaskEvent> = events
            .into_iter()
            .filter_map(|e| Some(craftcrew_proto::ipc::TaskEvent { id: e.id, ts: e.ts, event: serde_json::from_value(e.payload).ok()? }))
            .collect();
        to_value(events)
    });
    r.add("tasks.cancel", |d, _, p| {
        let TaskParams { id } = params("tasks.cancel", p)?;
        to_value(crate::runner::cancel(d, &crate::runner::resolve(d, &id)?)?)
    });
    r.add("tasks.cancel_all", |d, _, _| to_value(crate::runner::cancel_all(d)?));
    r.add("tasks.resume", |d, _, p| {
        let TaskParams { id } = params("tasks.resume", p)?;
        to_value(crate::runner::resume(d, &crate::runner::resolve(d, &id)?)?)
    });
    r.add("tasks.continue", |d, _, p| {
        let ContinueParams { id, prompt, model, effort } = params("tasks.continue", p)?;
        to_value(crate::runner::continue_task(d, &crate::runner::resolve(d, &id)?, &prompt, model.as_deref(), effort.as_deref())?)
    });
    r.add("approvals.list", |d, _, p| {
        let ApprovalsParams { all, task_id, .. } = if p.is_null() { ApprovalsParams::default() } else { params("approvals.list", p)? };
        to_value(crate::approvals::list(d, all, task_id.as_deref())?)
    });
    r.add("approvals.decide", |d, ctx, p| {
        let ApprovalsParams { id, decision, always_command, .. } = params("approvals.decide", p)?;
        let id = id.ok_or("approvals.decide: missing `id`")?;
        let decision = decision.ok_or("approvals.decide: missing `decision` (approved, denied, always)")?;
        if always_command && decision != craftcrew_proto::ApprovalDecision::Approved {
            return Err("approvals.decide: `always_command` goes with `approved`".into());
        }
        crate::origin::not_a_task_s_own(d, ctx, "decide an approval", "The user decides, in the window or with `craftcrew approve`.")?;
        to_value(crate::approvals::decide(d, id, decision, always_command, ctx)?)
    });
    r.add("apps.always_on", |d, _, p| {
        let AppParams { app, on, .. } = params("apps.always_on", p)?;
        let result = manage::always_on(&manage_config(d)?, app, on).map_err(|e| e.to_string())?;
        if let (true, Some(port)) = (result.port_changed, result.port) {
            remember_port(d, app, port)?;
        }
        set_config(d, &format!("apps.{app}.always_on"), if on { "true" } else { "false" })?;
        log::info!("{app}: always-on {}", if on { "on" } else { "off" });
        to_value(result)
    });
    r.add("tts.status", |d, _, p| {
        let UpdatesParams { refresh } = params("tts.status", p)?;
        to_value(crate::narration::status(d, refresh)?)
    });
    r.add("tts.voices", |d, _, p| {
        let TtsListParams { provider, language, refresh } = params("tts.voices", p)?;
        to_value(crate::narration::voices(d, provider, language.as_deref(), refresh)?)
    });
    r.add("tts.languages", |d, _, p| {
        let TtsListParams { provider, refresh, .. } = params("tts.languages", p)?;
        to_value(crate::narration::languages(d, provider, refresh)?)
    });
    r.add("tts.models", |d, _, p| {
        let UpdatesParams { refresh } = params("tts.models", p)?;
        to_value(crate::narration::models(d, refresh)?)
    });
    // The key is never echoed: not in the answer, the audit or the log.
    r.add("tts.set_key", |d, _, p| {
        let Key { key } = params("tts.set_key", p).map_err(|_| "tts.set_key needs {\"key\": \"…\"}".to_owned())?;
        to_value(crate::narration::set_key(d, &key)?)
    });
    r.add("tts.clear_key", |d, _, _| to_value(crate::narration::clear_key(d)?));
    r.add("tts.say", |d, _, p| {
        let SayParams { request, out, name } = params("tts.say", p)?;
        to_value(crate::narration::say(d, &request, out.as_deref(), name.as_deref())?)
    });
    r.add("tts.preview", |d, _, p| {
        let PreviewParams { provider, voice, language, text } = params("tts.preview", p)?;
        to_value(crate::narration::preview(d, provider, voice, language, text)?)
    });
    r.add("tts.preview_stop", |d, _, _| Ok(json!({"stopped": crate::narration::stop_preview(d)})));
    r.add("media.info", |d, _, p| {
        let craftcrew_proto::media::MediaInfoRequest { path } = params("media.info", p)?;
        to_value(crate::media_info::info(d, &path)?)
    });
    r.add("media.poster", |d, _, p| {
        let craftcrew_proto::media::MediaPosterRequest { path, max_px } = params("media.poster", p)?;
        to_value(crate::media_info::poster(d, &path, max_px)?)
    });
    r.add("media.play", |d, _, p| {
        let craftcrew_proto::playback::MediaPlayRequest { path } = params("media.play", p)?;
        to_value(crate::media_play::play(d, &path)?)
    });
    r.add("media.playing", |d, _, _| to_value(crate::media_play::playing(d)));
    r.add("media.stop", |d, _, _| to_value(crate::media_play::stop(d)));
    r.add("images.batch", |d, _, p| {
        let req: craftcrew_proto::images::ImagesBatchRequest = params("images.batch", p)?;
        to_value(crate::images::start(d, &req)?)
    });
    r.add("shutdown", |d, ctx, p| {
        // Any client of any version may send it without params: then the daemon stops.
        let asked: craftcrew_proto::ipc::ShutdownParams = if p.is_object() { params("shutdown", p)? } else { Default::default() };
        if asked.if_idle {
            let reply = crate::runner::working(d);
            if !reply.stopping {
                log::info!("asked to stop if idle (connection {}): staying, still working: {}", ctx.connection, reply.working());
                return to_value(reply);
            }
        }
        log::info!("stopping on request (connection {})", ctx.connection);
        ctx.stop_after_reply();
        to_value(craftcrew_proto::ipc::ShutdownReply { stopping: true, ..Default::default() })
    });
    r
}

fn restart(d: &Daemon, app: CraftApp, confirmed: bool, force: bool) -> Result<craftcrew_proto::ipc::AppStarted, String> {
    let _busy = d.apps_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // An app CraftCrew started stays its own after a restart; one the user opened stays the user's.
    let ours = crate::started::recorded(d, app);
    let started = manage::restart(&manage_config(d)?, app, confirmed, force).map_err(|e| e.to_string());
    crate::app_calls::forget_status(d, Some(app));
    if let (Ok(s), true) = (&started, ours) {
        crate::started::remember(d, &s.status);
    }
    push_app(d, app);
    let started = started?;
    if started.port_changed {
        remember_port(d, app, started.port)?;
    }
    log::info!("{app}: restarted on port {}", started.port);
    crate::commands::after_start(d, app);
    Ok(started)
}

/// Quit `app` regularly and start it with its channel: the user approved it, or the task runs
/// in Dangerous mode (`Hub::ready`). Never by force: an app that asks about unsaved changes stays
/// open, and this is an error.
pub(crate) fn restart_app(d: &Daemon, app: CraftApp) -> Result<craftcrew_proto::ipc::AppStarted, String> {
    restart(d, app, true, false)
}

/// Start `app` with its control channel (or attach to it), remember a changed port and read its
/// commands.
pub(crate) fn start_app(d: &Daemon, app: CraftApp) -> Result<craftcrew_proto::ipc::AppStarted, String> {
    let _busy = d.apps_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let started = manage::start(&manage_config(d)?, app).map_err(|e| e.to_string());
    crate::app_calls::forget_status(d, Some(app));
    if let Ok(s) = &started
        && !s.attached
    {
        crate::started::remember(d, &s.status);
    }
    push_app(d, app);
    let started = started?;
    if started.port_changed {
        remember_port(d, app, started.port)?;
    }
    log::info!("{app}: {} on port {}", if started.attached { "attached" } else { "started" }, started.port);
    crate::commands::after_start(d, app);
    Ok(started)
}

fn set_config(d: &Daemon, key: &str, value: &str) -> Result<(), String> {
    let _guard = d.config_lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    config::set(&d.paths, key, value).map(|_| ()).map_err(|e| e.to_string())
}

/// A port that had to change is kept in `config.toml`, so it stays unique next time.
fn remember_port(d: &Daemon, app: CraftApp, port: u16) -> Result<(), String> {
    log::info!("{app}: port {port} saved to settings");
    set_config(d, &format!("apps.{app}.control_port"), &port.to_string())
}

/// `app.inspect` params have no `method`.
fn with_method(mut p: Value) -> Value {
    if let Value::Object(map) = &mut p {
        map.entry("method").or_insert_with(|| json!("ui.inspect"));
    }
    p
}

/// Start/stop settings: the scan settings, logs, default automation roots (`~` to read,
/// `~/CraftCrew` to write) and the macOS tools (`CRAFTCREW_OSASCRIPT` / `CRAFTCREW_LAUNCHCTL`
/// replace them in tests).
/// Tell every client how `app` is now (after CraftCrew started, stopped or installed it, or
/// tried to: a failed attempt may still have changed something).
pub(crate) fn push_app(d: &Daemon, app: CraftApp) {
    match manage_config(d) {
        Ok(c) => d.server.push(&Push::App(app_status(d, &c, app))),
        Err(e) => log::warn!("{app}: status was not sent: {e}"),
    }
}

/// `app` as it is now, with `started_by_craftcrew`.
pub(crate) fn app_status(d: &Daemon, cfg: &ManageConfig, app: CraftApp) -> AppStatus {
    let mut status = [craftcrew_craft::status_of(&cfg.scan, app)];
    crate::started::mark(d, &mut status);
    let [status] = status;
    status
}

/// The apps' read root when none is configured: the home folder, or the workspace when it is not
/// inside it (`CRAFTCREW_WORKSPACE` elsewhere). An app reads only below its one read root, and
/// files moved between apps (`exchange/`) must be readable.
fn read_root(home: &std::path::Path, workspace: &std::path::Path) -> std::path::PathBuf {
    if workspace.starts_with(home) { home.to_owned() } else { workspace.to_owned() }
}

pub(crate) fn manage_config(d: &Daemon) -> Result<ManageConfig, String> {
    let config = config::load_config(&d.paths).map_err(|e| e.to_string())?;
    let tool = |env: &str, default: &str| std::env::var_os(env).filter(|v| !v.is_empty()).map_or_else(|| default.into(), Into::into);
    Ok(ManageConfig {
        scan: scan_config(d, &config)?,
        logs_dir: d.paths.dir(Dir::Logs).join("apps"),
        default_read_root: read_root(&user_home().map_err(|e| e.to_string())?, d.paths.workspace()),
        default_write_root: d.paths.workspace().to_owned(),
        osascript: tool("CRAFTCREW_OSASCRIPT", "/usr/bin/osascript"),
        launchctl: tool("CRAFTCREW_LAUNCHCTL", "/bin/launchctl"),
        wmctrl: tool("CRAFTCREW_WMCTRL", "wmctrl"),
        taskkill: tool("CRAFTCREW_TASKKILL", "taskkill"),
        channel_timeout: CHANNEL_TIMEOUT,
        // Tests wait less for an app that keeps asking.
        stop_timeout: std::env::var("CRAFTCREW_STOP_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .map_or(STOP_TIMEOUT, std::time::Duration::from_millis),
    })
}

/// At daemon start: `launchctl setenv` again for every app with `always_on`.
pub fn reapply_always_on(d: &Daemon) {
    let Ok(config) = config::load_config(&d.paths) else { return };
    let apps: Vec<CraftApp> = config.apps.iter().filter(|(_, a)| a.always_on).map(|(app, _)| *app).collect();
    if apps.is_empty() {
        return;
    }
    match manage_config(d) {
        Ok(cfg) => {
            for app in apps {
                match manage::always_on(&cfg, app, true) {
                    Ok(_) => log::info!("{app}: always-on applied again"),
                    Err(e) => log::warn!("{app}: always-on: {e}"),
                }
            }
        }
        Err(e) => log::warn!("always-on: {e}"),
    }
}

/// The scan settings from `config.toml`: `app_dirs` with `~` expanded, `[apps.<app>]`.
fn scan_config(d: &Daemon, config: &Config) -> Result<ScanConfig, String> {
    let home = user_home().map_err(|e| e.to_string())?;
    let expand = |p: &std::path::Path| expand_tilde(p, &home);
    Ok(ScanConfig {
        app_dirs: config.app_dirs.iter().map(|p| expand(p)).collect(),
        apps: config
            .apps
            .iter()
            .map(|(app, a)| {
                let settings = AppSettings {
                    path: a.path.as_deref().map(expand),
                    control_port: a.control_port,
                    token_file: a.token_file.as_deref().map(expand),
                    cli_path: a.cli_path.as_deref().map(expand),
                    automation_read_roots: a.automation_read_roots.iter().map(|p| expand(p)).collect(),
                    automation_write_roots: a.automation_write_roots.iter().map(|p| expand(p)).collect(),
                    source: a.source,
                    repo: a.repo.clone(),
                    git_ref: a.git_ref.clone(),
                };
                (*app, settings)
            })
            .collect(),
        bin_dir: d.paths.dir(Dir::Bin),
        apps_dir: d.paths.dir(Dir::Apps),
        platform: None,
        tokens_dir: d.paths.dir(Dir::Tokens),
        probe_timeout: None,
        reg: None,
    })
}

/// Look at every app (start nothing), remember the installed ones in `apps`, return all of them.
fn apps_list(d: &Daemon) -> Result<Value, String> {
    to_value(scan_apps(d)?)
}

/// [`apps_list`] as data (also for `doctor`).
pub(crate) fn scan_apps(d: &Daemon) -> Result<Vec<AppStatus>, String> {
    let config = config::load_config(&d.paths).map_err(|e| e.to_string())?;
    let mut statuses: Vec<AppStatus> = craftcrew_craft::scan(&scan_config(d, &config)?);
    crate::started::mark(d, &mut statuses);
    let now = now_ms();
    d.db.transaction(|tx| {
        for s in &statuses {
            match (&s.path, s.installed) {
                (Some(path), true) => upsert_app(
                    tx,
                    &AppRecord {
                        name: s.app,
                        path: path.into(),
                        version: s.version.clone(),
                        cli_version: s.cli_version.clone(),
                        control_port: s.control_port,
                        last_seen: now,
                    },
                )?,
                _ => {
                    delete_app(tx, s.app)?;
                }
            }
        }
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    Ok(statuses)
}

fn status(d: &Daemon) -> Result<Value, String> {
    to_value(DaemonStatus {
        pid: std::process::id(),
        version: VERSION.to_owned(),
        protocol: PROTOCOL_VERSION,
        build: crate::build_id(),
        started_at: d.started_at,
        uptime_ms: now_ms() - d.started_at,
        socket: d.paths.socket().display().to_string(),
        home: d.paths.home().display().to_string(),
        workspace: d.paths.workspace().display().to_string(),
        connections: d.server.connections(),
        subscribers: d.server.subscribers(),
        methods: d.methods().to_vec(),
    })
}

fn to_value<T: serde::Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn the_read_root_covers_the_workspace() {
        assert_eq!(read_root(Path::new("/Users/a"), Path::new("/Users/a/CraftCrew")), Path::new("/Users/a"));
        assert_eq!(read_root(Path::new("/Users/a"), Path::new("/var/folders/x/w")), Path::new("/var/folders/x/w"));
        assert_eq!(read_root(Path::new("/Users/a"), Path::new("/Users/ab/w")), Path::new("/Users/ab/w"));
    }
}
