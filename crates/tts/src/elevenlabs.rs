//! The ElevenLabs API through the system `curl` (no TLS crates).
//!
//! The key goes to `curl` only on its stdin, as a config file (`-K -` with `header = "xi-api-key:
//! …"`): never in its arguments, where `ps` would show it, never in a log line or an error message.
//! With stdin taken by the config, a POST body goes through a 0600 file in `cache/tts/`, removed
//! after the call. `-w "\n%{http_code}"` puts the status at the end of the output instead of `-f`,
//! so the body of an error stays readable.

use std::fmt;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use base64::Engine as _;
use serde_json::{Value, json};

use crate::{AudioFormat, Synthesis, TtsCredits, TtsError, TtsLanguage, TtsModel, TtsVoice, WordTiming};

/// The system `curl`.
pub const CURL: &str = "/usr/bin/curl";
/// The PCM sample rate asked for (`output_format=pcm_24000`).
pub const SAMPLE_RATE: u32 = 24_000;
/// Seconds for a listing request.
const TIMEOUT_S: u64 = 60;
/// Seconds for a synthesis: a long text takes a while to speak.
const SYNTHESIS_TIMEOUT_S: u64 = 180;
/// Most `/v2/voices` pages read (100 voices each).
const MAX_PAGES: usize = 10;

/// An ElevenLabs account, reached through `curl`.
pub struct ElevenLabs {
    curl: PathBuf,
    base_url: String,
    key: String,
    /// `~/.craftcrew/cache/tts`: where a POST body waits for `curl`.
    tmp_dir: PathBuf,
}

/// The key never shows, not even in `{:?}`.
impl fmt::Debug for ElevenLabs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ElevenLabs")
            .field("curl", &self.curl)
            .field("base_url", &self.base_url)
            .field("key", &"…")
            .field("tmp_dir", &self.tmp_dir)
            .finish()
    }
}

/// How one text is spoken (`[narration.elevenlabs]` and the call's own choices).
#[derive(Debug, Clone, PartialEq)]
pub struct ElevenOpts {
    pub model: String,
    /// ISO 639-1; sent only when the model speaks it, otherwise the model detects the language.
    pub language: Option<String>,
    pub stability: f64,
    pub similarity: f64,
    pub speed: f64,
    /// Most characters in one call (`narration.max_chars`).
    pub max_chars: usize,
    /// The languages `model` speaks, when the caller already knows them; `None`: asked with
    /// [`ElevenLabs::models`] when `language` is set.
    pub model_languages: Option<Vec<String>>,
}

impl Default for ElevenOpts {
    fn default() -> Self {
        Self {
            model: "eleven_multilingual_v2".into(),
            language: None,
            stability: 0.5,
            similarity: 0.75,
            speed: 1.0,
            max_chars: 5000,
            model_languages: None,
        }
    }
}

impl ElevenLabs {
    /// `base_url` is `narration.elevenlabs.url` (`https://api.elevenlabs.io`; a fake server in
    /// tests), `tmp_dir` is `~/.craftcrew/cache/tts`.
    pub fn new(curl: impl Into<PathBuf>, base_url: &str, key: &str, tmp_dir: impl Into<PathBuf>) -> Self {
        Self { curl: curl.into(), base_url: base_url.trim_end_matches('/').to_owned(), key: key.trim().to_owned(), tmp_dir: tmp_dir.into() }
    }

    /// The account's voices, every page of `/v2/voices` (at most 1000 voices).
    pub fn voices(&self) -> Result<Vec<TtsVoice>, TtsError> {
        let mut voices = Vec::new();
        let mut token: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let mut path = "/v2/voices?page_size=100".to_owned();
            if let Some(token) = &token {
                path.push_str("&next_page_token=");
                path.push_str(&percent_encode(token));
            }
            let page = self.get(&path)?;
            voices.extend(list(&page, "voices").iter().filter_map(voice));
            token = text(&page, "next_page_token");
            let more = page.get("has_more").and_then(Value::as_bool).unwrap_or(false);
            if !more || token.is_none() {
                return Ok(voices);
            }
        }
        log::warn!("ElevenLabs: more than {MAX_PAGES} pages of voices, the rest left out");
        Ok(voices)
    }

    /// The models that speak text, with their languages.
    pub fn models(&self) -> Result<Vec<TtsModel>, TtsError> {
        let models = self.get("/v1/models")?;
        let all = models.as_array().map(Vec::as_slice).unwrap_or_default();
        Ok(all
            .iter()
            .filter(|m| m.get("can_do_text_to_speech").and_then(Value::as_bool).unwrap_or(false))
            .filter_map(|m| {
                let id = text(m, "model_id")?;
                let languages = list(m, "languages")
                    .iter()
                    .filter_map(|l| Some(TtsLanguage { code: text(l, "language_id")?, name: text(l, "name").unwrap_or_default() }))
                    .collect();
                Some(TtsModel { name: text(m, "name").unwrap_or_else(|| id.clone()), id, languages })
            })
            .collect())
    }

    /// Characters used this month, the limit and when it resets.
    pub fn subscription(&self) -> Result<TtsCredits, TtsError> {
        let sub = self.get("/v1/user/subscription")?;
        let number = |key: &str| sub.get(key).and_then(Value::as_u64).unwrap_or(0);
        Ok(TtsCredits {
            used: number("character_count"),
            limit: number("character_limit"),
            resets_at_ms: sub.get("next_character_count_reset_unix").and_then(Value::as_i64).and_then(|s| s.checked_mul(1000)),
        })
    }

    /// Speak `text` with the voice `voice_id`: 24 kHz 16-bit mono PCM and when each word is heard.
    pub fn synthesize(&self, text: &str, voice_id: &str, opts: &ElevenOpts) -> Result<Synthesis, TtsError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TtsError::Refused("there is no text to speak".into()));
        }
        if text.chars().count() > opts.max_chars {
            return Err(TtsError::TooLong { max: opts.max_chars });
        }
        let voice_id = voice_id.trim();
        if voice_id.is_empty() {
            return Err(TtsError::Refused("no ElevenLabs voice is chosen: choose one in Settings › Narrator".into()));
        }
        let mut body = json!({
            "text": text,
            "model_id": opts.model,
            "voice_settings": {"stability": opts.stability, "similarity_boost": opts.similarity, "speed": opts.speed},
        });
        if let (Some(code), Some(object)) = (self.language_code(opts), body.as_object_mut()) {
            object.insert("language_code".into(), Value::String(code));
        }
        let path = format!("/v1/text-to-speech/{}/with-timestamps?output_format=pcm_{SAMPLE_RATE}", percent_encode(voice_id));
        let answer = self.call(&path, Some(&body), SYNTHESIS_TIMEOUT_S)?;
        let audio = answer.get("audio_base64").and_then(Value::as_str).ok_or_else(|| TtsError::Protocol("ElevenLabs sent no audio".into()))?;
        let audio = base64::engine::general_purpose::STANDARD
            .decode(audio)
            .map_err(|e| TtsError::Protocol(format!("ElevenLabs sent audio that is not base64: {e}")))?;
        let words = answer.get("alignment").map(words_from_alignment).unwrap_or_default();
        Ok(Synthesis { audio, format: AudioFormat::Pcm16 { sample_rate: SAMPLE_RATE }, words })
    }

    /// `opts.language` as the model names it, when the model speaks it.
    fn language_code(&self, opts: &ElevenOpts) -> Option<String> {
        let wanted = opts.language.as_deref().map(str::trim).filter(|l| !l.is_empty())?;
        let supported = match &opts.model_languages {
            Some(codes) => codes.clone(),
            None => match self.models() {
                Ok(models) => {
                    models.into_iter().find(|m| m.id == opts.model).map(|m| m.languages.into_iter().map(|l| l.code).collect()).unwrap_or_default()
                }
                Err(e) => {
                    log::warn!("ElevenLabs: cannot read the models' languages, the model detects the language: {e}");
                    return None;
                }
            },
        };
        let code = supported.into_iter().find(|code| same_language(code, wanted));
        if code.is_none() {
            log::info!("ElevenLabs: {} does not list the language {wanted}; the model detects the language", opts.model);
        }
        code
    }

    fn get(&self, path: &str) -> Result<Value, TtsError> {
        self.call(path, None, TIMEOUT_S)
    }

    /// One request: GET, or POST of `body`. The JSON of a 2xx answer, or the error it means.
    fn call(&self, path: &str, body: Option<&Value>, timeout_s: u64) -> Result<Value, TtsError> {
        if self.key.is_empty() {
            return Err(TtsError::NoKey);
        }
        // A key with a line break could add lines to curl's config.
        if self.key.chars().any(char::is_control) {
            return Err(TtsError::BadKey);
        }
        let url = format!("{}{path}", self.base_url);
        let method = if body.is_some() { "POST" } else { "GET" };
        log::debug!("ElevenLabs: {method} {path}");

        let mut config = format!("header = \"xi-api-key: {}\"\n", config_escape(&self.key));
        let mut command = Command::new(&self.curl);
        command.args(["-sS", "--max-time", &timeout_s.to_string(), "-K", "-", "-w", "\\n%{http_code}"]);
        let body_file = match body {
            Some(body) => {
                config.push_str("header = \"Content-Type: application/json\"\n");
                let file = BodyFile::write(&self.tmp_dir, body)?;
                command.arg("--data-binary").arg(format!("@{}", file.0.display()));
                Some(file)
            }
            None => None,
        };
        command.arg(&url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());

        let mut child = command.spawn().map_err(|e| TtsError::Network(format!("cannot run {}: {e}", self.curl.display())))?;
        if let Some(mut stdin) = child.stdin.take() {
            // curl reads its whole config before it starts; closing stdin ends it.
            if let Err(e) = stdin.write_all(config.as_bytes()) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(TtsError::Network(format!("cannot give curl its settings: {e}")));
            }
        }
        let out = child.wait_with_output().map_err(|e| TtsError::Network(format!("curl did not finish: {e}")))?;
        drop(body_file);

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(TtsError::Network(self.redact(&curl_failure(out.status.code(), stderr.trim(), "ElevenLabs", timeout_s))));
        }
        let (answer, status) = split_status(&out.stdout).ok_or_else(|| TtsError::Protocol("curl reported no HTTP status".into()))?;
        let json: Option<Value> = serde_json::from_slice(answer).ok();
        if (200..300).contains(&status) {
            return json.ok_or_else(|| TtsError::Protocol(format!("ElevenLabs answered {method} {path} with something that is not JSON")));
        }
        let error = http_error(status, json.as_ref(), &String::from_utf8_lossy(answer));
        log::warn!("ElevenLabs: {method} {path}: {status}");
        Err(match error {
            TtsError::Quota(m) => TtsError::Quota(self.redact(&m)),
            TtsError::Refused(m) => TtsError::Refused(self.redact(&m)),
            TtsError::Network(m) => TtsError::Network(self.redact(&m)),
            other => other,
        })
    }

    /// `text` with the key, should it ever appear, replaced.
    fn redact(&self, text: &str) -> String {
        if self.key.is_empty() { text.to_owned() } else { text.replace(&self.key, "…") }
    }
}

/// The error an HTTP status (and the `detail` of its body) means.
fn http_error(status: u16, json: Option<&Value>, raw: &str) -> TtsError {
    let detail = json.and_then(|j| j.get("detail"));
    let detail_status = detail.and_then(|d| d.get("status")).and_then(Value::as_str).unwrap_or_default();
    let message = detail.map(detail_message).filter(|m| !m.is_empty()).unwrap_or_else(|| {
        let raw = raw.trim();
        raw.chars().take(200).collect()
    });
    match (status, detail_status) {
        (_, "quota_exceeded") | (402, _) => TtsError::Quota(if message.is_empty() { "no characters are left this month".into() } else { message }),
        (401, _) => TtsError::BadKey,
        (429, _) | (_, "too_many_concurrent_requests" | "system_busy") => TtsError::RateLimited,
        (400 | 404 | 422, _) => TtsError::Refused(if message.is_empty() { format!("error {status}") } else { message }),
        _ if message.is_empty() => TtsError::Network(format!("ElevenLabs answered with error {status}")),
        _ => TtsError::Network(format!("ElevenLabs answered with error {status}: {message}")),
    }
}

/// `detail` as text: `{"status","message"}`, a plain string, or a list of `{"msg"}` (422).
fn detail_message(detail: &Value) -> String {
    match detail {
        Value::String(s) => s.trim().to_owned(),
        Value::Object(_) => text(detail, "message").unwrap_or_default(),
        Value::Array(items) => items.iter().filter_map(|i| text(i, "msg").or_else(|| i.as_str().map(str::to_owned))).collect::<Vec<_>>().join("; "),
        _ => String::new(),
    }
}

/// What a failed `curl` means, for people (exit codes from `man curl`).
pub(crate) fn curl_failure(code: Option<i32>, stderr: &str, service: &str, timeout_s: u64) -> String {
    match code {
        Some(6) => format!("no network: the {service} address was not found"),
        Some(7) => format!("no connection to {service}"),
        Some(28) => format!("{service} did not answer in {timeout_s} s"),
        Some(35 | 60) => format!("the TLS connection to {service} failed: {stderr}"),
        Some(c) => format!("curl ended with code {c}: {stderr}"),
        None => "curl was interrupted".to_owned(),
    }
}

/// The body and the status `-w "\n%{http_code}"` added after it.
fn split_status(out: &[u8]) -> Option<(&[u8], u16)> {
    let at = out.iter().rposition(|b| *b == b'\n')?;
    let status = std::str::from_utf8(out.get(at + 1..)?).ok()?.trim().parse().ok()?;
    Some((out.get(..at)?, status))
}

/// A `/v2/voices` entry; `None` without a `voice_id`.
fn voice(v: &Value) -> Option<TtsVoice> {
    let id = text(v, "voice_id")?;
    let labels = v.get("labels");
    let label = |key: &str| labels.and_then(|l| text(l, key));
    let verified = list(v, "verified_languages");
    let mut languages: Vec<String> = verified.iter().filter_map(|l| text(l, "language")).collect();
    languages.extend(label("language"));
    let mut seen = Vec::new();
    languages.retain(|l| {
        let fresh = !seen.contains(l);
        seen.push(l.clone());
        fresh
    });
    let described: Vec<String> = [label("accent"), label("description")].into_iter().flatten().collect();
    let description = if described.is_empty() { text(v, "description") } else { Some(described.join(", ")) };
    Some(TtsVoice {
        name: text(v, "name").unwrap_or_else(|| id.clone()),
        id,
        locale: verified.iter().find_map(|l| text(l, "locale")),
        languages,
        gender: label("gender"),
        description,
        preview_url: text(v, "preview_url"),
    })
}

/// Words from ElevenLabs' per-character `alignment`: a word is the characters up to a space,
/// from the start of its first to the end of its last.
fn words_from_alignment(alignment: &Value) -> Vec<WordTiming> {
    let chars = list(alignment, "characters");
    let starts = list(alignment, "character_start_times_seconds");
    let ends = list(alignment, "character_end_times_seconds");
    let mut words = Vec::new();
    let mut current: Option<WordTiming> = None;
    let mut last_ms = 0;
    for (i, c) in chars.iter().enumerate() {
        let c = c.as_str().unwrap_or_default();
        let start_ms = starts.get(i).and_then(Value::as_f64).map_or(last_ms, seconds_to_ms);
        let end_ms = ends.get(i).and_then(Value::as_f64).map_or(start_ms, seconds_to_ms).max(start_ms);
        last_ms = end_ms;
        if c.trim().is_empty() {
            words.extend(current.take());
            continue;
        }
        match current.as_mut() {
            Some(word) => {
                word.text.push_str(c);
                word.end_ms = word.end_ms.max(end_ms);
            }
            None => current = Some(WordTiming { text: c.to_owned(), start_ms, end_ms }),
        }
    }
    words.extend(current);
    words
}

fn seconds_to_ms(seconds: f64) -> u64 {
    if seconds.is_finite() && seconds > 0.0 { (seconds * 1000.0).round() as u64 } else { 0 }
}

/// `bs` matches `bs`, `BS` and `bs-BA`.
fn same_language(code: &str, wanted: &str) -> bool {
    let primary = |s: &str| s.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
    code.eq_ignore_ascii_case(wanted) || primary(code) == primary(wanted)
}

/// A non-empty string field.
fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

/// A path segment or query value: everything but unreserved characters as `%XX`.
fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A value inside double quotes in a curl config file.
fn config_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A POST body in a 0600 file, removed when dropped.
struct BodyFile(PathBuf);

impl BodyFile {
    fn write(dir: &Path, body: &Value) -> Result<Self, TtsError> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        DirBuilder::new().recursive(true).mode(0o700).create(dir).map_err(|e| TtsError::Io(format!("cannot create {}: {e}", dir.display())))?;
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("elevenlabs-{}-{n}.json", std::process::id()));
        let file = BodyFile(path);
        let err = |e: std::io::Error| TtsError::Io(format!("cannot write {}: {e}", file.0.display()));
        let mut handle = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&file.0).map_err(err)?;
        handle.write_all(body.to_string().as_bytes()).map_err(err)?;
        Ok(file)
    }
}

impl Drop for BodyFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Mutex, OnceLock};

    use craftcrew_testkit::FakeElevenLabs;

    use super::*;

    /// Every log line of this test binary, to check that none has the key.
    struct Capture(Mutex<Vec<String>>);

    impl log::Log for Capture {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }
        fn log(&self, record: &log::Record<'_>) {
            self.0.lock().unwrap().push(record.args().to_string());
        }
        fn flush(&self) {}
    }

    fn logs() -> &'static Capture {
        static CAPTURE: OnceLock<&'static Capture> = OnceLock::new();
        CAPTURE.get_or_init(|| {
            let capture: &'static Capture = Box::leak(Box::new(Capture(Mutex::new(Vec::new()))));
            let _ = log::set_logger(capture);
            log::set_max_level(log::LevelFilter::Trace);
            capture
        })
    }

    struct Lab {
        server: FakeElevenLabs,
        tmp: tempfile::TempDir,
        curl: PathBuf,
    }

    impl Lab {
        fn new() -> Self {
            logs();
            let (_addr, server) = FakeElevenLabs::start().unwrap();
            let tmp = tempfile::tempdir().unwrap();
            let curl = craftcrew_testkit::fake_curl(tmp.path()).unwrap();
            Self { server, tmp, curl }
        }

        fn client(&self, key: &str) -> ElevenLabs {
            ElevenLabs::new(&self.curl, &self.server.url(), key, self.tmp.path().join("cache/tts"))
        }

        fn good(&self) -> ElevenLabs {
            self.client(FakeElevenLabs::KEY)
        }

        fn curl_log(&self) -> String {
            fs::read_to_string(self.tmp.path().join("curl.log")).unwrap_or_default()
        }
    }

    #[test]
    fn voices_reads_every_page() {
        let lab = Lab::new();
        let voices = lab.good().voices().unwrap();
        assert_eq!(voices.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["21m00Tcm4TlvDq8ikWAM", "pNInz6obpgDQGcFmaJgB", "custom0001"]);
        let rachel = &voices[0];
        assert_eq!(rachel.name, "Rachel");
        assert_eq!(rachel.gender.as_deref(), Some("female"));
        assert_eq!(rachel.languages, ["en", "bs"]);
        assert_eq!(rachel.locale.as_deref(), Some("en-US"));
        assert_eq!(rachel.description.as_deref(), Some("american, calm"));
        assert_eq!(
            rachel.preview_url.as_deref(),
            Some("https://storage.googleapis.com/eleven-public-prod/premade/voices/21m00Tcm4TlvDq8ikWAM/preview.mp3")
        );
        let adam = &voices[1];
        assert_eq!(adam.gender.as_deref(), Some("male"));
        assert_eq!(adam.languages, ["en"], "labels.language counts");
        assert_eq!(adam.preview_url, None, "an empty preview is none");
        let clone = &voices[2];
        assert_eq!(clone.description.as_deref(), Some("My own voice"));
        assert_eq!(clone.languages, ["hr"]);
        assert_eq!(clone.gender, None);

        let paths: Vec<String> = lab.server.requests().into_iter().map(|r| r.path).collect();
        assert_eq!(paths, ["/v2/voices?page_size=100", "/v2/voices?page_size=100&next_page_token=page%202%2Fnext"]);
    }

    #[test]
    fn models_are_only_the_ones_that_speak() {
        let lab = Lab::new();
        let models = lab.good().models().unwrap();
        assert_eq!(models.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["eleven_multilingual_v2", "eleven_flash_v2_5"]);
        assert_eq!(models[1].name, "Eleven Flash v2.5");
        assert_eq!(
            models[1].languages,
            [TtsLanguage { code: "en".into(), name: "English".into() }, TtsLanguage { code: "bs".into(), name: "Bosnian".into() }]
        );
    }

    #[test]
    fn subscription_counts_characters() {
        let lab = Lab::new();
        let credits = lab.good().subscription().unwrap();
        assert_eq!(credits, TtsCredits { used: 12_345, limit: 100_000, resets_at_ms: Some(1_793_491_200_000) });
        lab.server.respond("/v1/user/subscription", 200, r#"{"tier":"free"}"#);
        assert_eq!(lab.good().subscription().unwrap(), TtsCredits::default(), "missing fields are empty, not an error");
    }

    #[test]
    fn synthesize_sends_the_settings_and_returns_pcm_with_words() {
        let lab = Lab::new();
        let opts = ElevenOpts {
            model: "eleven_flash_v2_5".into(),
            language: Some("bs".into()),
            stability: 0.4,
            similarity: 0.8,
            speed: 1.1,
            ..ElevenOpts::default()
        };
        let synthesis = lab.good().synthesize("Hi there.", "21m00Tcm4TlvDq8ikWAM", &opts).unwrap();
        assert_eq!(synthesis.format, AudioFormat::Pcm16 { sample_rate: 24_000 });
        assert_eq!(synthesis.audio.len(), 48);
        assert_eq!(&synthesis.audio[..4], &[0x00, 0x00, 0xE8, 0x03]);
        assert_eq!(
            synthesis.words,
            [WordTiming { text: "Hi".into(), start_ms: 0, end_ms: 200 }, WordTiming { text: "there.".into(), start_ms: 250, end_ms: 600 }]
        );

        let requests = lab.server.requests();
        assert_eq!(
            requests.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
            ["/v1/models", "/v1/text-to-speech/21m00Tcm4TlvDq8ikWAM/with-timestamps?output_format=pcm_24000"]
        );
        let post = &requests[1];
        assert_eq!(post.method, "POST");
        assert_eq!(post.header("content-type"), Some("application/json"));
        assert_eq!(
            post.json(),
            json!({"text": "Hi there.", "model_id": "eleven_flash_v2_5", "language_code": "bs", "voice_settings": {"stability": 0.4, "similarity_boost": 0.8, "speed": 1.1}})
        );
        assert_eq!(fs::read_dir(lab.tmp.path().join("cache/tts")).unwrap().count(), 0, "the body file is removed");
    }

    #[test]
    fn a_language_the_model_does_not_speak_is_left_out() {
        let lab = Lab::new();
        let opts = ElevenOpts { language: Some("bs-BA".into()), ..ElevenOpts::default() };
        lab.good().synthesize("Hi there.", "21m00Tcm4TlvDq8ikWAM", &opts).unwrap();
        let body = lab.server.requests().last().unwrap().json();
        assert_eq!(body["model_id"], "eleven_multilingual_v2");
        assert!(body.get("language_code").is_none(), "{body}");

        // Known languages save the question; `bs-BA` is sent as the model's `bs`.
        let lab = Lab::new();
        let opts = ElevenOpts { language: Some("bs-BA".into()), model_languages: Some(vec!["en".into(), "bs".into()]), ..ElevenOpts::default() };
        lab.good().synthesize("Hi there.", "v1", &opts).unwrap();
        let requests = lab.server.requests();
        assert_eq!(requests.len(), 1, "no /v1/models");
        assert_eq!(requests[0].json()["language_code"], "bs");

        let lab = Lab::new();
        lab.good().synthesize("Hi there.", "v1", &ElevenOpts::default()).unwrap();
        let requests = lab.server.requests();
        assert_eq!(requests.len(), 1);
        assert!(requests[0].json().get("language_code").is_none());
    }

    #[test]
    fn text_is_checked_before_anything_is_sent() {
        let lab = Lab::new();
        let opts = ElevenOpts { max_chars: 5, ..ElevenOpts::default() };
        assert_eq!(lab.good().synthesize("Hello there", "v1", &opts), Err(TtsError::TooLong { max: 5 }));
        assert_eq!(lab.good().synthesize("  čćžšđ ", "v1", &opts).map(|s| s.audio.len()), Ok(48), "characters, not bytes");
        assert!(matches!(lab.good().synthesize("   ", "v1", &opts), Err(TtsError::Refused(_))));
        assert!(matches!(lab.good().synthesize("Hi", " ", &opts), Err(TtsError::Refused(m)) if m.contains("Settings › Narrator")));
        assert_eq!(lab.client("").voices(), Err(TtsError::NoKey));
        assert_eq!(lab.client("sk_a\nheader = \"X: y\"").voices(), Err(TtsError::BadKey));
        assert_eq!(lab.server.requests().len(), 1);
    }

    #[test]
    fn the_key_goes_only_through_stdin() {
        let lab = Lab::new();
        lab.good().voices().unwrap();
        lab.good().synthesize("Hi there.", "v1", &ElevenOpts::default()).unwrap();
        let log = lab.curl_log();
        // One `-K -` per call (`sh`'s echo may print the `\n` of `-w` as a line break).
        assert_eq!(log.matches("-K -").count(), 3, "{log}");
        assert!(!log.contains(FakeElevenLabs::KEY), "the key is in curl's arguments: {log}");
        assert!(!log.contains("xi-api-key"), "{log}");
        assert!(log.contains("--data-binary @"), "{log}");
        assert!(lab.server.requests().iter().all(|r| r.header("xi-api-key") == Some(FakeElevenLabs::KEY)));
        assert!(!format!("{:?}", lab.good()).contains(FakeElevenLabs::KEY));
    }

    #[test]
    fn http_errors_read_for_people_without_the_key() {
        let lab = Lab::new();
        let wrong = "sk_wrong0key0that0must0never0show0f00d";
        let e = lab.client(wrong).voices().unwrap_err();
        assert_eq!(e, TtsError::BadKey);
        assert_eq!(e.to_string(), "ElevenLabs refused the key: check it in Settings › Narrator");

        lab.server.respond("/v1/models", 402, r#"{"detail":{"status":"payment_required","message":"Upgrade your plan to use this model."}}"#);
        assert_eq!(lab.good().models(), Err(TtsError::Quota("Upgrade your plan to use this model.".into())));

        lab.server.respond(
            "/v1/text-to-speech/",
            401,
            r#"{"detail":{"status":"quota_exceeded","message":"This request exceeds your quota of 10000. You have 12 credits remaining."}}"#,
        );
        let e = lab.good().synthesize("Hi", "v1", &ElevenOpts::default()).unwrap_err();
        assert!(matches!(&e, TtsError::Quota(m) if m.contains("You have 12 credits remaining")), "{e:?}");

        lab.server.respond("/v1/user/subscription", 429, r#"{"detail":{"status":"too_many_concurrent_requests","message":"Too many"}}"#);
        assert_eq!(lab.good().subscription(), Err(TtsError::RateLimited));
        assert!(TtsError::RateLimited.to_string().contains("try again"));

        lab.server.respond(
            "/v2/voices",
            422,
            r#"{"detail":[{"loc":["query","page_size"],"msg":"page_size must be at most 100","type":"value_error"}]}"#,
        );
        assert_eq!(lab.good().voices(), Err(TtsError::Refused("page_size must be at most 100".into())));

        lab.server.respond("/v1/models", 500, "Internal Server Error");
        assert_eq!(lab.good().models(), Err(TtsError::Network("ElevenLabs answered with error 500: Internal Server Error".into())));

        // An answer that repeats the key does not carry it on.
        lab.server.respond(
            "/v1/text-to-speech/",
            422,
            &format!(r#"{{"detail":{{"status":"invalid","message":"voice not found for key {}"}}}}"#, FakeElevenLabs::KEY),
        );
        let e = lab.good().synthesize("Hi", "v1", &ElevenOpts::default()).unwrap_err();
        assert_eq!(e, TtsError::Refused("voice not found for key …".into()));

        let lines = logs().0.lock().unwrap().clone();
        assert!(lines.iter().any(|l| l.starts_with("ElevenLabs: ")), "the capture works");
        for line in &lines {
            assert!(!line.contains(FakeElevenLabs::KEY) && !line.contains(wrong), "a log line has the key: {line}");
        }
    }

    #[test]
    fn network_failures() {
        let lab = Lab::new();
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let client = ElevenLabs::new(&lab.curl, &format!("http://{closed}"), FakeElevenLabs::KEY, lab.tmp.path());
        let e = client.voices().unwrap_err();
        assert_eq!(e, TtsError::Network("no connection to ElevenLabs".into()));
        assert_eq!(e.to_string(), "cannot reach the speech service: no connection to ElevenLabs");

        let missing = ElevenLabs::new(lab.tmp.path().join("no-curl"), &lab.server.url(), FakeElevenLabs::KEY, lab.tmp.path());
        assert!(matches!(missing.voices(), Err(TtsError::Network(m)) if m.contains("cannot run")));

        lab.server.respond("/v1/models", 200, "<html>");
        assert!(matches!(lab.good().models(), Err(TtsError::Protocol(_))));
        lab.server.respond("/v1/text-to-speech/", 200, r#"{"alignment":{}}"#);
        assert_eq!(lab.good().synthesize("Hi", "v1", &ElevenOpts::default()), Err(TtsError::Protocol("ElevenLabs sent no audio".into())));
    }

    #[test]
    fn helpers() {
        assert_eq!(split_status(b"{}\n200"), Some((&b"{}"[..], 200)));
        assert_eq!(split_status(b"a\nb\n404"), Some((&b"a\nb"[..], 404)));
        assert_eq!(split_status(b"\n000"), Some((&b""[..], 0)));
        assert_eq!(split_status(b"no status"), None);
        assert_eq!(percent_encode("page 2/next+ü"), "page%202%2Fnext%2B%C3%BC");
        assert_eq!(config_escape(r#"a"b\c"#), r#"a\"b\\c"#);
        assert!(same_language("bs", "bs-BA") && same_language("EN", "en") && !same_language("en", "es"));
        assert_eq!(seconds_to_ms(1.2345), 1235);
        assert_eq!(seconds_to_ms(-1.0), 0);
        assert_eq!(seconds_to_ms(f64::NAN), 0);
        let words = words_from_alignment(
            &json!({"characters": ["a", "b", " ", " ", "c"], "character_start_times_seconds": [0.0, 0.1], "character_end_times_seconds": [0.1]}),
        );
        assert_eq!(words, [WordTiming { text: "ab".into(), start_ms: 0, end_ms: 100 }, WordTiming { text: "c".into(), start_ms: 100, end_ms: 100 }]);
        assert!(words_from_alignment(&json!({})).is_empty());
    }
}
