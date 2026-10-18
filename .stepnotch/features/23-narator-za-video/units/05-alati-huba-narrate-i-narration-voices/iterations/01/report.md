---
schema_version: 1
iteration: 1
intent: initial
summary: Hub tools narrate and narration_voices (parse/validation, read-mode refusal, FileWritten + audit, agent-facing provider errors), plus fixes that make `cargo xtask ci` green again (SoundCraft replace policy, fake-craft bounce, Edge token test)
created_at: 2026-10-18T12:28:27Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "HubTask.narrator is always None until unit 6 sets it from the session; the narrator rule is unit-tested in narration.rs (with_narrator), the call > settings part end to end."
  - "At the user's request (\"make autoaccept and autonext work\") this iteration also fixes the checks that failed for units 2–4, which were not caused by the narrator: see the body. The tests were run for this (an exception to the usual no-test-runs rule, asked for by the user)."
---

## Making the checks pass (asked by the user)

The `cargo xtask ci` check of units 2, 3 and 4 failed outside the narrator, and `cargo test --workspace` stopped at the first failing crate, so the narrator tests had never run there. Fixed:

1. **`crates/core/tests/policy.rs::the_table`** — SoundCraft `session.save_as` with `replace: true` into `~/CraftCrew` was Allowed.
   - Cause: the `replace` rule kept it risky, then the path check (the target is inside the workspace) turned the overwrite back into a plain change.
   - Fix: a new rule effect, `Effect::OnPurpose(kind)`. It behaves like `OnlyRiskyWhen`, but a condition that replaces a file on purpose stays risky wherever the file is, as `Policy::overwrite` already says.
   - It is used for SoundCraft `session.save`, `session.save_as` and `session.save_copy`.
2. **`crates/craft/tests/adapters.rs::every_app_every_action`** — "soundcraft Export wav: promo-music.wav not written". `fake-craft` writes a file only for commands containing save, export or render; SoundCraft's `file.bounce_mix` contains none of them. "bounce" is now on that list (`crates/testkit/src/fake_craft/server.rs`).
3. **Narrator tests that had never run:**
   - `edge::tests::the_token_of_a_known_time` assumed the wrong 5-minute window boundary (windows start at …100 and …400 there). The test was wrong; the code was right.
   - The preview CLI test read `afplay.log` before the stand-in had written it. It now waits for the lines.

`cargo test --workspace --no-fail-fast` passed before the unit 5 changes, and the full `cargo xtask ci` with them ended with "ci: all checks passed" (fmt, clippy, every test, layers, no-api).

## Unit 5: the hub's narrator tools

**`crates/core/src/hub.rs`:**
- `narrate` and `narration_voices` are in `all_tool_definitions`, with English descriptions as in the brief.
  - `narrate` takes `text` (required), plus `name`, `voice`, `language`, `provider` (edge|elevenlabs), `rate` and `speed` (0.7–1.2). Its `readOnlyHint` is false.
  - `narration_voices` takes `language?` and `provider?`. Its `readOnlyHint` is true.
- The existing `tool_definitions` filter already gives the coordinator (`apps = []`) only `apps_list` and `workspace_info`, so it gets neither new tool (tested). Headless tasks get both (`call.app()` is `None`, so no app is started).
- `HubCall::Narrate(NarrateArgs)` and `HubCall::NarrationVoices { provider, language }`. `NarrateArgs` is public.
- `Hub::narrate_args` validates before anything is spoken:
  - empty text, or text over `max_narration_chars` (from `Hub::with_max_narration_chars`, which the daemon sets from `narration.max_chars`; default `NARRATION_MAX_CHARS` = 5000);
  - a `name` with anything other than ASCII letters, digits, `-` and `_` (so `/`, `..`, spaces and dots are refused);
  - an unknown provider, a `rate` that is not `[+-]` with 1–3 digits and `%`, a `speed` outside 0.7–1.2 or not a number.
- `run`:
  - `narrate` is refused when the strictest mode of the task's apps is `read`: "Narration writes a file; this task is read only…". `narration_voices` is allowed in every mode.
  - Otherwise `backend.narrate(&args, &task.workdir)` writes into the task or session folder. A `FileWritten` event follows for the WAV and the SRT.
  - The answer is JSON text: `{audio, srt, duration_s, provider, voice, language, chars, note?}`.
  - `narration_voices` answers `{voices: [{id, name, language, gender, description}] (at most 60), total, note?}`, where the note suggests `language` when the list was cut.
- `HubBackend` gets `narrate(&mut self, &NarrateArgs, out_dir)` and `narration_voices(provider, language)`. `HubTask` gets `narrator: Option<Narrator>`.
- `INSTRUCTIONS` gets one sentence about `narrate` and `narration_voices`.
- Tests use a fake backend (`Narrating`): the answer and `FileWritten` events; the default name; read-mode refusal with voices still allowed; every validation case with nothing spoken; a provider error passed through; voices capped at 60 with the note and the language filter; the coordinator gets neither tool; the instructions mention `narrate`. The tool-name test was updated.

**Daemon:**
- `hub.rs`: `hub_for` applies `max_chars`, `HubTask.narrator` is `None` until unit 6, and `DaemonHub` implements both new methods. `narration_voices` defaults to the narrator's provider, then the settings.
- `narration.rs`:
  - `narrate_for_task` applies the call's choices, then the task narrator's (its voice and language only for its own provider; `with_narrator`, unit-tested), then the settings.
  - It speaks through `synthesize_to`, into the task folder, never over a file (`-2`, …).
  - It audits `narrate` with `{task, provider, voice, chars, file}`, and the audit row's `task_id` is set.
- `synthesize_to` now returns a typed `SayError` (`Provider(provider, TtsError)` or `Other`). `for_agent()` tells the agent what to tell the user:
  - no key: "ElevenLabs has no key: ask the user to add it in Settings › Narrator, or use provider edge."
  - a refused key, used-up credits, busy, Edge refused or unreachable each get their own message.
  - `tts.say` and `tts.preview` keep the plain message.
- More `synthesize_to` changes:
  - With ElevenLabs, a missing key is reported before a missing voice.
  - A voice given by its exact name (any case) is resolved to its id from the cached voice list.
  - `SayRequest` gets `rate` (Edge) and `speed` (ElevenLabs) overrides. `Eq` was dropped from it because of the f64.

**Proto**: `SayRequest.rate` and `.speed`. In `text.rs`, the CLI and window show `→ narrate intro: "…"` and `→ narration_voices bs` (tested).

**End-to-end test** (`apps/craftcrew/tests/tts.rs::the_hub_narrates_into_the_task_folder`, `hub.call` against `FakeEdge` and `FakeElevenLabs` with the stand-in `afconvert`):
- WAV and SRT appear in the task folder; the same name again gives `intro-2`.
- A voice by its exact name ("vesna"), and the settings' voice otherwise.
- `narration_voices` filtered by `bs`; `FileWritten` events; 4 audit rows with the task.
- ElevenLabs without a key gives the "add it in Settings › Narrator, or use provider edge" text. With the key, the voice "Rachel" resolves to its id and `speed` 1.2 is sent. The key is never in the audit.
- Bad text, name or speed: nothing reaches the fake Edge server.
- A read-only task: `narrate` refused, `narration_voices` allowed.
- `apps/craftcrew/tests/hub.rs` lists the two new tools.

**Docs**: ARCHITECTURE.md › Narration describes the hub tools in full (choices, validation, read mode, events, audit, agent-facing errors). § Sessions notes that the coordinator gets no `narrate`.
