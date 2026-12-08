//! `craftcrew mcp --task <id>`: the CraftCrew MCP hub on stdio. A thin bridge: `tools/list` and
//! `tools/call` go to the daemon (`hub.list`, `hub.call`), which holds the apps, the policy and
//! the task. stdout is the protocol stream; nothing else is written there.

use craftcrew_ipc::{Client, IpcError};
use craftcrew_mcp::{Server, ToolResult, Tools};
use serde_json::{Value, json};

struct Bridge {
    client: Client,
    task_id: String,
    instructions: String,
}

impl Bridge {
    /// What the agent reads when the daemon is gone. The bridge does not connect again, unlike
    /// `craftcrew mcp`: its task ended with the daemon (interrupted), and an agent left over from
    /// it must not go on working in the apps through a new daemon under a task the user sees as
    /// failed.
    fn gone(&self) -> String {
        format!(
            "the CraftCrew daemon stopped, and task {} ended with it (interrupted). The apps cannot be reached from this task any more: \
             stop working and say so. The user can go on with `craftcrew resume {}`.",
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

    fn list(&mut self) -> Result<Vec<Value>, String> {
        let reply = self.client.request("hub.list", json!({"task_id": self.task_id})).map_err(|e| match e {
            IpcError::Closed | IpcError::Io(_) => self.gone(),
            e => e.to_string(),
        })?;
        Ok(reply.get("tools").and_then(Value::as_array).cloned().unwrap_or_default())
    }

    fn call(&mut self, name: &str, arguments: &Value) -> Result<ToolResult, String> {
        match self.client.request("hub.call", json!({"task_id": self.task_id, "name": name, "arguments": arguments})) {
            Ok(reply) => Ok(ToolResult::from_value(&reply)),
            // A tool result the model reads, not a protocol error its client may hide.
            Err(IpcError::Closed | IpcError::Io(_)) => Ok(ToolResult::error(self.gone())),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Serve the task's agent until stdin closes. An unknown task is an error before serving.
pub fn serve(client: Client, task_id: &str) -> Result<(), String> {
    let first = client.request("hub.list", json!({"task_id": task_id})).map_err(|e| e.to_string())?;
    let instructions = first.get("instructions").and_then(Value::as_str).unwrap_or_default().to_owned();
    let mut server = Server::new(Bridge { client, task_id: task_id.to_owned(), instructions });
    let stdin = std::io::stdin().lock();
    let stdout = std::io::stdout().lock();
    server.serve(stdin, stdout).map_err(|e| format!("mcp: {e}"))
}
