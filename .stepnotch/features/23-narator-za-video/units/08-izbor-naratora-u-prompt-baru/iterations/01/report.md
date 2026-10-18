---
schema_version: 1
iteration: 1
intent: initial
summary: A session's narrator in the window — "Narrator · …" button beside "Skills · N", a panel (default / provider / language / voice / preview) sharing a new voice_picker module with Settings, set_narrator for an open session and `narrator` with a new session's first message
created_at: 2026-10-18T14:14:43Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "For an open session, the Narrator button sits with Skills in the row under the header (beside \"Agent per app | One agent\"), not in the header line. With a third button there, \"Skills · N\" overlapped \"Rename\" in a 1300 px window, as the first screenshot showed. For a new session both stay in the header."
---

## What was done

**Shared picker** (`crates/ui-egui/src/voice_picker.rs`, new): `Item`, `pick` and `pick_sized` (the list with a filter at the top, at most 200 entries) were moved out of `settings_screen.rs`, which now uses them. New helpers:
- `language_items` (optionally with "Detect automatically") and `voice_items` ("Vesna · female").
- `voice_name`: from the lists, else from an Edge ShortName (`bs-BA-VesnaNeural` → Vesna), else the id.
- `default_narrator` (from `tts.status`) and `describe` ("Edge · Vesna").
- Unit-tested.

**State and actions:**
- `SessionsState` has `new_narrator: Option<Narrator>` (cleared by `sent`) and `narrator_open`.
- `prompt_params` adds `narrator` for a new session, like its skills.
- `Action::SetSessionNarrator(id, Option<Narrator>)` is sent as `sessions.set_narrator` and answered with `LinkEvent::SessionChanged`.
- The narrator lists are loaded once for both screens: lib.rs now handles `narrator.dirty` and `reload_elevenlabs` on any screen. Settings sets `dirty` when it opens; the panel sets it the first time it opens if no status is loaded yet.

**UI** (`sessions_screen.rs`):
- `narrator_button` reads "Narrator · default" or "Narrator · Edge · Vesna", and shortens to "Narrator · Vesna" when less than 300 px is free. Its hover text is the brief's.
- `narrator_panel`, in the same frame style as the Skills panel:
  - "Use the default (Edge · Vesna)": unchecking it starts from the default narrator.
  - Provider as "Edge TTS" / "ElevenLabs". ElevenLabs is disabled without a key, with hover "ElevenLabs has no key: add it in Settings › Narrator." and a grey note beside it.
  - "Language" and "Voice" lists. A new language keeps the voice if it speaks it, otherwise takes the first voice of that language.
  - ▶ Preview / ■ Stop and the preview's message. Without a voice of its own, the preview uses the provider's default voice; an ElevenLabs preview without text plays the voice's sample.
- An open session's change is sent at once; a new session's is kept until its first message.
- The open session's header shows "Narrator: Edge · Gabrijela" under the folder line when one is chosen.

**Looked at the result** (`craftcrew-app --demo --control 7990`, `ui.set`, `ui.click`, `ui.screenshot`):
- 1st screenshot: "Skills · 2" overlapped "Rename". The buttons were moved to the row below.
- 2nd: the header is clean, with "Skills · 2  Narrator · default" on the right.
- 3rd: the panel opens with "Use the default (Edge · Vesna)".
- 4th: a new session with the default unchecked shows Provider, Bosnian, Vesna and Preview/Stop, and the button reads "Narrator · Edge · Vesna".

**Tests** (`crates/ui-egui/tests/narrator_prompt.rs`, window plus a fake daemon):
- New session:
  - No `tts.status` before the panel opens. The checkbox starts on; unchecking it sets Edge · Vesna · bs-BA, and the button follows.
  - ElevenLabs is disabled, with the note.
  - The voice list holds only Bosnian voices; picking Goran works.
  - Preview sends `tts.preview` with text null.
  - Send carries `narrator`, and `new_narrator` is cleared afterwards.
- Open session: the header "Narrator: Edge · Gabrijela", the button, the panel's voice list, and "Use the default" sending `sessions.set_narrator {id, narrator: null}`.
- All ui-egui tests pass (`cargo test -p craftcrew-ui-egui`). The full `cargo xtask ci` is left to stepnotch's check.

**Docs**: ARCHITECTURE.md › Sessions has the window's narrator choice in the session-narrator item.
