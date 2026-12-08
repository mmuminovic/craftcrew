//! `craftcrew tts status | voices | languages | models | key set | key clear | say`: the narrator
//! from the terminal, through the daemon (`tts.*`). The ElevenLabs key is read from stdin or typed
//! without echo, never taken as an argument (which `ps` and the shell history would keep).

use std::io::{IsTerminal as _, Read as _, Write as _};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{Said, TtsStatus};
use craftcrew_proto::{TtsLanguage, TtsModel, TtsProvider, TtsVoice};
use serde_json::{Value, json};

/// Speaking a long text and reading a voice list can take a while.
pub const TTS_TIMEOUT: Duration = Duration::from_secs(5 * 60);

fn print_json<T: serde::Serialize>(value: &T) -> Result<(), String> {
    println!("{}", serde_json::to_string_pretty(value).map_err(|e| e.to_string())?);
    Ok(())
}

pub fn parse_provider(text: &str) -> Result<TtsProvider, String> {
    text.trim().to_ascii_lowercase().parse().map_err(|e: craftcrew_proto::ParseError| e.to_string())
}

/// `craftcrew tts status`.
pub fn status(client: &Client, refresh: bool, json: bool) -> Result<(), String> {
    let status: TtsStatus = client.call("tts.status", &json!({"refresh": refresh})).map_err(|e| e.to_string())?;
    if json {
        return print_json(&status);
    }
    print!("{}", describe_status(&status));
    Ok(())
}

fn describe_status(s: &TtsStatus) -> String {
    let mark = |p: TtsProvider| if p == s.default_provider { " (default)" } else { "" };
    let mut text = format!("Edge TTS{}\n  voice {} · language {}\n", mark(TtsProvider::Edge), s.edge.voice, s.edge.language);
    if let Some(problem) = &s.edge.problem {
        text.push_str(&format!("  ⚠ last time: {problem}\n"));
    }
    let el = &s.elevenlabs;
    text.push_str(&format!("ElevenLabs{}\n", mark(TtsProvider::ElevenLabs)));
    match &el.key_masked {
        None => text.push_str("  no API key: `craftcrew tts key set` (it is read from stdin, never from the command line)\n"),
        Some(masked) => text.push_str(&format!("  key {masked}\n")),
    }
    let voice = match (&el.voice_name, &el.voice) {
        (Some(name), Some(id)) => format!("{name} ({id})"),
        (None, Some(id)) => id.clone(),
        _ => "none chosen".to_owned(),
    };
    text.push_str(&format!("  voice {voice} · model {} · language {}\n", el.model, el.language.as_deref().unwrap_or("detected")));
    if let Some(c) = &el.credits {
        let resets = c.resets_at_ms.map(|ms| format!(", resets {}", craftcrew_core::time::utc_minute(ms))).unwrap_or_default();
        text.push_str(&format!("  {} of {} characters used this month{resets}\n", c.used, c.limit));
    }
    if let Some(problem) = &el.problem {
        text.push_str(&format!("  ⚠ {problem}\n"));
    }
    text
}

/// `craftcrew tts voices`.
pub fn voices(client: &Client, provider: Option<TtsProvider>, language: Option<&str>, refresh: bool, json: bool) -> Result<(), String> {
    let voices: Vec<TtsVoice> =
        client.call("tts.voices", &json!({"provider": provider, "language": language, "refresh": refresh})).map_err(|e| e.to_string())?;
    if json {
        return print_json(&voices);
    }
    if voices.is_empty() {
        println!("No voices{}.", language.map(|l| format!(" for \"{l}\"")).unwrap_or_default());
        return Ok(());
    }
    print!("{}", voice_table(&voices));
    Ok(())
}

fn voice_table(voices: &[TtsVoice]) -> String {
    let language = |v: &TtsVoice| v.locale.clone().unwrap_or_else(|| if v.languages.is_empty() { "any".to_owned() } else { v.languages.join(",") });
    let rows: Vec<[String; 4]> = voices.iter().map(|v| [v.id.clone(), v.name.clone(), language(v), v.gender.clone().unwrap_or_default()]).collect();
    let header = ["ID", "NAME", "LANGUAGE", "GENDER"].map(str::to_owned);
    let width = |i: usize| rows.iter().chain(std::iter::once(&header)).map(|r| r[i].chars().count()).max().unwrap_or(0);
    let (w0, w1, w2) = (width(0), width(1), width(2));
    std::iter::once(&header)
        .chain(rows.iter())
        .map(|[id, name, lang, gender]| format!("{id:<w0$}  {name:<w1$}  {lang:<w2$}  {gender}").trim_end().to_owned() + "\n")
        .collect()
}

/// `craftcrew tts languages`.
pub fn languages(client: &Client, provider: Option<TtsProvider>, json: bool) -> Result<(), String> {
    let languages: Vec<TtsLanguage> = client.call("tts.languages", &json!({"provider": provider})).map_err(|e| e.to_string())?;
    if json {
        return print_json(&languages);
    }
    if languages.is_empty() {
        println!("No languages.");
    }
    let width = languages.iter().map(|l| l.code.len()).max().unwrap_or(0);
    for l in &languages {
        println!("{:<width$}  {}", l.code, l.name);
    }
    Ok(())
}

/// `craftcrew tts models`.
pub fn models(client: &Client, refresh: bool, json: bool) -> Result<(), String> {
    let models: Vec<TtsModel> = client.call("tts.models", &json!({"refresh": refresh})).map_err(|e| e.to_string())?;
    if json {
        return print_json(&models);
    }
    for m in &models {
        let codes: Vec<&str> = m.languages.iter().map(|l| l.code.as_str()).collect();
        println!("{:<28} {}  ({} languages: {})", m.id, m.name, codes.len(), codes.join(", "));
    }
    Ok(())
}

/// `craftcrew tts key set`: the key from stdin, or typed without echo in a terminal.
pub fn key_set(client: &Client) -> Result<(), String> {
    let key = if std::io::stdin().is_terminal() { read_hidden("ElevenLabs API key: ")? } else { read_stdin()? };
    let key = key.trim();
    if key.is_empty() {
        return Err("no key given".into());
    }
    let status: TtsStatus = client.call("tts.set_key", &json!({"key": key})).map_err(|e| e.to_string())?;
    println!("ElevenLabs key {} saved.", status.elevenlabs.key_masked.as_deref().unwrap_or(""));
    if let Some(c) = &status.elevenlabs.credits {
        println!("{} of {} characters used this month.", c.used, c.limit);
    }
    Ok(())
}

fn read_stdin() -> Result<String, String> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|e| format!("cannot read the key from stdin: {e}"))?;
    Ok(text)
}

/// A line typed with echo off (`stty -echo`), so the key is not shown.
fn read_hidden(prompt: &str) -> Result<String, String> {
    let stty = |arg: &str| Command::new("/bin/stty").arg(arg).stdin(Stdio::inherit()).status().is_ok_and(|s| s.success());
    print!("{prompt}");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let hidden = stty("-echo");
    let mut line = String::new();
    let read = std::io::stdin().read_line(&mut line);
    if hidden {
        stty("echo");
    }
    println!();
    read.map_err(|e| format!("cannot read the key: {e}"))?;
    Ok(line)
}

/// `craftcrew tts key clear`.
pub fn key_clear(client: &Client, yes: bool) -> Result<(), String> {
    if !yes && !crate::confirm("Remove the ElevenLabs API key from this Mac?")? {
        println!("Nothing removed.");
        return Ok(());
    }
    client.request("tts.clear_key", Value::Null).map_err(|e| e.to_string())?;
    println!("ElevenLabs key removed.");
    Ok(())
}

/// The options of `craftcrew tts say`.
pub struct SayOptions {
    pub provider: Option<TtsProvider>,
    pub voice: Option<String>,
    pub language: Option<String>,
    pub out: Option<PathBuf>,
    pub name: Option<String>,
}

/// `craftcrew tts say <TEXT|->`.
pub fn say(client: &Client, text: &str, opts: SayOptions, json: bool) -> Result<(), String> {
    let text = if text == "-" { read_stdin()? } else { text.to_owned() };
    let out = opts.out.as_deref().map(std::path::absolute).transpose().map_err(|e| format!("bad --out folder: {e}"))?;
    let params = json!({"text": text, "provider": opts.provider, "voice": opts.voice, "language": opts.language, "out": out, "name": opts.name});
    let said: Said = client.call("tts.say", &params).map_err(|e| e.to_string())?;
    if json {
        return print_json(&said);
    }
    println!("{} ({:.1} s, {}, {})", said.audio.display(), said.duration_ms as f64 / 1000.0, said.provider.display_name(), said.voice);
    if let Some(srt) = &said.srt {
        println!("{}", srt.display());
    }
    if let Some(words) = &said.words {
        println!("{}", words.display());
    }
    if let Some(note) = &said.note {
        println!("⚠ {note}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::TtsCredits;
    use craftcrew_proto::ipc::{EdgeStatus, ElevenLabsStatus};

    use super::*;

    #[test]
    fn a_voice_table() {
        let voices = [
            TtsVoice {
                id: "bs-BA-VesnaNeural".into(),
                name: "Vesna".into(),
                locale: Some("bs-BA".into()),
                gender: Some("Female".into()),
                ..TtsVoice::default()
            },
            TtsVoice { id: "21m00Tcm4TlvDq8ikWAM".into(), name: "Rachel".into(), languages: vec!["en".into(), "bs".into()], ..TtsVoice::default() },
            TtsVoice { id: "x".into(), name: "Any".into(), ..TtsVoice::default() },
        ];
        assert_eq!(
            voice_table(&voices),
            "ID                    NAME    LANGUAGE  GENDER\n\
             bs-BA-VesnaNeural     Vesna   bs-BA     Female\n\
             21m00Tcm4TlvDq8ikWAM  Rachel  en,bs\n\
             x                     Any     any\n"
        );
    }

    #[test]
    fn a_status() {
        let mut s = TtsStatus {
            default_provider: TtsProvider::Edge,
            edge: EdgeStatus { voice: "en-US-AriaNeural".into(), language: "en-US".into(), problem: None },
            elevenlabs: ElevenLabsStatus { model: "eleven_multilingual_v2".into(), ..ElevenLabsStatus::default() },
        };
        let text = describe_status(&s);
        assert!(
            text.starts_with("Edge TTS (default)\n  voice en-US-AriaNeural · language en-US\nElevenLabs\n  no API key: `craftcrew tts key set`"),
            "{text}"
        );
        s.elevenlabs.key_masked = Some("sk_…a1b2".into());
        s.elevenlabs.voice = Some("21m00Tcm4TlvDq8ikWAM".into());
        s.elevenlabs.voice_name = Some("Rachel".into());
        s.elevenlabs.credits = Some(TtsCredits { used: 12_345, limit: 100_000, resets_at_ms: None });
        let text = describe_status(&s);
        assert!(
            text.contains("  key sk_…a1b2\n  voice Rachel (21m00Tcm4TlvDq8ikWAM) · model eleven_multilingual_v2 · language detected\n"),
            "{text}"
        );
        assert!(text.contains("  12345 of 100000 characters used this month\n"), "{text}");
    }

    #[test]
    fn providers() {
        assert_eq!(parse_provider("ElevenLabs").unwrap(), TtsProvider::ElevenLabs);
        assert!(parse_provider("polly").unwrap_err().contains("edge, elevenlabs"));
    }
}
