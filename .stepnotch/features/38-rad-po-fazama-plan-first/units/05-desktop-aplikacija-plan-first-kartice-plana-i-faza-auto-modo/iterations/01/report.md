---
schema_version: 1
iteration: 1
intent: initial
summary: The Sessions screen works in phases — Plan first / Auto-accept / Auto-next in the composer, the plan card, the phase strip, phase cards with Not done, files and previews, late review, "Improve phase N", the stop reason and the done summary
created_at: 2026-11-14T17:20:20Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Criterion 6 is left out: the egui_kittest tests are written and green, and the screenshot through `--control 7990` was taken and reviewed (it led to two layout fixes). But `cargo xtask ci` as one command stopped on `craftcrew-tts` › edge::tests::connection_failures, a crate this unit does not touch; that test passes on its own. Every part passes separately: fmt and clippy -D warnings (in the same `xtask ci` run), `cargo test --workspace --no-fail-fast` (exit 0, every test binary green, the tts test included), layers, no-api."
  - "Seen once, unrelated to this unit: crates/ui-egui/tests/settings_screen.rs › each_agent_s_default_model_and_effort is flaky. Two `config.set` calls (model, then the cleared effort) can reach the fake daemon in either order, and the test waits for the model's to be the last. It passes on most runs."
  - "The screenshot was taken with `--demo --control 7990`: a real daemon session in phases would need real agent runs, which the rules keep out of local checks. The demo now opens a session in phases; the crew session stays in its list."
---

## What was done

All of it lives in `crates/ui-egui`, which still depends only on proto and ipc. The screen holds no state logic: everything comes from `SessionInfo.summary.project`, and every action is `Action::Phases(PhasesCall)`. That covers `phases.decide`, `start_next`, `cancel` and `set_auto`, dispatched in `lib.rs` and answered with `LinkEvent::Project`, which updates the open session's project.

### Composer (`prompt_bar.rs`)
- **Toggles**: "Plan first", "Auto-accept" and "Auto-next" sit in the wrapping row after "Fresh start". The two Auto toggles are enabled only with Plan first, start from the config (`sessions.auto_accept` / `sessions.auto_next`, read at connect and after the settings load), and each has a hover with the exact meaning.
- **What `sessions.send` gets**: `plan_first`, `auto_accept` and `auto_next`. The toggles reset after a send.
- **Big-request hint**: with Plan first off and more than 40 words or 2 or more apps, a quiet line "Big request — work in phases?" appears with a "Use Plan first" button. The line changes the composer's height, which egui's bottom panel takes from the previous frame, so the frame is laid out again (`request_discard`) when the line comes or goes. Without that, the first frame after typing would put the buttons in the wrong place.
- **Improve from the composer**: while a decision waits, Send becomes "Improve phase N" ("Improve the plan" for the plan). The text goes as the comment of Improve; empty text gets a message instead. The button sizes itself to its words, and the row puts it on its own line when it doesn't fit.
- **Stop reason**: when `stopped_reason` is set, a warning banner above the composer shows it ("The automatic run stopped: …").

### Session (`phases_view.rs`, new; `sessions_screen.rs`)
- **Phase strip**, under the session's header:
  - a mark per phase in its tone, named "Phase N id: state" (pending, running with a spinner, waits for your review, approved, approved automatically with its own icon, declined, failed, stale);
  - a click scrolls to the phase's latest card;
  - a short status ("Phase 3 waits for your decision");
  - a second row with the project's Auto-accept and Auto-next (`phases.set_auto`) and "Cancel project";
  - when done, "N phases, M approved automatically — review them" with "Review phase k".
- **Plan card** under the plan's answer (the block is hidden, the prose stays): the brief; each phase with number, title, apps (or "the message's apps"), "Delivers", "You review"; missing material; assumptions. When it is the plan that waits: Approve plan, Improve (opens a comment field; "Send improvement" stays disabled until text is written) and Decline.
- **Phase card** under each run:
  - CraftCrew's long phase prompt is replaced by a slim divider ("Phase 3 of 4 · Voice-over · run v2");
  - header "Phase N · Title (vK)" with its state, or "an earlier run";
  - summary, Done, **Not done** in a warning frame ("Not done: nothing" when empty);
  - files with Show in Finder and Transfer to…;
  - preview thumbnails (a click enlarges, via the existing zoom);
  - notes (e.g. "Locked file changed: …").

  The latest run gets Approve / Improve (comment required) / Decline, and "Start next phase" when Auto-next is off and the next phase waits. An auto-approved phase keeps all three buttons with "Approved automatically — still yours to review…". A manually approved phase keeps Improve and Decline for a later look. A phase done by a crew gets its card from the crew's answer.

### Demo and screenshot
- **Demo** (`demo.rs`): the demo opens "Promo video for the launch" in phases. The plan has 4 phases: phase 1 approved automatically, phase 2 approved, phase 3 (voice-over) waiting for review with a Not done item, files and two preview images, phase 4 pending; Auto-next is on.
- **Screenshot**: taken with `craftcrew-app --demo --control 7990` → `ui.set {screen: Sessions}` → `ui.screenshot`. Reading the PNG showed two problems, both fixed and checked on a new screenshot: the Auto-next label wrapped away from its toggle (the strip's controls now have their own row, each toggle beside its name), and "Improve phase 3" overflowed its button and ran into the agent switch.

### Tests
- **New** `crates/ui-egui/tests/phases.rs` (egui_kittest, a fake daemon over IPC), 6 tests:
  1. The toggles: off by default; Auto-* disabled without Plan first; Auto-accept from the config; hover texts; the big-request hint; what `sessions.send` gets; the reset after sending.
  2. The plan card: brief, phases, missing, assumptions, the block hidden; Approve plan / Improve (disabled without a comment) / Decline and their `phases.decide` calls; Send as "Improve the plan".
  3. The strip in all 8 states; the stop banner; the project's auto toggles (`phases.set_auto`) and Cancel project.
  4. A phase card: the divider instead of the prompt, Not done, Notes with a locked-file note, files, a preview that enlarges, "Improve phase 1" with an empty text (message) and with a comment, and Approve.
  5. A done project: the summary "2 phases, 1 approved automatically — review them", the later look (Approve only on the automatic one, Improve and Decline on both), Improve with a comment on an approved phase.
  6. "Start next phase" → `phases.start_next`.
- **Changed**: `prompt_bar.rs` now waits for 14 `config.get` reads (2 new keys).
- All UI tests pass (the `settings_screen` flake noted above aside).
