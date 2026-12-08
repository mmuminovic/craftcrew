//! The rules of the hub's `transcribe` (speech of a recording as an `.srt`, a `.words.json` and a
//! `.txt`; the daemon runs `ffmpeg` and `whisper-cli` for it; whether a call may run is decided
//! like a media tool's, by `Hub::tool_allowed_as`), and of handing such words to
//! FilmCraft: `transcript.set` whose `transcript` names a `.words.json` is sent with the words
//! themselves, in FilmCraft's ticks ([`craftcrew_proto::transcript::film_transcript`]).

use std::path::{Path, PathBuf};

use craftcrew_proto::captions::Words;
use craftcrew_proto::transcript::film_transcript;
use serde_json::Value;

/// The hub tool's name.
pub const TOOL: &str = "transcribe";
/// FilmCraft's command that takes a transcript made elsewhere.
pub const FILM_IMPORT: &str = "transcript.set";
/// The largest `.words.json` read for FilmCraft (a day of fast speech is a few megabytes).
pub const MAX_WORDS_BYTES: u64 = 16 * 1024 * 1024;
/// The longest name of the three files, without their endings.
const MAX_NAME: usize = 80;

/// The arguments of `transcribe`, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscribeArgs {
    /// The recording: a real path of an existing file.
    pub source: PathBuf,
    /// The language spoken (`en`, `bs`); `None`: the model finds out.
    pub language: Option<String>,
    /// The files' name without an ending.
    pub name: String,
}

/// The file `given` names: absolute, or relative to the first of `bases` that has it. An
/// existing file inside one of `roots` (`None`: anywhere, the Dangerous mode), links followed
/// first; or why not, for the agent. `what` names the file in a sentence ("the recording").
fn file(given: &str, bases: &[&Path], roots: Option<&[PathBuf]>, what: &str) -> Result<PathBuf, String> {
    let given = given.trim();
    if given.is_empty() {
        return Err(format!("No file is named: give {what}."));
    }
    if given.contains("://") && !given.starts_with("file://") {
        return Err(format!("`{given}` is an address, not a file: download it first (fetch_file), then give the file."));
    }
    let given = given.strip_prefix("file://").unwrap_or(given);
    let path = if Path::new(given).is_absolute() {
        PathBuf::from(given)
    } else {
        let tried: Vec<PathBuf> = bases.iter().map(|base| base.join(given)).collect();
        match tried.iter().find(|p| p.exists()) {
            Some(found) => found.clone(),
            None => match tried.first() {
                Some(first) => first.clone(),
                None => PathBuf::from(given),
            },
        }
    };
    let real = path.canonicalize().map_err(|_| format!("{} does not exist.", path.display()))?;
    if !real.is_file() {
        return Err(format!("{} is not a file.", path.display()));
    }
    if let Some(roots) = roots
        && !inside(&real, roots)
    {
        return Err(format!(
            "{} is outside this task's folders and its material: only files there are read (see workspace_info). Tell the user, or ask for the file as material.",
            path.display()
        ));
    }
    Ok(real)
}

/// The language as `whisper-cli` takes it: two or three letters, a region dropped (`en-US` →
/// `en`); `None` for nothing or `auto`.
pub fn language(given: Option<&str>) -> Result<Option<String>, String> {
    let Some(given) = given.map(str::trim).filter(|l| !l.is_empty()) else { return Ok(None) };
    let code = given.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
    if code == "auto" {
        return Ok(None);
    }
    if !(2..=3).contains(&code.len()) || !code.chars().all(|c| c.is_ascii_lowercase()) {
        return Err(format!(
            "`language` \"{given}\" is not a language code: give two letters such as en, de or bs, or leave it out to let the model find out."
        ));
    }
    Ok(Some(code))
}

/// The files' name: `given` (letters, digits, `-`, `_`), or the recording's own name.
fn name(given: Option<&str>, source: &Path) -> Result<String, String> {
    if let Some(name) = given.map(str::trim).filter(|n| !n.is_empty()) {
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(format!(
                "`name` \"{name}\" may hold only letters, digits, - and _ (no folders, dots or spaces): the files go in the assets folder."
            ));
        }
        return Ok(name.chars().take(MAX_NAME).collect());
    }
    let stem = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut name: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).take(MAX_NAME).collect();
    while name.contains("--") {
        name = name.replace("--", "-");
    }
    let name = name.trim_matches('-').to_owned();
    Ok(if name.is_empty() { "transcript".to_owned() } else { name })
}

/// The call's arguments checked: `path` absolute, or relative to the first of `bases` that has
/// it. Where the recording may be is not decided here: [`inside`] says whether it is in the
/// folders the task may read, and the hub's gate (`Hub::tool_allowed_as`) what follows from it.
pub fn args(path: &str, given_language: Option<&str>, given_name: Option<&str>, bases: &[&Path]) -> Result<TranscribeArgs, String> {
    let source = file(path, bases, None, "the video or sound file to transcribe")?;
    Ok(TranscribeArgs { language: language(given_language)?, name: name(given_name, &source)?, source })
}

/// Whether `real` (a real path, links already followed) is inside one of `roots`.
pub fn inside(real: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().filter_map(|root| root.canonicalize().ok()).any(|root| real.starts_with(&root))
}

/// Whether `command params` is FilmCraft's `transcript.set` with a file named as its
/// `transcript` (and not the words themselves).
pub fn names_words_file(command: &str, params: &Value) -> bool {
    command == FILM_IMPORT && params.get("transcript").is_some_and(Value::is_string)
}

/// `params` of FilmCraft's `transcript.set` with the `.words.json` its `transcript` names (see
/// [`file`] for `bases` and `roots`) put in its place as FilmCraft takes it: the words in ticks.
/// Anything else comes back as it was.
pub fn film_import(params: &mut Value, bases: &[&Path], roots: Option<&[PathBuf]>) -> Result<(), String> {
    let Some(given) = params.get("transcript").and_then(Value::as_str).map(str::to_owned) else { return Ok(()) };
    let path = file(&given, bases, roots, "the .words.json file of the transcript")?;
    let size = std::fs::metadata(&path).map(|m| m.len()).map_err(|e| format!("{}: {e}", path.display()))?;
    if size > MAX_WORDS_BYTES {
        return Err(format!("{} is {} MB; a words file may be at most {} MB.", path.display(), size / 1_048_576, MAX_WORDS_BYTES / 1_048_576));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let words: Words = serde_json::from_slice(&bytes).map_err(|e| {
        format!("{} is not a words file ({e}): give the .words.json that transcribe or narrate wrote, or the words themselves.", path.display())
    })?;
    let film = film_transcript(&words);
    if film.words.is_empty() {
        return Err(format!("{} holds no words: there is nothing to give FilmCraft.", path.display()));
    }
    let film = serde_json::to_value(&film).map_err(|e| format!("{}: {e}", path.display()))?;
    if let Some(slot) = params.get_mut("transcript") {
        *slot = film;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_recording_is_a_file_named_from_the_tasks_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let (task, assets, elsewhere) = (tmp.path().join("task"), tmp.path().join("assets"), tmp.path().join("elsewhere"));
        for dir in [&task, &assets, &elsewhere] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(task.join("My talk (final).mp4"), "x").unwrap();
        std::fs::write(assets.join("voice.wav"), "x").unwrap();
        std::fs::write(elsewhere.join("secret.mp4"), "x").unwrap();
        let bases = [task.as_path(), assets.as_path()];
        let roots = vec![task.clone(), assets.clone()];

        let a = args("My talk (final).mp4", Some("en-US"), None, &bases).unwrap();
        assert_eq!(a.source, task.join("My talk (final).mp4").canonicalize().unwrap());
        assert_eq!((a.language.as_deref(), a.name.as_str()), (Some("en"), "My-talk-final"));
        assert!(inside(&a.source, &roots));
        // Relative to the assets folder too, and by its whole path.
        let a = args("voice.wav", None, Some("interview_1"), &bases).unwrap();
        assert_eq!((a.source.file_name().unwrap().to_str(), a.language, a.name.as_str()), (Some("voice.wav"), None, "interview_1"));
        assert!(args(assets.join("voice.wav").to_str().unwrap(), Some("auto"), None, &bases).unwrap().language.is_none());

        // A file elsewhere is named all the same; it is the policy that refuses it, by `inside`.
        let outside = elsewhere.join("secret.mp4");
        let a = args(outside.to_str().unwrap(), None, None, &bases).unwrap();
        assert!(!inside(&a.source, &roots));
        #[cfg(unix)]
        {
            // A link out of the task's folders is where it leads.
            std::os::unix::fs::symlink(&outside, task.join("link.mp4")).unwrap();
            assert!(!inside(&args("link.mp4", None, None, &bases).unwrap().source, &roots));
        }

        for (path, why) in [("", "No file is named"), ("nothing.mp4", "does not exist"), ("https://example.com/a.mp4", "is an address")] {
            let e = args(path, None, None, &bases).unwrap_err();
            assert!(e.contains(why), "{path}: {e}");
        }
        assert!(args(task.to_str().unwrap(), None, None, &bases).unwrap_err().contains("is not a file"));
        assert!(args("voice.wav", Some("english please"), None, &bases).unwrap_err().contains("is not a language code"));
        assert!(args("voice.wav", None, Some("../up"), &bases).unwrap_err().contains("may hold only letters"));
    }

    #[test]
    fn languages() {
        assert_eq!(language(None).unwrap(), None);
        assert_eq!(language(Some(" ")).unwrap(), None);
        assert_eq!(language(Some("AUTO")).unwrap(), None);
        assert_eq!(language(Some("bs")).unwrap().as_deref(), Some("bs"));
        assert_eq!(language(Some("sr_RS")).unwrap().as_deref(), Some("sr"));
        assert_eq!(language(Some("HAW")).unwrap().as_deref(), Some("haw"));
        for bad in ["e", "engl", "e1", "-l en", "--prompt"] {
            assert!(language(Some(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_words_file_named_in_transcript_set_becomes_the_words_in_ticks() {
        let tmp = tempfile::tempdir().unwrap();
        let assets = tmp.path().join("assets");
        std::fs::create_dir_all(&assets).unwrap();
        let words = json!({"language": "bs", "duration_ms": 900, "words": [{"text": "Dobar", "start_ms": 100, "end_ms": 400}, {"text": "dan.", "start_ms": 450, "end_ms": 800}]});
        std::fs::write(assets.join("talk.words.json"), words.to_string()).unwrap();
        let bases = [assets.as_path()];
        let roots = vec![assets.clone()];

        let mut params = json!({"item": 7, "transcript": "talk.words.json"});
        assert!(names_words_file("transcript.set", &params));
        film_import(&mut params, &bases, Some(&roots)).unwrap();
        assert_eq!(
            params,
            json!({"item": 7, "transcript": {
                "language": "bs",
                "speakers": [{"name": "Speaker 1"}],
                "words": [
                    {"text": "Dobar", "start": 25_401_600_000u64, "end": 101_606_400_000u64, "speaker": 0},
                    {"text": "dan.", "start": 114_307_200_000u64, "end": 203_212_800_000u64, "speaker": 0},
                ],
            }})
        );

        // The words themselves are left as the agent wrote them; another command is not touched.
        let whole = json!({"item": 7, "transcript": {"words": []}});
        assert!(!names_words_file("transcript.set", &whole));
        let mut same = whole.clone();
        film_import(&mut same, &bases, Some(&roots)).unwrap();
        assert_eq!(same, whole);
        assert!(!names_words_file("transcript.inspect", &json!({"transcript": "talk.words.json"})));

        std::fs::write(assets.join("empty.words.json"), json!({"words": []}).to_string()).unwrap();
        std::fs::write(assets.join("talk.srt"), "1\n00:00:00,000 --> 00:00:01,000\nHi\n").unwrap();
        for (file, why) in [("empty.words.json", "holds no words"), ("talk.srt", "is not a words file"), ("none.words.json", "does not exist")] {
            let e = film_import(&mut json!({"item": 7, "transcript": file}), &bases, Some(&roots)).unwrap_err();
            assert!(e.contains(why), "{file}: {e}");
        }
        let outside = tmp.path().join("other.words.json");
        std::fs::write(&outside, words.to_string()).unwrap();
        let e = film_import(&mut json!({"item": 7, "transcript": outside}), &bases, Some(&roots)).unwrap_err();
        assert!(e.contains("outside this task's folders"), "{e}");
    }
}
