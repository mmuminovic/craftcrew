//! A session's hand-off: the clips (or stills, or sounds) the user makes in a tool of their own
//! from the prompts CraftCrew wrote, and brings back (`sessions.get`, `sessions.handoff`;
//! docs/ARCHITECTURE.md › AI generation). No agent CLI makes a video on a subscription, so this
//! is how a generated video gets into a session.

use serde::{Deserialize, Serialize};

/// Where a hand-off stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandoffState {
    /// Clips are still missing and nothing new has come in.
    #[default]
    Waiting,
    /// Files came in that the session's last message has not seen: "Continue with these takes".
    NewTakes,
    /// Every clip asked for is there and the session has seen them.
    Complete,
}

/// One clip the user is asked to make: a section of `handoff.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffClip {
    /// The name its takes start with (`clip01` → `clip01.mp4`, `clip01_takeB.mov`).
    pub id: String,
    /// The rest of the section's heading.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// The prompt, exactly as it is to be pasted into the tool ("Copy prompt").
    pub prompt: String,
    /// The section's other lines: the tool, the model, the settings, the start frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Its takes in the inbox, as paths relative to it.
    #[serde(default)]
    pub takes: Vec<String>,
}

/// `sessions.handoff` and `SessionInfo.handoff`: what the user was asked to bring and what is there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionHandoff {
    /// The session's `handoff.md`; `None`: there are takes, but no hand-off that lists clips.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The inbox, `<session>/assets/takes/` ("Reveal folder").
    pub inbox: String,
    /// The clips asked for, in the hand-off's order.
    #[serde(default)]
    pub clips: Vec<HandoffClip>,
    /// Files in the inbox that are no clip's take.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_takes: Vec<String>,
    /// How many clips were asked for (0: the hand-off lists none).
    pub expected: u32,
    /// How many of them have a take; with none asked for, how many files are in the inbox.
    pub received: u32,
    /// The files the session's last message has not seen, as paths relative to the inbox.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_takes: Vec<String>,
    pub state: HandoffState,
    /// The state for people: "Waiting for your clips (0 of 6)".
    pub status: String,
    /// The message "Continue with these takes" sends (`sessions.send`); `None`: nothing new, or
    /// the session's last message still works.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continue_message: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wire_names() {
        let h = SessionHandoff {
            file: None,
            inbox: "/s/assets/takes".into(),
            clips: vec![HandoffClip { id: "clip01".into(), title: String::new(), prompt: "A slow push in.".into(), notes: None, takes: vec![] }],
            other_takes: vec![],
            expected: 1,
            received: 0,
            new_takes: vec![],
            state: HandoffState::Waiting,
            status: "Waiting for your clips (0 of 1)".into(),
            continue_message: None,
        };
        let v = serde_json::to_value(&h).unwrap_or_default();
        assert_eq!(v["state"], "waiting");
        assert_eq!(v["clips"][0], serde_json::json!({"id": "clip01", "prompt": "A slow push in.", "takes": []}));
        assert!(v.get("file").is_none() && v.get("continue_message").is_none() && v.get("new_takes").is_none());
        assert_eq!(serde_json::to_value(HandoffState::NewTakes).unwrap_or_default(), "new_takes");
        assert_eq!(serde_json::from_value::<SessionHandoff>(v).ok(), Some(h));
    }
}
