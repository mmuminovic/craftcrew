//! The hub's `transcribe`: the speech of a video or sound file as text, with whisper.cpp on this
//! computer (`craftcrew_core::transcript` has the rules).
//!
//! - `ffmpeg` makes the recording's first sound track a 16 kHz mono WAV in a scratch folder under
//!   the cache; `whisper-cli` listens to it, one word for each entry of its JSON (`-ml 1 -sow`).
//! - Both programs and the speech model come from the dependency registry (`crate::deps`). One
//!   missing is a sentence for the agent that says how the user installs it and, once per task,
//!   an `Error` event of the task for the user.
//! - The work is given up when the task is cancelled or the hub's time for a long job passes
//!   (`[hub] job_minutes`), and `whisper-cli`'s percent becomes `AgentEvent::Progress` of the
//!   task ("transcribe: 40% (talk.mp4)").
//! - Three files are written beside each other, never over a file: `<name>.srt`,
//!   `<name>.words.json` (the form the narrator writes) and `<name>.txt`; then the audit.

use std::collections::HashSet;
use std::io::{BufRead as _, BufReader, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant, SystemTime};

use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_core::transcript::TranscribeArgs;
use craftcrew_mcp::Progress;
use craftcrew_proto::captions::Words;
use craftcrew_proto::deps::{DepId, DepState};
use craftcrew_proto::transcript::Transcribed;
use craftcrew_proto::{AgentEvent, WordTiming};
use craftcrew_tts::srt;
use serde_json::{Value, json};

use crate::{Daemon, deps};

/// How long one transcription may take, both programs together, when the settings cannot be
/// read. Otherwise it is as long as the hub follows a long job of an app (`[hub] job_minutes`,
/// an hour unless changed): the task's bridge waits that long and a little more.
pub const TIMEOUT: Duration = Duration::from_secs(60 * 60);
/// The time limit in milliseconds instead, for tests.
pub const TIMEOUT_VAR: &str = "CRAFTCREW_TRANSCRIBE_TIMEOUT_MS";
/// A scratch folder older than this was left by a daemon that died.
const STALE: Duration = Duration::from_secs(3600);
/// How often `whisper-cli`'s progress is passed on, at most.
const PROGRESS_EVERY: Duration = Duration::from_secs(3);
/// A pause this long starts a new paragraph of the `.txt`.
const PARAGRAPH_GAP_MS: u64 = 2000;
/// The WAV both programs meet at: 16 kHz, mono, 16 bit — 32 bytes a millisecond after its header.
const WAV_RATE: &str = "16000";
const WAV_BYTES_PER_MS: u64 = 32;
const WAV_HEADER: u64 = 44;
/// The endings of the three files.
const ENDINGS: [&str; 3] = ["srt", "words.json", "txt"];
/// Most threads `whisper-cli` is given.
const MAX_THREADS: usize = 8;

/// What [`Daemon`] keeps for `transcribe`.
#[derive(Default)]
pub struct State {
    /// Tasks whose user was told that a program or the model is missing.
    noticed: Mutex<HashSet<String>>,
}

/// The programs and the model one transcription runs with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tools {
    pub ffmpeg: PathBuf,
    pub whisper: PathBuf,
    pub model: PathBuf,
    /// The model's name (`base`), when its file tells.
    pub model_name: Option<String>,
}

/// What the registry found, or the sentence for the agent that says what is missing (and, once
/// per task, the same for the user).
fn tools(d: &Daemon, task_id: &str) -> Result<Tools, String> {
    let needed = [DepId::Ffmpeg, DepId::Whisper, DepId::WhisperModel];
    let found: Vec<Option<deps::Found>> = needed.iter().map(|id| deps::find(d, *id)).collect();
    if let [Some(ffmpeg), Some(whisper), Some(model)] = found.as_slice() {
        return Ok(Tools {
            ffmpeg: ffmpeg.path.clone(),
            whisper: whisper.path.clone(),
            model: model.path.clone(),
            model_name: model.version.clone(),
        });
    }
    let missing: Vec<DepId> = needed.iter().zip(&found).filter(|(_, found)| found.is_none()).map(|(id, _)| *id).collect();
    let problems: Vec<String> = missing
        .iter()
        .map(|id| match deps::status(d, *id) {
            Some(row) => {
                let how = match row.state {
                    DepState::TooOld => format!("is too old{}", row.version.map(|v| format!(" ({v})")).unwrap_or_default()),
                    DepState::Unknown => "could not be checked".to_owned(),
                    _ => "is missing".to_owned(),
                };
                format!("{} {how}", row.title)
            }
            None => format!("{id} is missing"),
        })
        .collect();
    let what = problems.join("; ");
    let ids: Vec<&str> = missing.iter().map(|id| id.as_str()).collect();
    let install = format!("craftcrew deps install {}", ids.join(" "));
    let mut noticed = d.transcribe.noticed.lock().unwrap_or_else(PoisonError::into_inner);
    // Bounded: a task's id is kept only so its user is not told twice.
    if noticed.len() > 4096 {
        noticed.clear();
    }
    if noticed.insert(task_id.to_owned()) {
        let message = format!("Speech to text is not ready: {what}. Install it in Settings › Media tools, or with `{install}`.");
        crate::app_calls::record_event(d, task_id, AgentEvent::Error { message });
    }
    Err(format!(
        "Speech to text is not ready on this computer: {what}. Nothing was transcribed. Tell the user: Settings › Media tools (or `{install}`) installs it; the speech model is a download of about 150 MB that the user decides on. Do not install anything yourself."
    ))
}

/// [`TIMEOUT_VAR`]'s, else `[hub] job_minutes`, else [`TIMEOUT`].
fn time_limit(d: &Daemon) -> Duration {
    if let Some(ms) = std::env::var(TIMEOUT_VAR).ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|ms| *ms > 0) {
        return Duration::from_millis(ms);
    }
    craftcrew_core::config::load_config(&d.paths).map_or(TIMEOUT, |config| config.hub.job_limit())
}

/// Remove scratch folders a daemon that died left behind.
fn sweep(scratch_root: &Path) {
    let Ok(entries) = std::fs::read_dir(scratch_root) else { return };
    for entry in entries.flatten() {
        let old =
            entry.metadata().and_then(|m| m.modified()).ok().and_then(|at| SystemTime::now().duration_since(at).ok()).is_some_and(|age| age > STALE);
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// `transcribe` for task `task_id`: find the programs, listen, write the files and the audit.
pub(crate) fn for_task(d: &Daemon, task_id: &str, req: &TranscribeArgs, out_dir: &Path) -> Result<Transcribed, String> {
    let tools = tools(d, task_id)?;
    let scratch_root = d.paths.dir(Dir::Cache).join("transcribe");
    sweep(&scratch_root);
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let scratch = scratch_root.join(format!("{}-{}-{}", std::process::id(), now_ms(), COUNT.fetch_add(1, Ordering::Relaxed)));
    let asked = std::cell::Cell::new(0);
    let cancelled = || crate::official::task_cancelled(d, task_id, &asked);
    let file = req.source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut last: Option<(Instant, u8)> = None;
    let mut progress = |percent: u8| {
        let due = last.is_none_or(|(at, shown)| percent > shown && (at.elapsed() >= PROGRESS_EVERY || percent == 100));
        if due {
            last = Some((Instant::now(), percent));
            let step = Progress { progress: f64::from(percent), total: Some(100.0), message: Some(file.clone()) };
            crate::official::report_progress(d, task_id, "transcribe", &step);
        }
    };
    let started = Instant::now();
    let made = transcribe(&tools, req, out_dir, &scratch, time_limit(d), &cancelled, &mut progress);
    let _ = std::fs::remove_dir_all(&scratch);
    let made = made?;
    log::info!(
        "task {task_id}: transcribed {} ({} words, {} s of sound) in {} s",
        req.source.display(),
        made.word_count,
        made.duration_ms / 1000,
        started.elapsed().as_secs()
    );
    d.db.with(|c| {
        craftcrew_core::repo::insert_audit(
            c,
            "transcribe",
            Some(task_id),
            &json!({
                "task": task_id, "source": req.source, "srt": made.srt, "words": made.words, "text": made.text,
                "language": made.language, "duration_ms": made.duration_ms, "word_count": made.word_count, "model": made.model,
                "seconds": started.elapsed().as_secs(),
            }),
        )
    })
    .map_err(|e| e.to_string())?;
    Ok(made)
}

/// The speech of `req.source` as `<out_dir>/<name>.srt`, `.words.json` and `.txt` (`-2`, … when
/// one of the three is taken), never over a file. `scratch` is a folder of this run alone;
/// `progress` hears `whisper-cli`'s percent. An error is what the agent should be told.
pub(crate) fn transcribe(
    tools: &Tools,
    req: &TranscribeArgs,
    out_dir: &Path,
    scratch: &Path,
    limit: Duration,
    cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u8),
) -> Result<Transcribed, String> {
    let deadline = Instant::now() + limit;
    std::fs::create_dir_all(scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    let shown = req.source.display();

    // 1. The sound as whisper.cpp reads it.
    let wav = scratch.join("audio.wav");
    let mut ffmpeg = craftcrew_proto::process::command(&tools.ffmpeg);
    ffmpeg.args(["-nostdin", "-hide_banner", "-loglevel", "error", "-y", "-i"]).arg(&req.source);
    ffmpeg.args(["-map", "0:a:0", "-vn", "-ac", "1", "-ar", WAV_RATE, "-c:a", "pcm_s16le", "-f", "wav"]).arg(&wav);
    let ran = run(ffmpeg, "ffmpeg", deadline, limit, cancelled, &mut |_| {})?;
    if !ran.ok {
        let said = ran.said();
        if said.contains("matches no streams") || said.contains("does not contain any stream") {
            return Err(format!("{shown} has no sound: there is nothing to transcribe."));
        }
        return Err(format!("ffmpeg could not read the sound of {shown} ({}): {said}", ran.code));
    }
    let bytes = std::fs::metadata(&wav).map(|m| m.len()).unwrap_or(0);
    let duration_ms = bytes.saturating_sub(WAV_HEADER) / WAV_BYTES_PER_MS;
    if duration_ms == 0 {
        return Err(format!("{shown} has no sound: there is nothing to transcribe."));
    }

    // 2. The words: one entry for each (`-ml 1 -sow`), as JSON beside the WAV.
    let out = scratch.join("heard");
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(1, MAX_THREADS));
    let mut whisper = craftcrew_proto::process::command(&tools.whisper);
    whisper.arg("-m").arg(&tools.model).arg("-f").arg(&wav);
    whisper.args(["-l", req.language.as_deref().unwrap_or("auto"), "-t", &threads.to_string(), "-ml", "1", "-sow", "-oj", "-of"]).arg(&out);
    whisper.args(["-pp", "-np"]);
    progress(0);
    let ran = run(whisper, "whisper-cli", deadline, limit, cancelled, &mut |line| {
        if let Some(percent) = progress_of(line) {
            progress(percent);
        }
    })?;
    if !ran.ok {
        return Err(format!(
            "whisper-cli could not transcribe {shown} ({}): {}. If it names the model, tell the user (`craftcrew deps check --deep` says what is wrong).",
            ran.code,
            ran.said()
        ));
    }
    let json = std::fs::read(scratch.join("heard.json"))
        .map_err(|e| format!("whisper-cli finished without its transcript: {e}; it said: {}", ran.said()))?;
    let (words, heard_language) = heard(&String::from_utf8_lossy(&json))?;
    if words.is_empty() {
        return Err(format!(
            "No speech was heard in {shown} ({} s of sound{}): nothing was written. If there is speech, give its `language`.",
            duration_ms.div_ceil(1000),
            heard_language.as_deref().map(|l| format!(", taken as \"{l}\"")).unwrap_or_default()
        ));
    }
    progress(100);

    // 3. The three files.
    let language = req.language.clone().or(heard_language);
    let content = Words { language: language.clone(), duration_ms: Some(duration_ms), words };
    let words_json = serde_json::to_vec_pretty(&content).map_err(|e| format!("the words could not be written: {e}"))?;
    let subtitles = srt::srt_from_words(&content.words, srt::MAX_CHARS, srt::MAX_MS);
    let text = paragraphs(&content.words);
    let [srt, words, text] = write_new(out_dir, &req.name, [subtitles.as_bytes(), &words_json, text.as_bytes()])?;
    Ok(Transcribed { srt, words, text, language, duration_ms, word_count: content.words.len(), model: tools.model_name.clone() })
}

/// What a program did: whether it ended well, how it ended, and its last lines.
struct Ran {
    ok: bool,
    code: String,
    last: Vec<String>,
}

impl Ran {
    /// Its last lines as one, for an error.
    fn said(&self) -> String {
        let said: String = self.last.join(" · ").chars().take(500).collect();
        if said.is_empty() { "it said nothing".to_owned() } else { said }
    }
}

/// How many of a program's last lines are kept.
const LAST_LINES: usize = 4;

/// Run `command` (`name` in messages) until it ends, `deadline` passes or `cancelled` says so;
/// `on_line` hears every line it writes on its standard error.
fn run(
    mut command: Command,
    name: &str,
    deadline: Instant,
    limit: Duration,
    cancelled: &dyn Fn() -> bool,
    on_line: &mut dyn FnMut(&str),
) -> Result<Ran, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{name} at {} could not be started: {e}", command.get_program().to_string_lossy()))?;
    // Read on a thread: a full pipe would otherwise stop the program.
    let (lines, read) = mpsc::channel::<String>();
    if let Some(stderr) = child.stderr.take() {
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stderr);
            let mut line = Vec::new();
            // `\r` ends a line too: progress is often written over itself.
            while reader.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
                for part in String::from_utf8_lossy(&line).split(['\r', '\n']).map(str::trim).filter(|l| !l.is_empty()) {
                    if lines.send(part.to_owned()).is_err() {
                        return;
                    }
                }
                line.clear();
            }
        });
    }
    let mut last: Vec<String> = Vec::new();
    let mut hear = |line: String, on_line: &mut dyn FnMut(&str)| {
        on_line(&line);
        if last.len() == LAST_LINES {
            last.remove(0);
        }
        last.push(line);
    };
    let stop = |child: &mut std::process::Child| {
        let _ = child.kill();
        let _ = child.wait();
    };
    let status = loop {
        while let Ok(line) = read.try_recv() {
            hear(line, on_line);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => {
                stop(&mut child);
                return Err(format!("{name} could not be waited for: {e}"));
            }
        }
        if cancelled() {
            stop(&mut child);
            return Err("The task was cancelled; the transcription was stopped and nothing was written.".to_owned());
        }
        if Instant::now() >= deadline {
            stop(&mut child);
            return Err(format!(
                "The transcription did not finish within {} and was stopped; nothing was written. Cut the recording's sound into parts (media_run) and transcribe each, or tell the user.",
                span(limit)
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    // What it wrote last, without waiting long for a pipe something else may still hold.
    while let Ok(line) = read.recv_timeout(Duration::from_millis(500)) {
        hear(line, on_line);
    }
    let code = status.code().map_or_else(|| "stopped by a signal".to_owned(), |c| format!("exit code {c}"));
    Ok(Ran { ok: status.success(), code, last })
}

/// "10 minutes", "45 s".
fn span(time: Duration) -> String {
    if time.as_secs() >= 120 { format!("{} minutes", time.as_secs() / 60) } else { format!("{} s", time.as_secs().max(1)) }
}

/// The percent in `whisper_print_progress_callback: progress =  40%`, at most 100.
fn progress_of(line: &str) -> Option<u8> {
    let rest = line.split_once("progress =")?.1.trim();
    let percent: u32 = rest.strip_suffix('%')?.trim().parse().ok()?;
    u8::try_from(percent.min(100)).ok()
}

/// A note of what is heard that is no speech opens with one of these and closes with its pair:
/// `[BLANK_AUDIO]`, `(upbeat music)`, `*laughs*`.
fn note_end(open: char) -> Option<char> {
    match open {
        '[' => Some(']'),
        '(' => Some(')'),
        '*' => Some('*'),
        _ => None,
    }
}

/// The words of `whisper-cli`'s JSON (`-ml 1 -sow -oj`: one entry a word, times in milliseconds)
/// and the language it heard. Notes of what is no speech are left out, a mark that stands alone
/// joins the word before it, and no word starts before the one before it.
pub(crate) fn heard(json: &str) -> Result<(Vec<WordTiming>, Option<String>), String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("whisper-cli's transcript could not be read: {e}"))?;
    let language = value.pointer("/result/language").and_then(Value::as_str).map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned);
    let entries = value.get("transcription").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let mut words: Vec<WordTiming> = Vec::new();
    // The closing mark of a note that is still open.
    let mut note: Option<char> = None;
    for entry in entries {
        let text = entry.get("text").and_then(Value::as_str).unwrap_or_default().trim();
        if text.is_empty() {
            continue;
        }
        if let Some(close) = note {
            if text.contains(close) {
                note = None;
            }
            continue;
        }
        if let Some(close) = text.chars().next().and_then(note_end) {
            if !text.chars().skip(1).any(|c| c == close) {
                note = Some(close);
            }
            continue;
        }
        if text.chars().all(|c| matches!(c, '♪' | '♫')) {
            continue;
        }
        let at = |key: &str| entry.pointer(&format!("/offsets/{key}")).and_then(Value::as_u64);
        let floor = words.last().map_or(0, |w| w.start_ms);
        let start_ms = at("from").unwrap_or(floor).max(floor);
        let end_ms = at("to").unwrap_or(start_ms).max(start_ms);
        if !text.chars().any(char::is_alphanumeric) {
            // A mark alone ("." or "—"): it belongs to the word before it.
            if let Some(before) = words.last_mut() {
                before.text.push_str(text);
                before.end_ms = before.end_ms.max(end_ms);
            }
            continue;
        }
        words.push(WordTiming { text: text.to_owned(), start_ms, end_ms });
    }
    Ok((words, language))
}

/// The words as plain text: a new paragraph after each pause of [`PARAGRAPH_GAP_MS`].
pub(crate) fn paragraphs(words: &[WordTiming]) -> String {
    let mut text = String::new();
    let mut before: Option<&WordTiming> = None;
    for word in words {
        match before {
            Some(prev) if word.start_ms.saturating_sub(prev.end_ms) >= PARAGRAPH_GAP_MS => text.push_str("\n\n"),
            Some(_) => text.push(' '),
            None => {}
        }
        text.push_str(&word.text);
        before = Some(word);
    }
    text.push('\n');
    text
}

/// Write the three files as `<dir>/<name>.<ending>`, or `<name>-2`, … : the first name none of
/// the three has. Nothing is ever written over, and what was written is taken back when one of
/// them cannot be.
fn write_new(dir: &Path, name: &str, contents: [&[u8]; 3]) -> Result<[PathBuf; 3], String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    'names: for n in 1..1000 {
        let stem = if n == 1 { name.to_owned() } else { format!("{name}-{n}") };
        let paths = ENDINGS.map(|ending| dir.join(format!("{stem}.{ending}")));
        if paths.iter().any(|p| p.exists()) {
            continue;
        }
        let mut written: Vec<&PathBuf> = Vec::new();
        for (path, bytes) in paths.iter().zip(contents) {
            let made = std::fs::OpenOptions::new().write(true).create_new(true).open(path).and_then(|mut file| file.write_all(bytes));
            match made {
                Ok(()) => written.push(path),
                Err(e) => {
                    // Taken meanwhile: the next name. Anything else is the end.
                    let taken = e.kind() == ErrorKind::AlreadyExists;
                    if !taken {
                        let _ = std::fs::remove_file(path);
                    }
                    for done in written {
                        let _ = std::fs::remove_file(done);
                    }
                    if taken {
                        continue 'names;
                    }
                    return Err(format!("{}: {e}", path.display()));
                }
            }
        }
        return Ok(paths);
    }
    Err(format!("No free name for {name} in {}.", dir.display()))
}

// The stand-in programs are shell scripts.
#[cfg(test)]
#[cfg(unix)]
mod tests {
    use std::cell::RefCell;

    use craftcrew_testkit::fake_media::{fake_whisper, set_fake_transcript, whisper_transcript};
    use craftcrew_testkit::media::media_calls;

    use super::*;

    struct Lab {
        tmp: tempfile::TempDir,
        tools: Tools,
    }

    impl Lab {
        /// The stand-in programs in `bin/`, a recording `talk.mp4` and an empty `assets/`.
        fn new() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let bin = tmp.path().join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            std::fs::create_dir_all(tmp.path().join("assets")).unwrap();
            std::fs::write(tmp.path().join("talk.mp4"), "not really a video").unwrap();
            std::fs::write(bin.join("ggml-base.bin"), "not really a model").unwrap();
            let tools = Tools {
                ffmpeg: craftcrew_testkit::fake_ffmpeg(&bin).unwrap(),
                whisper: fake_whisper(&bin).unwrap(),
                model: bin.join("ggml-base.bin"),
                model_name: Some("base".to_owned()),
            };
            Self { tmp, tools }
        }

        fn bin(&self) -> PathBuf {
            self.tmp.path().join("bin")
        }

        fn assets(&self) -> PathBuf {
            self.tmp.path().join("assets")
        }

        fn req(&self, language: Option<&str>, name: &str) -> TranscribeArgs {
            TranscribeArgs { source: self.tmp.path().join("talk.mp4"), language: language.map(str::to_owned), name: name.to_owned() }
        }

        fn run(
            &self,
            req: &TranscribeArgs,
            limit: Duration,
            cancelled: &dyn Fn() -> bool,
            progress: &mut dyn FnMut(u8),
        ) -> Result<Transcribed, String> {
            transcribe(&self.tools, req, &self.assets(), &self.tmp.path().join("scratch"), limit, cancelled, progress)
        }

        fn go(&self, req: &TranscribeArgs) -> Result<Transcribed, String> {
            self.run(req, Duration::from_secs(30), &|| false, &mut |_| {})
        }

        fn files(&self) -> Vec<String> {
            let mut names: Vec<String> =
                std::fs::read_dir(self.assets()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
            names.sort();
            names
        }
    }

    fn talk() -> Value {
        whisper_transcript(
            "en",
            &[
                ("Welcome", 0, 300),
                ("back,", 300, 520),
                ("everyone.", 540, 1100),
                ("[BLANK_AUDIO]", 1100, 3400),
                ("Today", 3500, 3800),
                ("we", 3800, 3900),
                ("cut.", 3900, 4300),
            ],
        )
    }

    #[test]
    fn a_recording_becomes_three_files_never_over_older_ones() {
        let lab = Lab::new();
        set_fake_transcript(&lab.bin(), &talk()).unwrap();
        let seen = RefCell::new(Vec::new());
        let made = lab.run(&lab.req(None, "talk"), Duration::from_secs(30), &|| false, &mut |p| seen.borrow_mut().push(p)).unwrap();

        let assets = lab.assets();
        assert_eq!(
            (made.srt.clone(), made.words.clone(), made.text.clone()),
            (assets.join("talk.srt"), assets.join("talk.words.json"), assets.join("talk.txt"))
        );
        assert_eq!((made.language.as_deref(), made.word_count, made.model.as_deref()), (Some("en"), 6, Some("base")));
        // The stand-in ffmpeg writes the testkit's half second of 16 kHz mono sound.
        assert!((480..=520).contains(&made.duration_ms), "{}", made.duration_ms);
        // The start, whisper-cli's two lines, and the end.
        assert_eq!(*seen.borrow(), [0, 40, 100, 100]);

        // The words: the form the narrator writes, the note of silence left out.
        let words: Words = serde_json::from_slice(&std::fs::read(&made.words).unwrap()).unwrap();
        assert_eq!(words.language.as_deref(), Some("en"));
        assert_eq!(words.duration_ms, Some(made.duration_ms));
        let texts: Vec<&str> = words.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts, ["Welcome", "back,", "everyone.", "Today", "we", "cut."]);
        assert_eq!((words.words[3].start_ms, words.words[3].end_ms), (3500, 3800));
        // Subtitles that `captions_merge` reads, and the text with a paragraph at the pause.
        let cues = craftcrew_proto::captions::parse_srt(&std::fs::read_to_string(&made.srt).unwrap()).unwrap();
        assert_eq!(cues.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), ["Welcome back, everyone.", "Today we cut."]);
        assert_eq!(cues[1].start_ms, 3500);
        assert_eq!(std::fs::read_to_string(&made.text).unwrap(), "Welcome back, everyone.\n\nToday we cut.\n");

        // What the programs were asked: the first sound track as 16 kHz mono, one word an entry.
        let scratch = lab.tmp.path().join("scratch");
        let ffmpeg = media_calls(&lab.bin().join("ffmpeg.log"));
        let wav = scratch.join("audio.wav").display().to_string();
        let source = lab.tmp.path().join("talk.mp4").display().to_string();
        let expected: Vec<&str> = vec![
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-i",
            &source,
            "-map",
            "0:a:0",
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-c:a",
            "pcm_s16le",
            "-f",
            "wav",
            &wav,
        ];
        assert_eq!(ffmpeg, [expected.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>()]);
        let whisper = media_calls(&lab.bin().join("whisper.log"));
        let args = &whisper[0];
        let model = lab.bin().join("ggml-base.bin").display().to_string();
        assert_eq!(args[..6], ["-m", model.as_str(), "-f", wav.as_str(), "-l", "auto"]);
        for flag in ["-ml", "-sow", "-oj", "-pp"] {
            assert!(args.iter().any(|a| a == flag), "{flag}: {args:?}");
        }

        // Again under the same name, and under a name one file of which is taken: beside them.
        let first = std::fs::read(&made.words).unwrap();
        let again = lab.go(&lab.req(Some("bs"), "talk")).unwrap();
        assert_eq!(again.srt, assets.join("talk-2.srt"));
        assert_eq!(again.language.as_deref(), Some("bs"), "the language asked for");
        assert_eq!(media_calls(&lab.bin().join("whisper.log"))[1][4..6], ["-l", "bs"]);
        std::fs::write(assets.join("intro.txt"), "the user's own notes").unwrap();
        let third = lab.go(&lab.req(None, "intro")).unwrap();
        assert_eq!(third.text, assets.join("intro-2.txt"));
        assert_eq!(std::fs::read(&made.words).unwrap(), first);
        assert_eq!(std::fs::read_to_string(assets.join("intro.txt")).unwrap(), "the user's own notes");
        assert_eq!(
            lab.files(),
            [
                "intro-2.srt",
                "intro-2.txt",
                "intro-2.words.json",
                "intro.txt",
                "talk-2.srt",
                "talk-2.txt",
                "talk-2.words.json",
                "talk.srt",
                "talk.txt",
                "talk.words.json"
            ]
        );
    }

    #[test]
    fn what_goes_wrong_is_a_plain_sentence_and_writes_nothing() {
        let lab = Lab::new();
        // Nothing was said.
        let e = lab.go(&lab.req(None, "talk")).unwrap_err();
        assert!(e.contains("No speech was heard in") && e.contains("taken as \"en\""), "{e}");
        // The recording has no sound track.
        craftcrew_testkit::media::fail_next(&lab.bin(), "ffmpeg", "Stream map '0:a:0' matches no streams.").unwrap();
        let e = lab.go(&lab.req(None, "talk")).unwrap_err();
        assert!(e.ends_with("talk.mp4 has no sound: there is nothing to transcribe."), "{e}");
        // It is no media at all.
        craftcrew_testkit::media::fail_next(&lab.bin(), "ffmpeg", "talk.mp4: Invalid data found when processing input").unwrap();
        let e = lab.go(&lab.req(None, "talk")).unwrap_err();
        assert!(e.contains("ffmpeg could not read the sound of") && e.contains("exit code 1") && e.contains("Invalid data found"), "{e}");
        // The model cannot be loaded.
        std::fs::write(lab.bin().join("whisper.fail"), "whisper_init_from_file_with_params_no_state: failed to load model").unwrap();
        let e = lab.go(&lab.req(None, "talk")).unwrap_err();
        assert!(
            e.contains("whisper-cli could not transcribe") && e.contains("failed to load model") && e.contains("craftcrew deps check --deep"),
            "{e}"
        );
        std::fs::remove_file(lab.bin().join("whisper.fail")).unwrap();
        // A program that is not there.
        let mut gone = lab.tools.clone();
        gone.whisper = lab.bin().join("no-whisper");
        let e = transcribe(
            &gone,
            &lab.req(None, "talk"),
            &lab.assets(),
            &lab.tmp.path().join("scratch"),
            Duration::from_secs(30),
            &|| false,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(e.contains("whisper-cli at") && e.contains("could not be started"), "{e}");
        assert!(lab.files().is_empty(), "{:?}", lab.files());
    }

    #[test]
    fn a_cancelled_task_and_the_time_limit_stop_the_listening() {
        let lab = Lab::new();
        set_fake_transcript(&lab.bin(), &talk()).unwrap();
        std::fs::write(lab.bin().join("whisper.sleep"), "20").unwrap();

        let started = Instant::now();
        let e = lab.run(&lab.req(None, "talk"), Duration::from_millis(600), &|| false, &mut |_| {}).unwrap_err();
        assert!(e.contains("did not finish within 1 s and was stopped"), "{e}");
        // Cancelled once whisper-cli has started (it reported its first progress).
        let listening = std::cell::Cell::new(false);
        let e = lab.run(&lab.req(None, "talk"), Duration::from_secs(30), &|| listening.get(), &mut |p| listening.set(p > 0)).unwrap_err();
        assert!(e.contains("The task was cancelled"), "{e}");
        assert!(started.elapsed() < Duration::from_secs(10), "neither waited for the 20 s: {:?}", started.elapsed());
        assert!(lab.files().is_empty());
    }

    #[test]
    fn the_words_of_whispers_json() {
        let said = whisper_transcript(
            "de",
            &[
                ("(upbeat", 0, 500),
                ("music)", 500, 900),
                ("Guten", 1000, 1300),
                ("Tag", 1300, 1250),
                (".", 1500, 1600),
                ("*lacht*", 1600, 1700),
                ("♪", 1700, 1800),
                ("Ja", 1650, 1900),
            ],
        );
        let (words, language) = heard(&said.to_string()).unwrap();
        assert_eq!(language.as_deref(), Some("de"));
        let got: Vec<(&str, u64, u64)> = words.iter().map(|w| (w.text.as_str(), w.start_ms, w.end_ms)).collect();
        // The end never before the start, the lone mark joined, no word before the one before it.
        assert_eq!(got, [("Guten", 1000, 1300), ("Tag.", 1300, 1600), ("Ja", 1650, 1900)]);

        // A word before any other at the same time, entries without times, and no entries.
        let odd =
            json!({"result": {"language": " "}, "transcription": [{"text": " one"}, {"text": " two", "offsets": {"from": 50}}, {"text": "  "}]});
        let (words, language) = heard(&odd.to_string()).unwrap();
        assert_eq!(language, None);
        assert_eq!(words.iter().map(|w| (w.start_ms, w.end_ms)).collect::<Vec<_>>(), [(0, 0), (50, 50)]);
        assert_eq!(heard("{}").unwrap(), (vec![], None));
        assert!(heard("not json").unwrap_err().contains("could not be read"));
    }

    #[test]
    fn progress_lines_and_paragraphs() {
        assert_eq!(progress_of("whisper_print_progress_callback: progress =  40%"), Some(40));
        assert_eq!(progress_of("whisper_print_progress_callback: progress = 272%"), Some(100));
        assert_eq!(progress_of("output_json: saving output to 'out.json'"), None);
        assert_eq!(progress_of("progress = soon"), None);
        let word = |text: &str, start_ms: u64, end_ms: u64| WordTiming { text: text.to_owned(), start_ms, end_ms };
        assert_eq!(
            paragraphs(&[word("One", 0, 400), word("two.", 400, 800), word("Three.", 2800, 3000), word("Four", 4999, 5200)]),
            "One two.\n\nThree. Four\n"
        );
        assert_eq!(paragraphs(&[]), "\n");
        assert_eq!((span(Duration::from_secs(600)), span(Duration::from_millis(600))), ("10 minutes".to_owned(), "1 s".to_owned()));
    }
}
