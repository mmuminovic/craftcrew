---
schema_version: 1
iteration: 1
intent: initial
summary: "Eight small inconsistencies from the audit are fixed, each with a test: the Updates counter, the search hint, local time, the recipe run view on the kit, one colour for skip-permissions, bounded tasks and streams, Browse for recipe paths, and Antigravity as the third agent's name. Picture tests were not added."
created_at: 2026-12-08T02:20:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "UI-24 picture tests are not done: egui_kittest's snapshots need its wgpu renderer, which the workspace does not build; it was not tried on this machine."
  - "UI-25 for the user: AGENTS.md still points to the old design sketch; the file is the user's and was not changed."
  - "The history row still carries the daemon's `when` text; the window now formats `created_at` itself and uses `when` only for a row without a moment. The field can go once nothing else reads it."
  - "On the Recipes screen two step cards overlap their mode selector at 1280 wide (seen in the demo, 'new-document' row); it is layout, outside this unit."
---

## What was done

One entry per audit item, with the test that covers it.

- **UI-15, Updates counter.** `updates_screen::available` counts `UpdateAvailable` only; an app that is not installed is no longer an update, so the sidebar agrees with the screen. Tests: `tests/consistency.rs::the_updates_counter_counts_only_upgrades` (demo: 3 up to date, 13 not installed, counter 0; one upgrade gives 1), `tests/updates_screen.rs` (1 upgrade and 2 installs give 1, was 3).
- **UI-16, search hint.** The field says "Search sessions and tasks by title" (`shell::SEARCH_HINT`), which is what `UiState::search_results` looks in. Test: `tests/consistency.rs::the_search_says_what_it_searches` (a title is found; a file name and words of a message are not).
- **UI-17, local time.** New `crates/ui-egui/src/clock.rs` (`Clock` over the system time zone through `jiff`, a fixed zone for tests; `time`, `short`, `full`, `hover`, `day`; `utc`, `day_label`, `civil` moved here from the audit screen) and `UiState.clock`. Audit groups by the local day and shows local time (column "Time", UTC and the full local moment on hover); the history shows `12 Oct 20:34` from the row's moment with the same hover; the sessions list groups by calendar day instead of 24-hour windows. Tests: `clock::tests` (3), `tests/safety.rs::the_audit_screen` (18:34 UTC reads 20:34 two hours east and falls on the next day nine hours east; no "UTC" on screen), `tests/history.rs` (the same for a history row; a row without a moment keeps the daemon's text), `sessions_screen::tests::days_group_the_list`.
- **UI-18, recipe run on the kit.** `recipe_run.rs` uses `kit::Button`, `kit::text`, `kit::card` and the theme's fonts and radius; no raw egui button, `RichText::new`, font size or frame of its own is left. The kit's file tile takes its colours from the theme (`theme::FileKind`, `theme::file_color`) and its background from the tokens. Tests: `recipe_run::tests::the_run_view_is_on_the_kit` (reads both sources), `tests/recipe_run.rs` (2, unchanged labels still found).
- **UI-19, one colour for skip-permissions.** Red, as its badge already was: `danger_badge::TONE` and `danger_badge::look()` are the one source; the top bar's pill, the banner above the composer with its "Change" link, the mode menus, the permission select, the audit filter and the recipe views take it from there (they were amber or their own mix of red). The theme's comments say the same. Test: `danger_badge::tests::skip_permissions_is_red_from_one_place` (the look is the danger tokens, and no line of code that speaks of the dangerous mode uses a colour token of its own; it found one more place while it was written).
- **UI-22, growth.** `state::TASKS_KEPT` (500): past it the oldest finished tasks go, those that run or wait always stay; a task's stream is dropped when it ends, a late line does not bring it back, and a whole list from the daemon is bounded the same way. Test: `state::tests::the_tasks_and_their_streams_do_not_grow_without_end`.
- **UI-27, recipe paths.** A variable the recipe describes as a path (`recipes_screen::path_kind`: "path", "file", "folder", "directory" as whole words) has "Browse…" beside its field (`Action::PickRecipeVar`, the same system chooser as the prompt's material), and a file dropped on the Recipes screen fills it instead of becoming prompt material (`UiState::take_dropped`, `RecipesState::path_variable`). Test: `tests/consistency.rs::a_recipes_path_variable_is_chosen_or_dropped` (with a fake chooser).
- **UI-28, Antigravity.** `state::agent_name` is the one name of each agent ("Antigravity" for the third; the protocol's enum stays `Gemini`), `state::AGENT_NAMES` feeds the choices, and `state::agent_hint` names the CLI (`agy`) on hover in the composer's agent switch. Model names keep "Gemini". Tests: `tests/consistency.rs::the_third_agent_is_antigravity_everywhere`, `state::tests::who_did_it_and_with_what`, and the adapted `tests/prompt_bar.rs` and `tests/settings_screen.rs`.

Differences from the brief: the time helper is a new module (`clock.rs`) and a new dependency of the UI crate (`jiff`, already in the workspace for the daemon and the agents crate); `AGENTS.md` was not touched.

## Files

- New: `crates/ui-egui/src/clock.rs`, `crates/ui-egui/tests/consistency.rs`
- `crates/ui-egui/Cargo.toml`, `Cargo.lock` (the UI crate now depends on `jiff`)
- `crates/ui-egui/src/updates_screen.rs`, `audit_screen.rs`, `history_view.rs`, `sessions_screen.rs`, `recipe_run.rs`, `recipes_screen.rs`, `shell.rs`, `state.rs`, `lib.rs`, `kit.rs`, `theme.rs`, `danger_badge.rs`, `permission_select.rs`, `prompt_bar.rs`, `settings_screen.rs`
- Tests adapted: `crates/ui-egui/tests/updates_screen.rs`, `history.rs`, `safety.rs`, `prompt_bar.rs`, `settings_screen.rs`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, commit `049cf53`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-ui-egui`: 125 passed, 0 failed. `cargo test -p craftcrew-app`: 11 passed.
- `cargo xtask layers`: OK (14 crates). `cargo xtask no-api`: OK. `cargo xtask check-windows`: builds for Windows (not run there).
- Looked at in the demo app (`--demo --control 7991`, temporary home and workspace, 1280x800): the Audit log reads "Today · 8 Dec 2026" with local times and a "TIME" column; the sidebar shows no count beside Updates; the top bar's "Standard · 1 skip" pill is red; the search hint is the new one; the "RAW to PDF" recipe has "Browse…" beside `raw`; the run "Better of two" is drawn with the kit's buttons and cards.

## Not done

- UI-24, picture tests: not added and not tried. `egui_kittest` is built here without its snapshot renderer, and whether pictures compare stably under `cargo xtask ci` on this machine was not measured. The layout tests of unit 02 and the keyboard and notices tests cover behaviour, not pixels.
- UI-25: `AGENTS.md` still links the old sketch; that file is the user's.
- The Windows and Linux file choosers behind "Browse…" were compiled, not run.
