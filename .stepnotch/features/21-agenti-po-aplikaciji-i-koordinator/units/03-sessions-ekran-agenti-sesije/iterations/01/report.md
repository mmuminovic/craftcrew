---
schema_version: 1
iteration: 1
intent: initial
summary: The Sessions screen shows a session's mode (switch), its app agents (chips that filter the chat), a crew's message as one (plan with step states, folded step activity, answer, usage per step and in all), and a prompt bar that says where a per-app message goes
created_at: 2026-10-16T22:15:11Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Tests were NOT run, at the user's request (they test at the end). Run `cargo xtask ci` to confirm criterion 6 and the new kittest `an_agent_per_app_its_lanes_and_a_crews_message`. Already checked: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` (every test compiles), `cargo xtask layers`, `cargo xtask no-api`."
  - "Seen in the earlier units' CI runs (not caused by this unit): `crates/ui-egui/tests/prompt_bar.rs::sending_standard_then_dangerous_with_its_question` sometimes times out waiting for 'connected' (10 s) under load. The checks still passed, apparently on a retry. Worth a longer timeout or a look."
  - "A failed crew message has no '↻ Retry' (the retry request is built for a single message's task). Cancel works."
  - "Apps have no colors of their own anywhere in the UI. Chips and step rows use the app's name (the two-letter mark from the Apps screen was tried, but dropped from the chips to keep both lanes on one row at 1280 px)."
---

## What changed (`crates/ui-egui`)

**Mode** (`sessions_screen.rs`)
- `mode_switch` shows "One agent" / "Agent per app" on its own row under the session's title. The tooltip explains the difference, and the switch is disabled while a message works.
- In an open session it sends `Action::SetSessionMode` → `sessions.set_mode {id, mode}` (`lib.rs`). The answer, which is the session summary, is applied at once as a `Push::Session`.
- For a new session the choice is `SessionsState.new_mode`. `session_request` sends it with the first message as `mode: per_app`, the same way the skills are sent, and it resets to `single` after sending.
- `UiState::session_mode()` returns the open session's mode, or the new session's choice.

**Lanes** (`lanes`)
- In a `per_app` session there is a chip per `SessionSummary.agents` entry: "PhotoCraft · 2 messages · context 120K", with a spinner after it while that agent works and the agent and state in the tooltip.
- Clicking a chip sets `SessionsState.lane`, and the chat shows only that lane's messages (`shown`: single-app messages of that app, and crew messages with a step in it). The row then also shows "Only PhotoCraft's messages · Show all". Clicking again, or switching sessions, clears the filter.

**Crew message** (`items`, `Crew`, `crew_message`, `plan_step`)
- The session's tasks are grouped into display items: a crew's tasks (same `batch_id`) become one item where its first task is.
- The item shows the user's text, then a header ("Claude · coordinator", the overall state, the agents involved, Cancel for the whole message, Details).
- Then a collapsible **Plan · N steps** block:
  - the steps are read from the coordinator's ```json block on the UI side (`plan_steps`), plus any step task the plan doesn't name;
  - each step row shows a state pill (*waiting* / *running* with spinner / *done* / *failed* / *skipped* / *cancelled*, via `step_state`), the id, the app and its prompt cut to one line;
  - under each step, folded: its activity, its screenshots, its error, and its usage line (time · tokens · turns · context · cache).
- Then the answer (the merge task's text, as markdown), or "Planning…" / "The app agents are working…" / "Writing the answer…" while it runs, or the error if the plan failed.
- Finally "Whole message: took … · N tokens (…) · M turns", summed over every task (`crew_spent_text`).
- `SessionView::working()` now also counts a crew message with no answer yet.
- The activity and screenshot blocks were pulled out of `message` into `activity` / `shots` and reused for steps.
- The "New agent conversation …" line and the journal are unchanged.

**Prompt bar** (`prompt_bar.rs`, `state.rs`)
- In a `per_app` session the note under the controls (`apps_note`) says where the message goes:
  - one app: "Goes to the <App> agent.";
  - several: "A coordinator plans it and the app agents do the steps.";
  - none: "Agent per app: choose the apps for this message."
- `session_request` refuses to send with no app (`NO_APP_PER_APP`, shown as the bar's error).

**Demo** (`demo.rs`): the open demo session "Sarajevo Jazz poster" is now `per_app`. It has two lanes (VectorCraft 2 messages / 32K, PhotoCraft 2 / 120K, working): a VectorCraft logo message, a finished crew message (a plan with `badge` (VectorCraft) → `poster` (PhotoCraft), both done, and the answer), and a PhotoCraft message still running.

**Kittest** (`tests/sessions_screen.rs::an_agent_per_app_its_lanes_and_a_crews_message`), with a fake daemon over `craftcrew_ipc::Server` serving a `per_app` session:
- **Chips:** they show messages and context. Clicking PhotoCraft hides the VectorCraft-only message and keeps the crew message and the PhotoCraft one; clicking again shows all.
- **Crew message:** it appears once, with "Plan · 2 steps", the step id, *skipped* and its reason, the answer, and the whole-message usage. The merge task's own prompt is not shown.
- **Prompt bar:** with no app it shows the note and the refusal, and no `sessions.send` is made; it shows the one-app and several-apps notes.
- **Mode switch:** "One agent" sends `sessions.set_mode {"id": "s9", "mode": "single"}`, and the chips go away.
- **New session:** "Agent per app" puts `mode: per_app` in the first message.

**Looked at in the real app**: `craftcrew-app --demo --control 7990` (demo mode, no daemon), with `ui.set` / `ui.wheel` / `ui.resize` / `ui.screenshot` and the PNGs read. Fixed from what they showed:
- the mode switch overlapped the title and Rename, so it now has its own row;
- the chip row didn't wrap (a nested `horizontal`) and pushed the chat under the files panel; it is now a plain wrapping row;
- a spinner was left alone on a line, so the chips are smaller and the spinner follows its chip;
- truncated step prompts showed a doubled tooltip.

**Docs**: `docs/GUIDE.md` 6.7: the switch, the chips and filtering, the prompt bar notes, how a crew's message looks in the chat, and an example plan (`badge` → `poster`).
