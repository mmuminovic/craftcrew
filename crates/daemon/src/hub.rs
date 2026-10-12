//! `hub.list`, `hub.call`: the Orkestar MCP hub (`orkestar_core::hub`) for one task, behind
//! `ork mcp --task <id>`. Everything is read anew for every call (task, config, app status).

use std::path::Path;

use orkestar_core::config::{Config, load_config};
use orkestar_core::hub::{Hub, HubBackend, HubTask, INSTRUCTIONS, Official};
use orkestar_core::paths::Dir;
use orkestar_core::permissions::resolve_permission;
use orkestar_core::repo::{NewApproval, Task, get_task, insert_approval, list_approvals};
use orkestar_mcp::ToolResult;
use orkestar_proto::ipc::{AppCommands, AppStatus, ApprovalRequest, Push};
use orkestar_proto::{AgentEvent, CraftApp, PermissionMode, PermissionSource};
use serde_json::{Value, json};

use crate::Daemon;

fn task(d: &Daemon, task_id: &str) -> Result<Task, String> {
    d.db.with(|c| get_task(c, task_id)).map_err(|e| e.to_string())?.ok_or_else(|| format!("nema zadatka „{task_id}“"))
}

fn hub_task(d: &Daemon, task: &Task) -> HubTask {
    let workspace = d.paths.workspace().to_owned();
    let workdir = task.workdir.clone().unwrap_or_else(|| d.paths.dir(Dir::Tasks).join(&task.id));
    HubTask { id: task.id.clone(), apps: task.apps.clone(), workdir, workspace }
}

/// `hub.list`: the tools for the task's apps and the instructions.
pub fn list(d: &Daemon, task_id: &str) -> Result<Value, String> {
    let task = task(d, task_id)?;
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let hub = Hub::new(hub_task(d, &task));
    let mut backend = DaemonHub { d, task, config };
    Ok(json!({"tools": hub.tools(&mut backend), "instructions": INSTRUCTIONS}))
}

/// `hub.call`: one tool call, as an MCP `{content, isError}` result.
pub fn call(d: &Daemon, task_id: &str, name: &str, arguments: &Value) -> Result<Value, String> {
    let task = task(d, task_id)?;
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let hub = Hub::new(hub_task(d, &task));
    let mut backend = DaemonHub { d, task, config };
    Ok(hub.call(&mut backend, name, arguments).to_value())
}

struct DaemonHub<'a> {
    d: &'a Daemon,
    task: Task,
    config: Config,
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
        Ok(orkestar_craft::status_of(&crate::methods::manage_config(self.d)?.scan, app))
    }

    fn start_app(&mut self, app: CraftApp) -> Result<(), String> {
        crate::methods::start_app(self.d, app).map(drop)
    }

    fn call(&mut self, app: CraftApp, method: &str, params: Value, read: bool) -> Result<Value, String> {
        crate::app_calls::channel_call(self.d, app, method, params, read)
    }

    fn commands(&mut self, app: CraftApp, filter: Option<&str>) -> Result<AppCommands, String> {
        crate::commands::commands(self.d, app, None, false, filter)
    }

    fn screenshot(&mut self, app: CraftApp, out: &Path) -> Result<Value, String> {
        crate::app_calls::shoot(self.d, app, out, false)
    }

    fn request_approval(&mut self, app: CraftApp, action: &str, params: &Value, reason: &str) -> Result<i64, String> {
        let task_id = self.task.id.clone();
        let existing = self
            .d
            .db
            .with(|c| list_approvals(c, &task_id))
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|a| a.decision.is_none() && a.app == app && a.action == action && a.params == *params);
        if let Some(a) = existing {
            return Ok(a.id);
        }
        let new = NewApproval { task_id, app, action: action.to_owned(), params: params.clone(), reason: Some(reason.to_owned()) };
        let a = self.d.db.with(|c| insert_approval(c, &new)).map_err(|e| e.to_string())?;
        log::info!("odobrenje #{} za zadatak {}: {} {action}", a.id, a.task_id, app.display_name());
        self.d.server.push(&Push::Approval(ApprovalRequest {
            id: a.id,
            task_id: a.task_id.clone(),
            app,
            action: a.action.clone(),
            params: a.params.clone(),
            reason: a.reason.clone(),
            created_at: a.created_at,
        }));
        Ok(a.id)
    }

    fn event(&mut self, event: AgentEvent) {
        crate::app_calls::record_event(self.d, &self.task.id, event);
    }

    fn official_tools(&mut self, app: CraftApp) -> Official {
        crate::official::tools(self.d, app)
    }

    fn official_call(&mut self, app: CraftApp, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
        crate::official::call(self.d, app, tool, arguments)
    }
}
