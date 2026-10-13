//! `craftcrew mcp --task <id>`: the CraftCrew MCP hub on stdio. A thin bridge: `tools/list` and
//! `tools/call` go to the daemon (`hub.list`, `hub.call`), which holds the apps, the policy and
//! the task. stdout is the protocol stream; nothing else is written there.

use craftcrew_ipc::Client;
use craftcrew_mcp::{Server, ToolResult, Tools};
use serde_json::{Value, json};

struct Bridge {
    client: Client,
    task_id: String,
    instructions: String,
}

impl Bridge {
    fn request(&self, method: &str, params: Value) -> Result<Value, String> {
        self.client.request(method, params).map_err(|e| e.to_string())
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
        let reply = self.request("hub.list", json!({"task_id": self.task_id}))?;
        Ok(reply.get("tools").and_then(Value::as_array).cloned().unwrap_or_default())
    }

    fn call(&mut self, name: &str, arguments: &Value) -> Result<ToolResult, String> {
        let reply = self.request("hub.call", json!({"task_id": self.task_id, "name": name, "arguments": arguments}))?;
        Ok(ToolResult::from_value(&reply))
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
