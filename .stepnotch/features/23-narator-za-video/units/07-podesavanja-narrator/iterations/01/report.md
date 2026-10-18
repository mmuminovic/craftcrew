---
schema_version: 1
iteration: 1
intent: initial
summary: Settings › Narrator in the desktop app — default provider, Edge TTS and ElevenLabs (language → filtered voice, sliders, preview), the ElevenLabs key in a password field (checked, masked, removable), characters left; kittest tests and a reviewed screenshot
created_at: 2026-10-18T13:51:20Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The screenshot was taken with `craftcrew-app --demo --control 7990`, i.e. on the demo data, not with the real daemon. The real one would have called Microsoft's Edge voice list from the Settings screen."
  - "\"Get a key\" opens https://elevenlabs.io/app/settings/api-keys through the existing `Action::OpenLink`. `link.rs` is the daemon link, not a web-link helper as the brief assumed."
---

## What was done

**State** (`crates/ui-egui/src/state.rs`):
- `SettingsState.narrator: NarratorState` holds:
  - the status, the voices and languages per provider, and the ElevenLabs models;
  - `key_input`, which is emptied as soon as the key is sent;
  - the sample texts per provider, the filters of the open lists, and messages per part (`status`, `edge`, `elevenlabs`, `key`, `preview`);
  - `confirm_remove`, plus `dirty` (load everything, optionally with refresh) and `reload_elevenlabs`.
- `LinkEvent::Tts(TtsEvent)` carries `Status(Box<TtsStatus>)`, `Voices`, `Languages`, `Models` and `Message`. `NarratorState::apply` handles them:
  - a status that newly has a key asks for ElevenLabs' lists;
  - a status without a key drops them.
- `voices_for(provider, language)` filters the voices. Edge: the locale starts with the language. ElevenLabs: the voice lists the language (primary subtag), or lists none.

**Actions** (`shell.rs`, `lib.rs`): `Action::Tts(TtsCall)` with `Load { refresh }`, `LoadElevenLabs`, `SetKey(key)`, `ClearKey`, `Preview { provider, voice, language, text }` and `StopPreview`. `CraftCrewApp::tts` sends them through `DaemonLink::call`, and every answer comes back as `LinkEvent::Tts`.
- Opening Settings loads `tts.status` and Edge's voices and languages. ElevenLabs' voices, languages and models are loaded only once a status says a key is set.
- A preview shows "Playing the voice's sample (no characters spent)…" or "Speaking the preview…". Errors show in the section and the screen stays usable.

**UI** (`settings_screen.rs`, a "Narrator" section below "Skills"):
- Intro line, "Refresh voices" (sends `refresh: true`), and "Default narrator" as two choices, "Edge TTS (free)" / "ElevenLabs", saved to `narration.provider`.
- **Edge TTS**: the grey note `EDGE_NOTE`, the last Edge problem if any, then:
  - "Language": "Bosnian (Bosnia and Herzegovina) · bs-BA". Choosing a language also saves the first voice of that language unless the current voice already speaks it.
  - "Voice": filtered by the language, "Vesna · female", with the id and description on hover.
  - "Rate" (-50..+100 %, saved as `+N%`) and "Pitch" (-20..+20 Hz, saved as `+NHz`) sliders, saved when the drag ends.
  - "Sample text", and ▶ Preview / ■ Stop.
- **ElevenLabs**: a "Get a key" link and a note that the key stays on this Mac and agents never see it.
  - Without a key: "API key" as a `password(true)` field with "Save key" (or Enter). It sends `tts.set_key`, and the field is emptied at once. "Checking the key…" shows, then the error underneath if ElevenLabs refuses the key.
  - With a key:
    - "Key sk_…a1b2" with "Remove", which asks "Remove the key from this Mac?" → "Remove key" / "Cancel", then sends `tts.clear_key`.
    - "Characters: 12 345 of 100 000 left · resets in 6 d" (`credits_text`, `grouped`), and the credits problem if any.
    - "Model" (`tts.models`), "Language" (the model's languages plus "Detect automatically", which saves an empty language).
    - "Voice": name · gender — description, filtered by the language. Choosing one saves both `narration.elevenlabs.voice` (id) and `voice_name`.
    - "Speed" / "Stability" / "Similarity" sliders with 2 decimals.
    - "Sample text", whose hint says an empty text plays the voice's own sample at no cost, and Preview, whose tooltip says the same and that a text spends characters.
- Lists (`pick`) are ComboBoxes with a "Type to filter" field at the top. They draw at most 200 entries, with "… type to find more" after that, so hundreds of Edge voices are never drawn at once.
- **Demo** (`demo.rs`): a `narration` section in the demo config and `demo::narrator()`, with 6 Edge voices in 4 languages, 3 ElevenLabs voices, models, a masked key and the characters.

**Looked at the result**: `craftcrew-app --demo --control 7990`, then `ui.set {screen: Settings}`, `ui.wheel` and `ui.screenshot`.
- The first screenshot showed the "ElevenLabs" heading indented, and "0.0 Hz" and "1.000" decimals. Both were fixed.
- The second screenshot (with the voice list open) shows the filter field and only the Bosnian voices, and the section is laid out like the other cards.

**Tests**:
- `crates/ui-egui/tests/narrator_settings.rs` (window plus a fake daemon answering `tts.*`):
  - The section draws.
  - The Bosnian voice list has no Croatian or English voices. Choosing Croatian saves the language and a Croatian voice, after which the list shows Croatian voices only, and picking one saves it.
  - The default provider is saved; Preview sends `tts.preview` with the sample text.
  - No ElevenLabs lists are asked without a key, and the key is entered in a `PasswordInput`.
  - A refused key shows its error, the field is emptied, nothing is saved.
  - The right key: the typed key never appears in any accessibility label; the key shows only masked, with the characters left; ElevenLabs' lists arrive.
  - Picking a voice saves its id and name. A Preview without text sends `text: null` (the sample).
  - Remove asks first, then clears the key, and the password field returns.
  - The demo shows both providers.
- Unit tests for `grouped`, `credits_text` and `signed`.
- `tests/settings_screen.rs`: the skill checkbox step now lets the scroll animation finish (`h.run()`), because the section below Skills leaves room to scroll.
- The ui-egui and app tests pass (`cargo test -p craftcrew-ui-egui -p craftcrew-app`). The full `cargo xtask ci` is left to stepnotch's check: the user asked not to run it twice.
