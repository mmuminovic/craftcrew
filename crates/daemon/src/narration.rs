//! The narrator (`tts.*`): CraftCrew speaks a text through Edge TTS or ElevenLabs
//! (`craftcrew_tts`) and writes a WAV, with SRT subtitles and the words' timings
//! (`<name>.words.json`), into a folder.
//!
//! Clients are made from `[narration]` at every call, so a changed setting counts at once. The
//! ElevenLabs key is read from `~/.craftcrew/tokens/elevenlabs` here and never leaves the daemon:
//! answers carry it only masked, the audit only masked, the log not at all.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use craftcrew_core::config::{self, Narration};
use craftcrew_core::db::now_ms;
use craftcrew_core::hub::NarrateArgs;
use craftcrew_core::paths::Dir;
use craftcrew_proto::captions::Words;
use craftcrew_proto::ipc::{EdgeStatus, ElevenLabsStatus, NarrationHealth, Said, SayRequest, TtsPreview, TtsStatus};
use craftcrew_proto::{Narrator, TtsCredits, TtsLanguage, TtsModel, TtsProvider, TtsVoice};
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
/// How often the player of a preview is looked at, to notice that it ended.
const PREVIEW_WATCH: Duration = Duration::from_millis(200);

/// What the narrator remembers while the daemon runs.
#[derive(Default)]
pub(crate) struct State {
    /// The ElevenLabs credits and when they were asked (or why asking failed).
    credits: Mutex<Option<(i64, Result<TtsCredits, String>)>>,
    /// How the last Edge TTS call went; `None` before the first.
    edge_last: Mutex<Option<Result<(), String>>>,
    /// The player of the preview heard now ([`PreviewSlot`]); empty once it ended.
    preview: PreviewSlot,
}

/// The player (`afplay`) of the preview heard now. Its process is kept, not its id, and it is
/// reaped only by whoever holds it: while it is here its process id still names it, so a signal
/// to its group can never reach a process the system gave the same id later.
type PreviewSlot = Arc<Mutex<Option<Child>>>;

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

fn elevenlabs(d: &Daemon, config: &Narration) -> Result<ElevenLabs, TtsError> {
    let key = key::read_key(&tokens_dir(d))?.ok_or(TtsError::NoKey)?;
    Ok(ElevenLabs::new(crate::updates::curl(), &config.elevenlabs.url, &key, cache_dir(d)))
}

/// Why a narration failed: a provider's own error, or anything else.
#[derive(Debug)]
pub(crate) enum SayError {
    Provider(TtsProvider, TtsError),
    Other(String),
}

impl std::fmt::Display for SayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Provider(_, e) => write!(f, "{e}"),
            Self::Other(m) => f.write_str(m),
        }
    }
}

impl From<String> for SayError {
    fn from(m: String) -> Self {
        Self::Other(m)
    }
}

impl From<&str> for SayError {
    fn from(m: &str) -> Self {
        Self::Other(m.to_owned())
    }
}

impl SayError {
    /// For an agent: what went wrong and what to tell the user (or do instead).
    pub(crate) fn for_agent(&self) -> String {
        use TtsProvider::{Edge, ElevenLabs};
        let instead = |p: TtsProvider| match p {
            Edge => ", or with an ElevenLabs key (Settings › Narrator) use provider elevenlabs",
            ElevenLabs => ", or use provider edge",
        };
        match self {
            Self::Provider(ElevenLabs, TtsError::NoKey | TtsError::EmptyKey) => {
                "ElevenLabs has no key: ask the user to add it in Settings › Narrator, or use provider edge.".to_owned()
            }
            Self::Provider(ElevenLabs, TtsError::BadKey) => {
                "ElevenLabs refused its key: ask the user to check it in Settings › Narrator, or use provider edge.".to_owned()
            }
            Self::Provider(ElevenLabs, TtsError::Quota(m)) => {
                format!(
                    "ElevenLabs' characters for this month are used up ({m}): tell the user (they can add more on elevenlabs.io), or use provider edge."
                )
            }
            Self::Provider(p, TtsError::RateLimited) => format!("{} is busy: try again in a moment{}.", p.display_name(), instead(*p)),
            Self::Provider(Edge, TtsError::Refused(m)) => {
                format!("Edge TTS refused the request ({m}). Tell the user (Microsoft may have changed its free service){}.", instead(Edge))
            }
            Self::Provider(p, TtsError::Network(m)) => {
                format!("{} could not be reached ({m}): try again; tell the user if it goes on{}.", p.display_name(), instead(*p))
            }
            Self::Provider(_, TtsError::TooLong { max }) => {
                format!("The text is too long for one narration (at most {max} characters): split it into several clips.")
            }
            Self::Provider(p, other) => format!("{} failed: {other}. Tell the user{}.", p.display_name(), instead(*p)),
            Self::Other(m) => m.clone(),
        }
    }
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
    let asked = elevenlabs(d, config).and_then(|c| c.subscription()).map_err(|e| e.to_string());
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
    cached(&voices_file(d, TtsProvider::ElevenLabs), refresh, || elevenlabs(d, config).and_then(|c| c.voices()).map_err(|e| e.to_string()))
}

fn elevenlabs_models(d: &Daemon, config: &Narration, refresh: bool) -> Result<Vec<TtsModel>, String> {
    cached(&cache_dir(d).join("elevenlabs-models.json"), refresh, || elevenlabs(d, config).and_then(|c| c.models()).map_err(|e| e.to_string()))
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
        Some(language) => of_language(provider, all, language),
    })
}

/// The voices for `language`. Edge: those of its locale. ElevenLabs: all of them, since every
/// voice speaks every language of a multilingual model, those that list it first (they sound
/// most native).
fn of_language(provider: TtsProvider, voices: Vec<TtsVoice>, language: &str) -> Vec<TtsVoice> {
    match provider {
        TtsProvider::Edge => voices.into_iter().filter(|v| speaks(provider, v, language)).collect(),
        TtsProvider::ElevenLabs => {
            let (native, other): (Vec<_>, Vec<_>) = voices.into_iter().partition(|v| v.languages.iter().any(|l| same_language(l, language)));
            native.into_iter().chain(other).collect()
        }
    }
}

/// The ElevenLabs model for `language`: the settings' `configured` one when it speaks it (or no
/// language is asked, or the models are not known), otherwise the first of `models` that does,
/// with a note saying so. Also the languages of the model, when known.
fn model_for(models: Option<&[TtsModel]>, configured: &str, language: Option<&str>) -> (String, Option<Vec<String>>, Option<String>) {
    let codes = |m: &TtsModel| m.languages.iter().map(|l| l.code.clone()).collect::<Vec<_>>();
    let Some(models) = models else { return (configured.to_owned(), None, None) };
    let speaks_it = |m: &TtsModel| language.is_some_and(|l| m.languages.iter().any(|x| same_language(&x.code, l)));
    let current = models.iter().find(|m| m.id == configured);
    if let Some(language) = language
        && !current.is_some_and(speaks_it)
        && let Some(other) = models.iter().find(|m| speaks_it(m))
    {
        let note = format!("{configured} does not speak \"{language}\", so {} spoke it", other.id);
        return (other.id.clone(), Some(codes(other)), Some(note));
    }
    (configured.to_owned(), Some(current.map(codes).unwrap_or_default()), None)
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

/// Speak `req` and write `<out_dir>/<name>.wav` (or `.mp3` when neither FFmpeg nor `afconvert`
/// could make the WAV) and
/// `<name>.srt` when the provider told when the words are heard. An existing file is never
/// replaced: the name gets `-2`, `-3`, ….
pub(crate) fn synthesize_to(d: &Daemon, req: &SayRequest, out_dir: &Path, name: &str) -> Result<Said, SayError> {
    let config = narration_config(d)?;
    let text = req.text.trim();
    let chars = text.chars().count();
    if chars == 0 {
        return Err("there is no text to speak".into());
    }
    let max = usize::try_from(config.max_chars).unwrap_or(usize::MAX);
    if chars > max {
        return Err(SayError::Provider(req.provider.unwrap_or(config.provider), TtsError::TooLong { max }));
    }
    let provider = req.provider.unwrap_or(config.provider);
    let given = |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
    // What the agent should know besides the files (another ElevenLabs model spoke).
    let mut note = None;
    let (synthesis, voice, language) = match provider {
        TtsProvider::Edge => {
            let language = given(&req.language);
            let voice = match given(&req.voice) {
                Some(voice) => voice_id(d, &config, provider, &voice),
                None => edge_voice_for(d, &config, language.as_deref())?,
            };
            let rate = given(&req.rate).unwrap_or_else(|| config.edge.rate.clone());
            let result = edge(&config).synthesize(text, &voice, &rate, &config.edge.pitch);
            note_edge(d, &result);
            let language = language.or_else(|| voice_locale(&voice));
            (result.map_err(|e| SayError::Provider(provider, e))?, voice, language)
        }
        TtsProvider::ElevenLabs => {
            let el = &config.elevenlabs;
            // Without a key nothing else matters.
            let client = elevenlabs(d, &config).map_err(|e| SayError::Provider(provider, e))?;
            let voice = match given(&req.voice) {
                Some(voice) => voice_id(d, &config, provider, &voice),
                None => given(&Some(el.voice.clone()))
                    .ok_or("no ElevenLabs voice is chosen: choose one in Settings › Narrator (or narration.elevenlabs.voice), or pass a voice")?,
            };
            let language = given(&req.language).or_else(|| given(&Some(el.language.clone())));
            let models = elevenlabs_models(d, &config, false).ok();
            let (model, model_languages, model_note) = model_for(models.as_deref(), &el.model, language.as_deref());
            note = model_note;
            let opts = ElevenOpts {
                model,
                language: language.clone(),
                stability: el.stability,
                similarity: el.similarity,
                speed: req.speed.unwrap_or(el.speed),
                max_chars: max,
                model_languages,
            };
            let synthesis = client.synthesize(text, &voice, &opts).map_err(|e| SayError::Provider(provider, e))?;
            // The credits changed.
            *lock(&d.narration.credits) = None;
            (synthesis, voice, language)
        }
    };
    // FFmpeg, where the dependency registry found it: only asked for when there is an MP3.
    let ffmpeg = || crate::deps::find(d, craftcrew_proto::deps::DepId::Ffmpeg).map(|found| found.path);
    let Files { audio, srt, words, duration_ms, note: file_note } = write_files(&synthesis, out_dir, name, language.as_deref(), &ffmpeg)?;
    let note = match (note, file_note) {
        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        (a, b) => a.or(b),
    };
    log::info!("narrator: {provider} spoke {chars} characters into {}", audio.display());
    Ok(Said { audio, srt, words, duration_ms, provider, voice, language, chars, note })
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

/// A voice the caller named: its id when the list has it by id or by its exact name (any case),
/// otherwise as given (the provider then says whether it knows it).
fn voice_id(d: &Daemon, config: &Narration, provider: TtsProvider, voice: &str) -> String {
    let voices = match provider {
        TtsProvider::Edge => edge_catalog(d, config, false).map(|(v, _)| v),
        TtsProvider::ElevenLabs => elevenlabs_voices(d, config, false),
    };
    let Ok(voices) = voices else { return voice.to_owned() };
    if voices.iter().any(|v| v.id == voice) {
        return voice.to_owned();
    }
    voices.into_iter().find(|v| v.name.eq_ignore_ascii_case(voice)).map_or_else(|| voice.to_owned(), |v| v.id)
}

/// The hub's `narrate`: the call's choices, then the task's narrator (its voice and language only
/// for its own provider), then the settings; into the task folder, written to the audit.
pub(crate) fn narrate_for_task(d: &Daemon, task_id: &str, narrator: Option<&Narrator>, args: &NarrateArgs, out_dir: &Path) -> Result<Said, String> {
    let req = with_narrator(args, narrator);
    let said = synthesize_to(d, &req, out_dir, &args.name).map_err(|e| e.for_agent())?;
    d.db.with(|c| {
        craftcrew_core::repo::insert_audit(
            c,
            "narrate",
            Some(task_id),
            &json!({"task": task_id, "provider": said.provider, "voice": said.voice, "chars": said.chars, "file": said.audio}),
        )
    })
    .map_err(|e| e.to_string())?;
    Ok(said)
}

fn with_narrator(args: &NarrateArgs, narrator: Option<&Narrator>) -> SayRequest {
    let provider = args.provider.or_else(|| narrator.map(|n| n.provider));
    let own = narrator.filter(|n| provider.is_none_or(|p| p == n.provider));
    SayRequest {
        text: args.text.clone(),
        provider,
        voice: args.voice.clone().or_else(|| own.and_then(|n| n.voice.clone())),
        language: args.language.clone().or_else(|| own.and_then(|n| n.language.clone())),
        rate: args.rate.clone(),
        speed: args.speed,
    }
}

/// The narrator a task speaks with: its session's choice (`sessions.narrator_json`); `None` for a
/// task of no session or a session without one (the settings' then).
pub(crate) fn task_narrator(d: &Daemon, task: &craftcrew_core::repo::Task) -> Option<Narrator> {
    let id = task.crew_session.as_deref()?;
    d.db.with(|c| craftcrew_core::repo::get_session(c, id)).ok().flatten()?.narrator
}

/// Skills whose videos may have a voice-over: with one of them, a message gets the settings'
/// narrator even when its session chose none.
const VOICE_SKILLS: &[&str] = &["voice-over", "promo-video", "spec-ad", "ai-commercial", "ugc-video"];

/// Who speaks the voice-overs of a session's message, for its note: the session's narrator as it
/// is now (the user may have changed it since the last message), or — when the message has a
/// skill for voice-overs — the settings' one; otherwise none.
pub(crate) fn note_line(d: &Daemon, task: &craftcrew_core::repo::Task, skills: &[craftcrew_core::skills::Skill]) -> Option<String> {
    task.crew_session.as_ref()?;
    let chosen = task_narrator(d, task);
    let voice_skill = skills.iter().any(|s| VOICE_SKILLS.contains(&s.name.as_str()));
    if chosen.is_none() && !voice_skill {
        return None;
    }
    let config = narration_config(d).ok()?;
    let narrator = chosen.unwrap_or(Narrator { provider: config.provider, voice: None, language: None });
    let fallback = match narrator.provider {
        TtsProvider::Edge => format!("the settings' voice {} (or, for another language, the first voice of it)", config.edge.voice.trim()),
        TtsProvider::ElevenLabs => {
            let el = &config.elevenlabs;
            match (el.voice.trim(), el.voice_name.trim()) {
                ("", _) => "nobody: the settings have no ElevenLabs voice, so always pass one".to_owned(),
                (id, "") => format!("the settings' voice {id}"),
                (id, name) => format!("the settings' voice {name} ({id})"),
            }
        }
    };
    Some(craftcrew_core::runner::narrator_note(narrator.provider, narrator.voice.as_deref(), narrator.language.as_deref(), &fallback))
}

/// A session's narrator as given (`sessions.set_narrator`, `sessions.send`): ElevenLabs needs its
/// key; a voice or language is not empty (the voice is not looked up: CraftCrew may be offline).
pub(crate) fn check_narrator(d: &Daemon, narrator: Narrator) -> Result<Narrator, String> {
    let given = |what: &str, s: Option<String>| -> Result<Option<String>, String> {
        match s {
            Some(s) if s.trim().is_empty() => Err(format!("the narrator's {what} is empty; leave it out for the default")),
            other => Ok(other.map(|s| s.trim().to_owned())),
        }
    };
    let narrator = Narrator { provider: narrator.provider, voice: given("voice", narrator.voice)?, language: given("language", narrator.language)? };
    if narrator.provider == TtsProvider::ElevenLabs && key::read_key(&tokens_dir(d)).ok().flatten().is_none() {
        return Err("ElevenLabs has no key: add it in Settings › Narrator".into());
    }
    Ok(narrator)
}

/// `bs-BA-VesnaNeural` → `bs-BA`.
fn voice_locale(voice: &str) -> Option<String> {
    let mut parts = voice.split('-');
    let (lang, region) = (parts.next()?, parts.next()?);
    parts.next()?;
    Some(format!("{lang}-{region}"))
}

/// What one narration wrote.
#[derive(Debug)]
struct Files {
    /// `<name>.wav`, or `<name>.mp3` when no WAV could be made.
    audio: PathBuf,
    /// `<name>.srt`; with `words`, only when the provider told when the words are heard.
    srt: Option<PathBuf>,
    /// `<name>.words.json` ([`Words`]).
    words: Option<PathBuf>,
    duration_ms: u64,
    /// Why there is no WAV.
    note: Option<String>,
}

/// `mp3` made into `wav`: through `ffmpeg` when there is one (every system), and through the
/// system `afconvert` when there is none or it failed (macOS). The error is the last one.
fn mp3_to_wav(ffmpeg: Option<&Path>, mp3: &Path, wav: &Path) -> Result<(), craftcrew_tts::TtsError> {
    if let Some(ffmpeg) = ffmpeg {
        match audio::to_wav_with_ffmpeg(ffmpeg, mp3, wav) {
            Ok(()) => return Ok(()),
            Err(e) => {
                let _ = fs::remove_file(wav);
                log::warn!("narrator: {e}; trying afconvert");
            }
        }
    }
    audio::to_wav(&audio_tools(), mp3, wav)
}

/// The audio file, the subtitles and the words' timings, the length and a note when the WAV
/// could not be made. `ffmpeg` says where FFmpeg is (asked only for an MP3).
fn write_files(
    synthesis: &Synthesis,
    out_dir: &Path,
    name: &str,
    language: Option<&str>,
    ffmpeg: &dyn Fn() -> Option<PathBuf>,
) -> Result<Files, String> {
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
            let estimate = audio::mp3_duration_ms(synthesis.audio.len());
            let ffmpeg = ffmpeg();
            match mp3_to_wav(ffmpeg.as_deref(), &mp3, &wav) {
                Ok(()) => {
                    let _ = fs::remove_file(&mp3);
                    let duration = fs::read(&wav).ok().and_then(|b| audio::wav_duration_ms(&b)).unwrap_or(estimate);
                    (wav, duration, None)
                }
                Err(e) => {
                    let _ = fs::remove_file(&wav);
                    log::warn!("narrator: {e}");
                    let how = if ffmpeg.is_some() { "" } else { " (with FFmpeg installed, Settings › Media tools, it becomes a WAV)" };
                    (mp3, estimate, Some(format!("no WAV: {e}; the narration is an MP3, which the apps import too{how}")))
                }
            }
        }
    };
    let (srt, words) = if synthesis.words.is_empty() {
        (None, None)
    } else {
        let srt = path("srt");
        write_new(&srt, srt::srt_from_words(&synthesis.words, srt::MAX_CHARS, srt::MAX_MS).as_bytes())?;
        // The words as the provider timed them, for word-by-word captions and cuts on words.
        let words = path(WORDS_EXT);
        let content = Words { language: language.map(str::to_owned), duration_ms: Some(duration_ms), words: synthesis.words.clone() };
        let json = serde_json::to_vec_pretty(&content).map_err(|e| format!("cannot write {}: {e}", words.display()))?;
        write_new(&words, &json)?;
        (Some(srt), Some(words))
    };
    Ok(Files { audio, srt, words, duration_ms, note })
}

/// The ending of the file of the words' timings.
const WORDS_EXT: &str = "words.json";

/// A file name of letters, digits, `-`, `_` and `.`, without a `.wav`/`.mp3`/`.srt`/`.words.json`
/// ending.
fn clean_name(name: &str) -> String {
    let name = name.trim();
    let name = [".wav", ".mp3", ".srt", ".words.json"].iter().find_map(|ext| name.strip_suffix(ext)).unwrap_or(name);
    let clean: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' }).collect();
    let clean = clean.trim_matches(['.', '-']);
    if clean.is_empty() { "narration".to_owned() } else { clean.to_owned() }
}

/// `name`, or `name-2`, `name-3`, … : the first for which no `.wav`, `.mp3`, `.srt` or
/// `.words.json` exists.
fn free_stem(dir: &Path, name: &str) -> Result<String, String> {
    for n in 1..1000 {
        let stem = if n == 1 { name.to_owned() } else { format!("{name}-{n}") };
        if ["wav", "mp3", "srt", WORDS_EXT].iter().all(|ext| !dir.join(format!("{stem}.{ext}")).exists()) {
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
    let said = synthesize_to(d, req, &out_dir, name.unwrap_or("narration")).map_err(|e| e.to_string())?;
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
        let req = SayRequest { text, provider: Some(provider), voice, language, ..SayRequest::default() };
        synthesize_to(d, &req, &dir, "preview").map_err(|e| e.to_string())?.audio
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
    let out = craftcrew_proto::process::command(crate::updates::curl())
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

/// `afplay <file>` in its own process group, kept in the daemon's [`PreviewSlot`] until it ends.
/// Also what `media.play` plays a sound file with.
pub(crate) fn play(d: &Daemon, file: &Path) -> Result<(), String> {
    if cfg!(not(target_os = "macos")) && std::env::var_os("CRAFTCREW_AFPLAY").is_none() {
        return Err("voice previews play with macOS's afplay: not supported on this platform yet".into());
    }
    let tools = audio_tools();
    let child = craftcrew_craft::process::own_process_group(craftcrew_proto::process::command(&tools.afplay).arg(file))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot run {}: {e}", tools.afplay.display()))?;
    // Whatever played before is stopped, not forgotten.
    stop_preview(d);
    keep_player(&d.narration.preview, child, PREVIEW_WATCH);
    Ok(())
}

/// Put `player` into `slot` and watch it on a thread: once it has ended it is reaped and the
/// slot emptied, both under the slot's lock, so nothing can signal its process id afterwards.
/// The watch ends when the slot holds another player or none ([`stop_player`] took it).
fn keep_player(slot: &PreviewSlot, player: Child, every: Duration) {
    let pid = player.id();
    *lock(slot) = Some(player);
    let slot = Arc::clone(slot);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(every);
            let mut held = lock(&slot);
            let Some(child) = held.as_mut().filter(|child| child.id() == pid) else {
                // Stopped, or another preview plays: no longer this watch's.
                return;
            };
            // Ended (or it cannot be asked): `try_wait` reaped it; forget it.
            if !matches!(child.try_wait(), Ok(None)) {
                *held = None;
                return;
            }
        }
    });
}

/// Take the player out of `slot` and, only when it still runs, `signal` its process group
/// (`true`: the signal was sent). A player that has ended is reaped and nothing is signalled:
/// its id may belong to another process by now. The stopped player is waited for on a thread.
fn stop_player(slot: &PreviewSlot, signal: impl FnOnce(u32) -> bool) -> bool {
    let Some(mut child) = lock(slot).take() else { return false };
    // Not reaped until here, so the id is still this player's.
    if !matches!(child.try_wait(), Ok(None)) {
        return false;
    }
    let sent = signal(child.id());
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    sent
}

/// `media.playing`: whether the slot's player (a preview, or a sound file of `media.play`) is
/// still heard.
pub(crate) fn preview_playing(d: &Daemon) -> bool {
    lock(&d.narration.preview).as_mut().is_some_and(|player| matches!(player.try_wait(), Ok(None)))
}

/// `tts.preview_stop` (and before a new preview, and when the daemon stops): stop the preview
/// playing now. `false` when none is: nothing is signalled after a preview has ended.
pub(crate) fn stop_preview(d: &Daemon) -> bool {
    stop_player(&d.narration.preview, |pid| {
        craftcrew_agents::spawn::signal_process_group(pid, craftcrew_agents::spawn::GroupSignal::Terminate).is_ok()
    })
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
        fs::write(tmp.path().join("intro-3.words.json"), "").unwrap();
        assert_eq!(free_stem(tmp.path(), "intro").unwrap(), "intro-4");
        assert_eq!(clean_name("intro.words.json"), "intro");
        assert!(write_new(&tmp.path().join("intro.srt"), b"x").unwrap_err().contains("already exists"));
    }

    /// An MP3 (Edge) becomes a WAV through the FFmpeg the caller found; `afconvert` is not asked.
    #[cfg(unix)]
    #[test]
    fn an_mp3_becomes_a_wav_through_ffmpeg_when_there_is_one() {
        let tmp = tempfile::tempdir().unwrap();
        let tools = tmp.path().join("tools");
        fs::create_dir_all(&tools).unwrap();
        let ffmpeg = craftcrew_testkit::fake_media::fake_ffmpeg(&tools).unwrap();
        let out = tmp.path().join("out");
        let spoken = Synthesis { audio: b"ID3 mp3 bytes".to_vec(), format: AudioFormat::Mp3, words: Vec::new() };
        let asked = std::cell::Cell::new(0);
        let found = || {
            asked.set(asked.get() + 1);
            Some(ffmpeg.clone())
        };
        let files = write_files(&spoken, &out, "intro", None, &found).unwrap();
        // The stand-in writes half a second of sound; the length is read from the WAV, not guessed.
        assert_eq!((files.audio.clone(), files.duration_ms, files.note), (out.join("intro.wav"), 500, None));
        assert!(!out.join("intro.mp3").exists(), "the MP3 goes once it is a WAV");
        let log = fs::read_to_string(tools.join("ffmpeg.log")).unwrap();
        assert_eq!(
            log.trim(),
            format!(
                "-nostdin -hide_banner -loglevel error -n -i {} -vn -c:a pcm_s16le -f wav {}",
                out.join("intro.mp3").display(),
                out.join("intro.wav").display()
            )
        );
        assert_eq!(asked.get(), 1);

        // Samples (ElevenLabs) need no program: FFmpeg is not even looked for.
        let pcm = Synthesis { audio: vec![0; 48_000], format: AudioFormat::Pcm16 { sample_rate: 24_000 }, words: Vec::new() };
        let files = write_files(&pcm, &out, "plain", None, &found).unwrap();
        assert_eq!((files.audio, files.duration_ms), (out.join("plain.wav"), 1000));
        assert_eq!(asked.get(), 1);
    }

    #[test]
    fn a_narration_writes_its_words_beside_the_subtitles() {
        use craftcrew_proto::WordTiming;
        let tmp = tempfile::tempdir().unwrap();
        // One second of 24 kHz mono silence, as ElevenLabs sends it.
        let spoken = Synthesis {
            audio: vec![0; 48_000],
            format: AudioFormat::Pcm16 { sample_rate: 24_000 },
            words: vec![
                WordTiming { text: "Hello".into(), start_ms: 100, end_ms: 450 },
                WordTiming { text: "world.".into(), start_ms: 500, end_ms: 950 },
            ],
        };
        let files = write_files(&spoken, tmp.path(), "intro", Some("en-US"), &|| None).unwrap();
        assert_eq!(files.audio, tmp.path().join("intro.wav"));
        assert_eq!(files.srt.as_deref(), Some(tmp.path().join("intro.srt").as_path()));
        assert_eq!(files.words.as_deref(), Some(tmp.path().join("intro.words.json").as_path()));
        assert_eq!((files.duration_ms, files.note), (1000, None));
        let words: Words = serde_json::from_slice(&fs::read(tmp.path().join("intro.words.json")).unwrap()).unwrap();
        assert_eq!(words, Words { language: Some("en-US".into()), duration_ms: Some(1000), words: spoken.words.clone() });
        // The subtitle stays a second after its start, though its words take 850 ms.
        assert_eq!(fs::read_to_string(tmp.path().join("intro.srt")).unwrap(), "1\n00:00:00,100 --> 00:00:01,150\nHello world.\n\n");

        // The same name again: all three files get the next number, none is written over.
        let again = write_files(&spoken, tmp.path(), "intro", None, &|| None).unwrap();
        assert_eq!(again.words.as_deref(), Some(tmp.path().join("intro-2.words.json").as_path()));
        assert!(!fs::read_to_string(tmp.path().join("intro-2.words.json")).unwrap().contains("language"));

        // No timings from the provider: neither subtitles nor a words file.
        let silent = Synthesis { words: Vec::new(), ..spoken };
        let files = write_files(&silent, tmp.path(), "plain", None, &|| None).unwrap();
        assert_eq!((files.srt, files.words), (None, None));
        assert!(!tmp.path().join("plain.words.json").exists());
    }

    /// A process that runs `script` with `/bin/sh`, in a process group of its own.
    #[cfg(unix)]
    fn player(script: &str) -> Child {
        craftcrew_craft::process::own_process_group(std::process::Command::new("/bin/sh").args(["-c", script]))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }

    /// Wait until `done`, at most 5 s.
    #[cfg(unix)]
    fn within_5s(mut done: impl FnMut() -> bool) -> bool {
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_secs(5) {
            if done() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[cfg(unix)]
    #[test]
    fn stopping_a_preview_signals_nothing_after_the_player_ended() {
        let signals = std::cell::Cell::new(0);
        let count = |_pid: u32| {
            signals.set(signals.get() + 1);
            true
        };

        // The player ends on its own: the watch reaps it and forgets it.
        let slot = PreviewSlot::default();
        keep_player(&slot, player("exit 0"), Duration::from_millis(20));
        assert!(within_5s(|| lock(&slot).is_none()), "the ended player is forgotten");
        assert!(!stop_player(&slot, count));
        assert_eq!(signals.get(), 0, "nothing is signalled once the preview has ended");

        // It ended, but the watch has not looked yet (it looks once a minute here): the stop
        // itself sees that and signals nothing either.
        let slot = PreviewSlot::default();
        keep_player(&slot, player("exit 0"), Duration::from_secs(60));
        let pid = lock(&slot).as_ref().unwrap().id();
        // Ended (a zombie until it is reaped): `ps` shows its state as Z.
        let ended = || {
            let out = std::process::Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().unwrap();
            String::from_utf8_lossy(&out.stdout).trim().starts_with('Z')
        };
        assert!(within_5s(ended), "the player ended");
        assert!(lock(&slot).is_some(), "still held: the watch has not looked");
        assert!(!stop_player(&slot, count));
        assert_eq!(signals.get(), 0);
        assert!(lock(&slot).is_none());

        // Nothing playing at all.
        assert!(!stop_player(&PreviewSlot::default(), count));
        assert_eq!(signals.get(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn stopping_a_preview_that_plays_ends_its_process_group() {
        let slot = PreviewSlot::default();
        keep_player(&slot, player("sleep 30"), Duration::from_millis(20));
        let pid = lock(&slot).as_ref().unwrap().id();
        let alive = || std::process::Command::new("kill").args(["-0", &pid.to_string()]).stderr(Stdio::null()).status().unwrap().success();
        assert!(alive());
        let signalled = std::cell::Cell::new(None);
        let stopped = stop_player(&slot, |pid| {
            signalled.set(Some(pid));
            craftcrew_agents::spawn::signal_process_group(pid, craftcrew_agents::spawn::GroupSignal::Terminate).is_ok()
        });
        assert!(stopped);
        assert_eq!(signalled.get(), Some(pid), "its own group, while it still runs");
        assert!(lock(&slot).is_none());
        assert!(within_5s(|| !alive()), "the player is gone and reaped");
        // A second stop has nothing to do.
        assert!(!stop_player(&slot, |_| true));

        // A new preview takes the slot; the watch of the one before ends without touching it.
        keep_player(&slot, player("sleep 30"), Duration::from_millis(20));
        let second = lock(&slot).as_ref().unwrap().id();
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!(lock(&slot).as_ref().map(Child::id), Some(second));
        assert!(stop_player(&slot, |pid| {
            craftcrew_agents::spawn::signal_process_group(pid, craftcrew_agents::spawn::GroupSignal::Terminate).is_ok()
        }));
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
    fn the_call_then_the_narrator_then_the_settings() {
        let args = |voice: Option<&str>, provider: Option<TtsProvider>| NarrateArgs {
            text: "Hi".into(),
            name: "n".into(),
            voice: voice.map(str::to_owned),
            language: None,
            provider,
            rate: None,
            speed: None,
        };
        let vesna = Narrator { provider: TtsProvider::Edge, voice: Some("bs-BA-VesnaNeural".into()), language: Some("bs-BA".into()) };
        // The call's voice wins; the narrator's language still counts.
        let req = with_narrator(&args(Some("hr-HR-GabrijelaNeural"), None), Some(&vesna));
        assert_eq!(
            (req.provider, req.voice.as_deref(), req.language.as_deref()),
            (Some(TtsProvider::Edge), Some("hr-HR-GabrijelaNeural"), Some("bs-BA"))
        );
        // No voice in the call: the narrator's.
        let req = with_narrator(&args(None, None), Some(&vesna));
        assert_eq!(req.voice.as_deref(), Some("bs-BA-VesnaNeural"));
        // Another provider: none of the narrator's Edge choices.
        let req = with_narrator(&args(None, Some(TtsProvider::ElevenLabs)), Some(&vesna));
        assert_eq!((req.provider, req.voice, req.language), (Some(TtsProvider::ElevenLabs), None, None));
        // No narrator: nothing chosen, the settings decide.
        let req = with_narrator(&args(None, None), None);
        assert_eq!((req.provider, req.voice, req.language), (None, None, None));
    }

    #[test]
    fn elevenlabs_voices_of_a_language_list_the_native_ones_first() {
        let voice = |id: &str, languages: &[&str]| TtsVoice {
            id: id.into(),
            languages: languages.iter().map(|l| (*l).to_owned()).collect(),
            ..TtsVoice::default()
        };
        let voices = vec![voice("daniel", &["en", "de"]), voice("will", &["en", "sr"]), voice("plain", &[])];
        let ids = |v: Vec<TtsVoice>| v.into_iter().map(|v| v.id).collect::<Vec<_>>();
        assert_eq!(ids(of_language(TtsProvider::ElevenLabs, voices.clone(), "sr-RS")), ["will", "daniel", "plain"]);
        // Edge: only the locale's voices.
        let edge = vec![
            TtsVoice { id: "sr-RS-SophieNeural".into(), locale: Some("sr-RS".into()), ..TtsVoice::default() },
            TtsVoice { id: "en-US-AriaNeural".into(), locale: Some("en-US".into()), ..TtsVoice::default() },
        ];
        assert_eq!(ids(of_language(TtsProvider::Edge, edge, "sr")), ["sr-RS-SophieNeural"]);
    }

    #[test]
    fn a_language_the_model_does_not_speak_takes_one_that_does() {
        let model = |id: &str, codes: &[&str]| TtsModel {
            id: id.into(),
            name: id.into(),
            languages: codes.iter().map(|c| TtsLanguage { code: (*c).to_owned(), name: String::new() }).collect(),
        };
        let models = [model("eleven_v3", &["en", "sr", "bs"]), model("eleven_multilingual_v2", &["en", "hr"])];
        // The settings' model speaks it, or nothing is asked: it stays.
        assert_eq!(
            model_for(Some(&models), "eleven_multilingual_v2", Some("en")),
            ("eleven_multilingual_v2".into(), Some(vec!["en".into(), "hr".into()]), None)
        );
        assert_eq!(model_for(Some(&models), "eleven_multilingual_v2", None).0, "eleven_multilingual_v2");
        // Serbian: another model, and the agent is told.
        let (id, languages, note) = model_for(Some(&models), "eleven_multilingual_v2", Some("sr"));
        assert_eq!((id.as_str(), languages.unwrap().len()), ("eleven_v3", 3));
        assert_eq!(note.as_deref(), Some("eleven_multilingual_v2 does not speak \"sr\", so eleven_v3 spoke it"));
        // No model speaks it, or the models are unknown: the settings' one.
        assert_eq!(model_for(Some(&models), "eleven_multilingual_v2", Some("xx")).0, "eleven_multilingual_v2");
        assert_eq!(model_for(None, "eleven_multilingual_v2", Some("sr")), ("eleven_multilingual_v2".into(), None, None));
    }

    #[test]
    fn provider_errors_tell_the_agent_what_to_say() {
        let msg = |p, e| SayError::Provider(p, e).for_agent();
        assert_eq!(
            msg(TtsProvider::ElevenLabs, TtsError::NoKey),
            "ElevenLabs has no key: ask the user to add it in Settings › Narrator, or use provider edge."
        );
        assert!(msg(TtsProvider::ElevenLabs, TtsError::BadKey).contains("check it in Settings › Narrator"));
        assert!(msg(TtsProvider::ElevenLabs, TtsError::Quota("12 left".into())).contains("used up (12 left)"));
        assert!(msg(TtsProvider::Edge, TtsError::Refused("403".into())).contains("use provider elevenlabs"));
        assert!(msg(TtsProvider::Edge, TtsError::Network("no connection".into())).starts_with("Edge TTS could not be reached (no connection)"));
        assert_eq!(SayError::from("plain").for_agent(), "plain");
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
