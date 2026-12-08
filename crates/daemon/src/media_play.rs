//! `media.play`, `media.playing` and `media.stop`: hear a sound file a session made, from the
//! window's play and stop. It plays as a voice preview does (`afplay`, in the narrator's one
//! player slot), so one sound is heard at a time: a new one stops the one before, and
//! `tts.preview_stop` stops it too. Only files `media.info` may read are played.

use std::path::Path;

use craftcrew_proto::playback::{MediaPlaying, MediaStopped};

use crate::Daemon;

/// `media.play`.
pub(crate) fn play(d: &Daemon, path: &Path) -> Result<MediaPlaying, String> {
    let file = crate::media_info::allowed_file(d, path)?;
    if cfg!(not(target_os = "macos")) && std::env::var_os("CRAFTCREW_AFPLAY").is_none() {
        return Err("sound files play with macOS's afplay: not supported on this platform yet; open the file with the system's player".into());
    }
    crate::narration::play(d, &file)?;
    Ok(MediaPlaying { playing: true, path: Some(file) })
}

/// `media.playing`.
pub(crate) fn playing(d: &Daemon) -> MediaPlaying {
    MediaPlaying { playing: crate::narration::preview_playing(d), path: None }
}

/// `media.stop`.
pub(crate) fn stop(d: &Daemon) -> MediaStopped {
    MediaStopped { stopped: crate::narration::stop_preview(d) }
}
