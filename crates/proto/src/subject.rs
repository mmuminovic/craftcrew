//! What a permission decision or an approval is about: one of the ArtCraft apps, or a tool of
//! the hub that works without an app (`media_run`, `narrate`, `fetch_file`, …).
//!
//! On the wire and in stored events it is one key next to the others: `"app": "vectorcraft"` or
//! `"tool": "media_run"` (`#[serde(flatten)]` where it is used). Answers written before the tool
//! subject existed have `app` and read as they did.

use serde::{Deserialize, Serialize};

use crate::CraftApp;

/// An app, or a hub tool that needs none.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Subject {
    #[serde(rename = "app")]
    App(CraftApp),
    /// The hub tool's name, as the agent calls it.
    #[serde(rename = "tool")]
    Tool(String),
}

/// Hub tools without an app, with their names for people.
const TOOLS: &[(&str, &str)] = &[
    ("media_run", "Media tools"),
    ("media_job", "Media tools"),
    ("narrate", "Narrator"),
    ("fetch_file", "Web references"),
    ("transcribe", "Speech to text"),
    ("images_batch", "Image batch"),
    ("generate_image", "Image generation"),
    ("render_html", "Page renderer"),
    ("captions_merge", "Captions"),
];

impl Subject {
    pub fn tool(name: impl Into<String>) -> Self {
        Self::Tool(name.into())
    }

    /// The app, when the subject is one.
    pub fn app(&self) -> Option<CraftApp> {
        match self {
            Self::App(app) => Some(*app),
            Self::Tool(_) => None,
        }
    }

    /// The hub tool's name, when the subject is one.
    pub fn tool_name(&self) -> Option<&str> {
        match self {
            Self::App(_) => None,
            Self::Tool(tool) => Some(tool),
        }
    }

    /// For people: "VectorCraft", "Media tools"; a tool without a name of its own by its id.
    pub fn label(&self) -> &str {
        match self {
            Self::App(app) => app.display_name(),
            Self::Tool(tool) => TOOLS.iter().find(|(id, _)| id == tool).map_or(tool.as_str(), |(_, label)| label),
        }
    }

    /// The short id: the app's (`vectorcraft`) or the tool's (`media_run`).
    pub fn id(&self) -> &str {
        match self {
            Self::App(app) => app.as_str(),
            Self::Tool(tool) => tool,
        }
    }
}

impl From<CraftApp> for Subject {
    fn from(app: CraftApp) -> Self {
        Self::App(app)
    }
}

impl std::fmt::Display for Subject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.id())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ipc::{ApprovalInfo, ApprovalRequest, Push};
    use crate::{AgentEvent, ApprovalDecision};

    #[test]
    fn one_key_beside_the_others() {
        let app = ApprovalRequest {
            id: 7,
            task_id: "t1".into(),
            subject: CraftApp::VectorCraft.into(),
            action: "file.close".into(),
            params: json!({}),
            reason: None,
            created_at: 5,
        };
        let wire = serde_json::to_value(&app).unwrap_or_default();
        assert_eq!(
            wire,
            json!({"id": 7, "task_id": "t1", "app": "vectorcraft", "action": "file.close", "params": {}, "reason": null, "created_at": 5})
        );
        let tool = ApprovalRequest { subject: Subject::tool("media_run"), action: "cut.overwrite".into(), ..app.clone() };
        let wire = serde_json::to_value(&tool).unwrap_or_default();
        assert_eq!(wire["tool"], "media_run");
        assert!(wire.get("app").is_none(), "{wire}");
        assert_eq!(serde_json::from_value::<ApprovalRequest>(wire).ok(), Some(tool.clone()));
        // Inside a push and an event, which carry a `type` of their own.
        for push in [Push::Approval(app), Push::Approval(tool)] {
            let wire = serde_json::to_value(&push).unwrap_or_default();
            assert_eq!(wire["type"], "approval", "{wire}");
            assert_eq!(serde_json::from_value::<Push>(wire).ok(), Some(push));
        }
        let event = AgentEvent::ApprovalNeeded { request_id: "7".into(), subject: Subject::tool("narrate"), action: "narrate".into() };
        let wire = serde_json::to_value(&event).unwrap_or_default();
        assert_eq!(wire, json!({"type": "approval_needed", "request_id": "7", "tool": "narrate", "action": "narrate"}));
        assert_eq!(serde_json::from_value::<AgentEvent>(wire).ok(), Some(event));
    }

    #[test]
    fn what_was_written_before_the_tool_subject_still_reads() {
        let old = r#"{"id":3,"task_id":"t","app":"photocraft","action":"app.quit","params":{},"reason":"quit","created_at":1,"decision":"approved","decided_at":2}"#;
        let info: ApprovalInfo = serde_json::from_str(old).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((info.subject.app(), info.decision), (Some(CraftApp::PhotoCraft), Some(ApprovalDecision::Approved)));
        let event: AgentEvent = serde_json::from_str(r#"{"type":"approval_needed","request_id":"3","app":"photocraft","action":"app.quit"}"#)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(event, AgentEvent::ApprovalNeeded { request_id: "3".into(), subject: CraftApp::PhotoCraft.into(), action: "app.quit".into() });
        // Neither key: not an approval.
        assert!(serde_json::from_str::<ApprovalRequest>(r#"{"id":3,"task_id":"t","action":"a","params":{},"reason":null,"created_at":1}"#).is_err());
    }

    #[test]
    fn names_for_people() {
        assert_eq!(Subject::from(CraftApp::PhotoCraft).label(), "PhotoCraft");
        assert_eq!((Subject::tool("media_run").label(), Subject::tool("media_run").id()), ("Media tools", "media_run"));
        assert_eq!(Subject::tool("something_new").label(), "something_new");
        assert_eq!(Subject::tool("narrate").to_string(), "narrate");
    }
}
