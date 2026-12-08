//! What a video or sound file is (`media.info`) and a picture of it (`media.poster`): what the
//! window needs to show a result as more than a tile with its extension.

use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::ParseError;

named_enum! {
    /// What a media file holds.
    pub enum MediaKind ("media kind") {
        /// Moving pictures, with or without sound.
        Video = "video",
        /// Sound only (a cover picture inside it does not make it a video).
        Audio = "audio",
        /// One still picture.
        Image = "image",
    }
}

/// `media.info`: the file to describe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaInfoRequest {
    /// Absolute; inside the workspace or a folder the user gave as material.
    pub path: PathBuf,
}

/// The answer of `media.info`. What the file does not have, or `ffprobe` did not say, is left out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaInfo {
    pub kind: MediaKind,
    /// The picture as it is shown: a phone video recorded upright has its sides swapped here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<f64>,
    /// Frames a second (the average rate).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    /// As `ffprobe` names it: `h264`, `hevc`, `prores`, `vp9`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    /// `aac`, `mp3`, `pcm_s16le`, `opus`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    /// Channels of the first sound stream (1 mono, 2 stereo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<u32>,
    /// The file's size.
    pub bytes: u64,
}

/// `media.poster`: the file to picture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaPosterRequest {
    /// Absolute; inside the workspace or a folder the user gave as material.
    pub path: PathBuf,
    /// The longer side of the picture, in pixels; default [`POSTER_PX`], from [`POSTER_MIN_PX`]
    /// to [`POSTER_MAX_PX`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_px: Option<u32>,
}

/// The longer side of a poster when the call does not say.
pub const POSTER_PX: u32 = 640;
pub const POSTER_MIN_PX: u32 = 64;
pub const POSTER_MAX_PX: u32 = 2048;

/// The answer of `media.poster`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaPoster {
    /// A PNG in `~/.craftcrew/cache/posters/`: a frame from about a tenth into the video. It
    /// stays until the file changes (another size or time of change gives another picture).
    pub png_path: PathBuf,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn messages_read_and_write() {
        let info = MediaInfo {
            kind: MediaKind::Video,
            width: Some(1080),
            height: Some(1920),
            duration_s: Some(12.5),
            fps: Some(29.97),
            video_codec: Some("h264".into()),
            audio_codec: Some("aac".into()),
            channels: Some(2),
            bytes: 1_234_567,
        };
        let value = serde_json::to_value(&info).unwrap();
        assert_eq!(
            value,
            json!({"kind": "video", "width": 1080, "height": 1920, "duration_s": 12.5, "fps": 29.97, "video_codec": "h264", "audio_codec": "aac", "channels": 2, "bytes": 1_234_567})
        );
        assert_eq!(serde_json::from_value::<MediaInfo>(value).unwrap(), info);
        // A sound file: nothing about a picture.
        let sound: MediaInfo =
            serde_json::from_value(json!({"kind": "audio", "duration_s": 3.0, "audio_codec": "mp3", "channels": 1, "bytes": 9})).unwrap();
        assert_eq!((sound.kind, sound.width, sound.fps, sound.video_codec.as_deref()), (MediaKind::Audio, None, None, None));
        assert_eq!(
            serde_json::to_value(&sound).unwrap(),
            json!({"kind": "audio", "duration_s": 3.0, "audio_codec": "mp3", "channels": 1, "bytes": 9})
        );

        let req: MediaPosterRequest = serde_json::from_value(json!({"path": "/w/a.mp4"})).unwrap();
        assert_eq!(req, MediaPosterRequest { path: "/w/a.mp4".into(), max_px: None });
        assert_eq!(serde_json::to_value(MediaPoster { png_path: "/c/posters/ab.png".into() }).unwrap(), json!({"png_path": "/c/posters/ab.png"}));
        assert!(serde_json::from_value::<MediaInfoRequest>(json!({})).is_err());
        assert!("film".parse::<MediaKind>().is_err());
    }
}
