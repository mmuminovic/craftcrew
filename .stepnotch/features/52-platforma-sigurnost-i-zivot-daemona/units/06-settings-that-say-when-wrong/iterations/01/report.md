---
schema_version: 1
iteration: 1
intent: initial
summary: A setting typed wrong is named with the nearest known one in doctor, in the daemon log once and after config set; a config.toml that cannot be used is said (log, push, doctor with the number of waiting tasks) and tasks start when it is fixed; the bridge waits approval_timeout_s plus the app's time
created_at: 2026-12-08T05:40:00Z
criteria_met: [1, 2, 3]
follow_ups: ["The window does not show `Push::Settings` or `DoctorReport::settings` yet (the arm in `crates/ui-egui/src/state.rs` is empty): the UI area can show the lines of `SettingsHealth::lines()` on the Settings screen or as a notice.", "The bridge reads `approval_timeout_s` when it starts: a change made while a task runs reaches that task's bridge with its next start (the daemon itself reads it for every approval).", "`tasks.enqueue` and most other methods still answer a broken file with the parse error as it is (several lines); only `doctor`, the log and the push use the one-line form."]
---

# Settings that say when they are wrong

Commit `4cd9b20` on `crew/platform`.

## What was done

- **Unknown settings are named** (`crates/core/src/config.rs`): `unknown_settings(paths)` walks `config.toml` and
  returns every setting or table CraftCrew does not know, each with `nearest_key`: the known setting closest by
  edit distance, whole name or last part (so `default_permision` gives `default_permission`, `ask_first` at the top
  gives `sessions.ask_first`, `apps.photocraft.contol_port` gives `apps.photocraft.control_port`; a name far from
  everything gets none). The file still loads as before: a newer version's setting must not stop this one. The error
  of `config set <unknown>` carries the same hint: `unknown setting "default_permision" (did you mean
  "default_permission"?); there are: …`. A test fails when a field is added to `Config` without a line in `KEYS`
  (it would otherwise be reported as unknown).
- **Where it is said**: `doctor` (`DoctorReport::settings`, and as the first block of `craftcrew doctor`: "Settings
  (config.toml) / ⚠ unknown setting … (did you mean …?): it changes nothing"); the daemon's log, once per change
  (`crates/daemon/src/settings.rs`, new: what was said last is kept, and the file is read again only when its time
  or size changes); after `craftcrew config set` (the answer of `config.set` has `unknown`, printed to stderr).
- **A file that cannot be used** (`runner.rs` `schedule`): instead of `let Ok(config) = load_config(..) else { return }`
  the scheduler asks `settings::load`, which logs the reason once as an error, pushes `Push::Settings`, and says
  once when the file is right again. `doctor` then still answers (apps and updates empty when they cannot be read)
  with the reason on one line and the number of tasks that wait; `craftcrew doctor` ends with an error. The tasks
  start by themselves when the file is fixed (the scheduler looks every 500 ms). The TOML reader's several-line
  drawing of the place is folded into one line (`one_line`).
- **Bridge timeout** (`apps/craftcrew/src/lib.rs`): `craftcrew mcp --task` waits for one tool call
  `approval_timeout_s` (asked from the daemon at start) plus the 11 minutes an app call may take, instead of a fixed
  11 minutes that an approval timeout above 660 s would have cut short.
- **Saved session values that cannot be read** (`crates/core/src/repo/sessions.rs`): settings, narrator, skills and
  mode fall back to the default as before, and the log now says so, once per session and value.
- New types in a new proto module, `crates/proto/src/settings.rs`: `SettingsHealth { error, unknown, waiting_tasks }`
  (`is_ok`, `lines`), `UnknownSetting { key, nearest }`. `Push::Settings(SettingsHealth)` and
  `DoctorReport.settings` (`#[serde(default)]`) are added at the end of their types in `ipc.rs`.
- `docs/GUIDE.md` (§10 and two Troubleshooting rows), `docs/ARCHITECTURE.md` (§ Folders).

## Files

- `crates/proto/src/settings.rs` (new), `crates/proto/src/lib.rs` (the module), `crates/proto/src/ipc.rs` (one push
  variant, one report field).
- `crates/core/src/config.rs`, `crates/core/src/repo/sessions.rs`.
- `crates/daemon/src/settings.rs` (new), `crates/daemon/src/{runner,doctor,methods,lib}.rs`.
- `apps/craftcrew/src/lib.rs`, `apps/craftcrew/tests/settings_health.rs` (new).
- Outside the brief's list, because the new report field and push variant do not compile without them:
  `crates/ui-egui/src/state.rs` (one empty match arm, `settings: Default::default()` in two test literals),
  `crates/ui-egui/tests/window.rs` (one line).
- `docs/GUIDE.md`, `docs/ARCHITECTURE.md`.

## How it was verified

`export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree:

- `cargo fmt --all -- --check` — clean.
- `cargo clippy --workspace --all-targets -- -D warnings` — clean.
- `cargo test -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon -p craftcrew-ui-egui --no-fail-fast` — 29
  test binaries, 336 passed, 0 failed.
- `cargo test -p craftcrew -p craftcrew-app --no-fail-fast` — 43 test binaries, 225 passed, 0 failed.
- `cargo test -p craftcrew --test settings_health` — three more times, passed each time.
- `cargo xtask layers` — OK; `cargo xtask no-api` — OK.
- `cargo xtask check-windows` — the workspace passes clippy for `x86_64-pc-windows-gnu` (checked once, after all six
  units; nothing ran on Windows).

Tests by criterion:

1. `crates/core/src/config.rs::a_setting_typed_wrong_is_named_with_the_one_that_was_meant` (the keys and their
   nearest ones, the text, `config set`'s error) and `apps/craftcrew/tests/settings_health.rs::
   a_setting_typed_wrong_is_named_with_the_one_that_was_meant`: with `default_permision = "read"` in the file,
   `craftcrew doctor` starts with the warning naming the key and `default_permission`, `doctor --json` carries it,
   the daemon's log has the line exactly once (also after the file is rewritten with the same mistake),
   `config set max_turns 30` prints it to stderr, and after the fix the log says the file is used again.
2. `settings_health.rs::a_file_that_cannot_be_used_is_in_doctor_while_the_tasks_wait`: one task runs and one is
   queued, the file is broken; `craftcrew doctor` answers with "the settings cannot be used: … config.toml is not
   valid: …; 1 task waits until it is fixed" on one line and exits 1, the log has the error once, the queued task
   stays queued after the first ends, and it runs to `done` by itself once the file is fixed.

Also: `crates/proto/src/settings.rs` (lines and serde), `crates/daemon/src/settings.rs::a_parse_error_fits_one_line`,
`crates/core/src/repo/sessions.rs::saved_values_this_version_cannot_read_fall_back_to_the_default`,
`apps/craftcrew/src/lib.rs::a_bridge_waits_for_the_approval_and_the_app`.

## Not done

- The push `Push::Settings` is sent but no test reads it from a subscribed client, and nothing in the window shows it.
- That the log line for unreadable session values appears was not asserted (the test covers the fallback only).
- The bridge's longer wait is tested as arithmetic (`bridge_timeout`), not with a real approval that waits longer
  than 11 minutes.
- A copy of the database before a migration: out of scope, as the brief says.
