//! Microsoft Edge TTS: the free, **unofficial** "Read aloud" service of the Edge browser.
//!
//! The voice list is plain HTTPS (the system `curl`); synthesis is a WebSocket over TLS (`wss`),
//! which `curl` cannot do, so it goes through blocking `tungstenite` with `native-tls`
//! (Security.framework). Every request carries the browser's public client token, a
//! `Sec-MS-GEC` token made from the clock ([`sec_ms_gec`]) and a random `muid` cookie. The
//! protocol is the one the Python package `edge-tts` speaks; Microsoft may change it at any time.
//!
//! One synthesis: connect, send `speech.config` and `ssml`, then read `audio.metadata` (word
//! boundaries, in 100 ns units), binary `Path:audio` messages (MP3) and `turn.end`. A text longer
//! than [`MAX_SSML_TEXT_BYTES`] (escaped) is spoken in several turns, one connection each, and the
//! later words are moved by the length of the earlier parts.

use std::collections::BTreeMap;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use sha2::{Digest, Sha256};
use tungstenite::client::IntoClientRequest as _;
use tungstenite::handshake::HandshakeError;
use tungstenite::http::HeaderValue;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Connector, Message, WebSocket};

use crate::elevenlabs::curl_failure;
use crate::{AudioFormat, Synthesis, TtsError, TtsLanguage, TtsVoice, WordTiming};

/// The public token of the Edge browser's "Read aloud".
pub const TRUSTED_CLIENT_TOKEN: &str = "6A5AA1D4EAFF4E9FB37E23D68491D6F4";
/// Most bytes of escaped text in one `ssml` request.
pub const MAX_SSML_TEXT_BYTES: usize = 4000;
/// Seconds from 1601-01-01 (Windows file time) to 1970-01-01.
const WIN_EPOCH_S: u64 = 11_644_473_600;
const ORIGIN: &str = "chrome-extension://jdiccldimpdaibmpdkjnbmckianbfold";
/// The time one turn (connect, speak, read the audio) may take.
const TIMEOUT: Duration = Duration::from_secs(60);
const SPEECH_CONFIG: &str = r#"{"context":{"synthesis":{"audio":{"metadataoptions":{"sentenceBoundaryEnabled":"false","wordBoundaryEnabled":"true"},"outputFormat":"audio-24khz-48kbitrate-mono-mp3"}}}}"#;
const REFUSED: &str = "Edge TTS refused the request; Microsoft may have changed it — check narration.edge.client_version";

/// `Sec-MS-GEC-Version` is this, a dash and the client version.
const GEC_VERSION: &str = "2";

/// The `Sec-MS-GEC` token at `now_unix_s` (version 2, [`crate::gec`]) of the Windows file time
/// (100 ns units), rounded down to 5 minutes, followed by [`TRUSTED_CLIENT_TOKEN`].
pub fn sec_ms_gec(now_unix_s: u64) -> String {
    let mut seconds = now_unix_s.saturating_add(WIN_EPOCH_S);
    seconds -= seconds % 300;
    let ticks = u128::from(seconds) * 10_000_000;
    // The text is always longer than the 7 bytes the token needs.
    crate::gec::token(format!("{ticks}{TRUSTED_CLIENT_TOKEN}").as_bytes()).unwrap_or_default()
}

/// The `muid` cookie: 32 random upper-case hex characters, new for every request.
fn muid_cookie() -> String {
    format!("muid={};", request_id().to_ascii_uppercase())
}

/// Edge TTS, configured by `[narration.edge]`.
#[derive(Debug)]
pub struct Edge {
    curl: PathBuf,
    url: String,
    voices_url: String,
    client_version: String,
    /// How far Microsoft's clock is ahead of this Mac's, in seconds, learned from a refusal.
    skew_s: AtomicI64,
}

/// What one turn returned.
struct Part {
    audio: Vec<u8>,
    words: Vec<WordTiming>,
}

/// Why a connection did not open.
enum Connect {
    /// 403, with the answer's `Date`.
    Forbidden(Option<String>),
    Failed(TtsError),
}

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

impl Edge {
    /// `url` (`wss://…/edge/v1`, or `ws://` for a fake server), `voices_url` and `client_version`
    /// are `narration.edge.*`.
    pub fn new(curl: impl Into<PathBuf>, url: &str, voices_url: &str, client_version: &str) -> Self {
        Self {
            curl: curl.into(),
            url: url.trim().to_owned(),
            voices_url: voices_url.trim().to_owned(),
            client_version: client_version.trim().to_owned(),
            skew_s: AtomicI64::new(0),
        }
    }

    /// Every voice of the service.
    pub fn voices(&self) -> Result<Vec<TtsVoice>, TtsError> {
        self.catalog().map(|(voices, _)| voices)
    }

    /// The languages of the voices: each locale once, with its name ("Bosnian (Bosnia and
    /// Herzegovina)"), by code.
    pub fn languages(&self) -> Result<Vec<TtsLanguage>, TtsError> {
        self.catalog().map(|(_, languages)| languages)
    }

    /// The voices and their languages from one request of the voice list.
    pub fn catalog(&self) -> Result<(Vec<TtsVoice>, Vec<TtsLanguage>), TtsError> {
        let url = format!(
            "{}?trustedclienttoken={TRUSTED_CLIENT_TOKEN}&Sec-MS-GEC={}&Sec-MS-GEC-Version={GEC_VERSION}-{}",
            self.voices_url,
            sec_ms_gec(self.now_s()),
            self.client_version
        );
        log::debug!("Edge TTS: GET {}", self.voices_url);
        let out = craftcrew_proto::process::command(&self.curl)
            .args(["-fsS", "--max-time", &TIMEOUT.as_secs().to_string()])
            .args(["-H", &format!("User-Agent: {}", self.user_agent()), "-H", "Accept: */*", "-H", "Accept-Language: en-US,en;q=0.9"])
            .args(["-H", &format!("Cookie: {}", muid_cookie())])
            .arg(&url)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| TtsError::Network(format!("cannot run {}: {e}", self.curl.display())))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            if out.status.code() == Some(22) && stderr.contains("403") {
                return Err(TtsError::Refused(REFUSED.into()));
            }
            return Err(TtsError::Network(curl_failure(out.status.code(), stderr.trim(), "Edge TTS", TIMEOUT.as_secs())));
        }
        let json: Value = serde_json::from_slice(&out.stdout).map_err(|e| TtsError::Protocol(format!("the Edge TTS voice list is not JSON: {e}")))?;
        let entries = json.as_array().map(Vec::as_slice).unwrap_or_default();
        let voices = entries.iter().filter_map(edge_voice).collect();
        let mut languages = BTreeMap::new();
        for entry in entries {
            if let Some(code) = text(entry, "Locale") {
                let name = text(entry, "FriendlyName").as_deref().and_then(friendly_language).unwrap_or_else(|| code.clone());
                languages.entry(code).or_insert(name);
            }
        }
        Ok((voices, languages.into_iter().map(|(code, name)| TtsLanguage { code, name }).collect()))
    }

    /// Speak `text` with `voice` (a `ShortName`), `rate` (`+0%`) and `pitch` (`+0Hz`): MP3 and when
    /// each word is heard.
    pub fn synthesize(&self, text: &str, voice: &str, rate: &str, pitch: &str) -> Result<Synthesis, TtsError> {
        let (rate, pitch, voice) = (rate.trim(), pitch.trim(), voice.trim());
        if !signed_amount(rate, "%") {
            return Err(TtsError::Refused(format!("the speaking rate \"{rate}\" is not like +0% or -20% (narration.edge.rate)")));
        }
        if !signed_amount(pitch, "Hz") {
            return Err(TtsError::Refused(format!("the pitch \"{pitch}\" is not like +0Hz or -5Hz (narration.edge.pitch)")));
        }
        if voice.is_empty() || !voice.chars().all(|c| c.is_ascii_alphanumeric() || "-_ (),".contains(c)) {
            return Err(TtsError::Refused(format!("\"{voice}\" is not an Edge TTS voice like en-US-AriaNeural")));
        }
        let clean = clean_text(text);
        let chunks = split_text(&clean, MAX_SSML_TEXT_BYTES);
        if chunks.is_empty() {
            return Err(TtsError::Refused("there is no text to speak".into()));
        }
        let mut audio = Vec::new();
        let mut words = Vec::new();
        let mut offset_ms = 0u64;
        for chunk in &chunks {
            // A connection that failed at once (Wi-Fi waking up, a dropped socket) is opened
            // once more; the part is spoken again from its start, so nothing is doubled.
            let escaped = escape_xml(chunk);
            let part = crate::retry_network(crate::RETRY_WITHIN, crate::RETRY_PAUSE, || self.speak(&escaped, voice, rate, pitch))?;
            // The part lasts until its last word ends, or longer: the MP3's own length counts the
            // silence after it.
            let audio_ms = crate::audio::mp3_duration_ms(part.audio.len());
            let part_ms = part.words.last().map_or(0, |w| w.end_ms).max(audio_ms);
            words.extend(part.words.into_iter().map(|w| WordTiming { start_ms: w.start_ms + offset_ms, end_ms: w.end_ms + offset_ms, ..w }));
            audio.extend(part.audio);
            offset_ms = offset_ms.saturating_add(part_ms);
        }
        Ok(Synthesis { audio, format: AudioFormat::Mp3, words })
    }

    /// One turn: `escaped` text (at most [`MAX_SSML_TEXT_BYTES`]) on a connection of its own.
    fn speak(&self, escaped: &str, voice: &str, rate: &str, pitch: &str) -> Result<Part, TtsError> {
        let deadline = Instant::now() + TIMEOUT;
        let (mut ws, socket) = self.connect(deadline)?;
        let date = js_date(self.now_s());
        let config = format!("X-Timestamp:{date}\r\nContent-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n{SPEECH_CONFIG}");
        let ssml = format!(
            "<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='{}'><voice name='{}'><prosody pitch='{pitch}' rate='{rate}' volume='+0%'>{escaped}</prosody></voice></speak>",
            voice_locale(voice),
            escape_xml(&long_voice_name(voice))
        );
        let request = format!("X-RequestId:{}\r\nContent-Type:application/ssml+xml\r\nX-Timestamp:{date}Z\r\nPath:ssml\r\n\r\n{ssml}", request_id());
        set_timeouts(&socket, deadline)?;
        ws.send(Message::text(config)).map_err(ws_error)?;
        ws.send(Message::text(request)).map_err(ws_error)?;

        let mut part = Part { audio: Vec::new(), words: Vec::new() };
        loop {
            set_timeouts(&socket, deadline)?;
            match ws.read().map_err(ws_error)? {
                Message::Text(t) => {
                    let (headers, body) = split_message(t.as_str());
                    match header(headers, "Path") {
                        Some("audio.metadata") => part.words.extend(word_boundaries(body)),
                        Some("turn.end") => break,
                        _ => {}
                    }
                }
                Message::Binary(b) => part.audio.extend_from_slice(audio_payload(&b)?),
                Message::Close(_) => return Err(TtsError::Protocol("Edge TTS closed the connection before the end of the speech".into())),
                _ => {}
            }
        }
        let _ = ws.close(None);
        if part.audio.is_empty() {
            return Err(TtsError::Protocol("no audio came from Edge TTS before the end of the speech".into()));
        }
        Ok(part)
    }

    /// Open the WebSocket. A 403 is tried once more with the token of Microsoft's clock, from
    /// the refusal's `Date`.
    fn connect(&self, deadline: Instant) -> Result<(Socket, TcpStream), TtsError> {
        match self.connect_once(deadline) {
            Ok(connected) => Ok(connected),
            Err(Connect::Failed(e)) => Err(e),
            Err(Connect::Forbidden(date)) => {
                let Some(server_s) = date.as_deref().and_then(parse_http_date) else {
                    return Err(TtsError::Refused(REFUSED.into()));
                };
                let skew = i64::try_from(server_s).unwrap_or(i64::MAX).saturating_sub(i64::try_from(local_now_s()).unwrap_or(0));
                self.skew_s.store(skew, Ordering::Relaxed);
                log::info!("Edge TTS refused the token; Microsoft's clock is {skew} s from this Mac's, trying once more");
                match self.connect_once(deadline) {
                    Ok(connected) => Ok(connected),
                    Err(Connect::Failed(e)) => Err(e),
                    Err(Connect::Forbidden(_)) => Err(TtsError::Refused(REFUSED.into())),
                }
            }
        }
    }

    fn connect_once(&self, deadline: Instant) -> Result<(Socket, TcpStream), Connect> {
        let failed = |e| Connect::Failed(e);
        let (secure, host, port) = parse_ws_url(&self.url).map_err(failed)?;
        let url = format!(
            "{}?TrustedClientToken={TRUSTED_CLIENT_TOKEN}&Sec-MS-GEC={}&Sec-MS-GEC-Version={GEC_VERSION}-{}&ConnectionId={}",
            self.url,
            sec_ms_gec(self.now_s()),
            self.client_version,
            request_id()
        );
        let mut request = url
            .as_str()
            .into_client_request()
            .map_err(|e| failed(TtsError::Refused(format!("narration.edge.url is not a WebSocket address: {e}"))))?;
        let headers = request.headers_mut();
        let user_agent = HeaderValue::from_str(&self.user_agent())
            .map_err(|_| failed(TtsError::Refused("narration.edge.client_version is not a version".into())))?;
        headers.insert("Origin", HeaderValue::from_static(ORIGIN));
        headers.insert("User-Agent", user_agent);
        headers.insert("Pragma", HeaderValue::from_static("no-cache"));
        headers.insert("Cache-Control", HeaderValue::from_static("no-cache"));
        headers.insert("Accept-Language", HeaderValue::from_static("en-US,en;q=0.9"));
        if let Ok(cookie) = HeaderValue::from_str(&muid_cookie()) {
            headers.insert("Cookie", cookie);
        }

        let addrs: Vec<_> = (host.as_str(), port)
            .to_socket_addrs()
            .map_err(|_| failed(TtsError::Network(format!("no network: the address {host} was not found"))))?
            .collect();
        let mut stream = None;
        let mut last_error = None;
        for addr in addrs {
            match TcpStream::connect_timeout(&addr, remaining(deadline).map_err(failed)?) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) => last_error = Some(e),
            }
        }
        let stream = stream.ok_or_else(|| {
            let reason = last_error.map(|e| format!(": {e}")).unwrap_or_default();
            failed(TtsError::Network(format!("no connection to Edge TTS ({host}){reason}")))
        })?;
        let socket = stream.try_clone().map_err(|e| failed(TtsError::Network(format!("the connection to Edge TTS failed: {e}"))))?;
        set_timeouts(&socket, deadline).map_err(failed)?;
        let connector = if secure {
            let tls = native_tls::TlsConnector::new().map_err(|e| failed(TtsError::Network(format!("cannot set up TLS: {e}"))))?;
            Some(Connector::NativeTls(tls))
        } else {
            None
        };
        log::debug!("Edge TTS: connecting to {host}");
        match tungstenite::client_tls_with_config(request, stream, None, connector) {
            Ok((ws, _response)) => Ok((ws, socket)),
            Err(HandshakeError::Failure(tungstenite::Error::Http(response))) if response.status() == 403 => {
                let date = response.headers().get("date").and_then(|v| v.to_str().ok()).map(str::to_owned);
                log::warn!("Edge TTS: 403 on connect");
                Err(Connect::Forbidden(date))
            }
            Err(HandshakeError::Failure(e)) => Err(failed(ws_error(e))),
            Err(HandshakeError::Interrupted(_)) => Err(failed(TtsError::Network(format!("Edge TTS did not answer in {} s", TIMEOUT.as_secs())))),
        }
    }

    /// The Edge browser of `client_version`.
    fn user_agent(&self) -> String {
        let major = self.client_version.split('.').next().unwrap_or_default();
        format!(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{major}.0.0.0 Safari/537.36 Edg/{major}.0.0.0"
        )
    }

    /// Now by Microsoft's clock, as far as it is known.
    fn now_s(&self) -> u64 {
        local_now_s().saturating_add_signed(self.skew_s.load(Ordering::Relaxed))
    }
}

fn local_now_s() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The time left until `deadline`, or the error that it has passed.
fn remaining(deadline: Instant) -> Result<Duration, TtsError> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left < Duration::from_millis(1) {
        return Err(TtsError::Network(format!("Edge TTS did not answer in {} s", TIMEOUT.as_secs())));
    }
    Ok(left)
}

fn set_timeouts(socket: &TcpStream, deadline: Instant) -> Result<(), TtsError> {
    let left = remaining(deadline)?;
    socket
        .set_read_timeout(Some(left))
        .and_then(|()| socket.set_write_timeout(Some(left)))
        .map_err(|e| TtsError::Network(format!("the connection to Edge TTS failed: {e}")))
}

/// A WebSocket error, for people.
fn ws_error(e: tungstenite::Error) -> TtsError {
    use std::io::ErrorKind;
    match e {
        tungstenite::Error::Io(io) if matches!(io.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            TtsError::Network(format!("Edge TTS did not answer in {} s", TIMEOUT.as_secs()))
        }
        tungstenite::Error::Io(io) => TtsError::Network(format!("the connection to Edge TTS failed: {io}")),
        tungstenite::Error::Tls(tls) => TtsError::Network(format!("the TLS connection to Edge TTS failed: {tls}")),
        tungstenite::Error::Http(response) => TtsError::Network(format!("Edge TTS answered with error {}", response.status())),
        // The socket went away without a close frame: the network, not the service's answer.
        tungstenite::Error::Protocol(
            tungstenite::error::ProtocolError::ResetWithoutClosingHandshake | tungstenite::error::ProtocolError::HandshakeIncomplete,
        ) => TtsError::Network("the connection to Edge TTS was dropped".into()),
        tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed => {
            TtsError::Protocol("Edge TTS closed the connection before the end of the speech".into())
        }
        other => TtsError::Protocol(format!("Edge TTS: {other}")),
    }
}

/// `(secure, host, port)` of a `wss://` or `ws://` address.
fn parse_ws_url(url: &str) -> Result<(bool, String, u16), TtsError> {
    let (secure, rest) = if let Some(rest) = url.strip_prefix("wss://") {
        (true, rest)
    } else if let Some(rest) = url.strip_prefix("ws://") {
        (false, rest)
    } else {
        return Err(TtsError::Refused(format!("narration.edge.url must start with wss:// (it is \"{url}\")")));
    };
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().map_err(|_| TtsError::Refused(format!("narration.edge.url has a bad port: \"{url}\"")))?),
        None => (authority, if secure { 443 } else { 80 }),
    };
    if host.is_empty() {
        return Err(TtsError::Refused(format!("narration.edge.url has no host: \"{url}\"")));
    }
    Ok((secure, host.to_owned(), port))
}

/// The headers and the body of a text message (`Name:value` lines, an empty line, the body).
fn split_message(message: &str) -> (&str, &str) {
    message.split_once("\r\n\r\n").unwrap_or((message, ""))
}

/// The value of header `name` in `headers`.
fn header<'a>(headers: &'a str, name: &str) -> Option<&'a str> {
    headers.lines().find_map(|line| {
        let (n, v) = line.split_once(':')?;
        n.trim().eq_ignore_ascii_case(name).then(|| v.trim())
    })
}

/// The MP3 bytes of a binary message: 2 bytes big-endian header length, the headers, the data.
/// Messages that are not `Path:audio` give nothing.
fn audio_payload(message: &[u8]) -> Result<&[u8], TtsError> {
    let bad = || TtsError::Protocol("Edge TTS sent a binary message without its headers".into());
    let length = message.get(..2).and_then(|b| <[u8; 2]>::try_from(b).ok()).map(u16::from_be_bytes).ok_or_else(bad)?;
    let end = 2 + usize::from(length);
    let headers = message.get(2..end).ok_or_else(bad)?;
    let headers = String::from_utf8_lossy(headers);
    if header(&headers, "Path") != Some("audio") {
        return Ok(&[]);
    }
    Ok(message.get(end..).unwrap_or_default())
}

/// The words of an `audio.metadata` body: `Metadata[]` entries of `Type` `WordBoundary`.
fn word_boundaries(body: &str) -> Vec<WordTiming> {
    let json: Value = serde_json::from_str(body).unwrap_or_default();
    let entries = json.get("Metadata").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    entries
        .iter()
        .filter(|m| m.get("Type").and_then(Value::as_str) == Some("WordBoundary"))
        .filter_map(|m| {
            let data = m.get("Data")?;
            let offset = data.get("Offset").and_then(Value::as_u64)?;
            let duration = data.get("Duration").and_then(Value::as_u64).unwrap_or(0);
            let text = data.get("text").and_then(|t| t.get("Text")).and_then(Value::as_str)?;
            Some(WordTiming { text: text.to_owned(), start_ms: offset / 10_000, end_ms: offset.saturating_add(duration) / 10_000 })
        })
        .collect()
}

/// `+10%`, `-5Hz`: a sign, 1 to 3 digits and `unit`.
fn signed_amount(value: &str, unit: &str) -> bool {
    let Some(number) = value.strip_suffix(unit) else { return false };
    let Some(digits) = number.strip_prefix(['+', '-']) else { return false };
    (1..=3).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Line breaks and tabs become spaces, other control characters go.
fn clean_text(text: &str) -> String {
    text.chars()
        .filter_map(|c| {
            if matches!(c, '\n' | '\r' | '\t') {
                Some(' ')
            } else if c.is_control() {
                None
            } else {
                Some(c)
            }
        })
        .collect()
}

/// `& < > " '` as XML entities.
pub fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match escaped(c) {
            Some(entity) => out.push_str(entity),
            None => out.push(c),
        }
    }
    out
}

fn escaped(c: char) -> Option<&'static str> {
    match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        '\'' => Some("&apos;"),
        _ => None,
    }
}

fn escaped_len(c: char) -> usize {
    escaped(c).map_or(c.len_utf8(), str::len)
}

/// `text` in pieces whose escaped length is at most `max_bytes`, cut after a sentence when one
/// ends in the second half of a piece, otherwise after the last whole word (inside a word only
/// when it has no space).
fn split_text(text: &str, max_bytes: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let mut used = 0;
        let mut fit = 0;
        for (i, c) in rest.char_indices() {
            used += escaped_len(c);
            if used > max_bytes {
                break;
            }
            fit = i + c.len_utf8();
        }
        let cut = if fit == rest.len() {
            fit
        } else {
            let prefix = rest.get(..fit).unwrap_or_default();
            let sentence = sentence_end(prefix).filter(|&at| at * 2 >= fit);
            // The piece ends right before a space: a whole word fits.
            let word_end = rest.get(fit..).and_then(|t| t.chars().next()).is_some_and(char::is_whitespace).then_some(fit);
            let space = prefix.rfind(char::is_whitespace).filter(|&at| at > 0);
            // Not even one character fits: take it anyway, so the text always shrinks.
            sentence.or(word_end).or(space).unwrap_or(fit).max(rest.chars().next().map_or(rest.len(), char::len_utf8))
        };
        let (head, tail) = rest.split_at_checked(cut).unwrap_or((rest, ""));
        let head = head.trim();
        if !head.is_empty() {
            chunks.push(head.to_owned());
        }
        rest = tail.trim_start();
    }
    chunks
}

/// Where the last sentence of `text` ends (after `.`, `!`, `?` or `…` followed by a space).
fn sentence_end(text: &str) -> Option<usize> {
    let mut found = None;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(c, '.' | '!' | '?' | '…') && chars.peek().is_some_and(|(_, next)| next.is_whitespace()) {
            found = Some(i + c.len_utf8());
        }
    }
    found
}

/// The service's name of a voice: `en-US-AriaNeural` → `Microsoft Server Speech Text to Speech
/// Voice (en-US, AriaNeural)`; anything else stays as it is.
fn long_voice_name(voice: &str) -> String {
    let parts: Vec<&str> = voice.split('-').collect();
    if let [lang, region, rest @ ..] = parts.as_slice()
        && let Some((name, extra)) = rest.split_last()
        && lang.len() >= 2
        && lang.bytes().all(|b| b.is_ascii_lowercase())
        && region.len() >= 2
        && region.bytes().all(|b| b.is_ascii_uppercase())
        && name.ends_with("Neural")
    {
        let region = std::iter::once(*region).chain(extra.iter().copied()).collect::<Vec<_>>().join("-");
        return format!("Microsoft Server Speech Text to Speech Voice ({lang}-{region}, {name})");
    }
    voice.to_owned()
}

/// The locale a voice speaks, from its name (`bs-BA-VesnaNeural` → `bs-BA`).
fn voice_locale(voice: &str) -> String {
    let mut parts = voice.split('-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(lang), Some(region), Some(_)) if lang.bytes().all(|b| b.is_ascii_alphabetic()) && region.bytes().all(|b| b.is_ascii_alphabetic()) => {
            format!("{lang}-{region}")
        }
        _ => "en-US".to_owned(),
    }
}

/// A voice-list entry; `None` without a `ShortName`.
fn edge_voice(v: &Value) -> Option<TtsVoice> {
    let id = text(v, "ShortName")?;
    let friendly = text(v, "FriendlyName");
    let name = text(v, "DisplayName").or_else(|| friendly.as_deref().and_then(friendly_voice_name)).unwrap_or_else(|| id.clone());
    let locale = text(v, "Locale");
    let tag = v.get("VoiceTag");
    let described: Vec<String> = ["ContentCategories", "VoicePersonalities"]
        .iter()
        .flat_map(|key| tag.and_then(|t| t.get(*key)).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default())
        .filter_map(|s| s.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned))
        .collect();
    Some(TtsVoice {
        id,
        name,
        languages: locale.iter().cloned().collect(),
        locale,
        gender: text(v, "Gender"),
        description: (!described.is_empty()).then(|| described.join(", ")),
        preview_url: None,
    })
}

/// `Microsoft Aria Online (Natural) - English (United States)` → `Aria`.
fn friendly_voice_name(friendly: &str) -> Option<String> {
    let head = friendly.split(" - ").next()?.trim();
    let head = head.strip_prefix("Microsoft ").unwrap_or(head);
    let name = head.split(" Online").next()?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// `Microsoft Aria Online (Natural) - English (United States)` → `English (United States)`.
fn friendly_language(friendly: &str) -> Option<String> {
    let (_, language) = friendly.split_once(" - ")?;
    let language = language.trim();
    (!language.is_empty()).then(|| language.to_owned())
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

/// 32 hex characters, different for every call (not secret).
fn request_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let digest = Sha256::digest(format!("{nanos}-{}-{n}", std::process::id()).as_bytes());
    digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// JavaScript's `Date().toString()` in UTC: `Thu Oct 09 2025 08:53:20 GMT+0000 (Coordinated
/// Universal Time)`.
fn js_date(unix_s: u64) -> String {
    let (weekday, y, mo, d, h, mi, s) = parts(unix_s);
    format!("{weekday} {mo} {d:02} {y} {h:02}:{mi:02}:{s:02} GMT+0000 (Coordinated Universal Time)")
}

/// An HTTP `Date`: `Thu, 09 Oct 2025 08:53:20 GMT`.
pub fn http_date(unix_s: u64) -> String {
    let (weekday, y, mo, d, h, mi, s) = parts(unix_s);
    format!("{weekday}, {d:02} {mo} {y} {h:02}:{mi:02}:{s:02} GMT")
}

/// Unix seconds of an HTTP `Date` (`Thu, 09 Oct 2025 08:53:20 GMT`).
fn parse_http_date(date: &str) -> Option<u64> {
    let fields: Vec<&str> = date.split_whitespace().collect();
    let [_, day, month, year, time, ..] = fields.as_slice() else { return None };
    let day: u32 = day.parse().ok()?;
    let month = u32::try_from(MONTHS.iter().position(|m| m.eq_ignore_ascii_case(month))? + 1).ok()?;
    let year: i64 = year.parse().ok()?;
    let mut hms = time.split(':').map(|n| n.parse::<u64>().ok());
    let (h, mi, s) = (hms.next()??, hms.next()??, hms.next()??);
    if !(1..=31).contains(&day) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    let days = u64::try_from(days_from_civil(year, month, day)).ok()?;
    Some(days * 86_400 + h * 3600 + mi * 60 + s)
}

/// (weekday, year, month name, day, hour, minute, second) of `unix_s` in UTC.
fn parts(unix_s: u64) -> (&'static str, u64, &'static str, u64, u64, u64, u64) {
    let days = unix_s / 86_400;
    let rem = unix_s % 86_400;
    let (y, m, d) = civil_from_days(days);
    let weekday = WEEKDAYS.get(usize::try_from((days + 4) % 7).unwrap_or(0)).copied().unwrap_or_default();
    let month = MONTHS.get(usize::try_from(m.saturating_sub(1)).unwrap_or(0)).copied().unwrap_or_default();
    (weekday, y, month, d, rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Days since 1970-01-01 to (year, month, day) (H. Hinnant's `civil_from_days`, from 1970 on).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + u64::from(month <= 2), month, day)
}

/// (year, month, day) to days since 1970-01-01 (H. Hinnant's `days_from_civil`).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = i64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use craftcrew_testkit::{EDGE_HELLO_MP3, FakeEdge, FakeEdgeOptions};

    use super::*;

    const VERSION: &str = "143.0.3650.75";

    fn client(fake: &FakeEdge) -> Edge {
        Edge::new(curl_for_tests(), &fake.url(), &fake.voices_url(), VERSION)
    }

    thread_local! {
        /// The test kit's stand-in for `curl`, one per test (each runs on its own thread; the
        /// folder goes with it).
        static CURL: (tempfile::TempDir, PathBuf) = {
            let dir = tempfile::tempdir().unwrap();
            let curl = craftcrew_testkit::fake_curl(dir.path()).unwrap();
            (dir, curl)
        };
    }

    /// The system `curl` behind the test kit's stand-in: it asks no proxy the person running the
    /// tests has set (a proxy answers for a service that is not there, and the test of a lost
    /// connection sees an HTTP error instead), and it reaches only this machine.
    fn curl_for_tests() -> PathBuf {
        CURL.with(|(_, curl)| curl.clone())
    }

    /// `muid=` and 32 upper-case hex characters, then `;`.
    fn is_muid(cookie: &str) -> bool {
        cookie
            .strip_prefix("muid=")
            .and_then(|c| c.strip_suffix(';'))
            .is_some_and(|id| id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b)))
    }

    /// The token of any second in `from..=to`.
    fn tokens(from: u64, to: u64) -> Vec<String> {
        (from..=to).map(sec_ms_gec).collect()
    }

    #[test]
    fn the_token_of_a_known_time() {
        // As `edge-tts` 7.3.1 (`generate_sec_ms_gec_v2`) makes them.
        assert_eq!(sec_ms_gec(0), "52BC7A17B50DFEC9-28C4394775C8751CD2F6859C030C06DB1489ACAB3B3A7651831FC26895177ED6");
        assert_eq!(sec_ms_gec(1_700_000_000), "2CD23A2CA0B2595A-F3C846C370E05F9CC83ACC5F995C5F5D87A4D0F14CE8936A0F902E64099E38A2");
        assert_eq!(sec_ms_gec(1_760_792_700), "F59837EE3B832B5B-6621F54483455928B94725B814ECE44C736DBB5E5422DF440F98BACB56B5A266");
        // Rounded down to 5 minutes: the same token for the whole window.
        assert_eq!(sec_ms_gec(1_760_000_299), sec_ms_gec(1_760_000_123));
        // The windows start at Windows file time multiples of 300 s: here at …100 and …400.
        assert_ne!(sec_ms_gec(1_760_000_400), sec_ms_gec(1_760_000_399));
        assert_eq!(sec_ms_gec(1_760_000_100), sec_ms_gec(1_760_000_399));
    }

    #[test]
    fn voices_and_languages_from_the_list() {
        let fake = FakeEdge::start().unwrap();
        let (voices, languages) = client(&fake).catalog().unwrap();
        assert_eq!(
            voices.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(),
            ["bs-BA-VesnaNeural", "en-US-AriaNeural", "en-US-GuyNeural", "hr-HR-GabrijelaNeural", "sr-RS-SophieNeural"]
        );
        let vesna = &voices[0];
        assert_eq!(vesna.name, "Vesna");
        assert_eq!(vesna.locale.as_deref(), Some("bs-BA"));
        assert_eq!(vesna.languages, ["bs-BA"]);
        assert_eq!(vesna.gender.as_deref(), Some("Female"));
        assert_eq!(vesna.description.as_deref(), Some("General, Friendly, Positive"));
        assert_eq!(voices[2].gender.as_deref(), Some("Male"));
        assert_eq!(voices[1].description.as_deref(), Some("News, Novel, Positive, Confident"));
        assert_eq!(
            languages,
            [
                TtsLanguage { code: "bs-BA".into(), name: "Bosnian (Bosnia and Herzegovina)".into() },
                TtsLanguage { code: "en-US".into(), name: "English (United States)".into() },
                TtsLanguage { code: "hr-HR".into(), name: "Croatian (Croatia)".into() },
                TtsLanguage { code: "sr-RS".into(), name: "Serbian (Cyrillic, Serbia)".into() },
                TtsLanguage { code: "xx-XX".into(), name: "xx-XX".into() },
            ]
        );
        assert_eq!(client(&fake).voices().unwrap().len(), 5);
        assert_eq!(client(&fake).languages().unwrap().len(), 5);

        let request = &fake.http().requests()[0];
        assert!(
            request
                .path
                .starts_with("/consumer/speech/synthesize/readaloud/voices/list?trustedclienttoken=6A5AA1D4EAFF4E9FB37E23D68491D6F4&Sec-MS-GEC="),
            "{}",
            request.path
        );
        assert!(request.path.ends_with("&Sec-MS-GEC-Version=2-143.0.3650.75"), "{}", request.path);
        assert!(request.header("user-agent").unwrap().contains("Edg/143.0.0.0"));
        assert!(is_muid(request.header("cookie").unwrap()), "{:?}", request.header("cookie"));
    }

    #[test]
    fn a_refused_voice_list_points_to_the_client_version() {
        let fake = FakeEdge::start().unwrap();
        fake.http().respond("/consumer/speech/synthesize/readaloud/voices/list", 403, "");
        let e = client(&fake).voices().unwrap_err();
        assert!(matches!(&e, TtsError::Refused(m) if m.contains("narration.edge.client_version")), "{e:?}");
        fake.http().respond("/consumer/speech/synthesize/readaloud/voices/list", 200, "<html>");
        assert!(matches!(client(&fake).voices(), Err(TtsError::Protocol(_))));
    }

    #[test]
    fn synthesize_returns_the_mp3_and_the_words() {
        let fake = FakeEdge::start().unwrap();
        let before = local_now_s();
        let synthesis = client(&fake).synthesize("Hello world", "en-US-AriaNeural", "+10%", "-5Hz").unwrap();
        let after = local_now_s();
        assert_eq!(synthesis.format, AudioFormat::Mp3);
        assert_eq!(synthesis.audio, EDGE_HELLO_MP3);
        assert_eq!(
            synthesis.words,
            [WordTiming { text: "Hello".into(), start_ms: 100, end_ms: 500 }, WordTiming { text: "world".into(), start_ms: 550, end_ms: 1050 }]
        );

        let connections = fake.connections();
        assert_eq!(connections.len(), 1);
        let c = &connections[0];
        assert!(c.path.starts_with("/consumer/speech/synthesize/readaloud/edge/v1?"), "{}", c.path);
        assert_eq!(c.query("TrustedClientToken"), Some(TRUSTED_CLIENT_TOKEN));
        assert!(tokens(before, after).iter().any(|t| Some(t.as_str()) == c.query("Sec-MS-GEC")), "{}", c.path);
        assert_eq!(c.query("Sec-MS-GEC-Version"), Some("2-143.0.3650.75"));
        let id = c.query("ConnectionId").unwrap();
        assert!(id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()), "{id}");
        assert_eq!(c.header("origin"), Some(ORIGIN));
        assert!(c.header("user-agent").unwrap().ends_with("Edg/143.0.0.0"));
        assert!(is_muid(c.header("cookie").unwrap()), "{:?}", c.header("cookie"));
        assert_eq!(c.header("pragma"), Some("no-cache"));
        assert_eq!(c.header("cache-control"), Some("no-cache"));

        assert_eq!(c.messages.len(), 2);
        let config = &c.messages[0];
        assert!(config.starts_with("X-Timestamp:") && config.contains(" GMT+0000 (Coordinated Universal Time)\r\n"), "{config}");
        assert!(config.contains("\r\nPath:speech.config\r\n\r\n{\"context\":{\"synthesis\""), "{config}");
        assert!(config.ends_with(SPEECH_CONFIG));
        let ssml_message = &c.messages[1];
        assert!(ssml_message.starts_with("X-RequestId:"), "{ssml_message}");
        assert!(ssml_message.contains("\r\nContent-Type:application/ssml+xml\r\nX-Timestamp:"), "{ssml_message}");
        assert!(ssml_message.contains("(Coordinated Universal Time)Z\r\nPath:ssml\r\n\r\n"), "{ssml_message}");
        assert_eq!(
            c.ssml(),
            Some(
                "<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='en-US'><voice name='Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)'><prosody pitch='-5Hz' rate='+10%' volume='+0%'>Hello world</prosody></voice></speak>"
            )
        );
    }

    #[test]
    fn a_dropped_connection_is_opened_once_more() {
        let fake = FakeEdge::start_with(FakeEdgeOptions { drop_first: true, ..FakeEdgeOptions::default() }).unwrap();
        let synthesis = client(&fake).synthesize("Hello world", "en-US-AriaNeural", "+0%", "+0Hz").unwrap();
        // The whole part again on a new connection: the audio and the words once.
        assert_eq!(synthesis.audio, EDGE_HELLO_MP3);
        assert_eq!(synthesis.words.len(), 2);
        let connections = fake.connections();
        assert_eq!(connections.len(), 2);
        assert_eq!(connections[0].ssml(), connections[1].ssml());

        // A service that is not there is asked twice, then the error is the network's.
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let edge = Edge::new(curl_for_tests(), &format!("ws://{closed}/edge/v1"), "http://127.0.0.1:1/voices/list", VERSION);
        let started = Instant::now();
        assert!(matches!(edge.synthesize("Hi", "en-US-AriaNeural", "+0%", "+0Hz"), Err(e) if e.is_network()));
        assert!(started.elapsed() >= crate::RETRY_PAUSE, "the second try waits");
    }

    #[test]
    fn text_is_escaped_and_cleaned() {
        let fake = FakeEdge::start().unwrap();
        client(&fake).synthesize("Tom & Jerry <3 \"quotes\" 'it's'\u{7}bell\nnew\tline", "bs-BA-VesnaNeural", "+0%", "+0Hz").unwrap();
        let ssml = fake.connections()[0].ssml().unwrap().to_owned();
        assert!(ssml.contains("xml:lang='bs-BA'"), "{ssml}");
        assert!(ssml.contains(">Tom &amp; Jerry &lt;3 &quot;quotes&quot; &apos;it&apos;s&apos;bell new line</prosody>"), "{ssml}");
    }

    #[test]
    fn long_text_is_spoken_in_parts_with_moved_times() {
        let fake = FakeEdge::start().unwrap();
        let text: String = (0..300).map(|i| format!("Sentence number {i} & more. ")).collect();
        let synthesis = client(&fake).synthesize(&text, "en-US-AriaNeural", "+0%", "+0Hz").unwrap();
        let connections = fake.connections();
        let parts = connections.len();
        assert!(parts >= 3, "{parts} parts");

        let mut spoken = Vec::new();
        for c in &connections {
            let ssml = c.ssml().unwrap();
            let body = ssml.split_once("volume='+0%'>").unwrap().1.strip_suffix("</prosody></voice></speak>").unwrap();
            assert!(body.len() <= MAX_SSML_TEXT_BYTES, "{} bytes", body.len());
            assert!(body.ends_with("more."), "parts end with a sentence: {body}");
            spoken.push(body.replace("&amp;", "&"));
        }
        assert_eq!(spoken.join(" "), text.trim());

        assert_eq!(synthesis.audio, EDGE_HELLO_MP3.repeat(parts));
        assert_eq!(synthesis.words.len(), 2 * parts);
        // Each part lasts until "world" ends (1050 ms; its 600 MP3 bytes are only 100 ms).
        for (i, pair) in synthesis.words.chunks(2).enumerate() {
            let offset = 1050 * i as u64;
            assert_eq!(pair[0], WordTiming { text: "Hello".into(), start_ms: offset + 100, end_ms: offset + 500 });
            assert_eq!(pair[1], WordTiming { text: "world".into(), start_ms: offset + 550, end_ms: offset + 1050 });
        }
    }

    #[test]
    fn a_403_is_tried_once_more_by_microsofts_clock() {
        let now = local_now_s();
        let fake =
            FakeEdge::start_with(FakeEdgeOptions { refuse_first: true, date: Some(http_date(now + 3600)), ..FakeEdgeOptions::default() }).unwrap();
        let edge = client(&fake);
        let synthesis = edge.synthesize("Hello world", "en-US-AriaNeural", "+0%", "+0Hz").unwrap();
        assert_eq!(synthesis.audio, EDGE_HELLO_MP3);
        let connections = fake.connections();
        assert_eq!(connections.len(), 2);
        assert!(connections[0].refused && !connections[1].refused);
        let first = connections[0].query("Sec-MS-GEC").unwrap();
        let second = connections[1].query("Sec-MS-GEC").unwrap();
        let later = local_now_s();
        assert!(tokens(now, later).iter().any(|t| t == first), "the first token is by this Mac's clock");
        assert!(tokens(now + 3600 - 2, later + 3600 + 2).iter().any(|t| t == second), "the second is an hour ahead");
        assert_ne!(first, second);

        // The clock's difference is kept for the next call.
        edge.synthesize("Hello", "en-US-AriaNeural", "+0%", "+0Hz").unwrap();
        let third = fake.connections()[2].query("Sec-MS-GEC").unwrap().to_owned();
        assert!(tokens(now + 3600 - 2, local_now_s() + 3600 + 2).contains(&third));
    }

    #[test]
    fn a_second_403_is_an_error_about_the_client_version() {
        let fake = FakeEdge::start_with(FakeEdgeOptions { refuse_always: true, date: Some(http_date(local_now_s())), ..FakeEdgeOptions::default() })
            .unwrap();
        let e = client(&fake).synthesize("Hello", "en-US-AriaNeural", "+0%", "+0Hz").unwrap_err();
        assert_eq!(e, TtsError::Refused(REFUSED.into()));
        assert!(e.to_string().contains("narration.edge.client_version"), "{e}");
        assert_eq!(fake.connections().len(), 2, "exactly one more try");

        // Without a `Date` there is nothing to correct: no second try.
        let fake = FakeEdge::start_with(FakeEdgeOptions { refuse_always: true, ..FakeEdgeOptions::default() }).unwrap();
        assert_eq!(client(&fake).synthesize("Hello", "en-US-AriaNeural", "+0%", "+0Hz"), Err(TtsError::Refused(REFUSED.into())));
        assert_eq!(fake.connections().len(), 1);
    }

    #[test]
    fn a_turn_without_audio_is_an_error() {
        let fake = FakeEdge::start_with(FakeEdgeOptions { no_audio: true, ..FakeEdgeOptions::default() }).unwrap();
        let e = client(&fake).synthesize("Hello", "en-US-AriaNeural", "+0%", "+0Hz").unwrap_err();
        assert!(matches!(&e, TtsError::Protocol(m) if m.contains("no audio")), "{e:?}");
    }

    #[test]
    fn bad_input_is_refused_before_connecting() {
        let fake = FakeEdge::start().unwrap();
        let edge = client(&fake);
        for rate in ["10%", "+1000%", "+10", "+x%", "", "+10Hz", "++1%", "+%", "+１%"] {
            assert!(
                matches!(edge.synthesize("Hi", "en-US-AriaNeural", rate, "+0Hz"), Err(TtsError::Refused(m)) if m.contains("narration.edge.rate")),
                "{rate:?}"
            );
        }
        for pitch in ["+5%", "5Hz", "+Hz", "-1234Hz", "+5hz", "+5 Hz"] {
            assert!(
                matches!(edge.synthesize("Hi", "en-US-AriaNeural", "+0%", pitch), Err(TtsError::Refused(m)) if m.contains("narration.edge.pitch")),
                "{pitch:?}"
            );
        }
        for voice in ["", "en-US-Aria'Neural", "<voice>"] {
            assert!(matches!(edge.synthesize("Hi", voice, "+0%", "+0Hz"), Err(TtsError::Refused(_))), "{voice:?}");
        }
        assert!(matches!(edge.synthesize(" \n\u{0}\t ", "en-US-AriaNeural", "+0%", "+0Hz"), Err(TtsError::Refused(m)) if m.contains("no text")));
        assert!(fake.connections().is_empty());
    }

    #[test]
    fn connection_failures() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let edge = Edge::new(curl_for_tests(), &format!("ws://{closed}/edge/v1"), "http://127.0.0.1:1/voices/list", VERSION);
        assert!(matches!(edge.synthesize("Hi", "en-US-AriaNeural", "+0%", "+0Hz"), Err(TtsError::Network(m)) if m.contains("no connection")));
        assert!(matches!(edge.voices(), Err(TtsError::Network(m)) if m.contains("no connection to Edge TTS")));

        for url in ["https://speech.platform.bing.com/edge/v1", "wss://", "ws://host:port/x"] {
            let edge = Edge::new(curl_for_tests(), url, "", VERSION);
            assert!(
                matches!(edge.synthesize("Hi", "en-US-AriaNeural", "+0%", "+0Hz"), Err(TtsError::Refused(m)) if m.contains("narration.edge.url")),
                "{url}"
            );
        }
    }

    #[test]
    fn rate_and_pitch() {
        for ok in ["+0%", "-50%", "+100%", "+999%", "-1%"] {
            assert!(signed_amount(ok, "%"), "{ok}");
        }
        for ok in ["+0Hz", "-10Hz", "+100Hz"] {
            assert!(signed_amount(ok, "Hz"), "{ok}");
        }
        for bad in ["0%", "+%", "+1000%", "-5", "+5Hz", "%", "+-5%", "+5.5%", "+٣%"] {
            assert!(!signed_amount(bad, "%"), "{bad}");
        }
    }

    #[test]
    fn xml_and_text() {
        assert_eq!(escape_xml(r#"a & b < c > d " e ' f"#), "a &amp; b &lt; c &gt; d &quot; e &apos; f");
        assert_eq!(escape_xml("čćž — ok"), "čćž — ok");
        assert_eq!(clean_text("a\u{0}b\u{1b}c\r\nd\te\u{7f}"), "abc  d e");
    }

    #[test]
    fn splitting_text() {
        assert_eq!(split_text("  short text  ", 4000), ["short text"]);
        assert!(split_text("   ", 4000).is_empty());
        assert_eq!(split_text("One two three. Four five six.", 20), ["One two three.", "Four five six."]);
        assert_eq!(split_text("aaaa bbbb cccc", 10), ["aaaa bbbb", "cccc"]);
        // A sentence end early in the piece loses to the last space.
        assert_eq!(split_text("A. bbbb cccc dddd eeee", 15), ["A. bbbb cccc", "dddd eeee"]);
        // `&` counts as the 5 bytes of `&amp;`.
        assert_eq!(split_text("& & & &", 11), ["& &", "& &"]);
        assert_eq!(split_text("& & & &", 10), ["&", "&", "&", "&"]);
        // No space: cut inside the word, on a character boundary.
        let word = "ž".repeat(3000);
        let parts = split_text(&word, 4000);
        assert_eq!(parts.len(), 2);
        assert!(parts.iter().all(|p| p.len() <= 4000));
        assert_eq!(parts.concat(), word);
        // Nothing fits: one character at a time, never stuck.
        assert_eq!(split_text("&&", 1), ["&", "&"]);
    }

    #[test]
    fn voice_names() {
        assert_eq!(long_voice_name("en-US-AriaNeural"), "Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)");
        assert_eq!(long_voice_name("zh-CN-liaoning-XiaobeiNeural"), "Microsoft Server Speech Text to Speech Voice (zh-CN-liaoning, XiaobeiNeural)");
        assert_eq!(
            long_voice_name("Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)"),
            "Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)"
        );
        assert_eq!(long_voice_name("en-US-Aria"), "en-US-Aria");
        assert_eq!(voice_locale("sr-RS-SophieNeural"), "sr-RS");
        assert_eq!(voice_locale("Aria"), "en-US");
        assert_eq!(friendly_voice_name("Microsoft Aria Online (Natural) - English (United States)").as_deref(), Some("Aria"));
        assert_eq!(friendly_language("Microsoft Aria Online (Natural) - English (United States)").as_deref(), Some("English (United States)"));
    }

    #[test]
    fn messages() {
        assert_eq!(header("X-RequestId:abc\r\nPath:turn.end", "path"), Some("turn.end"));
        assert_eq!(split_message("Path:x\r\n\r\n{}"), ("Path:x", "{}"));
        let mut binary = 18u16.to_be_bytes().to_vec();
        binary.extend_from_slice(b"Path:audio\r\nX-A:1\r\n");
        binary.extend_from_slice(b"mp3");
        assert_eq!(binary.len(), 2 + 19 + 3);
        assert_eq!(audio_payload(&binary).unwrap(), b"\nmp3", "the header length is taken as given");
        let mut metadata = 6u16.to_be_bytes().to_vec();
        metadata.extend_from_slice(b"Path:xdata");
        assert_eq!(audio_payload(&metadata).unwrap(), b"");
        for bad in [&b""[..], &[0][..], &[0, 9, b'a'][..]] {
            assert!(matches!(audio_payload(bad), Err(TtsError::Protocol(_))), "{bad:?}");
        }
        let words = word_boundaries(
            r#"{"Metadata":[{"Type":"WordBoundary","Data":{"Offset":1000000,"Duration":4000000,"text":{"Text":"Hi"}}},{"Type":"SessionEnd","Data":{"Offset":0}},{"Type":"WordBoundary","Data":{}}]}"#,
        );
        assert_eq!(words, [WordTiming { text: "Hi".into(), start_ms: 100, end_ms: 500 }]);
        assert!(word_boundaries("not json").is_empty());
    }

    #[test]
    fn dates() {
        assert_eq!(js_date(1_760_000_000), "Thu Oct 09 2025 08:53:20 GMT+0000 (Coordinated Universal Time)");
        assert_eq!(http_date(1_760_000_000), "Thu, 09 Oct 2025 08:53:20 GMT");
        assert_eq!(http_date(951_868_799), "Tue, 29 Feb 2000 23:59:59 GMT");
        assert_eq!(parse_http_date("Thu, 09 Oct 2025 08:53:20 GMT"), Some(1_760_000_000));
        assert_eq!(parse_http_date("Tue, 29 Feb 2000 23:59:59 GMT"), Some(951_868_799));
        for t in [0, 86_399, 1_000_000_000, 1_793_491_200, 4_102_444_800] {
            assert_eq!(parse_http_date(&http_date(t)), Some(t), "{t}");
        }
        for bad in [
            "",
            "yesterday",
            "Thu, 09 Foo 2025 08:53:20 GMT",
            "Thu, 32 Oct 2025 08:53:20 GMT",
            "Thu, 09 Oct 2025 25:00:00 GMT",
            "Thu, 09 Oct 1969 00:00:00 GMT",
        ] {
            assert_eq!(parse_http_date(bad), None, "{bad}");
        }
    }
}
