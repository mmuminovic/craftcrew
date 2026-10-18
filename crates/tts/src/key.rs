//! The ElevenLabs API key: `~/.craftcrew/tokens/elevenlabs` (0600, in the 0700 `tokens/` folder).
//!
//! Only the daemon reads it, to call ElevenLabs itself; it never goes into an agent's environment,
//! instructions or tool results, and it is never logged. People see it [`masked`].

use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{ErrorKind, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use crate::TtsError;

/// The key file's name in the tokens folder.
pub const KEY_FILE: &str = "elevenlabs";

/// `<tokens_dir>/elevenlabs`.
pub fn key_file(tokens_dir: &Path) -> PathBuf {
    tokens_dir.join(KEY_FILE)
}

/// The stored key, trimmed; `None` when there is none (or the file is empty).
pub fn read_key(tokens_dir: &Path) -> Result<Option<String>, TtsError> {
    let path = key_file(tokens_dir);
    match fs::read_to_string(&path) {
        Ok(text) => {
            let key = text.trim();
            Ok((!key.is_empty()).then(|| key.to_owned()))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(TtsError::Io(format!("cannot read {}: {e}", path.display()))),
    }
}

/// Store `key` (trimmed) in place of the old one, readable only by the user (0600).
pub fn write_key(tokens_dir: &Path, key: &str) -> Result<(), TtsError> {
    let key = key.trim();
    if key.is_empty() {
        return Err(TtsError::EmptyKey);
    }
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(tokens_dir)
        .map_err(|e| TtsError::Io(format!("cannot create {}: {e}", tokens_dir.display())))?;
    let path = key_file(tokens_dir);
    let tmp = tokens_dir.join(format!(".{KEY_FILE}.tmp"));
    let err = |e: std::io::Error| TtsError::Io(format!("cannot write {}: {e}", path.display()));
    let written = (|| {
        let mut file = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
        // `mode` applies only to a new file; one left over from an earlier attempt is reset too.
        file.set_permissions(Permissions::from_mode(0o600))?;
        file.write_all(key.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        fs::rename(&tmp, &path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written.map_err(err)
}

/// Remove the stored key; `true` when there was one.
pub fn delete_key(tokens_dir: &Path) -> Result<bool, TtsError> {
    let path = key_file(tokens_dir);
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(TtsError::Io(format!("cannot remove {}: {e}", path.display()))),
    }
}

/// The key for people: its `sk_` prefix and last 4 characters (`sk_…a1b2`).
pub fn masked(key: &str) -> String {
    let key = key.trim();
    let chars: Vec<char> = key.chars().collect();
    let prefix = if key.starts_with("sk_") && chars.len() > 3 + 4 { "sk_" } else { "" };
    match chars.len().checked_sub(4) {
        Some(from) if from > 0 => {
            let tail: String = chars.get(from..).unwrap_or_default().iter().collect();
            format!("{prefix}…{tail}")
        }
        _ => "…".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn write_read_delete() {
        let tmp = tempfile::tempdir().unwrap();
        let tokens = tmp.path().join("tokens");
        assert_eq!(read_key(&tokens).unwrap(), None);
        assert!(!delete_key(&tokens).unwrap());

        write_key(&tokens, "  sk_0123456789abcdefa1b2\n").unwrap();
        let file = key_file(&tokens);
        assert_eq!(file, tokens.join("elevenlabs"));
        assert_eq!(mode(&file), 0o600);
        assert_eq!(mode(&tokens), 0o700);
        assert_eq!(fs::read_to_string(&file).unwrap(), "sk_0123456789abcdefa1b2\n");
        assert_eq!(read_key(&tokens).unwrap().as_deref(), Some("sk_0123456789abcdefa1b2"));

        write_key(&tokens, "sk_second").unwrap();
        assert_eq!(read_key(&tokens).unwrap().as_deref(), Some("sk_second"));
        assert_eq!(mode(&file), 0o600);
        assert_eq!(fs::read_dir(&tokens).unwrap().count(), 1, "no temporary file is left");

        assert!(delete_key(&tokens).unwrap());
        assert_eq!(read_key(&tokens).unwrap(), None);
        assert!(!file.exists());
    }

    #[test]
    fn an_open_file_is_tightened_when_replaced() {
        let tmp = tempfile::tempdir().unwrap();
        let file = key_file(tmp.path());
        fs::write(&file, "old").unwrap();
        fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();
        let leftover = tmp.path().join(".elevenlabs.tmp");
        fs::write(&leftover, "junk").unwrap();
        fs::set_permissions(&leftover, Permissions::from_mode(0o644)).unwrap();
        write_key(tmp.path(), "sk_new_key_1234").unwrap();
        assert_eq!(mode(&file), 0o600);
        assert_eq!(read_key(tmp.path()).unwrap().as_deref(), Some("sk_new_key_1234"));
    }

    #[test]
    fn an_empty_key_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(write_key(tmp.path(), "   \n"), Err(TtsError::EmptyKey));
        assert!(!key_file(tmp.path()).exists());
        fs::write(key_file(tmp.path()), "\n").unwrap();
        assert_eq!(read_key(tmp.path()).unwrap(), None, "an empty file is no key");
    }

    #[test]
    fn masked_shows_only_the_last_four() {
        assert_eq!(masked("sk_0123456789abcdefa1b2"), "sk_…a1b2");
        assert_eq!(masked("  0123456789abcdefa1b2 "), "…a1b2");
        assert_eq!(masked("sk_abcd"), "…abcd");
        assert_eq!(masked("abcd"), "…");
        assert_eq!(masked(""), "…");
        assert_eq!(masked("ключ-šđčćž"), "…đčćž", "characters, not bytes");
    }
}
