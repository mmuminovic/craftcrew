---
schema_version: 1
iteration: 1
intent: initial
summary: A per_app session's message for several apps is done by a crew — coordinator plan (validated, one retry), steps as lane tasks by their needs (independent ones at once, failed ones skip dependents), merge answer in the coordinator's conversation
created_at: 2026-10-16T21:54:46Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Tests were NOT run, at the user's request (they test at the end). Run `cargo xtask ci` to confirm criterion 6 and the new tests (`apps/craftcrew/tests/crew.rs`, the crew unit tests, `fake_agent_run::every_run_takes_the_next_fixture`). Already checked: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` (every test compiles), `cargo xtask layers`, `cargo xtask no-api`. The crew tests depend on timing (parallel steps overlapping; cancelling while two steps run, with 700 ms per fixture line), so they are the first place to look if one is flaky."
  - "Migration 011 adds two columns beyond `crew_role`: `crew_step` (which plan step a task is) and `crew_json` on the coordinator (the apps it may plan for, the message's permission mode and model). The steps are created later, by `crew::advance`, and need these. The coordinator itself keeps `apps = []`, so the hub has no app tools for it."
  - "`craftcrew_recipes::plan` isn't used. A recipe's plan has its own types and states (`RecipeStepState`), so ordering and validation are done in `crew.rs` (`order`, `parse_plan`)."
  - "Changed from the previous unit: in a `per_app` session a message for several apps (or none) is no longer refused but goes to the coordinator. The refusal checks in `an_agent_per_app_has_its_own_conversation` were removed, and `ONE_APP_PER_MESSAGE` is gone."
  - "After a daemon restart, `recover` advances only the crew messages one of whose tasks was interrupted. A message whose coordinator finished just before the daemon went down, with no step created yet, stays open until one of its tasks ends; cancelling its coordinator ends it."
  - "UI: the Sessions screen now lists every task of a crew's message as its own message (coordinator, steps, answer). Showing them as one message with its plan is the next unit (out of scope here)."
---

## What changed

**Core**
- Migration `011_crew_roles.sql`: `tasks.crew_role` (`coordinator` | `step` | `merge`), `crew_step`, `crew_json`.
- `Task` carries the three new fields. New setter `set_task_crew` writes role, `batch_id`, step and JSON together. Tests cover the repo round trip and the `tasks` column list (`repo::TASK_COLUMNS`).
- `TaskSummary.crew_role` / `.crew_step` (serde default/skip). `TaskInfo` gets them through its flattened summary, and every struct literal was updated.
- New prompt `core/src/prompts/coordinator.md` (`runner::COORDINATOR_PROMPT`): the role, the apps, the rules (short self-contained steps, one app each, exact file names through the session folder, at most 8 steps, nothing done itself) and the exact output, one ```json block `{"steps": [{id, app, prompt, needs}], "note"}`.
- Hub: `tool_definitions(&[])` returns only `apps_list` and `workspace_info`. Test: `no_apps_no_app_tools`.
- New config key `sessions.coordinator_model` (empty = the message's own model), in `DEFAULT_TOML`, `KEYS` and the GUIDE table.
- Journal: entries are headed `## Step <id> of message N · …`, `… · the plan · …` and `… · the answer · …`. New `changed_files_between`, for the files of one task among several.

**Daemon**
- `sessions::insert_message` is a shared helper for every new task of a session: message, coordinator, retry, step, answer. It handles the lane (`Agent` / `App` / `Coordinator` / `Exact`), the fresh-start rule, the model and the crew part, pushes, and wakes the scheduler. `send` uses it. `message_number` counts all of a crew's tasks as one message. This feeds the journal and `context`, so a step's paragraph says the right message number.
- `send` in a `per_app` session:
  - one app: that app's lane, as before;
  - several apps, or none: a coordinator task with the message's agent, `read` permission, `apps = []`, and `crew_json = Brief {apps, permission, model}`. Its conversation continues from message to message (the coordinator lane) under the same fresh-start rule.
- `crew.rs`:
  - **`parse_plan`**: takes the last ```json block, or the whole text if it is only JSON, and checks it: 1–8 steps, unique ids, apps of the message, a prompt each, `needs` naming other steps, no cycle (`order`). Errors are written for the coordinator to read.
  - **`check_plan`** runs in `run_task` before the end is stored: a second plan that is still not valid makes that coordinator `failed`, with the reason in `error`.
  - **`advance`** runs after every crew task ends (`finish`, cancelling a waiting task, `recover`), one at a time under `Daemon::crew_lock`:
    - a first plan that isn't valid → a retry coordinator in the same conversation;
    - steps whose `needs` are all done → their lane's task, with `crew_role = step`, `batch_id` = the coordinator, `apps = [app]`, the lane's resume/fresh rules and the message's permission resolved for that app;
    - two steps of the same app run one after the other, so each continues the lane's latest conversation;
    - steps whose needed step ended other than done → inserted already `cancelled` in one transaction, "skipped: step <id> failed";
    - when every step has ended → the merge task, continuing the coordinator's conversation;
    - if a task can't be created, the message fails instead of keeping the session busy.
  - **Step prompt**: the plan's prompt, then "This is step `<id>` of message N…", the whole plan, and for each needed step its result (≤ 1500 characters) and the files it made.
  - **Merge prompt**: every step's result and state, then a request for the final answer to the user.
  - **`instructions`** (coordinator and merge): `coordinator.md`, plus the journal entries this conversation doesn't remember, plus up to 60 files of the folder. No skills are installed.
  - **`open_message`**: the session stays busy until the merge has ended or the plan has failed.
  - **`cancel_message`**: `tasks.cancel` on a coordinator marks its finished plan cancelled, so nothing more starts, then cancels every open task of the message.
- `runner.rs`: the crew hooks, the coordinator's instructions without skills, and `cancel` split into a crew-aware `cancel` and `cancel_one`.

**fake-agent**: `FAKE_FIXTURE_DIR` with `01.jsonl`, `02.jsonl`, …. Each run claims the first one not yet taken by creating `.taken-NN` with `create_new`, which stays safe when steps run in parallel. With none left the run exits 2. Documented in `fake_agent_run.rs` and `fixtures/README.md`; covered by a unit test.

**Tests**
- `crew.rs` unit tests: plan parsing (last block, JSON only), every reason a plan is rejected (none, 0/9 steps, duplicate id, app not in the message, unknown app, empty prompt, missing or self need, a cycle), and ordering.
- `apps/craftcrew/tests/crew.rs`:
  - **Dependent steps:**
    - the coordinator has `apps = []`, and `hub.list` gives it only `apps_list` and `workspace_info`;
    - the session is busy while the message runs;
    - the tasks are coordinator → logo → poster → merge, and poster starts after logo has finished;
    - the poster prompt contains the logo's result;
    - the merge resumes `coord-1` and becomes the answer;
    - the journal has the plan, both steps and the answer;
    - the next one-app message makes no coordinator and continues the VectorCraft lane (`vector-1`).
  - **Independent steps:** their running times overlap.
  - **Invalid plan:** the retry continues `coord-1` with "The plan was not valid: … Answer with the corrected JSON only."; the second try ends `failed` with the reason; the session is free afterwards.
  - **Failed step:** `logo` fails, `poster` (which needs it) is skipped as cancelled, `icon` finishes, and the merge sees all three.
  - **Cancel:** cancelling the coordinator while two steps run cancels everything, no answer is made, and the session is free.

**Docs**: `docs/ARCHITECTURE.md` Sessions (a "crew" item with the four parts, `advance`, busy and cancel) and `docs/GUIDE.md` 6.7 and the config table.
