---
schema_version: 1
iteration: 1
intent: initial
summary: Every stored version is compared with the previous one (summary in capabilities.diff_json, audit commands_diff); suspicious new commands with an unknown basis are Risky/Unreviewed until reviewed (command_reviews), in the CLI, the Updates screen, approvals and notifications
created_at: 2026-10-24T20:00:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8, 9]
follow_ups:
  - "Criterion 10: `cargo xtask check-windows` passes. I did not run the full `cargo xtask ci` (project rule: stepnotch's check runs it). What passed: `cargo fmt --all`; `cargo clippy -D warnings --all-targets` on core, craft, daemon, proto, ui-egui, craftcrew and craftcrew-app; tests for core, craft (lib), daemon, ui-egui (all), and craftcrew `reviews`, `commands`, `approvals`, `hub`, `install`, `updates`, `doctor`, `cli`, `app`, `permissions`, `official_mcp` (and the lib)."
  - "Criterion 3 vs unit 02: unit 02 already documented `layer.layerStyle.contours.delete`, so today it is risky by the document and not 'suspicious'. The test (`capabilities::tests::what_an_update_brought`) checks it both ways: with today's classification it is not suspicious, and as the rules classified it before unit 02 (basis unknown) it is suspicious ('delete'). `tools.nextBrush`, `layerComp.reorder` and `layer.xmpMetadata` are not suspicious."
  - "A rollback to a version whose own list is already stored computes no new summary (the summary is made when a list is stored). The `informative` path (previous newer than the version) is used when a rollback stores a list, and is unit-tested in `summarize`. The installed version's earlier summary stays what the Updates screen shows."
  - "`craftcrew approvals --watch` (the terminal prompt) offers y/n/a only. 'Allow always for this command' is available as `craftcrew approve <id> --always-command` and as the button in the window."
  - "'Updated in the last N days': N = 14 (`reviews::WHATS_NEW_DAYS`). An app with commands waiting for review is shown regardless of the date."
---

## Calibration of the suspicious words (step 2)
I ran it on the real lists. VectorCraft, PhotoCraft and FigCraft came from `~/.craftcrew/craftcrew.db` (read-only). The other five came
from the headless `<app>-cli` of both versions kept in `~/.craftcrew/bin` (scratch HOME and profile folders). The brief's list, applied to the
id and to the whole params text, flagged 7 of VectorCraft's 31 new commands, and 2 of DesignCraft's 6 (`guide.moveBy`, `layout.moveColumnGuide`).
Prose such as "so small type does not run together" and "move" in design apps gave false positives. Final rule:
- **id words** (segments plus camelCase/snake_case words): the list without `move`.
- **params text**: only delete, remove, replace, reset, clear, wipe, erase, purge, overwrite.

| update | new | new with unknown basis | suspicious |
|---|---|---|---|
| VectorCraft 0.14.0 → 0.16.0 | 31 | 31 | 3: `effect.lightingPreset` (replace), `type.ruby` (remove), `variable.loadLibrary` (load) |
| PhotoCraft 0.12.0 → 0.15.1 | 11 | 7 | 0 (before unit 02: `contours.delete`, `contours.load`) |
| DesignCraft 0.11.0 → 0.12.0 | 6 | 6 | 0 |
| EffectCraft, FilmCraft, FigCraft, LightCraft, SoundCraft | 0 | 0 | 0 |

The trimmed real lists for PhotoCraft 0.12.0/0.15.1 and VectorCraft 0.14.0/0.16.0 are in `crates/testkit/fixtures/craft/<app>/capabilities-<v>.json`.

## Design
- **Risk:** a new `Risk::Unreviewed = "unreviewed"`. Wish: "use a command new in this version that you have not reviewed". Label: "is new
  and not reviewed yet". I added it rather than reusing an existing risk, because nothing is known about what such a command does.
  The reason is "<App> wants to use `<id>`, new in <v> and not reviewed yet" (`policy::risky_reason`). The hub asks the approval with that
  sentence, so the user sees which command and since when.
- **One place for the policy:** the daemon's command list (`commands::commands`) carries an overlay (`reviews::overlay`). A command
  waiting for review becomes `Risky`/`Unreviewed` with a note. A reviewed one becomes Modify (edit) or Risky with no risk kind and the note "you
  marked it risky": `Files` would be wrong for something like a publish. The hub's `classification`, used for calls, for `command_run` and similar tools,
  and for `HubCall::Channel`, reads this list. Batch steps go through the new `Policy::decide_with(…, steps)` lookup over the same list.
  Dangerous returns `Allow` before anything else, as before.
- A review applies only to commands the rules don't know (`basis` unknown). `app.review` refuses others, because the document and the
  name rules come first.
- **Waiting:** a command is waiting if it is in the `suspicious` list of any stored version's (non-informative) summary, the installed version
  still has it, it is still suspicious by the rules, and it has no review. It is listed under the version where it first appeared.
- **Previous version:** the `from_version` of the latest non-failed `updates` row to this version (still `started` while the install reads
  the list), as long as its list is stored. Otherwise the newest older version stored, by semver (`releases::Version`). A summary is
  computed whenever a list is stored: the headless list after install, and again when `cli` is replaced by `app`.
- **"Allow always for this command":** `approvals.decide {decision: approved, always_command: true}`. The approval's action (or the
  batch's steps in its params) that are waiting for review get `verdict = edit`. This needs no change to the approvals schema.
  `ApprovalInfo::about_unreviewed()` (reason contains "not reviewed yet") decides when the button is shown.

## What changed
- Migration `016_command_reviews.sql`: `capabilities.diff_json`, plus the `command_reviews` table as in the brief. Repo: `put_summary`, `list_summaries`,
  `put_review`, `delete_review`, `list_reviews` (with tests).
- proto: `Risk::Unreviewed`, `ReviewVerdict`, `CommandsSummary`, `Unreviewed`, `WhatsNew` (`line()`, `warnings()`), `ReviewParams`,
  `NOT_REVIEWED`, `AppUpdate.whats_new` (`#[serde(default)]`), `ApprovalInfo::about_unreviewed`.
- craft: `SUSPICIOUS_WORDS`, `SUSPICIOUS_PARAM_WORDS`, `suspicious`, `suspicious_word`, `suspicious_in`, `summarize` (removed documented
  commands from `documented(app)` with a risk, plus the policy's `param_rule_commands`).
- daemon: the new `reviews.rs` module (summarize with its audit `commands_diff`, overlay, waiting, whats_new, recent, review with its audit
  `command_review`, allow_always), plus the methods `app.whats_new` and `app.review`, `approvals.decide` with `always_command`, and
  `updates.list` carrying `whats_new`.
- CLI: `craftcrew app <app> unreviewed [--json]`, `craftcrew app <app> review <id> --as edit|risky` and `--reset <id>`,
  `craftcrew approve <id> --always-command`. `craftcrew updates` prints "<App>: New in <v>: X new, Y removed, Z changed (since P); K waiting
  for review", the waiting commands, and a warning for each removed documented command. `commands` shows the note of a reviewed-risky command.
- Desktop: under an app's row on the Updates screen, a badge "N new · K to review" (a button) and the summary line. Clicking it opens the
  list: To review, with Edit and Risky for each command, then New, Removed and Changed. Documented risky commands that were removed are shown as warnings. The approval card gets
  "Allow always for this command". `notify.rs` sends one notice per version that brought commands to review. The demo state (`--demo`) shows PhotoCraft with 2 to review.
- Screenshot: I ran `craftcrew-app --demo --control 7990`, switched to the Updates screen, used `ui.screenshot` and read `/tmp/craftcrew.png`,
  both closed and after a `ui.click` on the badge. The list renders as described, then I stopped the demo process.
- Docs: `docs/APPS.md` § How CraftCrew knows what each version can do (summary, suspicious words and calibration, waiting, review, what is shown)
  and `docs/ARCHITECTURE.md` § Permission modes (unreviewed commands in each mode).

## Tests
- craft: `suspicious_words` (word splitting and the real ids), `what_an_update_brought` (PhotoCraft and VectorCraft fixtures, rollback informative,
  removed documented).
- core: repo `reviews::crud`, the summary in `capabilities::crud`; `tests/policy.rs::a_command_waiting_for_review` (DNDA, the reason, a batch step via
  `decide_with`).
- craftcrew `tests/reviews.rs`: fake VectorCraft 0.9.0 → 0.10.0 with `variable.loadLibrary`, `type.ruby` and `brush.move` added and `file.revert` removed.
  Covers the audit `commands_diff`, `unreviewed`, `commands`, `updates` (the line, the commands to review, the warning), review risky/reset, refusing to review a documented command,
  the `command_review` audit. Then the Standard approval with the reason, `--always-command` allowing it later without asking, a batch step asked and denied with
  nothing recorded, Auto refused, and Dangerous allowed.
- `tests/install.rs`: two `commands_diff` records for 0.10.0 vs 0.9.0 (`cli`, then `app`).
- ui-egui: `tests/updates_screen.rs::what_an_update_brought_and_its_reviews` (badge, line, warning, opened list, Edit calling `app.review`, the badge
  updating). `notify::what_is_told` (once per version). `tasks_screen::an_approval_of_a_command_not_reviewed_can_allow_it_for_good`.
