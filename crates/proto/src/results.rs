//! What a message of a session made, as data (`sessions.results`): one manifest per message,
//! kept by the daemon in the session folder (`.craftcrew/results/<n>.json`) and written when each
//! of the message's tasks ends. The window shows pictures and clips from it, the journal's
//! `**Files:**` line is made of it, and tools that work on files take their paths from it.
//!
//! Every field has a default, so a manifest written by an older or a newer CraftCrew still reads.
//! Sizes and times are the file system's; what is in a file (dimensions, duration) is not read
//! here (`image_info`, `media.info`).

use serde::{Deserialize, Serialize};

use crate::CraftApp;

/// What a file is, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    Image,
    Video,
    Audio,
    /// Text, a page, a table, subtitles, a PDF.
    Document,
    /// An app's own document, which the result is made from (`.psd`, `.vectorcraft`, `.ecproj`).
    Project,
    #[default]
    #[serde(other)]
    Other,
}

impl FileKind {
    /// The kind of the file `path`, by its extension (case ignored); no or an unknown one: `Other`.
    pub fn of(path: &str) -> Self {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        let Some((stem, ext)) = name.rsplit_once('.') else { return Self::Other };
        if stem.is_empty() {
            return Self::Other;
        }
        match ext.to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "avif" | "heic" | "heif" | "tif" | "tiff" | "bmp" | "svg" | "ico" | "exr" | "hdr" | "tga" => {
                Self::Image
            }
            "mp4" | "mov" | "webm" | "mkv" | "m4v" | "avi" | "mpg" | "mpeg" | "mts" | "m2ts" | "wmv" | "flv" | "ogv" | "mxf" => Self::Video,
            "wav" | "mp3" | "m4a" | "aac" | "flac" | "ogg" | "opus" | "aif" | "aiff" | "wma" => Self::Audio,
            "md" | "txt" | "pdf" | "html" | "htm" | "json" | "csv" | "tsv" | "srt" | "vtt" | "ass" | "rtf" | "docx" | "doc" | "odt" | "xlsx"
            | "pptx" | "xml" | "yaml" | "yml" | "toml" => Self::Document,
            "psd" | "psb" | "xcf" | "kra" | "ai" | "afdesign" | "afphoto" | "sketch" | "fig" | "blend" | "aep" | "prproj" | "drp" | "fcpxml"
            | "otio" | "edl" | "kdenlive" | "mlt" => Self::Project,
            // The ArtCraft apps' own documents: `.vectorcraft`, `.photocraft`, `.ecproj`, `.fcproj`, …
            other if other.ends_with("craft") || (other.ends_with("proj") && other.len() > 4) => Self::Project,
            _ => Self::Other,
        }
    }

    /// Whether the window can show it as it is: a picture, a clip, a sound.
    pub const fn is_media(self) -> bool {
        matches!(self, Self::Image | Self::Video | Self::Audio)
    }
}

/// What a file is for, by where it is in the session folder and by what the agent called it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileRole {
    /// What the user asked for: in an app's version folder (`<app>/v<K>/`), or named as a result
    /// by the agent (a phase report's `files`).
    Result,
    /// To look at first: named so by the agent (a phase report's `previews`).
    Preview,
    /// A piece results are built from (`assets/`).
    Asset,
    /// Scripts, drafts, tests (`work/`).
    Work,
    /// Anywhere else (`exchange/`, a session from before the folders).
    #[default]
    #[serde(other)]
    Other,
}

/// One file a message made or changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ResultFile {
    /// Relative to the session folder, with `/` between its parts.
    pub path: String,
    pub kind: FileKind,
    pub bytes: u64,
    /// When it was last changed, unix ms.
    pub mtime: i64,
    /// The app whose folder it is in (`<app>/v<K>/`).
    pub app: Option<CraftApp>,
    /// `K` of that folder.
    pub version: Option<u32>,
    pub role: FileRole,
    /// The agent named it in its report (a phase report's `files` or `previews`).
    pub named: bool,
    /// The task that made or changed it last.
    pub task: Option<String>,
    /// Work in phases: the phase's number in the plan, and which of its runs.
    pub phase: Option<u32>,
    pub run: Option<u32>,
}

/// What one message of a session made (`.craftcrew/results/<n>.json`): the files of all its tasks
/// (one agent's task, or a crew's steps), each once, sorted by path.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ResultsManifest {
    /// The format's version, for readers: 1.
    pub schema: u32,
    pub session: String,
    /// The message's number in the session, from 1.
    pub message: u32,
    /// The message's tasks that ended, oldest first.
    pub tasks: Vec<String>,
    /// When it was last written, unix ms.
    pub updated_at: i64,
    pub files: Vec<ResultFile>,
}

/// `sessions.results {id, message?}`: the manifests of a session's messages, oldest first — of
/// every message that has one, or of the one named (`message`: its number, or the id of one of
/// its tasks). Files gone since (deleted, declined) are left out.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionResults {
    pub session: String,
    pub manifests: Vec<ResultsManifest>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kind_is_the_extension() {
        for (path, kind) in [
            ("filmcraft/v1/cut.mp4", FileKind::Video),
            ("assets/frame-0001.PNG", FileKind::Image),
            ("assets/voice.wav", FileKind::Audio),
            ("work/script.md", FileKind::Document),
            ("work/captions.srt", FileKind::Document),
            ("photocraft/v2/poster.psd", FileKind::Project),
            ("vectorcraft/v1/logo.vectorcraft", FileKind::Project),
            ("effectcraft/v1/promo.ecproj", FileKind::Project),
            ("work/render.py", FileKind::Other),
            ("work/Makefile", FileKind::Other),
            ("work/.hidden", FileKind::Other),
            ("work/proj", FileKind::Other),
        ] {
            assert_eq!(FileKind::of(path), kind, "{path}");
        }
        assert!(FileKind::Video.is_media() && !FileKind::Project.is_media());
    }

    #[test]
    fn a_manifest_of_another_version_still_reads() {
        // Fields left out, a kind and a role from the future, a field nobody knows.
        let text = r#"{"session": "s1", "message": 3, "later": true,
            "files": [{"path": "assets/a.glb", "kind": "model", "role": "reference", "bytes": 7}, {"path": "b.png", "kind": "image"}]}"#;
        let m: ResultsManifest = serde_json::from_str(text).unwrap();
        assert_eq!((m.session.as_str(), m.message, m.tasks.len(), m.schema), ("s1", 3, 0, 0));
        assert_eq!(
            m.files.iter().map(|f| (f.kind, f.role, f.bytes)).collect::<Vec<_>>(),
            [(FileKind::Other, FileRole::Other, 7), (FileKind::Image, FileRole::Other, 0)]
        );
        let file = ResultFile { path: "photocraft/v2/poster.png".into(), kind: FileKind::Image, role: FileRole::Result, ..ResultFile::default() };
        let json = serde_json::to_value(&file).unwrap();
        assert_eq!((json["kind"].as_str(), json["role"].as_str(), json["app"].is_null()), (Some("image"), Some("result"), true));
    }
}
