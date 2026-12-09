//! `hub.list`, `hub.call`: the CraftCrew MCP hub (`craftcrew_core::hub`) for one task, behind
//! `craftcrew mcp --task <id>`. Everything is read anew for every call (task, config, app status).

use std::path::{Path, PathBuf};

use craftcrew_core::config::{Config, load_config};
use craftcrew_core::fetch::{FetchArgs, Fetched};
use craftcrew_core::hub::{ApprovalAsk, Hub, HubBackend, HubLimits, HubTask, INSTRUCTIONS, NarrateArgs, Official, Reduced, ShotView};
use craftcrew_core::paths::Dir;
use craftcrew_core::permissions::resolve_permission;
use craftcrew_core::repo::{Task, get_task};
use craftcrew_mcp::ToolResult;
use craftcrew_proto::ipc::{AppCommands, AppStatus, Said};
use craftcrew_proto::{AgentEvent, ApprovalDecision, CraftApp, Narrator, PermissionMode, PermissionSource, TtsProvider, TtsVoice};
use serde_json::{Value, json};

use crate::Daemon;

fn task(d: &Daemon, task_id: &str) -> Result<Task, String> {
    d.db.with(|c| get_task(c, task_id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("no task \"{task_id}\""))
}

fn hub_task(d: &Daemon, task: &Task) -> HubTask {
    let workspace = d.paths.workspace().to_owned();
    let workdir = task.workdir.clone().unwrap_or_else(|| d.paths.dir(Dir::Tasks).join(&task.id));
    let exchange = craftcrew_core::runner::exchange_dir(task, &workspace);
    // A message of a session sorts its files into the session's folders.
    let (results, results_by_app, assets) = match crate::sessions::message_of(d, task) {
        Some((folder, n)) => {
            let by_app: Vec<(CraftApp, PathBuf)> = task.apps.iter().map(|a| (*a, craftcrew_core::layout::app_results_dir(&folder, n, *a))).collect();
            // One app: its version folder; several: the session's, each app's in `results_by_app`.
            let results = match by_app.as_slice() {
                [(_, dir)] => dir.clone(),
                _ => folder.clone(),
            };
            (results, by_app, folder.join(craftcrew_core::layout::ASSETS))
        }
        None => (workdir.clone(), Vec::new(), workdir.clone()),
    };
    // A message of a session (a crew's step too) speaks with the session's narrator.
    let narrator = crate::narration::task_narrator(d, task);
    // A task in no app that does not only plan makes material with FFmpeg and the image tool.
    let plans = matches!(task.crew_role.as_deref(), Some(crate::crew::COORDINATOR | crate::crew::MERGE))
        || task.lane.as_deref() == Some(crate::sessions::LANE_PLAN)
        || matches!(task.intent.as_deref(), Some(crate::sessions::INTENT_TALK | crate::sessions::INTENT_REVIEW));
    let media = task.apps.is_empty() && !plans;
    HubTask { id: task.id.clone(), apps: task.apps.clone(), workdir, workspace, exchange, results, results_by_app, assets, narrator, media }
}

fn hub_for(d: &Daemon, task: &Task, config: &Config) -> Hub {
    Hub::new(hub_task(d, task))
        .with_max_narration_chars(usize::try_from(config.narration.max_chars).unwrap_or(usize::MAX))
        .with_limits(config.hub.limits())
        // A new file in CraftCrew's own folder (settings, skills, tokens) is asked about.
        .with_guarded(d.paths.home())
}

/// The hub and its backend for the task `task_id` (for a transfer task, too).
pub(crate) fn for_task<'a>(d: &'a Daemon, task_id: &str) -> Result<(Hub, DaemonHub<'a>), String> {
    let task = task(d, task_id)?;
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let hub = hub_for(d, &task, &config);
    let narrator = hub.task().narrator.clone();
    Ok((hub, DaemonHub { d, task, config, narrator }))
}

/// `hub.list`: the tools for the task's apps and the instructions.
pub fn list(d: &Daemon, task_id: &str) -> Result<Value, String> {
    let task = task(d, task_id)?;
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let hub = hub_for(d, &task, &config);
    let narrator = hub.task().narrator.clone();
    let mut backend = DaemonHub { d, task, config, narrator };
    Ok(json!({"tools": hub.tools(&mut backend), "instructions": INSTRUCTIONS}))
}

/// `hub.call`: one tool call, as an MCP `{content, isError}` result.
pub fn call(d: &Daemon, task_id: &str, name: &str, arguments: &Value) -> Result<Value, String> {
    let task = task(d, task_id)?;
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let hub = hub_for(d, &task, &config);
    let narrator = hub.task().narrator.clone();
    let mut backend = DaemonHub { d, task, config, narrator };
    Ok(hub.call(&mut backend, name, arguments).to_value())
}

pub(crate) struct DaemonHub<'a> {
    d: &'a Daemon,
    task: Task,
    config: Config,
    /// The task's narrator (`HubTask::narrator`).
    narrator: Option<Narrator>,
}

impl HubBackend for DaemonHub<'_> {
    /// The task's own choice (explicit, recipe step) holds for every app; otherwise each app has
    /// its own default.
    fn mode(&self, app: CraftApp) -> PermissionMode {
        let source = self.task.permission_source.as_deref().and_then(|s| s.parse::<PermissionSource>().ok());
        match source {
            Some(PermissionSource::Explicit | PermissionSource::RecipeStep) => self.task.permission,
            _ => resolve_permission(None, None, &[app], &self.config).0,
        }
    }

    fn app_status(&mut self, app: CraftApp) -> Result<AppStatus, String> {
        crate::app_calls::status(self.d, app)
    }

    fn start_app(&mut self, app: CraftApp) -> Result<(), String> {
        crate::methods::start_app(self.d, app)?;
        // Now that it runs, its official tools are read and stored for its version: the next
        // task's agent is offered them from the start without the app being started for that.
        if let Official::Unavailable(why) = crate::official::known_tools(self.d, app) {
            log::info!("{}: official MCP: {why}", app.display_name());
        }
        Ok(())
    }

    fn call(&mut self, app: CraftApp, method: &str, params: Value, read: bool) -> Result<Value, String> {
        if self.headless_app(app) {
            return self.headless_call(app, method, &params);
        }
        crate::app_calls::task_call(self.d, &self.task.id, app, method, params, read)
    }

    fn wait(&mut self, app: CraftApp, job: Option<&Value>, path: Option<&Path>, limit: Option<std::time::Duration>) -> Result<Value, String> {
        match (self.headless_app(app), path) {
            (false, _) => crate::app_calls::task_wait(self.d, &self.task.id, app, job, path, limit),
            (true, Some(path)) if job.is_none() => crate::app_calls::file_wait(self.d, &self.task.id, app, path, limit),
            (true, _) => {
                Err(format!("{} works without its window here and has no jobs to ask about; pass `path`, the file to wait for", app.display_name()))
            }
        }
    }

    fn commands(&mut self, app: CraftApp, filter: Option<&str>) -> Result<AppCommands, String> {
        crate::commands::commands(self.d, app, None, false, filter)
    }

    fn screenshot(&mut self, app: CraftApp, out: &Path) -> Result<Value, String> {
        if self.headless_app(app) {
            return self.headless_shot(app, out);
        }
        crate::app_calls::shoot(self.d, app, out, false)
    }

    fn reduce_png(&mut self, full: &Path, view: &ShotView, limits: &HubLimits) -> Result<Reduced, String> {
        let png = std::fs::read(full).map_err(|e| format!("{}: {e}", full.display()))?;
        crate::shrink::reduce(&png, view, limits)
    }

    fn ask_approval(&mut self, ask: &ApprovalAsk) -> Result<(i64, ApprovalDecision), String> {
        crate::approvals::ask(self.d, &self.task.id, ask)
    }

    fn restart_app(&mut self, app: CraftApp) -> Result<(), String> {
        crate::methods::restart_app(self.d, app).map(drop)
    }

    fn ask_before_restart_in_dangerous(&self) -> bool {
        self.config.ask_before_restart_in_dangerous
    }

    fn event(&mut self, event: AgentEvent) {
        crate::app_calls::record_event(self.d, &self.task.id, event);
    }

    fn official_tools(&mut self, app: CraftApp) -> Official {
        if self.headless_app(app) {
            return match self.session_tools(app) {
                Ok(tools) => Official::Tools(tools),
                Err(e) => Official::Unavailable(e),
            };
        }
        // Listing the tools starts no app: an app not running yet starts when it is first used.
        crate::official::known_tools(self.d, app)
    }

    fn official_call(&mut self, app: CraftApp, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
        if self.headless_app(app) {
            let root = self.root()?;
            return crate::official::headless_call(self.d, &self.task.id, app, &root, tool, arguments);
        }
        crate::official::call(self.d, &self.task.id, app, tool, arguments)
    }

    fn headless(&self) -> bool {
        self.task.headless
    }

    fn narrate(&mut self, req: &NarrateArgs, out_dir: &Path) -> Result<Said, String> {
        crate::narration::narrate_for_task(self.d, &self.task.id, self.narrator.as_ref(), req, out_dir)
    }

    fn narration_voices(&mut self, provider: Option<TtsProvider>, language: Option<&str>) -> Result<Vec<TtsVoice>, String> {
        let provider = provider.or_else(|| self.narrator.as_ref().map(|n| n.provider));
        crate::narration::voices(self.d, provider, language, false)
    }

    fn transcribe(
        &mut self,
        req: &craftcrew_core::transcript::TranscribeArgs,
        out_dir: &Path,
    ) -> Result<craftcrew_proto::transcript::Transcribed, String> {
        crate::transcribe::for_task(self.d, &self.task.id, req, out_dir)
    }

    fn fetch_file(&mut self, req: &FetchArgs, out_dir: &Path) -> Result<Fetched, String> {
        crate::fetch::for_task(self.d, &self.task.id, req, out_dir)
    }

    fn render_html(&mut self, req: &craftcrew_core::render::RenderArgs, out_dir: &Path) -> Result<craftcrew_core::render::Rendered, String> {
        crate::render::for_task(self.d, &self.task.id, req, out_dir)
    }

    fn image_budget(&mut self) -> craftcrew_core::generate::ImageBudget {
        crate::generate::budget(self.d, &self.task, &self.config)
    }

    fn generate_image(
        &mut self,
        req: &craftcrew_core::generate::GenerateArgs,
        out_dir: &Path,
    ) -> Result<craftcrew_core::generate::Generated, String> {
        crate::generate::for_task(self.d, &self.task, req, out_dir)
    }

    /// What the agent itself may read of the user's files: each material folder, and the folder
    /// of each material file (a headless task: their copies in its folder).
    fn material_folders(&self) -> Vec<PathBuf> {
        craftcrew_core::runner::material_dirs(&craftcrew_core::runner::material_folders(&self.task, self.d.paths.workspace()))
    }

    /// The task's own choice, otherwise the settings' default.
    fn task_mode(&self) -> PermissionMode {
        let source = self.task.permission_source.as_deref().and_then(|s| s.parse::<PermissionSource>().ok());
        match source {
            Some(PermissionSource::Explicit | PermissionSource::RecipeStep) => self.task.permission,
            _ => resolve_permission(None, None, &[], &self.config).0,
        }
    }

    fn media_tools(&mut self, server: &craftcrew_core::media::Server<'_>) -> Result<Vec<Value>, String> {
        crate::media::tools(self.d, &self.task.id, server)
    }

    fn media_examples(&mut self, tool: &str) -> Option<Value> {
        crate::media::examples(self.d, &self.task.id, tool)
    }

    fn media_call(&mut self, server: &craftcrew_core::media::Server<'_>, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
        crate::media::call(self.d, &self.task.id, server, tool, arguments)
    }

    fn media_start(&mut self, server: &craftcrew_core::media::Server<'_>, job: &craftcrew_core::media::Job) -> Result<String, String> {
        crate::media::start(self.d, &self.task.id, server, job)
    }

    fn media_job(&mut self, id: &str, wait: std::time::Duration) -> Result<craftcrew_core::media::JobReport, String> {
        crate::media::job(self.d, &self.task.id, id, wait)
    }

    fn images_batch(
        &mut self,
        batch: &craftcrew_proto::images::ImagesBatch,
        base: &std::path::Path,
        roots: Option<&[PathBuf]>,
        results: &std::path::Path,
    ) -> Result<craftcrew_proto::images::ImagesBatchDone, String> {
        let plan = crate::images::plan(self.d, batch, base, roots)?;
        crate::images::run(self.d, &plan, &self.task.id, results)
    }

    fn audit(&mut self, action: &str, details: &Value) {
        if let Err(e) = self.d.db.with(|c| craftcrew_core::repo::insert_audit(c, action, Some(&self.task.id), details)) {
            log::warn!("task {}: the audit record of {action} was not written: {e}", self.task.id);
        }
    }
}

/// Official tools that run a command by id, inspect the document, take a picture.
const RUN_TOOLS: &[&str] = &["command_run", "run_command", "command", "exec", "anicraft_run"];
const INSPECT_TOOLS: &[&str] = &["doc_inspect", "inspect_document", "session_list", "project_inspect", "sequence_inspect", "anicraft_document"];
const LIST_TOOLS: &[&str] = &["command_list", "list_commands", "anicraft_commands"];
const SHOT_TOOLS: &[&str] = &["screenshot", "render_preview", "doc_render_preview", "render_frame", "anicraft_render"];

/// The text of a result, as JSON when it is.
fn result_value(r: &ToolResult) -> Value {
    let text: String = r.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n");
    serde_json::from_str(&text).unwrap_or(Value::String(text))
}

impl DaemonHub<'_> {
    /// The task folder: a headless session sees only it.
    fn root(&self) -> Result<std::path::PathBuf, String> {
        let dir = craftcrew_core::runner::task_dir(&self.task, self.d.paths.workspace());
        std::fs::create_dir_all(dir.join("screenshots")).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(dir)
    }

    fn session_tools(&self, app: CraftApp) -> Result<Vec<Value>, String> {
        let root = self.root()?;
        crate::official::headless_tools(self.d, &self.task.id, app, &root)
    }

    /// The first of `names` the session offers, with its definition.
    fn tool(&self, app: CraftApp, names: &[&str]) -> Result<Value, String> {
        let tools = self.session_tools(app)?;
        names
            .iter()
            .find_map(|n| tools.iter().find(|t| t.get("name").and_then(Value::as_str) == Some(n)).cloned())
            .ok_or_else(|| format!("{}-cli (headless) has no tool for this ({})", app, names.join(", ")))
    }

    fn run_tool(&self, app: CraftApp, tool: &Value, arguments: &Value) -> Result<ToolResult, String> {
        let root = self.root()?;
        let name = tool.get("name").and_then(Value::as_str).unwrap_or_default();
        crate::official::headless_call(self.d, &self.task.id, app, &root, name, arguments)
    }

    /// A control-channel request, done by the session's own tools: a command, the document, the
    /// command list. Anything of the window (`ui.*`, `app.*`) has no session equivalent.
    fn headless_call(&self, app: CraftApp, method: &str, params: &Value) -> Result<Value, String> {
        let (names, arguments) = match method {
            "engine.execute" | "ui.menu.invoke" => {
                let tool = self.tool(app, RUN_TOOLS)?;
                let props = tool.pointer("/inputSchema/properties").cloned().unwrap_or_default();
                let key = ["id", "command", "command_id"].into_iter().find(|k| props.get(*k).is_some()).unwrap_or("id");
                let mut args = json!({"params": params.get("params").cloned().unwrap_or_else(|| json!({}))});
                args[key] = params.get("command").cloned().unwrap_or(Value::Null);
                (RUN_TOOLS, args)
            }
            "ui.inspect" | "document.inspect" => (INSPECT_TOOLS, json!({})),
            "engine.commands" => (LIST_TOOLS, json!({"filter": params.get("filter").cloned().unwrap_or(json!(""))})),
            other => {
                return Err(format!(
                    "{} runs in a headless session, without a window: `{other}` does not exist here. Use commands (app_execute) and the {app}__… tools",
                    app.display_name()
                ));
            }
        };
        let tool = self.tool(app, names)?;
        let r = self.run_tool(app, &tool, &arguments)?;
        if r.is_error { Err(result_value(&r).as_str().map_or_else(|| result_value(&r).to_string(), str::to_owned)) } else { Ok(result_value(&r)) }
    }

    /// A picture of the session's document into `out`: by its path when the tool takes one,
    /// otherwise from the image it returns.
    fn headless_shot(&self, app: CraftApp, out: &Path) -> Result<Value, String> {
        let tool = self.tool(app, SHOT_TOOLS)?;
        let takes_path = tool.pointer("/inputSchema/properties/path").is_some();
        let arguments = if takes_path { json!({"path": out}) } else { json!({}) };
        let r = self.run_tool(app, &tool, &arguments)?;
        if r.is_error {
            return Err(result_value(&r).to_string());
        }
        let written = std::fs::metadata(out).is_ok_and(|m| m.len() > 0);
        if !written {
            let data =
                r.content.iter().find(|c| c.get("type").and_then(Value::as_str) == Some("image")).and_then(|c| c.get("data")).and_then(Value::as_str);
            let bytes = data.and_then(craftcrew_craft::control::base64_decode).ok_or_else(|| format!("{app}-cli (headless) returned no image"))?;
            std::fs::write(out, bytes).map_err(|e| format!("{}: {e}", out.display()))?;
        }
        let png = std::fs::read(out).map_err(|e| format!("{}: {e}", out.display()))?;
        let (width, height) = craftcrew_craft::control::png_size(&png).ok_or_else(|| format!("{} is not a PNG", out.display()))?;
        Ok(json!({"path": out, "width": width, "height": height, "bytes": png.len()}))
    }
}
