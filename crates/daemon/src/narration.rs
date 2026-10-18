//! The narrator (`tts.*`): CraftCrew speaks a text through Edge TTS or ElevenLabs
//! (`craftcrew_tts`) and writes a WAV, with SRT subtitles, into a folder.
//!
//! Clients are made from `[narration]` at every call, so a changed setting counts at once. The
//! ElevenLabs key is read from `~/.craftcrew/tokens/elevenlabs` here and never leaves the daemon:
//! answers carry it only masked, the audit only masked, the log not at all.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};

use craftcrew_core::config::{self, Narration};
use craftcrew_core::db::now_ms;
use craftcrew_core::paths::Dir;
use craftcrew_proto::ipc::{EdgeStatus, ElevenLabsStatus, NarrationHealth, Said, SayRequest, TtsPreview, TtsStatus};
use craftcrew_proto::{TtsCredits, TtsLanguage, TtsModel, TtsProvider, TtsVoice};
use craftcrew_tts::audio::{self, AudioTools};
use craftcrew_tts::edge::Edge;
use craftcrew_tts::elevenlabs::{ElevenLabs, ElevenOpts};
use craftcrew_tts::{AudioFormat, Synthesis, TtsError, key, srt};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Daemon;

/// How long a voice list (or the ElevenLabs models) is kept.
const VOICES_TTL_MS: i64 = 24 * 3600 * 1000;
/// How long the ElevenLabs credits are kept before `tts.status` asks again.
const CREDITS_TTL_MS: i64 = 10 * 60 * 1000;
/// Most characters of a preview.
const PREVIEW_MAX_CHARS: usize = 300;
/// Edge's MP3 is 48 kbit/s: 6 bytes a millisecond.
const MP3_BYTES_PER_MS: u64 = 6;

/// What the narrator remembers while the daemon runs.
#[derive(Default)]
pub(crate) struct State {
    /// The ElevenLabs credits and when they were asked (or why asking failed).
    credits: Mutex<Option<(i64, Result<TtsCredits, String>)>>,
    /// How the last Edge TTS call went; `None` before the first.
    edge_last: Mutex<Option<Result<(), String>>>,
    /// The process group of the preview playing now.
    preview: Mutex<Option<u32>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The system tools: `CRAFTCREW_AFCONVERT` / `CRAFTCREW_AFPLAY` replace them in tests, like
/// `CRAFTCREW_CURL` for `curl`.
pub(crate) fn audio_tools() -> AudioTools {
    let tool = |env: &str, default: PathBuf| std::env::var_os(env).filter(|v| !v.is_empty()).map_or(default, Into::into);
    let system = AudioTools::system();
    AudioTools { afconvert: tool("CRAFTCREW_AFCONVERT", system.afconvert), afplay: tool("CRAFTCREW_AFPLAY", system.afplay) }
}

fn narration_config(d: &Daemon) -> Result<Narration, String> {
    Ok(config::load_config(&d.paths).map_err(|e| e.to_string())?.narration)
}

/// `~/.craftcrew/cache/tts`.
fn cache_dir(d: &Daemon) -> PathBuf {
    d.paths.dir(Dir::Cache).join("tts")
}

fn tokens_dir(d: &Daemon) -> PathBuf {
    d.paths.dir(Dir::Tokens)
}

fn edge(config: &Narration) -> Edge {
    Edge::new(crate::updates::curl(), &config.edge.url, &config.edge.voices_url, &config.edge.client_version)
}

fn elevenlabs(d: &Daemon, config: &Narration) -> Result<ElevenLabs, String> {
    let key = key::read_key(&tokens_dir(d)).map_err(|e| e.to_string())?.ok_or_else(|| TtsError::NoKey.to_string())?;
    Ok(ElevenLabs::new(crate::updates::curl(), &config.elevenlabs.url, &key, cache_dir(d)))
}

/// Remember how an Edge call went, for `tts.status` and `doctor`.
fn note_edge<T>(d: &Daemon, result: &Result<T, TtsError>) {
    *lock(&d.narration.edge_last) = Some(result.as_ref().map(|_| ()).map_err(ToString::to_string));
}

// ---- status -------------------------------------------------------------------------------

/// `tts.status`: the default provider, both providers' settings, the key (masked) and the
/// credits (asked again with `refresh`, or when the last answer is older than 10 minutes).
pub(crate) fn status(d: &Daemon, refresh: bool) -> Result<TtsStatus, String> {
    let config = narration_config(d)?;
    let key = key::read_key(&tokens_dir(d)).map_err(|e| e.to_string())?;
    let (credits, problem) = match &key {
        None => (None, None),
        Some(_) => match credits(d, &config, refresh) {
            Ok(c) => (Some(c), None),
            Err(e) => (None, Some(e)),
        },
    };
    let edge_problem = lock(&d.narration.edge_last).as_ref().and_then(|r| r.as_ref().err().cloned());
    let el = &config.elevenlabs;
    let text = |s: &str| (!s.trim().is_empty()).then(|| s.trim().to_owned());
    Ok(TtsStatus {
        default_provider: config.provider,
        edge: EdgeStatus { voice: config.edge.voice.clone(), language: config.edge.language.clone(), problem: edge_problem },
        elevenlabs: ElevenLabsStatus {
            key_set: key.is_some(),
            key_masked: key.as_deref().map(key::masked),
            voice: text(&el.voice),
            voice_name: text(&el.voice_name),
            model: el.model.clone(),
            language: text(&el.language),
            credits,
            problem,
        },
    })
}

fn credits(d: &Daemon, config: &Narration, refresh: bool) -> Result<TtsCredits, String> {
    let now = now_ms();
    if !refresh
        && let Some((at, cached)) = lock(&d.narration.credits).as_ref()
        && now - at < CREDITS_TTL_MS
    {
        return cached.clone();
    }
    let asked = elevenlabs(d, config).and_then(|c| c.subscription().map_err(|e| e.to_string()));
    *lock(&d.narration.credits) = Some((now, asked.clone()));
    asked
}

/// `doctor`: the narrator in a few facts, without asking any service.
pub(crate) fn health(d: &Daemon) -> NarrationHealth {
    let edge = lock(&d.narration.edge_last).clone();
    let tools = audio_tools();
    NarrationHealth {
        edge_ok: edge.as_ref().map(Result::is_ok),
        edge_problem: edge.and_then(Result::err),
        elevenlabs_key_set: key::read_key(&tokens_dir(d)).ok().flatten().is_some(),
        afconvert: tools.afconvert.is_file(),
        afplay: tools.afplay.is_file(),
    }
}

// ---- voices, languages, models ------------------------------------------------------------

/// What `cache/tts/<provider>-voices.json` holds.
#[derive(Serialize, Deserialize)]
struct Cached<T> {
    fetched_at: i64,
    data: T,
}

/// `data` from `file` when it is younger than a day (and `refresh` is off), otherwise fetched and
/// stored. When fetching fails, an older copy is better than nothing (unless `refresh` asked).
fn cached<T: Serialize + DeserializeOwned>(file: &Path, refresh: bool, fetch: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let stored: Option<Cached<T>> = fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let now = now_ms();
    let stored = match stored {
        Some(c) if !refresh && now - c.fetched_at < VOICES_TTL_MS => return Ok(c.data),
        other => other,
    };
    match fetch() {
        Ok(data) => {
            let fresh = Cached { fetched_at: now, data };
            if let Err(e) = write_json(file, &fresh) {
                log::warn!("narrator: cannot keep {}: {e}", file.display());
            }
            Ok(fresh.data)
        }
        Err(e) => match stored {
            Some(old) if !refresh => {
                log::warn!("narrator: {e}; using the list from {}", craftcrew_core::time::utc_minute(old.fetched_at));
                Ok(old.data)
            }
            _ => Err(e),
        },
    }
}

fn write_json<T: Serialize>(file: &Path, value: &T) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, file).map_err(|e| e.to_string())
}

fn voices_file(d: &Daemon, provider: TtsProvider) -> PathBuf {
    cache_dir(d).join(format!("{provider}-voices.json"))
}

/// Edge's voices with their languages (one request gives both).
fn edge_catalog(d: &Daemon, config: &Narration, refresh: bool) -> Result<(Vec<TtsVoice>, Vec<TtsLanguage>), String> {
    cached(&voices_file(d, TtsProvider::Edge), refresh, || {
        let result = edge(config).catalog();
        note_edge(d, &result);
        result.map_err(|e| e.to_string())
    })
}

fn elevenlabs_voices(d: &Daemon, config: &Narration, refresh: bool) -> Result<Vec<TtsVoice>, String> {
    cached(&voices_file(d, TtsProvider::ElevenLabs), refresh, || elevenlabs(d, config)?.voices().map_err(|e| e.to_string()))
}

fn elevenlabs_models(d: &Daemon, config: &Narration, refresh: bool) -> Result<Vec<TtsModel>, String> {
    cached(&cache_dir(d).join("elevenlabs-models.json"), refresh, || elevenlabs(d, config)?.models().map_err(|e| e.to_string()))
}

/// `tts.voices`: a provider's voices (kept a day), those that speak `language` when given.
pub(crate) fn voices(d: &Daemon, provider: Option<TtsProvider>, language: Option<&str>, refresh: bool) -> Result<Vec<TtsVoice>, String> {
    let config = narration_config(d)?;
    let provider = provider.unwrap_or(config.provider);
    let all = match provider {
        TtsProvider::Edge => edge_catalog(d, &config, refresh)?.0,
        TtsProvider::ElevenLabs => elevenlabs_voices(d, &config, refresh)?,
    };
    let language = language.map(str::trim).filter(|l| !l.is_empty());
    Ok(match language {
        None => all,
        Some(language) => all.into_iter().filter(|v| speaks(provider, v, language)).collect(),
    })
}

/// Edge: the voice's locale starts with `language` (`bs` or `bs-BA`); ElevenLabs: the voice lists
/// it, or lists nothing (multilingual).
fn speaks(provider: TtsProvider, voice: &TtsVoice, language: &str) -> bool {
    match provider {
        TtsProvider::Edge => voice.locale.as_deref().is_some_and(|l| l.to_ascii_lowercase().starts_with(&language.to_ascii_lowercase())),
        TtsProvider::ElevenLabs => voice.languages.is_empty() || voice.languages.iter().any(|l| same_language(l, language)),
    }
}

/// `bs` matches `bs`, `BS` and `bs-BA`.
fn same_language(a: &str, b: &str) -> bool {
    let primary = |s: &str| s.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
    a.eq_ignore_ascii_case(b) || primary(a) == primary(b)
}

/// `tts.languages`: Edge's from its voices, ElevenLabs' from `narration.elevenlabs.model`.
pub(crate) fn languages(d: &Daemon, provider: Option<TtsProvider>, refresh: bool) -> Result<Vec<TtsLanguage>, String> {
    let config = narration_config(d)?;
    match provider.unwrap_or(config.provider) {
        TtsProvider::Edge => Ok(edge_catalog(d, &config, refresh)?.1),
        TtsProvider::ElevenLabs => {
            let models = elevenlabs_models(d, &config, refresh)?;
            Ok(models.into_iter().find(|m| m.id == config.elevenlabs.model).map(|m| m.languages).unwrap_or_default())
        }
    }
}

/// `tts.models`: ElevenLabs' models that speak text.
pub(crate) fn models(d: &Daemon, refresh: bool) -> Result<Vec<TtsModel>, String> {
    let config = narration_config(d)?;
    elevenlabs_models(d, &config, refresh)
}

// ---- the key ------------------------------------------------------------------------------

/// `tts.set_key`: the key is tried first (ElevenLabs' subscription); only a key ElevenLabs takes
/// is stored. The voice lists of the old account go.
pub(crate) fn set_key(d: &Daemon, key: &str) -> Result<TtsStatus, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err(TtsError::EmptyKey.to_string());
    }
    let config = narration_config(d)?;
    let client = ElevenLabs::new(crate::updates::curl(), &config.elevenlabs.url, key, cache_dir(d));
    let credits = client.subscription().map_err(|e| match e {
        TtsError::BadKey => "ElevenLabs refused the key: it was not saved; check that you copied all of it".to_owned(),
        other => format!("the key could not be checked, so it was not saved: {other}"),
    })?;
    key::write_key(&tokens_dir(d), key).map_err(|e| e.to_string())?;
    *lock(&d.narration.credits) = Some((now_ms(), Ok(credits)));
    forget_elevenlabs_lists(d);
    d.db.with(|c| craftcrew_core::repo::insert_audit(c, "tts_key", None, &json!({"action": "set", "masked": key::masked(key)})))
        .map_err(|e| e.to_string())?;
    log::info!("narrator: the ElevenLabs key was saved");
    status(d, false)
}

/// `tts.clear_key`.
pub(crate) fn clear_key(d: &Daemon) -> Result<TtsStatus, String> {
    let removed = key::delete_key(&tokens_dir(d)).map_err(|e| e.to_string())?;
    *lock(&d.narration.credits) = None;
    forget_elevenlabs_lists(d);
    d.db.with(|c| craftcrew_core::repo::insert_audit(c, "tts_key", None, &json!({"action": "clear"}))).map_err(|e| e.to_string())?;
    log::info!("narrator: the ElevenLabs key was {}", if removed { "removed" } else { "not set" });
    status(d, false)
}

fn forget_elevenlabs_lists(d: &Daemon) {
    for file in [voices_file(d, TtsProvider::ElevenLabs), cache_dir(d).join("elevenlabs-models.json")] {
        let _ = fs::remove_file(file);
    }
}

// ---- speaking -----------------------------------------------------------------------------

/// Speak `req` and write `<out_dir>/<name>.wav` (or `.mp3` when `afconvert` fails) and
/// `<name>.srt` when the provider told when the words are heard. An existing file is never
/// replaced: the name gets `-2`, `-3`, ….
pub(crate) fn synthesize_to(d: &Daemon, req: &SayRequest, out_dir: &Path, name: &str) -> Result<Said, String> {
    let config = narration_config(d)?;
    let text = req.text.trim();
    let chars = text.chars().count();
    if chars == 0 {
        return Err("there is no text to speak".into());
    }
    let max = usize::try_from(config.max_chars).unwrap_or(usize::MAX);
    if chars > max {
        return Err(TtsError::TooLong { max }.to_string());
    }
    let provider = req.provider.unwrap_or(config.provider);
    let given = |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
    let (synthesis, voice, language) = match provider {
        TtsProvider::Edge => {
            let language = given(&req.language);
            let voice = match given(&req.voice) {
                Some(voice) => voice,
                None => edge_voice_for(d, &config, language.as_deref())?,
            };
            let result = edge(&config).synthesize(text, &voice, &config.edge.rate, &config.edge.pitch);
            note_edge(d, &result);
            let language = language.or_else(|| voice_locale(&voice));
            (result.map_err(|e| e.to_string())?, voice, language)
        }
        TtsProvider::ElevenLabs => {
            let el = &config.elevenlabs;
            let voice = given(&req.voice)
                .or_else(|| given(&Some(el.voice.clone())))
                .ok_or("no ElevenLabs voice is chosen: choose one in Settings › Narrator (or narration.elevenlabs.voice)")?;
            let language = given(&req.language).or_else(|| given(&Some(el.language.clone())));
            let model_languages = elevenlabs_models(d, &config, false).ok().map(|models| {
                models.into_iter().find(|m| m.id == el.model).map(|m| m.languages.into_iter().map(|l| l.code).collect()).unwrap_or_default()
            });
            let opts = ElevenOpts {
                model: el.model.clone(),
                language: language.clone(),
                stability: el.stability,
                similarity: el.similarity,
                speed: el.speed,
                max_chars: max,
                model_languages,
            };
            let synthesis = elevenlabs(d, &config)?.synthesize(text, &voice, &opts).map_err(|e| e.to_string())?;
            // The credits changed.
            *lock(&d.narration.credits) = None;
            (synthesis, voice, language)
        }
    };
    let (audio, srt, duration_ms, note) = write_files(&synthesis, out_dir, name)?;
    log::info!("narrator: {provider} spoke {chars} characters into {}", audio.display());
    Ok(Said { audio, srt, duration_ms, provider, voice, language, chars, note })
}

/// Edge's voice for `language`: the configured one when it speaks it (or no language is asked),
/// otherwise the first voice of that language.
fn edge_voice_for(d: &Daemon, config: &Narration, language: Option<&str>) -> Result<String, String> {
    let configured = config.edge.voice.trim();
    let Some(language) = language else {
        return if configured.is_empty() { Err("no Edge TTS voice is set (narration.edge.voice)".into()) } else { Ok(configured.to_owned()) };
    };
    if !configured.is_empty() && configured.to_ascii_lowercase().starts_with(&language.to_ascii_lowercase()) {
        return Ok(configured.to_owned());
    }
    let (voices, _) = edge_catalog(d, config, false)?;
    voices
        .into_iter()
        .find(|v| speaks(TtsProvider::Edge, v, language))
        .map(|v| v.id)
        .ok_or_else(|| format!("no Edge TTS voice speaks \"{language}\" (`craftcrew tts languages --provider edge` lists them)"))
}

/// `bs-BA-VesnaNeural` → `bs-BA`.
fn voice_locale(voice: &str) -> Option<String> {
    let mut parts = voice.split('-');
    let (lang, region) = (parts.next()?, parts.next()?);
    parts.next()?;
    Some(format!("{lang}-{region}"))
}

/// The audio file, the subtitles, the length and a note when the WAV could not be made.
fn write_files(synthesis: &Synthesis, out_dir: &Path, name: &str) -> Result<(PathBuf, Option<PathBuf>, u64, Option<String>), String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;
    let stem = free_stem(out_dir, &clean_name(name))?;
    let path = |ext: &str| out_dir.join(format!("{stem}.{ext}"));
    let (audio, duration_ms, note) = match synthesis.format {
        AudioFormat::Pcm16 { sample_rate } => {
            let wav = audio::wav_from_pcm16(&synthesis.audio, sample_rate, 1);
            let file = path("wav");
            write_new(&file, &wav)?;
            (file, audio::wav_duration_ms(&wav).unwrap_or(0), None)
        }
        AudioFormat::Mp3 => {
            let mp3 = path("mp3");
            let wav = path("wav");
            write_new(&mp3, &synthesis.audio)?;
            let estimate = u64::try_from(synthesis.audio.len()).unwrap_or(u64::MAX) / MP3_BYTES_PER_MS;
            match audio::to_wav(&audio_tools(), &mp3, &wav) {
                Ok(()) => {
                    let _ = fs::remove_file(&mp3);
                    let duration = fs::read(&wav).ok().and_then(|b| audio::wav_duration_ms(&b)).unwrap_or(estimate);
                    (wav, duration, None)
                }
                Err(e) => {
                    let _ = fs::remove_file(&wav);
                    log::warn!("narrator: {e}");
                    (mp3, estimate, Some(format!("no WAV: {e}; the narration is an MP3, which the apps import too")))
                }
            }
        }
    };
    let srt = if synthesis.words.is_empty() {
        None
    } else {
        let file = path("srt");
        write_new(&file, srt::srt_from_words(&synthesis.words, srt::MAX_CHARS, srt::MAX_MS).as_bytes())?;
        Some(file)
    };
    Ok((audio, srt, duration_ms, note))
}

/// A file name of letters, digits, `-`, `_` and `.`, without a `.wav`/`.mp3`/`.srt` ending.
fn clean_name(name: &str) -> String {
    let name = name.trim();
    let name = [".wav", ".mp3", ".srt"].iter().find_map(|ext| name.strip_suffix(ext)).unwrap_or(name);
    let clean: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' }).collect();
    let clean = clean.trim_matches(['.', '-']);
    if clean.is_empty() { "narration".to_owned() } else { clean.to_owned() }
}

/// `name`, or `name-2`, `name-3`, … : the first for which no `.wav`, `.mp3` or `.srt` exists.
fn free_stem(dir: &Path, name: &str) -> Result<String, String> {
    for n in 1..1000 {
        let stem = if n == 1 { name.to_owned() } else { format!("{name}-{n}") };
        if ["wav", "mp3", "srt"].iter().all(|ext| !dir.join(format!("{stem}.{ext}")).exists()) {
            return Ok(stem);
        }
    }
    Err(format!("{}: no free name for {name}", dir.display()))
}

/// Write a file that must not exist yet.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let err = |e: std::io::Error| format!("cannot write {}: {e}", path.display());
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| if e.kind() == ErrorKind::AlreadyExists { format!("{} already exists", path.display()) } else { err(e) })?;
    file.write_all(bytes).map_err(err)
}

/// `tts.say`: speak into `out` (default `~/CraftCrew/narration/`) and write it to the audit.
pub(crate) fn say(d: &Daemon, req: &SayRequest, out: Option<&Path>, name: Option<&str>) -> Result<Said, String> {
    let out_dir = match out {
        Some(dir) => craftcrew_core::paths::expand_tilde(dir, &craftcrew_core::paths::user_home().map_err(|e| e.to_string())?),
        None => d.paths.workspace().join("narration"),
    };
    let said = synthesize_to(d, req, &out_dir, name.unwrap_or("narration"))?;
    d.db.with(|c| {
        craftcrew_core::repo::insert_audit(
            c,
            "narrate",
            None,
            &json!({"provider": said.provider, "voice": said.voice, "chars": said.chars, "file": said.audio}),
        )
    })
    .map_err(|e| e.to_string())?;
    Ok(said)
}

// ---- previews -----------------------------------------------------------------------------

/// The sentence a voice is heard with when no text is given.
fn preview_text(language: Option<&str>) -> &'static str {
    let primary = language.and_then(|l| l.split(['-', '_']).next()).map(str::to_ascii_lowercase);
    match primary.as_deref() {
        Some("bs" | "sr" | "hr") => "Zdravo, ja ću biti narator vašeg videa.",
        _ => "Hello, I will be the narrator of your video.",
    }
}

/// `tts.preview`: hear a voice. An ElevenLabs voice without `text` plays its sample
/// (`preview_url`, no credits); otherwise a short text is spoken. It plays with `afplay` in the
/// background; a new preview stops the one before.
pub(crate) fn preview(
    d: &Daemon,
    provider: Option<TtsProvider>,
    voice: Option<String>,
    language: Option<String>,
    text: Option<String>,
) -> Result<TtsPreview, String> {
    stop_preview(d);
    let config = narration_config(d)?;
    let provider = provider.unwrap_or(config.provider);
    let dir = cache_dir(d).join("preview");
    let text = text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
    let sample = provider == TtsProvider::ElevenLabs && text.is_none();
    let file = if sample {
        let voice = voice
            .filter(|v| !v.trim().is_empty())
            .or_else(|| (!config.elevenlabs.voice.trim().is_empty()).then(|| config.elevenlabs.voice.trim().to_owned()))
            .ok_or("no ElevenLabs voice is chosen to preview")?;
        let found =
            elevenlabs_voices(d, &config, false)?.into_iter().find(|v| v.id == voice).ok_or_else(|| format!("no ElevenLabs voice \"{voice}\""))?;
        let url = found.preview_url.ok_or_else(|| format!("{} has no sample; give a text to hear it", found.name))?;
        download_sample(&url, &dir)?
    } else {
        let _ = fs::remove_dir_all(&dir);
        let text: String = text.unwrap_or_else(|| preview_text(language.as_deref()).to_owned()).chars().take(PREVIEW_MAX_CHARS).collect();
        let req = SayRequest { text, provider: Some(provider), voice, language };
        synthesize_to(d, &req, &dir, "preview")?.audio
    };
    play(d, &file)?;
    Ok(TtsPreview { file, sample })
}

/// `curl` the voice's sample into `dir/sample.mp3`.
fn download_sample(url: &str, dir: &Path) -> Result<PathBuf, String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(format!("the voice's sample is not a web address: {url}"));
    }
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let file = dir.join("sample.mp3");
    let out = Command::new(crate::updates::curl())
        .args(["-fsSL", "--max-time", "60", "-o"])
        .arg(&file)
        .arg(url)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run curl: {e}"))?;
    if !out.status.success() {
        return Err(format!("the voice's sample could not be downloaded: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(file)
}

/// `afplay <file>` in its own process group, waited for on a thread.
fn play(d: &Daemon, file: &Path) -> Result<(), String> {
    use std::os::unix::process::CommandExt as _;
    let tools = audio_tools();
    let mut child = Command::new(&tools.afplay)
        .arg(file)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot run {}: {e}", tools.afplay.display()))?;
    let pid = child.id();
    *lock(&d.narration.preview) = Some(pid);
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// `tts.preview_stop` (and before a new preview): stop the preview playing now.
pub(crate) fn stop_preview(d: &Daemon) -> bool {
    let Some(pid) = lock(&d.narration.preview).take() else { return false };
    let Some(group) = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw) else { return false };
    rustix::process::kill_process_group(group, rustix::process::Signal::TERM).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_clean_and_never_taken() {
        assert_eq!(clean_name("intro"), "intro");
        assert_eq!(clean_name(" scene 1/voice.wav "), "scene-1-voice");
        assert_eq!(clean_name("../../etc"), "etc");
        assert_eq!(clean_name("  "), "narration");
        assert_eq!(clean_name("glas-čćž"), "glas-čćž");

        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(free_stem(tmp.path(), "intro").unwrap(), "intro");
        fs::write(tmp.path().join("intro.srt"), "").unwrap();
        assert_eq!(free_stem(tmp.path(), "intro").unwrap(), "intro-2");
        fs::write(tmp.path().join("intro-2.mp3"), "").unwrap();
        assert_eq!(free_stem(tmp.path(), "intro").unwrap(), "intro-3");
        assert!(write_new(&tmp.path().join("intro.srt"), b"x").unwrap_err().contains("already exists"));
    }

    #[test]
    fn languages_match() {
        let edge = TtsVoice { id: "bs-BA-VesnaNeural".into(), locale: Some("bs-BA".into()), ..TtsVoice::default() };
        assert!(speaks(TtsProvider::Edge, &edge, "bs"));
        assert!(speaks(TtsProvider::Edge, &edge, "BS-ba"));
        assert!(!speaks(TtsProvider::Edge, &edge, "en"));
        let multi = TtsVoice { id: "x".into(), ..TtsVoice::default() };
        assert!(speaks(TtsProvider::ElevenLabs, &multi, "bs"), "a voice without languages speaks all");
        let english = TtsVoice { id: "y".into(), languages: vec!["en".into()], ..TtsVoice::default() };
        assert!(speaks(TtsProvider::ElevenLabs, &english, "en-US"));
        assert!(!speaks(TtsProvider::ElevenLabs, &english, "bs"));
        assert_eq!(voice_locale("sr-RS-SophieNeural").as_deref(), Some("sr-RS"));
        assert_eq!(voice_locale("21m00Tcm4TlvDq8ikWAM"), None);
        assert_eq!(preview_text(Some("bs-BA")), "Zdravo, ja ću biti narator vašeg videa.");
        assert_eq!(preview_text(Some("hr")), "Zdravo, ja ću biti narator vašeg videa.");
        assert_eq!(preview_text(None), "Hello, I will be the narrator of your video.");
    }

    #[test]
    fn the_cache_keeps_a_day_and_refresh_asks_again() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("tts/edge-voices.json");
        let calls = std::cell::Cell::new(0);
        let fetch = || {
            calls.set(calls.get() + 1);
            Ok(vec![calls.get()])
        };
        assert_eq!(cached(&file, false, fetch).unwrap(), [1]);
        assert_eq!(cached(&file, false, fetch).unwrap(), [1], "from the file");
        assert_eq!(cached(&file, true, fetch).unwrap(), [2]);
        // A day old: asked again; when that fails, the old list still serves.
        write_json(&file, &Cached { fetched_at: now_ms() - VOICES_TTL_MS - 1, data: vec![7] }).unwrap();
        assert_eq!(cached(&file, false, || Err::<Vec<i32>, _>("offline".to_owned())).unwrap(), [7]);
        assert_eq!(cached(&file, true, || Err::<Vec<i32>, _>("offline".to_owned())), Err("offline".to_owned()));
        assert_eq!(cached(&file, false, fetch).unwrap(), [3]);
    }
}
