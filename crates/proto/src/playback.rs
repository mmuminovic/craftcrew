//! Hearing a sound file (`media.play`, `media.playing`, `media.stop`): the window's play and
//! stop beside a narration, a track or any other sound a session made. The daemon plays it the
//! way it plays a voice preview (`tts.preview`), and one sound at a time: a new one stops the one
//! before, a preview included.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// `media.play`: the file to hear.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaPlayRequest {
    /// Absolute; inside the workspace or a folder the user gave as material.
    pub path: PathBuf,
}

/// The answer of `media.play` (the file, with links followed) and of `media.playing`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MediaPlaying {
    /// A sound is heard now.
    pub playing: bool,
    /// What `media.play` started; `media.playing` does not say which sound it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
}

/// The answer of `media.stop`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MediaStopped {
    /// A sound was playing and was stopped; `false`: nothing was heard any more.
    pub stopped: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn messages_read_and_write() {
        let req: MediaPlayRequest = serde_json::from_value(json!({"path": "/w/voice.wav"})).unwrap();
        assert_eq!(req, MediaPlayRequest { path: "/w/voice.wav".into() });
        assert!(serde_json::from_value::<MediaPlayRequest>(json!({})).is_err());
        let started = MediaPlaying { playing: true, path: Some("/w/voice.wav".into()) };
        assert_eq!(serde_json::to_value(&started).unwrap(), json!({"playing": true, "path": "/w/voice.wav"}));
        assert_eq!(serde_json::to_value(MediaPlaying::default()).unwrap(), json!({"playing": false}));
        assert_eq!(serde_json::from_value::<MediaPlaying>(json!({"playing": true})).unwrap(), MediaPlaying { playing: true, path: None });
        assert_eq!(serde_json::to_value(MediaStopped { stopped: true }).unwrap(), json!({"stopped": true}));
    }
}
