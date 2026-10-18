---
schema_version: 1
iteration: 1
intent: initial
summary: Narrator per session — migration 12 (sessions.narrator_json), sessions.set_narrator and `narrator` in sessions.send, HubTask.narrator for messages and crew steps, a `## Narrator` instructions section, and the CLI `session narrator` / `session send --narrator`
created_at: 2026-10-18T13:05:33Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "HubTask.narrator is read from the session when a message's hub is made, which happens at every tool call. A change made while a message is running therefore applies to that message's later `narrate` calls too, not only from the next message on. The UI (unit 8) changes it between messages."
---

## What was done

**Database:**
- `012_session_narrator.sql` adds `ALTER TABLE sessions ADD COLUMN narrator_json TEXT` and is registered in `db::MIGRATIONS`.
- `repo::Session.narrator` is read from that column. A value this version cannot read is treated as `None`.
- `repo::set_session_narrator` is new and re-exported.
- Tests:
  - set, get, clear and not-found, in `repo/sessions.rs`.
  - `db::tests::sessions_from_before_the_narrator_read_without_one` builds a version-11 database with a session, opens it (which migrates it to 12), and checks that the session reads `narrator: None`.

**Proto**: `SessionSummary.narrator: Option<Narrator>` with `serde(default, skip_serializing_if = "Option::is_none")`. It is set in the push round-trip test, and the demo UI literal gets the field.

**Daemon:**
- `sessions.set_narrator {id, narrator | null}` (`sessions::set_narrator`) checks the narrator, saves it, logs it, sends `Push::Session` and returns the summary.
- `sessions.send` accepts `narrator`. It is checked before a new session is made, so a refused narrator creates no session, and saved like `skills`. `summary_of` includes it, so `sessions.list` and `sessions.get` show it.
- `narration::check_narrator` refuses ElevenLabs without a key ("ElevenLabs has no key: add it in Settings › Narrator") and an empty voice or language. The voice is not looked up over the network.
- `narration::task_narrator(d, task)` returns the narrator of the task's session (`crew_session`). Every message carries it, crew steps included, since they go through `insert_message`.
- `hub::hub_task` sets `HubTask.narrator` from it, and `DaemonHub` passes it to `narrate` and `narration_voices`.
- `narration::instructions_section` builds the section; the text comes from `core::runner::narrator_section`, which is unit-tested.
  - A chosen narrator gives "The session's narrator is <Provider>, voice …, language …. Use narrate for voice-overs; pass voice only to use a different voice for one clip."
  - Without a choice, it names the settings' narrator ("The narrator (the default from the settings) is …") only when the message's skills include `voice-over` or `promo-video`; otherwise there is no section.
  - The Edge language defaults to the voice's locale. An ElevenLabs voice from the settings is shown as "Name (id)", and its language as "detected by the model" when it is empty.
- `runner::execute` appends the section for every task except a coordinator or merge, which have no tools.

**CLI:**
- `craftcrew session narrator <SESSION> edge|elevenlabs|default [--voice ID] [--language CODE]`. `default` refuses `--voice` and `--language`, and an unknown provider is an error.
- `craftcrew session send … --narrator edge|elevenlabs [--voice] [--language]`, where `--voice` and `--language` require `--narrator`.
- `session list --json` shows `narrator`.

**Tests** (`apps/craftcrew/tests/session_narrator.rs`, fake agent calling `narrate`, against `FakeEdge`):
- A new session gets the narrator from `sessions.send`.
- `narrate` speaks with the Vesna voice: the SSML has `xml:lang='bs-BA'` and `(bs-BA, VesnaNeural)`.
- `intro.wav` lands in the session folder.
- The instructions contain the exact `## Narrator` section, and `sessions.get` shows the narrator.
- `set_narrator null` sends a `Push::Session`. After it, a message with `promo-video` names the settings' narrator and speaks with Aria, and a message with only `brand-kit` has no section.
- ElevenLabs without a key is refused by both `set_narrator` and `send`, and no session is made. An empty voice is refused.
- The CLI test covers `narrator edge --voice --language`, `default`, an unknown provider, `default --voice`, ElevenLabs without a key, `send --narrator … --detach`, and `--voice` without `--narrator`.
- The daemon's method-list test includes `sessions.set_narrator`.

The two new test files pass, and the full `cargo xtask ci` ended with "ci: all checks passed".

**Docs**: ARCHITECTURE.md › Sessions has an item about `sessions.narrator_json` (migration 12), how it is checked and applied, and the CLI.
