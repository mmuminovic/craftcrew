//! `captions_merge`: the subtitle files of several clips (each `narrate` writes one beside its
//! WAV) as one `.srt` for the whole cut, so no agent moves times and numbers by hand.

use std::path::{Path, PathBuf};

use craftcrew_proto::captions::{self, Cue};
use serde_json::Value;

/// Most clips of one merge.
pub const MAX_CLIPS: usize = 200;
/// The largest subtitle file read.
pub const MAX_BYTES: u64 = 2 * 1024 * 1024;
/// The latest a clip may start in the cut, in seconds (a day).
pub const MAX_AT_S: f64 = 86_400.0;
/// The merged file's name when the call gives none.
pub const DEFAULT_NAME: &str = "captions";

/// One clip of the cut: its subtitles and where it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    /// As the agent gave it: absolute, or relative to the assets folder.
    pub srt: PathBuf,
    /// Where the clip starts in the cut, in milliseconds.
    pub at_ms: u64,
}

/// The arguments of `captions_merge`, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeArgs {
    pub clips: Vec<Clip>,
    /// A file name without extension (letters, digits, `-`, `_`).
    pub name: String,
}

/// What a merge wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    /// `<out_dir>/<name>.srt` (or `<name>-2.srt`, …).
    pub path: PathBuf,
    /// Subtitles in the file.
    pub cues: usize,
    /// When the last one ends, in milliseconds.
    pub end_ms: u64,
    /// Subtitles cut short because the next one starts before they end.
    pub shortened: usize,
}

/// Read and check the arguments: `clips` (`[{srt, at_s}]`, at least one) and `name`.
pub fn merge_args(args: &Value) -> Result<MergeArgs, String> {
    let given = match args.get("clips") {
        Some(Value::Array(list)) if !list.is_empty() => list,
        _ => return Err("`captions_merge` needs `clips`: a list of {srt, at_s}, one for each clip of the cut.".into()),
    };
    if given.len() > MAX_CLIPS {
        return Err(format!("`clips` has {} entries; one merge takes at most {MAX_CLIPS}.", given.len()));
    }
    let mut clips = Vec::with_capacity(given.len());
    for (i, clip) in given.iter().enumerate() {
        let n = i + 1;
        let srt = clip.get("srt").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
        let Some(srt) = srt else { return Err(format!("clip {n} needs `srt`: the path of its .srt file (narrate returns it).")) };
        let at_s = match clip.get("at_s") {
            None | Some(Value::Null) => {
                return Err(format!("clip {n} needs `at_s`: where the clip starts in the cut, in seconds (0 for the first)."));
            }
            Some(v) => v.as_f64().filter(|s| s.is_finite() && (0.0..=MAX_AT_S).contains(s)),
        };
        let Some(at_s) = at_s else { return Err(format!("clip {n}: `at_s` must be seconds from 0 to {MAX_AT_S}.")) };
        // Checked above: finite, not negative and far below the largest whole number.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let at_ms = (at_s * 1000.0).round() as u64;
        clips.push(Clip { srt: PathBuf::from(srt), at_ms });
    }
    let name = args.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).unwrap_or(DEFAULT_NAME).to_owned();
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!(
            "`name` \"{name}\" may hold only letters, digits, - and _ (no folders, dots or spaces): the file goes in the assets folder."
        ));
    }
    Ok(MergeArgs { clips, name })
}

/// Merge the clips' subtitles into a new `<out_dir>/<name>.srt`, never over a file. A clip's
/// path is taken from `out_dir` when it is not absolute, and must be a `.srt` inside one of
/// `roots` (the task's folders). An error is already what the agent should be told.
pub fn merge(args: &MergeArgs, roots: &[PathBuf], out_dir: &Path) -> Result<Merged, String> {
    let roots: Vec<PathBuf> = roots.iter().filter_map(|r| r.canonicalize().ok()).collect();
    let mut clips = Vec::with_capacity(args.clips.len());
    for (i, clip) in args.clips.iter().enumerate() {
        let n = i + 1;
        let cues = read_clip(&clip.srt, &roots, out_dir).map_err(|e| format!("clip {n}: {e}"))?;
        clips.push((clip.at_ms, cues));
    }
    let (cues, shortened) = captions::merge(clips);
    if cues.is_empty() {
        return Err("The clips' files hold no subtitles, so nothing was written.".into());
    }
    std::fs::create_dir_all(out_dir).map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;
    let path = write_new(out_dir, &args.name, captions::to_srt(&cues).as_bytes())?;
    Ok(Merged { path, cues: cues.len(), end_ms: cues.iter().map(|c| c.end_ms).max().unwrap_or(0), shortened })
}

/// The cues of one clip's file.
fn read_clip(given: &Path, roots: &[PathBuf], base: &Path) -> Result<Vec<Cue>, String> {
    let shown = given.display();
    if !given.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("srt")) {
        return Err(format!("{shown} is not an .srt file."));
    }
    let path = if given.is_absolute() { given.to_path_buf() } else { base.join(given) };
    // The real place of the file: a link out of the task's folders does not count as inside.
    let real = path
        .canonicalize()
        .map_err(|_| format!("{shown} was not found (paths are absolute, or relative to the assets folder; see workspace_info)."))?;
    if !roots.iter().any(|root| real.starts_with(root)) {
        return Err(format!("{shown} is outside this task's folders (see workspace_info)."));
    }
    let size = std::fs::metadata(&real).map_err(|e| format!("{shown}: {e}"))?;
    if !size.is_file() {
        return Err(format!("{shown} is not a file."));
    }
    if size.len() > MAX_BYTES {
        return Err(format!("{shown} is {} bytes; a subtitle file may have at most {MAX_BYTES}.", size.len()));
    }
    let bytes = std::fs::read(&real).map_err(|e| format!("{shown}: {e}"))?;
    let text = String::from_utf8(bytes).map_err(|_| format!("{shown} is not UTF-8 text."))?;
    captions::parse_srt(&text).map_err(|e| format!("{shown}: {e}"))
}

/// Write `<dir>/<name>.srt`, or `<name>-2.srt`, … : the first that does not exist yet.
fn write_new(dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    use std::io::Write as _;
    for n in 1..1000 {
        let path = dir.join(if n == 1 { format!("{name}.srt") } else { format!("{name}-{n}.srt") });
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => return file.write_all(bytes).map(|()| path.clone()).map_err(|e| format!("cannot write {}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("cannot write {}: {e}", path.display())),
        }
    }
    Err(format!("{}: no free name for {name}.srt", dir.display()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const INTRO: &str = "1\n00:00:00,100 --> 00:00:01,400\nWelcome to the show.\n\n2\n00:00:01,500 --> 00:00:02,600\nStay with us.\n\n";
    const OUTRO: &str = "1\n00:00:00,000 --> 00:00:01,300\nSee you soon.\n\n";

    #[test]
    fn two_clips_become_one_file_numbered_again() {
        let tmp = tempfile::tempdir().unwrap();
        let assets = tmp.path().join("assets");
        std::fs::create_dir_all(&assets).unwrap();
        std::fs::write(assets.join("intro.srt"), INTRO).unwrap();
        std::fs::write(assets.join("outro.srt"), OUTRO).unwrap();
        // One path absolute, one relative to the assets folder; the outro given first.
        let args =
            merge_args(&json!({"clips": [{"srt": assets.join("outro.srt"), "at_s": 12.5}, {"srt": "intro.srt", "at_s": 2}], "name": "cut"})).unwrap();
        assert_eq!(args.clips, [Clip { srt: assets.join("outro.srt"), at_ms: 12_500 }, Clip { srt: "intro.srt".into(), at_ms: 2000 }]);
        let roots = [tmp.path().to_path_buf()];
        let merged = merge(&args, &roots, &assets).unwrap();
        assert_eq!(merged, Merged { path: assets.join("cut.srt"), cues: 3, end_ms: 13_800, shortened: 0 });
        assert_eq!(
            std::fs::read_to_string(&merged.path).unwrap(),
            "1\n00:00:02,100 --> 00:00:03,400\nWelcome to the show.\n\n\
             2\n00:00:03,500 --> 00:00:04,600\nStay with us.\n\n\
             3\n00:00:12,500 --> 00:00:13,800\nSee you soon.\n\n"
        );
        // The clips' own files are as they were, and the same name again is a new file.
        assert_eq!(std::fs::read_to_string(assets.join("intro.srt")).unwrap(), INTRO);
        assert_eq!(merge(&args, &roots, &assets).unwrap().path, assets.join("cut-2.srt"));

        // The second clip starts while the first still shows a subtitle: that one ends there.
        let tight = merge_args(&json!({"clips": [{"srt": "intro.srt", "at_s": 0}, {"srt": "outro.srt", "at_s": 2.0}]})).unwrap();
        assert_eq!(tight.name, "captions");
        let merged = merge(&tight, &roots, &assets).unwrap();
        assert_eq!((merged.cues, merged.shortened, merged.path.clone()), (3, 1, assets.join("captions.srt")));
        assert!(std::fs::read_to_string(&merged.path).unwrap().contains("2\n00:00:01,500 --> 00:00:02,000\nStay with us.\n\n3\n00:00:02,000 -->"));
    }

    #[test]
    fn arguments_are_checked() {
        let err = |v: Value| merge_args(&v).unwrap_err();
        assert!(err(json!({})).contains("needs `clips`"));
        assert!(err(json!({"clips": []})).contains("needs `clips`"));
        assert!(err(json!({"clips": [{"at_s": 0}]})).contains("clip 1 needs `srt`"));
        assert!(err(json!({"clips": [{"srt": "a.srt", "at_s": 0}, {"srt": "b.srt"}]})).contains("clip 2 needs `at_s`"));
        assert!(err(json!({"clips": [{"srt": "a.srt", "at_s": -1}]})).contains("`at_s` must be seconds"));
        assert!(err(json!({"clips": [{"srt": "a.srt", "at_s": "2"}]})).contains("`at_s` must be seconds"));
        assert!(err(json!({"clips": [{"srt": "a.srt", "at_s": 0}], "name": "../x"})).contains("`name`"));
        let many: Vec<Value> = (0..=MAX_CLIPS).map(|_| json!({"srt": "a.srt", "at_s": 0})).collect();
        assert!(err(json!({"clips": many})).contains("at most 200"));
    }

    #[test]
    fn only_subtitle_files_of_the_task_are_read() {
        let tmp = tempfile::tempdir().unwrap();
        let (task, elsewhere) = (tmp.path().join("task"), tmp.path().join("elsewhere"));
        std::fs::create_dir_all(&task).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("secret.srt"), INTRO).unwrap();
        std::fs::write(task.join("notes.txt"), INTRO).unwrap();
        std::fs::write(task.join("empty.srt"), "").unwrap();
        std::fs::write(task.join("bad.srt"), "1\n00:00:01,000 --> later\nHi\n").unwrap();
        let roots = [task.clone()];
        let run = |srt: &str| {
            let args = MergeArgs { clips: vec![Clip { srt: srt.into(), at_ms: 0 }], name: "out".into() };
            merge(&args, &roots, &task).unwrap_err()
        };
        assert!(run(elsewhere.join("secret.srt").to_str().unwrap()).contains("outside this task's folders"));
        assert!(run("../elsewhere/secret.srt").contains("outside this task's folders"));
        assert!(run("notes.txt").contains("is not an .srt file"));
        assert!(run("missing.srt").contains("was not found"));
        assert!(run("bad.srt").contains("clip 1: bad.srt: line 2"));
        assert!(run("empty.srt").contains("hold no subtitles"));
        #[cfg(unix)]
        {
            // A link inside the task that points out of it is still outside.
            std::os::unix::fs::symlink(elsewhere.join("secret.srt"), task.join("link.srt")).unwrap();
            assert!(run("link.srt").contains("outside this task's folders"));
        }
        assert!(!task.join("out.srt").exists(), "nothing is written when a clip is refused");
    }
}
