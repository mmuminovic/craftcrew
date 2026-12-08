---
schema_version: 1
iteration: 1
intent: initial
summary: "Three facts that belong to one message moved from the conversation's instructions to CraftCrew's note on the message: what to know about an app the conversation has not had before, a coordinator's apps by id with their version folders, and the narrator as it is when the message runs."
created_at: 2026-12-08T05:05:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The narrator is no longer a `## Narrator` section of the instructions; anything that looked for that heading in a system prompt finds the line \"The narrator of this message is …\" in the prompt's note instead."
  - "Which apps a conversation has had is read from the earlier tasks with the same agent session id. If a CLI gives a resumed conversation a new id, an app's note is told once more after that; nothing is lost."
---
## What was done

A conversation keeps the instructions it started with, so what is true for one message cannot be an instruction.

1. **App notes** (`runner::APP_NOTES`, text unchanged). The instructions still carry the notes of the apps of the message a conversation starts with. `sessions::note` now works out which of the message's apps no earlier message of the same conversation had (`Note::new_apps`), and `runner::session_note` adds, for each that has a note: "- PhotoCraft is new to this conversation. What to know about it: …". It is told once: the next message of that conversation with the same app has no such line. A coordinator gets none (it works in no app).
2. **The coordinator's apps.** Its note line now gives each app with the id a step's `app` takes and says to plan only for these: "- The apps of this message, each with the id a step's `app` takes: PhotoCraft (`photocraft`), FilmCraft (`filmcraft`). Plan only for these, whatever an earlier message had. Their results of this message go in `photocraft/v1`, `filmcraft/v1` …". `prompts/coordinator.md` says that the note on each message names its apps, ids and folders, and gives the first message's only as that (`{apps}`, `{app_ids}`, `{results}` are still filled in).
3. **The narrator.** `runner::narrator_section` became `runner::narrator_note` (one line: "The narrator of this message is Edge TTS. Use narrate only when the user asks … Language: … Voice: …"), `narration::instructions_section` became `narration::note_line`, and the runner passes it to `sessions::note` instead of appending a `## Narrator` section to the instructions. It is read when the message runs, so a narrator changed between two messages is in the next note; a message with no narrator has no line. A coordinator and a planner get none, as before.

## Decisions
- App notes go in the note only for apps new to the conversation, not in every note and not all of them in every session's instructions: the four notes are long, and most sessions use one or two apps.
- The narrator left the instructions entirely, so a conversation never holds a narrator that is no longer the session's.

## Files
- `crates/core/src/runner.rs`: `Note::new_apps`, `Note::narrator`, `session_note`, `narrator_note`; tests `every_message_of_a_session_comes_with_its_note` (extended), `the_narrator_of_a_message`.
- `crates/core/src/prompts/coordinator.md`.
- `crates/daemon/src/sessions.rs` (`note`), `crates/daemon/src/runner.rs` (`execute`), `crates/daemon/src/narration.rs` (`note_line`).
- `apps/craftcrew/tests/sessions.rs`, `crew.rs`, `session_narrator.rs`; `docs/ARCHITECTURE.md`.

## How it was verified
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo xtask layers`; `cargo xtask no-api`: pass.
- `cargo test -p craftcrew-core -p craftcrew-daemon`: pass (core 266, daemon 77 and 11).
- All 49 integration test binaries of `craftcrew` (after `git merge media-studio`), in four slices: pass. One failure on the way: `crew::a_plan_whose_steps_need_each_other` asserted the coordinator instructions' old sentence "The apps of this message: …"; it now expects "The first message's apps: …", and the binary passed after that (18 tests).
- Criterion 1: `sessions::a_message_that_adds_an_app_brings_that_apps_note` (message 1 for VectorCraft, message 2 adds PhotoCraft in the same conversation: its prompt has PhotoCraft's note; message 3 does not repeat it).
- Criterion 2: `crew::a_later_message_tells_the_coordinator_its_apps_by_id` (a second message for PhotoCraft and FilmCraft in the coordinator's conversation: the note names `filmcraft`, the plan's FilmCraft step is accepted and runs).
- Criterion 3: `session_narrator::the_sessions_narrator_speaks_its_messages` (the narrator in the note of message 1; the settings' one with a voice-over skill; none without; then a narrator set between messages 3 and 4 is in message 4's note, and `narrate` speaks with it).

## Not done
- The ui-egui tests were not run (nothing of theirs changed; the workspace lints with all targets).
- Notes for apps are not told again after a fresh start of a conversation through the note: a fresh conversation gets them in its instructions, as any new one.
