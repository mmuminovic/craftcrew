//! Speech as text: what the hub's `transcribe` wrote, and a transcript in the form FilmCraft's
//! `transcript.set` takes, so its `transcript.removePauses`, `transcript.removeFillers` and
//! `transcript.createCaptions` work on words CraftCrew timed (a transcription, or a narration).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::captions::Words;

/// What one `transcribe` wrote, beside each other in the assets folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transcribed {
    /// `<name>.srt`: the speech as subtitles.
    pub srt: PathBuf,
    /// `<name>.words.json` ([`Words`]): when each word is heard, as the narrator writes it.
    pub words: PathBuf,
    /// `<name>.txt`: the speech as plain text, a new paragraph after each longer pause.
    pub text: PathBuf,
    /// The language spoken: the one asked for, else the one the model heard.
    pub language: Option<String>,
    /// The length of the recording's sound.
    pub duration_ms: u64,
    pub word_count: usize,
    /// The speech model that listened (`base`), when its file tells.
    pub model: Option<String>,
}

/// FilmCraft counts time in ticks: 254 016 000 000 a second.
pub const FILM_TICKS_PER_MS: u64 = 254_016_000;

/// The one speaker a transcript made here has: neither the narrator nor whisper.cpp tells
/// speakers apart.
pub const FILM_SPEAKER: &str = "Speaker 1";

/// The `transcript` of FilmCraft's `transcript.set {item, transcript}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilmTranscript {
    /// Two or three letters (`en`); left out when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    pub speakers: Vec<FilmSpeaker>,
    pub words: Vec<FilmWord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilmSpeaker {
    pub name: String,
}

/// One word; `start` and `end` in ticks from the start of the clip's media.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilmWord {
    pub text: String,
    pub start: u64,
    pub end: u64,
    /// The index into [`FilmTranscript::speakers`].
    pub speaker: u32,
}

/// `words` as FilmCraft takes them: milliseconds become ticks, a word without text is left out,
/// a word that would end before it starts ends where it starts, and the language loses its
/// region (`en-US` → `en`).
pub fn film_transcript(words: &Words) -> FilmTranscript {
    let language =
        words.language.as_deref().and_then(|l| l.split(['-', '_']).next()).map(|l| l.trim().to_ascii_lowercase()).filter(|l| !l.is_empty());
    let ticks = |ms: u64| ms.saturating_mul(FILM_TICKS_PER_MS);
    let words = words
        .words
        .iter()
        .filter(|w| !w.text.trim().is_empty())
        .map(|w| FilmWord { text: w.text.trim().to_owned(), start: ticks(w.start_ms), end: ticks(w.end_ms.max(w.start_ms)), speaker: 0 })
        .collect();
    FilmTranscript { language, speakers: vec![FilmSpeaker { name: FILM_SPEAKER.to_owned() }], words }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WordTiming;

    fn word(text: &str, start_ms: u64, end_ms: u64) -> WordTiming {
        WordTiming { text: text.to_owned(), start_ms, end_ms }
    }

    #[test]
    fn words_become_a_filmcraft_transcript_in_ticks() {
        let words = Words {
            language: Some("en-US".to_owned()),
            duration_ms: Some(2000),
            words: vec![word("Hello", 100, 400), word(" world. ", 450, 800), word("  ", 800, 900), word("Again", 1500, 1400)],
        };
        let film = film_transcript(&words);
        // What FilmCraft 0.20.1 takes as `transcript.set`'s `transcript` (tried on its own CLI).
        assert_eq!(
            serde_json::to_value(&film).unwrap(),
            serde_json::json!({
                "language": "en",
                "speakers": [{"name": "Speaker 1"}],
                "words": [
                    {"text": "Hello", "start": 25_401_600_000u64, "end": 101_606_400_000u64, "speaker": 0},
                    {"text": "world.", "start": 114_307_200_000u64, "end": 203_212_800_000u64, "speaker": 0},
                    {"text": "Again", "start": 381_024_000_000u64, "end": 381_024_000_000u64, "speaker": 0},
                ],
            })
        );
        // A second is 254 016 000 000 ticks.
        assert_eq!(film_transcript(&Words { words: vec![word("a", 1000, 2000)], ..Words::default() }).words[0].start, 254_016_000_000);
    }

    #[test]
    fn an_unknown_language_is_left_out_and_a_day_does_not_overflow() {
        let film = film_transcript(&Words { language: Some(" ".to_owned()), duration_ms: None, words: vec![word("late", 86_400_000, u64::MAX)] });
        assert!(serde_json::to_value(&film).unwrap().get("language").is_none());
        assert_eq!(film.words[0].start, 86_400_000 * FILM_TICKS_PER_MS);
        assert_eq!(film.words[0].end, u64::MAX);
    }
}
