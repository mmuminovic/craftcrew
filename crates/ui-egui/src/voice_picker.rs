//! Picking a narrator's language and voice: a list with a filter at its top (hundreds of Edge
//! voices are never drawn at once), shared by Settings › Narrator and a session's Narrator panel.
//! The lists come from `NarratorState` (`tts.voices`, `tts.languages`), loaded once for both.

use std::collections::BTreeMap;

use craftcrew_proto::{Narrator, TtsProvider};
use egui::RichText;

use crate::state::NarratorState;
use crate::theme::TOKENS;

/// One choice of a list: what is saved, what is shown, and a hover text.
pub struct Item {
    pub value: String,
    pub label: String,
    pub hover: Option<String>,
}

/// Most entries an open list draws; the filter finds the rest.
pub const LIST_MAX: usize = 200;

/// A list to pick from, with a filter typed at its top. Returns the value picked.
pub fn pick(ui: &mut egui::Ui, filters: &mut BTreeMap<String, String>, id: &str, current: &str, items: &[Item]) -> Option<String> {
    pick_sized(ui, filters, id, current, items, 330.0)
}

/// [`pick`] of a given width.
pub fn pick_sized(ui: &mut egui::Ui, filters: &mut BTreeMap<String, String>, id: &str, current: &str, items: &[Item], width: f32) -> Option<String> {
    let selected = items
        .iter()
        .find(|i| i.value == current)
        .map_or_else(|| if current.is_empty() { "—".to_owned() } else { current.to_owned() }, |i| i.label.clone());
    let filter = filters.entry(id.to_owned()).or_default();
    let mut chosen = None;
    // A click into the filter must not close the list: only a click outside it or a pick does.
    let combo = egui::ComboBox::from_id_salt(id)
        .selected_text(selected)
        .width(width)
        .height(320.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    combo.show_ui(ui, |ui| {
        ui.add(egui::TextEdit::singleline(filter).hint_text("Type to filter").desired_width(width - 30.0));
        let needle = filter.to_lowercase();
        let matching =
            items.iter().filter(|i| needle.is_empty() || i.label.to_lowercase().contains(&needle) || i.value.to_lowercase().contains(&needle));
        for (n, item) in matching.enumerate() {
            if n == LIST_MAX {
                ui.label(RichText::new("… type to find more").size(11.5).color(TOKENS.muted));
                break;
            }
            let mut response = ui.selectable_label(item.value == current, &item.label);
            if let Some(hover) = &item.hover {
                response = response.on_hover_text(hover);
            }
            if response.clicked() {
                chosen = Some(item.value.clone());
                ui.close();
            }
        }
    });
    if chosen.is_some() {
        filter.clear();
    }
    chosen
}

/// The languages of `provider` as list entries ("Bosnian (Bosnia and Herzegovina) · bs-BA"); with
/// `detect`, "Detect automatically" (an empty value) first.
pub fn language_items(n: &NarratorState, provider: TtsProvider, detect: bool) -> Vec<Item> {
    let mut items = Vec::new();
    if detect {
        items.push(Item { value: String::new(), label: "Detect automatically".into(), hover: None });
    }
    items.extend(n.languages.get(&provider).into_iter().flatten().map(|l| Item {
        value: l.code.clone(),
        label: format!("{} · {}", l.name, l.code),
        hover: None,
    }));
    items
}

/// The voices of `provider` that speak `language`, as list entries ("Vesna · female").
pub fn voice_items(n: &NarratorState, provider: TtsProvider, language: Option<&str>) -> Vec<Item> {
    n.voices_for(provider, language)
        .into_iter()
        .map(|v| {
            let mut label = v.name.clone();
            if let Some(g) = &v.gender {
                label.push_str(&format!(" · {}", g.to_lowercase()));
            }
            Item {
                value: v.id.clone(),
                label,
                hover: Some(format!("{}{}", v.id, v.description.as_deref().map(|d| format!(" — {d}")).unwrap_or_default())),
            }
        })
        .collect()
}

/// A voice's name for people: from the lists, else from an Edge ShortName (`bs-BA-VesnaNeural` →
/// `Vesna`), else the id.
pub fn voice_name(n: &NarratorState, provider: TtsProvider, id: &str) -> String {
    if let Some(v) = n.voices.get(&provider).into_iter().flatten().find(|v| v.id == id) {
        return v.name.clone();
    }
    match id.rsplit('-').next() {
        Some(last) if id.matches('-').count() >= 2 => last.trim_end_matches("Neural").trim_end_matches("Multilingual").to_owned(),
        _ => id.to_owned(),
    }
}

/// The narrator the settings give (`tts.status`): its provider and that provider's voice.
pub fn default_narrator(n: &NarratorState) -> Option<Narrator> {
    let status = n.status.as_ref()?;
    let (voice, language) = match status.default_provider {
        TtsProvider::Edge => (Some(status.edge.voice.clone()), Some(status.edge.language.clone())),
        TtsProvider::ElevenLabs => (status.elevenlabs.voice.clone(), status.elevenlabs.language.clone()),
    };
    Some(Narrator { provider: status.default_provider, voice: voice.filter(|v| !v.is_empty()), language: language.filter(|l| !l.is_empty()) })
}

/// "Edge · Vesna", "ElevenLabs · Rachel", "Edge" (no voice).
pub fn describe(n: &NarratorState, narrator: &Narrator) -> String {
    let provider = match narrator.provider {
        TtsProvider::Edge => "Edge",
        TtsProvider::ElevenLabs => "ElevenLabs",
    };
    match &narrator.voice {
        Some(voice) => format!("{provider} · {}", voice_name(n, narrator.provider, voice)),
        None => provider.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_names() {
        let n = NarratorState::default();
        assert_eq!(voice_name(&n, TtsProvider::Edge, "bs-BA-VesnaNeural"), "Vesna");
        assert_eq!(voice_name(&n, TtsProvider::Edge, "en-US-AvaMultilingualNeural"), "Ava");
        assert_eq!(voice_name(&n, TtsProvider::ElevenLabs, "21m00Tcm4TlvDq8ikWAM"), "21m00Tcm4TlvDq8ikWAM");
        let demo = crate::demo::narrator();
        assert_eq!(voice_name(&demo, TtsProvider::ElevenLabs, "21m00Tcm4TlvDq8ikWAM"), "Rachel");
        let rachel = Narrator { provider: TtsProvider::ElevenLabs, voice: Some("21m00Tcm4TlvDq8ikWAM".into()), language: None };
        assert_eq!(describe(&demo, &rachel), "ElevenLabs · Rachel");
        assert_eq!(default_narrator(&demo).map(|d| describe(&demo, &d)).as_deref(), Some("Edge · Vesna"));
    }
}
