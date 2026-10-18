//! Narration (text to speech): the providers, their voices and languages, a session's choice and
//! the word timings of a spoken text. Shared by the daemon (`craftcrew-tts`), the CLI and the UI.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::ParseError;

named_enum! {
    /// Who speaks a narration.
    #[derive(Default)]
    pub enum TtsProvider ("narration provider") {
        /// Microsoft Edge "Read aloud": free, no key, an unofficial endpoint.
        #[default]
        Edge = "edge",
        /// ElevenLabs: paid, with the user's API key (Settings › Narrator).
        ElevenLabs = "elevenlabs",
    }
}

impl TtsProvider {
    /// The name people see.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Edge => "Edge TTS",
            Self::ElevenLabs => "ElevenLabs",
        }
    }
}

/// One voice of a provider.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TtsVoice {
    /// Edge `ShortName` (`en-US-AriaNeural`) or ElevenLabs `voice_id`.
    pub id: String,
    pub name: String,
    /// Edge: the voice's locale (`en-US`); ElevenLabs: the accent's locale, when it says one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Languages the voice speaks (Edge: its locale; ElevenLabs: ISO 639-1 codes).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A short sample of the voice (ElevenLabs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<String>,
}

/// A language a provider speaks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TtsLanguage {
    /// Edge: a locale (`bs-BA`); ElevenLabs: ISO 639-1 (`bs`, `en`).
    pub code: String,
    /// For people: "Bosnian (Bosnia and Herzegovina)".
    pub name: String,
}

/// A model of a provider that speaks text (ElevenLabs `eleven_multilingual_v2`, …).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TtsModel {
    pub id: String,
    pub name: String,
    /// The languages it speaks (ISO 639-1 codes for ElevenLabs).
    pub languages: Vec<TtsLanguage>,
}

/// How much of a paid provider's monthly quota is used, in characters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TtsCredits {
    pub used: u64,
    pub limit: u64,
    /// When `used` goes back to 0, unix ms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resets_at_ms: Option<i64>,
}

/// A session's narrator; `None` takes the provider's default from the settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Narrator {
    pub provider: TtsProvider,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// When one word of a spoken text is heard, in milliseconds from the start of the audio.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WordTiming {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn providers_round_trip() {
        for (provider, name, display) in [(TtsProvider::Edge, "edge", "Edge TTS"), (TtsProvider::ElevenLabs, "elevenlabs", "ElevenLabs")] {
            assert_eq!(provider.as_str(), name);
            assert_eq!(provider.display_name(), display);
            assert_eq!(name.parse::<TtsProvider>().unwrap(), provider);
            let json = serde_json::to_string(&provider).unwrap();
            assert_eq!(json, format!("\"{name}\""));
            assert_eq!(serde_json::from_str::<TtsProvider>(&json).unwrap(), provider);
        }
        assert_eq!(TtsProvider::default(), TtsProvider::Edge);
        let e = "google".parse::<TtsProvider>().unwrap_err();
        assert_eq!(e.to_string(), "unknown value \"google\" for narration provider; allowed values: edge, elevenlabs");
    }

    #[test]
    fn voice_round_trips_and_reads_partial_json() {
        let voice = TtsVoice {
            id: "en-US-AriaNeural".into(),
            name: "Aria".into(),
            locale: Some("en-US".into()),
            languages: vec!["en-US".into()],
            gender: Some("Female".into()),
            description: Some("Positive, confident".into()),
            preview_url: None,
        };
        let json = serde_json::to_string(&voice).unwrap();
        assert!(!json.contains("preview_url"), "{json}");
        assert_eq!(serde_json::from_str::<TtsVoice>(&json).unwrap(), voice);

        let minimal: TtsVoice = serde_json::from_str(r#"{"id":"21m00Tcm4TlvDq8ikWAM","name":"Rachel"}"#).unwrap();
        assert_eq!(minimal, TtsVoice { id: "21m00Tcm4TlvDq8ikWAM".into(), name: "Rachel".into(), ..TtsVoice::default() });
    }

    #[test]
    fn language_round_trips() {
        let lang = TtsLanguage { code: "bs-BA".into(), name: "Bosnian (Bosnia and Herzegovina)".into() };
        let json = serde_json::to_string(&lang).unwrap();
        assert_eq!(json, r#"{"code":"bs-BA","name":"Bosnian (Bosnia and Herzegovina)"}"#);
        assert_eq!(serde_json::from_str::<TtsLanguage>(&json).unwrap(), lang);
    }

    #[test]
    fn narrator_round_trips_with_defaults() {
        let narrator = Narrator { provider: TtsProvider::ElevenLabs, voice: Some("21m00Tcm4TlvDq8ikWAM".into()), language: Some("bs".into()) };
        let json = serde_json::to_string(&narrator).unwrap();
        assert_eq!(json, r#"{"provider":"elevenlabs","voice":"21m00Tcm4TlvDq8ikWAM","language":"bs"}"#);
        assert_eq!(serde_json::from_str::<Narrator>(&json).unwrap(), narrator);

        let edge = Narrator::default();
        assert_eq!(serde_json::to_string(&edge).unwrap(), r#"{"provider":"edge"}"#);
        assert_eq!(serde_json::from_str::<Narrator>("{}").unwrap(), edge);
        assert!(serde_json::from_str::<Narrator>(r#"{"provider":"polly"}"#).is_err());
    }

    #[test]
    fn model_and_credits_round_trip() {
        let model = TtsModel {
            id: "eleven_flash_v2_5".into(),
            name: "Eleven Flash v2.5".into(),
            languages: vec![TtsLanguage { code: "bs".into(), name: "Bosnian".into() }],
        };
        let json = serde_json::to_string(&model).unwrap();
        assert_eq!(json, r#"{"id":"eleven_flash_v2_5","name":"Eleven Flash v2.5","languages":[{"code":"bs","name":"Bosnian"}]}"#);
        assert_eq!(serde_json::from_str::<TtsModel>(&json).unwrap(), model);

        let credits = TtsCredits { used: 12_345, limit: 100_000, resets_at_ms: Some(1_793_491_200_000) };
        let json = serde_json::to_string(&credits).unwrap();
        assert_eq!(json, r#"{"used":12345,"limit":100000,"resets_at_ms":1793491200000}"#);
        assert_eq!(serde_json::from_str::<TtsCredits>(&json).unwrap(), credits);
        assert_eq!(serde_json::from_str::<TtsCredits>("{}").unwrap(), TtsCredits::default());
    }

    #[test]
    fn word_timing_round_trips() {
        let word = WordTiming { text: "Hello".into(), start_ms: 100, end_ms: 450 };
        let json = serde_json::to_string(&word).unwrap();
        assert_eq!(json, r#"{"text":"Hello","start_ms":100,"end_ms":450}"#);
        assert_eq!(serde_json::from_str::<WordTiming>(&json).unwrap(), word);
    }
}
