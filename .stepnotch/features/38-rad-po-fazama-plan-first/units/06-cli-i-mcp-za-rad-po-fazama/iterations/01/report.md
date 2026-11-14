---
schema_version: 1
iteration: 1
intent: initial
summary: Work in phases from the terminal (session send --plan-first, phases, decide, next, auto, cancel-project, --wait) and from the user's Claude (session_send, session_phases, decide_phase), with GUIDE §9 and tests; a daemon race with Auto-accept fixed
created_at: 2026-11-14T17:36:08Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "decide_phase also takes `decision: \"next\"`, which starts the next phase (`phases.start_next`). The unit names three tools, and without this an MCP client with Auto-next off could not move on after an approval."
  - "`--wait` on `session send` goes with `--plan-first` (without it, a plain message is followed as before). It conflicts with `--detach`."
---

## What was done

### CLI (`apps/craftcrew/src/lib.rs`, `session_cmd.rs`)
- **`session send`** gets `--plan-first`, `--auto-accept`, `--auto-next` and `--wait`.
  - `--auto-accept`, `--auto-next` or `--wait` without `--plan-first` is an error: "--auto-accept, --auto-next and --wait go with --plan-first: …", exit 1.
  - A flag not given leaves the setting to the config (`sessions.auto_accept` / `sessions.auto_next`).
  - With Plan first, the plan task is followed as before, then the work is printed. The plan is checked a moment after its task ends, so `send` waits for that check (at most 10 s) before printing. With `--wait` it follows until the work stops at a decision or ends.
- **`session phases <SESSION> [--json]`**:
  - text: the state, auto modes and plan version; "Stopped: …"; the plan (`plain_text_plan`); each phase with its state and run; the latest report (`plain_text_report`) with files and previews as full paths and the report file; and the next command;
  - `--json`: the daemon's `ProjectInfo` unchanged (`null` when there is none);
  - with no work in phases, an error that says how to start it.
- **`session decide <SESSION> plan|<N> approve|improve|decline [--comment] [--wait]`**: improve without `--comment` is an error, and so is a target that is not "plan" or a number.
- **Other commands**: `session next <SESSION> [--wait]`, `session auto <SESSION> [--accept on|off] [--next on|off]` (neither given is an error) and `session cancel-project <SESSION>`.
- **`--wait`** polls `phases.get` and prints a line on stderr for every state and phase change, until the project waits for a decision, asks a question, or ends; then it prints the report.
- **Errors**: anything the daemon refuses is printed, with exit 1.
- **Docs**: the doc comment at the top of `lib.rs` lists the session commands, and the help has `PHASES_HELP` with the exact meaning of the modes and examples.

### MCP (`mcp_control.rs`)
- **`session_send`**: prompt, session, apps, folders, agent, permission, `plan_first`, `auto_accept`, `auto_next` (refused without `plan_first`), `wait_seconds`. With Plan first it returns the project, waiting until it stops; otherwise the message's task.
- **`session_phases`**: the `ProjectInfo` with the session folder and files and previews as full paths, a `next` hint, and `wait_seconds`.
- **`decide_phase`**: session, target ("plan" or a number), decision (approve, improve, decline, next), comment (needed for improve), `wait_seconds`. Its description says "Ask the user before deciding, unless they told you to decide."
- **Server instructions** mention working in phases.

### A daemon fix found on the way
With Auto-accept the daemon briefly wrote `plan_review` (and `phase_review`) before approving by itself and starting the next phase. A reader polling in between (`--wait`, `session_phases`) saw a decision that was not one, and the test of both auto modes stopped at the plan. Now, when Auto-accept goes straight on, the project stays `planning` / `running` until the next state is written. The 11 daemon tests of work in phases still pass.

### GUIDE
- **§9**: rows for `session_send`, `session_phases` and `decide_phase`, and an example of asking your Claude for a promo in phases ("ask me before you approve anything").
- **6.7 › Working in phases**: the terminal commands with `--wait`.

### Tests
- **New** `apps/craftcrew/tests/phases_cli.rs` (fake-agent fixtures, temporary home and workspace):
  1. Auto flags without `--plan-first` are refused. Then the full manual flow:
     - the plan printed;
     - `--json` parses as `ProjectInfo`;
     - `decide plan approve --wait` shows phase 1's report with Not done, full paths and the report file;
     - improve without a comment is refused, and so is a bad target;
     - improve with a comment and `--wait` shows v2;
     - `next` while phase 1 still waits is refused by the daemon;
     - approve, then `auto --next on` (and `auto` with no flags is refused);
     - `next --wait` shows phase 2's report; approve → done;
     - a second project sent detached, then `cancel-project`, then a second `cancel-project` refused.
  2. Both auto modes with `--wait`: done, both phases "approved automatically", and the "review them" line.
- **`mcp_control.rs`**: the three tools in the list and decide_phase's description; a new test runs the whole flow through MCP (`session_send` → plan_review, approve → phase 1 report with full paths, improve without a comment refused, approve, `next`, `session_phases`, approve → done, and a daemon refusal as text).
- **Shared fixture helpers** are in `tests/common/mod.rs` (`claude_run`, `sandbox_answering`, `plan_answer`, `plan_phase`, `report_answer`).
- **`cargo xtask ci`**: "ci: all checks passed".
