---
schema_version: 1
iteration: 1
intent: initial
summary: "A session's video hand-off has an inbox (assets/takes/): the daemon reads the clips from handoff.md, counts the takes against them, says 'Waiting for your clips (0 of 6)' and offers the text of 'Continue with these takes' for files that came after the last message; skills and the generator note name the inbox."
created_at: 2026-12-08T01:08:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Wave 2 (ui): the session card. Everything it needs is in SessionInfo.handoff / sessions.handoff {id}: status (the line), clips[].prompt (Copy prompt), inbox (Reveal folder), continue_message (send it with sessions.send). Poll sessions.handoff while the state is waiting; nothing watches the folder."
  - "sessions.handoff is an IPC method that is not in the contract list: the manager should accept or drop it (the same data is in sessions.get)."
  - "The built-in templates say takes/ about 180 times, session-relative. The note that goes with every generator template now says that folder is assets/takes/, but the templates' own text should say it too (owner of templates/)."
  - "The skills product-scenes (lines 92, 136) and storyboard (line 100) still tell the user to put generated pictures in 'the material folder'; they describe no handoff.md, so they were left alone. Their owner may want the same inbox."
  - "No CLI command shows the hand-off (craftcrew sessions handoff <id>); out of this unit's scope."
---

## What was done

- **The format.** `handoff.md`, written by the agent anywhere in the session's folder (the one changed last counts; `_declined/`, `exchange/`, `screenshots/` and hidden folders are skipped, three levels deep). A clip or still the user must bring is a section whose heading starts with the name its file gets (`## clip01 — the pour`) and that holds a fenced block marked `prompt`. Other lines of the section are its notes. Sections without such a block are for people only, so a creator brief's hand-off is not a video hand-off.
- **The inbox.** `assets/takes/` (`layout::TAKES`, `layout::takes_dir`). A file there belongs to a clip when its name starts with the clip's name and the name ends there (`clip01.mp4`, `clip01_takeB.mov`; `clip010.mp4` is not `clip01`'s; with two clips that fit, the longer name wins). Pictures, video and sound count; hidden files, empty files and unfinished downloads (`.part`, `.crdownload`, `.download`, `.tmp`) do not.
- **The state** (`craftcrew_core::handoff::read`, types in the new `craftcrew_proto::handoff`): `SessionHandoff {file?, inbox, clips: [{id, title, prompt, notes?, takes}], other_takes, expected, received, new_takes, state: waiting|new_takes|complete, status, continue_message?}`. `status` is the line for people: "Waiting for your clips (0 of 6)", "2 new clips in assets/takes (1 of 2)", "All 2 clips are in". A take is new when it came into the inbox after the session's last message started (the later of its modification time and of the inode change time on Unix / creation time on Windows, so a file copied in with an old date still counts). `continue_message` is the text "Continue with these takes" sends (the new files and the clips still to come); it is there only when there are new takes and the last message is over.
- **IPC.** `SessionInfo.handoff` (absent when the session hands nothing over) and a light `sessions.handoff {id}` for polling. The daemon makes `assets/takes/` when a hand-off lists clips, so "Reveal folder" has a folder.
- **What the agents are told.** The session folder's layout instructions name `assets/takes/` as the user's inbox (read, never write). The note that goes with every `generator` template now gives the `handoff.md` shape and the inbox and says that a brief's `takes/` is that folder. `skills/video-prompts` has a new section "The hand-off (`handoff.md`)" with an example, and names `assets/takes/` where it said "the material folder"; `skills/ai-commercial` says the same for stills and clips.
- `docs/ARCHITECTURE.md` › AI generation › "The video hand-off".

Decisions where the brief left room: the window card is wave 2 (as the brief says), so nothing in `craftcrew-ui-egui` changed besides `handoff: None` in the two demo sessions; no folder watcher (the state is read when asked); the extra method `sessions.handoff`; templates were not edited (not in the file list), the run-time note covers them.

## Files

- `crates/proto/src/handoff.rs` (new), `crates/proto/src/lib.rs`, `crates/proto/src/ipc.rs` (`SessionInfo.handoff`)
- `crates/core/src/handoff.rs` (new), `crates/core/src/lib.rs`, `crates/core/src/layout.rs`, `crates/core/src/templates.rs` (the generator note)
- `crates/daemon/src/sessions.rs` (`handoff`, `handoff_of`, the field in `get`), `crates/daemon/src/methods.rs` (`sessions.handoff`), `crates/daemon/tests/daemon.rs` (the methods list)
- `crates/ui-egui/src/demo.rs` (`handoff: None`, twice)
- `skills/video-prompts/SKILL.md`, `skills/ai-commercial/SKILL.md`
- `apps/craftcrew/tests/handoff.rs` (new)
- `docs/ARCHITECTURE.md`

## How it was verified

In the worktree, commit `11062ce`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p <crate> --all-targets -- -D warnings` for `craftcrew-proto`, `craftcrew-core`, `craftcrew-daemon`, `craftcrew`, `craftcrew-ui-egui`: clean.
- `cargo test -p craftcrew-proto` (45), `-p craftcrew-core` (156 + 5 + 3), `-p craftcrew-daemon` (35 + 8, 1 ignored: the real-browser test of unit 2), `-p craftcrew` (42 test binaries, all ok), `-p craftcrew-ui-egui` (all ok, no flaky failure this time).
- `cargo xtask layers`, `cargo xtask no-api`: OK.
- New tests: `craftcrew_core::handoff` (7: parsing, which file a take belongs to, counting and new takes, unfinished downloads, the hand-off changed last, a session without one, and `every_hand_off_a_skill_describes_names_the_inbox`, which also parses the example in `video-prompts` and checks the generator note and the layout instructions); `craftcrew_proto::handoff::the_wire_names`; `apps/craftcrew/tests/handoff.rs` over IPC with the fake `claude`: `a_session_without_a_hand_off_has_none` and `takes_are_counted_and_new_ones_offer_to_continue` (waiting 0 of 2, two takes of one clip, the continue message, sent, waiting 1 of 2, the last clip, complete).

No real agent was started and nothing was generated.

## Not done

- The card in the window (wave 2 by the brief) and a CLI view of the hand-off.
- The templates' own wording (`takes/`) and the two neighbouring skills (see follow-ups).
- Nothing watches the folder: a client sees a new take when it asks again.
