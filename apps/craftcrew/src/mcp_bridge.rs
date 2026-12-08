//! `craftcrew mcp --task <id>`: the CraftCrew MCP hub on stdio. A thin bridge: `tools/list` and
//! `tools/call` go to the daemon (`hub.list`, `hub.call`), which holds the apps, the policy and
//! the task. stdout is the protocol stream; nothing else is written there.

use std::sync::{Mutex, PoisonError};

use craftcrew_ipc::{Client, IpcError};
use craftcrew_mcp::{Call, CallError, Server, ToolResult, Tools};
use serde_json::{Value, json};

struct Bridge {
    client: Client,
    task_id: String,
    instructions: String,
    /// One call at a time, as the daemon takes them on this connection: a call that waits behind
    /// another must not use up its own time limit while it waits.
    one_at_a_time: Mutex<()>,
}

impl Bridge {
    /// What the agent reads when the daemon is gone. The bridge does not connect again, unlike
    /// `craftcrew mcp`: this run of its task stopped with the daemon, and an agent left over from
    /// it must not go on working in the apps through a new daemon beside the run the daemon
    /// itself starts for the task (a part of a session goes on by itself) or under a task the
    /// user sees as interrupted.
    fn gone(&self) -> String {
        format!(
            "the CraftCrew daemon stopped, and this run of task {} stopped with it. The apps cannot be reached from this process any more: \
             stop working now and say so. The task is not lost: CraftCrew goes on with it when it starts again, or the user does with \
             `craftcrew resume {}`.",
            self.task_id, self.task_id
        )
    }
}

impl Tools for Bridge {
    fn name(&self) -> String {
        "craftcrew".into()
    }

    fn instructions(&self) -> String {
        self.instructions.clone()
    }

    fn list(&self) -> Result<Vec<Value>, String> {
        let reply = self.client.request("hub.list", json!({"task_id": self.task_id})).map_err(|e| match e {
            IpcError::Closed | IpcError::Io(_) => self.gone(),
            e => e.to_string(),
        })?;
        Ok(reply.get("tools").and_then(Value::as_array).cloned().unwrap_or_default())
    }

    /// The daemon does the waiting (for the app, for an approval), so a cancelled request ends
    /// when the daemon answers; the server still answers `ping` and reports progress meanwhile.
    fn call(&self, name: &str, arguments: &Value, call: &Call) -> Result<ToolResult, CallError> {
        let _turn = self.one_at_a_time.lock().unwrap_or_else(PoisonError::into_inner);
        // Cancelled while it waited for its turn: nothing was asked of the app.
        if call.is_cancelled() {
            return Ok(ToolResult::error(format!("{name} was cancelled before it started")));
        }
        call.progress(format!("{name}: waiting for the app"));
        match self.client.request("hub.call", json!({"task_id": self.task_id, "name": name, "arguments": arguments})) {
            Ok(reply) => Ok(ToolResult::from_value(&reply)),
            // A tool result the model reads, not a protocol error its client may hide.
            Err(IpcError::Closed | IpcError::Io(_)) => Ok(ToolResult::error(self.gone())),
            Err(IpcError::Remote(message)) if message.starts_with("unknown tool `") => Err(CallError::UnknownTool(message)),
            Err(e) => Err(CallError::Failed(e.to_string())),
        }
    }
}

/// Serve the task's agent until stdin closes. An unknown task is an error before serving.
pub fn serve(client: Client, task_id: &str) -> Result<(), String> {
    let first = client.request("hub.list", json!({"task_id": task_id})).map_err(|e| e.to_string())?;
    let instructions = first.get("instructions").and_then(Value::as_str).unwrap_or_default().to_owned();
    let server = Server::new(Bridge { client, task_id: task_id.to_owned(), instructions, one_at_a_time: Mutex::new(()) });
    let stdin = std::io::stdin().lock();
    // Not locked: the answers are written by the threads the calls run on.
    let stdout = std::io::stdout();
    server.serve(stdin, stdout).map_err(|e| format!("mcp: {e}"))
}
