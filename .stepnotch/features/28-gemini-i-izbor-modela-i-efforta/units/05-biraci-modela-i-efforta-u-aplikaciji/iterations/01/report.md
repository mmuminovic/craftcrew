---
schema_version: 1
iteration: 1
intent: initial
summary: Model and effort pickers in the desktop app — prompt bar (from agents.models, Default, Claude "Other…"), Settings › Agents defaults and Refresh models, "Agent · model · effort" on tasks and session messages
created_at: 2026-10-21T06:00:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8]
follow_ups:
  - "The pickers are not egui ComboBoxes but buttons with a `Popup::menu`, like `PermissionSelect` (\"Opus  ⏷\"). A ComboBox list always opened downward from the prompt bar and its last items fell below the window. egui also measures a popup only when it opens, so a list opened while its catalog was loading stayed small. The list now opens above the button (below if there's no room), and is reopened, and measured anew, once the catalog arrives (`model_picker::picker`). There is no filter field (`voice_picker`'s has one): no CLI lists more than about ten models; the lists still stop at 200 entries."
  - "The prompt bar is two rows now: app chips, then agent, model, effort, permission and Send. With everything on one row, Send was pushed out of reach at 1280 px. Each row still wraps on a narrow window."
  - "In the closed effort picker the value reads \"Effort: …\" (\"Effort: Default (low)\") so it can't be confused with the model picker's \"Default (…)\"."
  - "Settings' \"Subscriptions\" section is now \"Agents\" and holds the status, plan limit, concurrency, default model, default effort and Refresh models for each of the three agents. The default agent's choice under Global already offered all three."
  - "No IPC was added. `[agents.<agent>]` is read with six `config.get` calls at connect (`LinkEvent::AgentDefaults`) and updated in the window when Settings saves a choice."
  - "The task history table (`history_view`) has no model/effort column: `HistoryRow` doesn't carry them. The history's agent filter now offers Gemini."
  - "The full `cargo xtask ci` was not run here (the stepnotch check runs it). Passing: fmt, clippy -D warnings (workspace, all targets; `effort_combo` carries `#[allow(clippy::too_many_arguments)]`, as `cmd_run` does), and all 19 craftcrew-ui-egui test binaries."
---

## What was done

**State** (`state.rs`):
- `UiState.catalogs: BTreeMap<AgentKind, Catalog {Loading | Loaded(AgentModels) | Failed}>`,
  asked for only by `want_models` (once per agent, or again with refresh) through
  `Action::LoadModels` → `agents.models {agent, refresh}` → `LinkEvent::Models`;
- `UiState.agent_defaults` (`[agents.<agent>]`, loaded at connect);
- `PromptState.model / effort / other_model` (`None` is "Default"). `set_agent` clears model
  and effort; `set_model` clears an effort the new model doesn't take.
- `session_request` sends `model` / `effort` only when they aren't Default.
- `agent_label(agent, model, effort)` gives "Codex · gpt-6-sol · high".

**`model_picker.rs`** (new): `model_combo` and `effort_combo`.
- The model list: "Default (<Settings' value, else CLI's>)", then the catalog's models (name,
  with the id on hover), and for Claude "Other…".
- The effort list: "Default (…)", then the model's efforts (or the agent's, for a model the list
  doesn't name), the model's own default marked "(default)".
- A failed catalog, or one with an `error` such as "agy is not installed", shows
  "<error> — `craftcrew doctor`" in the list, with only Default to pick.
- Helpers: `efforts_for` (`None` when the model takes none, which hides the effort picker),
  `default_effort`, `model_name`, `listed`.

**Prompt bar**:
- next to Claude / Codex / Gemini sit the model picker, a full-name field for Claude after
  "Other…" (or for a name not in the list), and the effort picker;
- the effort picker is hidden for a Gemini slug that names its effort;
- the catalog is asked for the first time a picker opens.

**Settings › Agents**: for each agent, the status (version, sign-in, "not installed
(optional)" with the install command for a missing `agy`), plan limit and concurrency, plus:
- "Default model" (Claude: also a full name, saved when the field is left) and "Default effort",
  saved as `config.set agents.<agent>.model|effort`; empty is "CLI default";
- choosing a model whose efforts exclude the saved effort also clears that effort;
- "Refresh models" → `agents.models {agent, refresh: true}`, then "N models from the CLI
  (<version>)" or the error.

**Showing**: task details (`tasks_screen`) and each session message's header (and a crew's
coordinator line) read "<Agent> · <model> · <effort>" when they're set. `retry_request` keeps the
effort (done in unit 04, now covered by a test).

**Demo**: `demo::catalogs()` gives all three agents as read on this Mac; Gemini's status, Codex
default model and a session's model/effort are in the demo state, also used by the tests' fake
daemons.

**Checked in the real app**: `cargo run -p craftcrew-app -- --control 7990` with a temporary
CRAFTCREW_HOME, then `ui.set` / `ui.click` / `ui.screenshot`:
- the prompt bar with "Default (CLI's)" and "Effort: Default (CLI's)";
- Codex's real model list (7 models from `codex debug models`), opening upward;
- GPT-6-Luna's efforts low–max with "medium (default)" marked;
- Settings › Agents for all three agents;
- Gemini's real `agy models` list.

The styling (raised button with ⏷, popup frame, `TOKENS`) is the same as `PermissionSelect`'s.

## Tests (`egui_kittest`, all with captured IPC)
- `prompt_bar.rs`: `a_model_and_an_effort_from_what_the_cli_offers`.
  - Nothing is asked before a list opens, and the catalog is asked once.
  - Codex: a model, its efforts with "(default)", effort ultra; a model without ultra puts the
    effort back to Default; `sessions.send` carries model and effort, and the message shows
    "Codex · gpt-6-luna · high".
  - Gemini: "agy is not installed — `craftcrew doctor`" shows in the list.
  - Claude: "Other…" plus a typed full name is sent as `model`, and Default sends no effort.
- `settings_screen.rs`: `each_agent_s_default_model_and_effort`.
  - Codex's default model and effort are saved through `config.set`.
  - Another model without that effort clears it (`config.set … ""`).
  - "Refresh models" sends `refresh: true` and shows "3 models from the CLI (1.4.3)".
- `sessions_screen.rs`: Retry keeps `model` and `effort`; the message header reads
  "Claude · opus · high".
- Unit tests: `model_picker` efforts and names; `state` labels and the reset rules.
