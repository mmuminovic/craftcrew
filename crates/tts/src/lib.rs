//! `craftcrew-tts` (L1): CraftCrew's narrator.
//!
//! An agent writes the text, CraftCrew speaks it through ElevenLabs (paid, the user's API key)
//! or Microsoft Edge TTS (free, the unofficial "Read aloud" endpoint) and writes a WAV, with an
//! SRT of the words' timings, into the task's or session's folder. This crate holds what both
//! providers share: the result of a synthesis, its errors, WAV and SRT files, and the ElevenLabs
//! key in `~/.craftcrew/tokens/elevenlabs`, which never reaches an agent.

pub mod audio;
pub mod edge;
pub mod elevenlabs;
mod gec;
pub mod key;
mod private;
pub mod srt;

use std::time::{Duration, Instant};

pub use craftcrew_proto::{Narrator, TtsCredits, TtsLanguage, TtsModel, TtsProvider, TtsVoice, WordTiming};

/// The spoken text, as a provider returned it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Synthesis {
    pub audio: Vec<u8>,
    pub format: AudioFormat,
    /// When each word is heard; empty when the provider did not say.
    pub words: Vec<WordTiming>,
}

/// What `Synthesis::audio` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    /// MP3 (Edge TTS); made into a WAV with `afconvert` ([`audio::to_wav`]).
    Mp3,
    /// Raw signed 16-bit little-endian mono samples (ElevenLabs `pcm_24000`); made into a WAV
    /// without outside tools ([`audio::wav_from_pcm16`]).
    Pcm16 { sample_rate: u32 },
}

/// Why a narration failed, for people.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TtsError {
    #[error("there is no ElevenLabs API key: add it in Settings › Narrator")]
    NoKey,
    #[error("the ElevenLabs API key is empty: paste the whole key")]
    EmptyKey,
    #[error("ElevenLabs refused the key: check it in Settings › Narrator")]
    BadKey,
    #[error("the ElevenLabs quota is used up: {0}")]
    Quota(String),
    #[error("the speech service is busy (too many requests): try again in a moment")]
    RateLimited,
    #[error("cannot reach the speech service: {0}")]
    Network(String),
    #[error("the speech service refused the request: {0}")]
    Refused(String),
    #[error("the speech service answered something unexpected: {0}")]
    Protocol(String),
    #[error("the text is too long: at most {max} characters in one narration")]
    TooLong { max: usize },
    #[error("{0}")]
    Io(String),
}

impl TtsError {
    /// The service was not reached or did not answer: trying again may work.
    pub const fn is_network(&self) -> bool {
        matches!(self, Self::Network(_))
    }
}

/// A network error is tried again only when it came this soon: after a long wait (a timeout)
/// the caller is told at once.
pub const RETRY_WITHIN: Duration = Duration::from_secs(20);
/// The pause before the second try.
pub const RETRY_PAUSE: Duration = Duration::from_millis(400);

/// `turn`, and once more after `pause` when it failed with a network error within `within`.
/// Every other error, and the second try's, is returned as it is.
pub fn retry_network<T>(within: Duration, pause: Duration, mut turn: impl FnMut() -> Result<T, TtsError>) -> Result<T, TtsError> {
    let started = Instant::now();
    match turn() {
        Err(e) if e.is_network() && started.elapsed() <= within => {
            log::info!("narrator: {e}; trying once more");
            std::thread::sleep(pause);
            turn()
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_network_error_is_tried_once_more() {
        let none = Duration::ZERO;
        let run = |answers: &[Result<u8, TtsError>], within: Duration| {
            let mut left = answers.iter().cloned();
            let mut calls = 0;
            let got = retry_network(within, none, || {
                calls += 1;
                left.next().unwrap()
            });
            (got, calls)
        };
        let network = || Err(TtsError::Network("no connection".into()));
        // The second try's answer is the answer.
        assert_eq!(run(&[network(), Ok(7)], RETRY_WITHIN), (Ok(7), 2));
        // Only one more try.
        assert_eq!(
            run(&[network(), Err(TtsError::Network("still none".into())), Ok(7)], RETRY_WITHIN),
            (Err(TtsError::Network("still none".into())), 2)
        );
        // Nothing else is tried again.
        assert_eq!(run(&[Ok(1), Ok(2)], RETRY_WITHIN), (Ok(1), 1));
        assert_eq!(run(&[Err(TtsError::Refused("403".into())), Ok(2)], RETRY_WITHIN), (Err(TtsError::Refused("403".into())), 1));
        assert_eq!(run(&[Err(TtsError::RateLimited), Ok(2)], RETRY_WITHIN), (Err(TtsError::RateLimited), 1));
        // A network error that took longer than the limit (a timeout) is final.
        let mut calls = 0;
        let got: Result<u8, _> = retry_network(Duration::from_millis(5), none, || {
            calls += 1;
            std::thread::sleep(Duration::from_millis(30));
            Err(TtsError::Network("did not answer".into()))
        });
        assert_eq!((got, calls), (Err(TtsError::Network("did not answer".into())), 1));
    }

    #[test]
    fn errors_read_for_people() {
        assert_eq!(TtsError::BadKey.to_string(), "ElevenLabs refused the key: check it in Settings › Narrator");
        assert_eq!(TtsError::TooLong { max: 5000 }.to_string(), "the text is too long: at most 5000 characters in one narration");
        assert_eq!(TtsError::Network("timed out".into()).to_string(), "cannot reach the speech service: timed out");
    }
}
