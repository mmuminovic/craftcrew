---
schema_version: 1
iteration: 1
intent: initial
summary: PhotoCraft contours.delete is a documented risky (Profile) command; contours.load is risky only with mode "replace" (policy parameter rule); docs and tests updated
created_at: 2026-10-24T13:00:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "Criterion 7: I did not run the full `cargo xtask ci` (per the project rule, stepnotch's check runs it). What passed: `cargo fmt --all`, `cargo clippy -p craftcrew-craft -p craftcrew-core --all-targets -D warnings`, `cargo test -p craftcrew-craft --lib capabilities` (7/7, incl. documented_commands_are_in_the_document), `cargo test -p craftcrew-core --test policy` (4/4)."
---

## Where PhotoCraft keeps the contours (step 1)
I read the v0.15.1 source on GitHub (`api.github.com/repos/storytold/photocraft/git/trees/v0.15.1`
and raw files; the local checkout was not touched). The user contour library is
`PresetState::contours`, a preset set saved inside the **preferences document** (under `"presets"`
by `Session::prefs_to_json`), not a file of its own. Every change calls `presets_changed()`,
which marks the prefs dirty, and is not in the document's history (no undo):
- `crates/engine/src/contour_lib_cmds.rs:5-7` (module doc: "lives in the preferences document and
  changes the preferences, not a document's history"), `:104-142` (`delete`, `load` with
  `mode: "replace"` starting from an empty library);
- `crates/engine/src/presets/mod.rs:19-20`, `:94-95`, `:249-252`.

So the risk is **`Risk::Profile`**, not `Files`. That matches PhotoCraft's existing
`document.presets.delete` and `actions.delete`, which are also Profile. The reason is recorded in
the comment above the new entries in `capabilities.rs` and in `docs/APPS.md`.

## Approach (step 2)
I used documented commands in `PHOTOCRAFT` (`crates/craft/src/capabilities.rs`), not a new
`STORED` stem. `"contour"` in `STORED` would have changed the rule for every app, and it would
still be wrong here, because the risk is to the profile, not to a file.
- `r("layer.layerStyle.contours.delete", Profile, "deletes a saved contour, without undo")`
- `r("layer.layerStyle.contours.load", Profile, "with `mode: \"replace\"` replaces all saved contours")`
- `crates/core/src/policy.rs`: a `ParamRule` for PhotoCraft `layer.layerStyle.contours.load`,
  `risky_when: mode == "replace"`, `OnlyRiskyWhen(Modify)`. This is the same mechanism as LightCraft
  `library.import {mode:"move"}`. Without `mode`, or with `"append"`, the call is an edit. `load {path}`
  is not treated as a write (`load` is not a writing word, and `path` is not an output key), so the
  path doesn't change it.

## Tests
- `capabilities.rs` `documented_commands_come_first`: delete/load → Risky Profile; `new` → Modify,
  `list` → Read, `save` → Risky Overwrite with basis `*.save*, *.export*` (unchanged name rules);
  VectorCraft `layer.layerStyle.contours.delete` stays Modify (the rule is PhotoCraft-only).
- `crates/core/tests/policy.rs` `the_table` (all four modes: Read/Standard/Auto/Dangerous):
  delete → `D N D A`; `load {mode:"replace"}` → `D N D A`; `load {path}` and
  `load {mode:"append"}` → change; `new` → change; `list` → read; `save` over an existing file
  outside `~/CraftCrew` → risky, into `~/CraftCrew` → change. Dangerous allows all of them (criterion 6).
- Criterion 4 is conditional on the `STORED` route, which I did not take. Nothing in
  `crates/testkit/fixtures/` has "contour" in a command name. The VectorCraft assertion above shows
  other apps aren't affected.

## Docs (`docs/APPS.md`)
- § Risky actions summary table, PhotoCraft row: both commands with the condition (in the column
  that already holds `prefs.set`/`prefs.reset`; the table has no separate profile column).
- § How the permission policy looks at parameters: PhotoCraft `layer.layerStyle.contours.load
  {mode:"replace"}`.
- PhotoCraft › Risky actions › Permanent changes to the user's profile: a new bullet with the
  sources. "Deleting: there is no command for deleting files" stays true, because contours are not files.
