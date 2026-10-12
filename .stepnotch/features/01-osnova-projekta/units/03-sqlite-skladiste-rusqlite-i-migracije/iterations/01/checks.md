---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T11:05:13.912Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 1211
---

## cargo xtask ci

_✓ passed · 1211 ms_

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/xtask ci`
$ cargo fmt --all --check
$ cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.12s
$ cargo test --workspace
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s
     Running unittests src/main.rs (target/debug/deps/ork-448b51c7b7c83677)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/cli.rs (target/debug/deps/cli-7a06e907a06fdf82)

running 3 tests
test unknown_argument_fails ... ok
test version_prints_package_version ... ok
test help_is_in_serbian ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s

     Running tests/config.rs (target/debug/deps/config-2bf21c22e94244c8)

running 5 tests
test without_overrides_home_folders_are_used ... ok
test unset_optional_setting ... ok
test invalid_value_is_refused_in_serbian ... ok
test first_call_creates_commented_config_and_workspace ... ok
test set_dangerous_then_get_keeps_comments ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running unittests src/lib.rs (target/debug/deps/orkestar_core-4f975cce50820815)

running 45 tests
test config::tests::default_file_is_the_default_config ... ok
test config::tests::keys_match_the_config_struct ... ok
test config::tests::existing_file_is_left_alone ... ok
test config::tests::set_rechecks_the_whole_file_before_writing ... ok
test config::tests::hand_edited_mistakes_are_reported_with_the_key ... ok
test config::tests::first_load_creates_file_and_workspace ... ok
test config::tests::save_keeps_how_unchanged_values_are_written ... ok
test config::tests::invalid_values_are_refused_in_serbian_and_file_stays ... ok
test config::tests::set_refuses_to_write_a_file_that_would_not_load ... ok
test db::tests::migrations_are_numbered_from_one_without_gaps ... ok
test config::tests::set_keeps_comments ... ok
test config::tests::unknown_keys_and_apps_are_refused ... ok
test db::tests::now_is_unix_milliseconds ... ok
test config::tests::set_keeps_trailing_comment_and_formats_values ... ok
test paths::tests::env_override_wins_over_home ... ok
test config::tests::unknown_settings_in_the_file_are_kept ... ok
test paths::tests::layout ... ok
test config::tests::set_accepts_toml_syntax ... ok
test paths::tests::missing_home_is_an_error ... ok
test paths::tests::relative_override_becomes_absolute ... ok
test paths::tests::existing_home_is_made_private ... ok
test paths::tests::folders_are_created_on_demand ... ok
test config::tests::save_merges_into_the_commented_file ... ok
test config::tests::per_app_settings ... ok
test db::tests::failed_transaction_rolls_back ... ok
test db::tests::migrations_are_idempotent ... ok
test repo::apps::tests::crud ... ok
test db::tests::open_sets_pragmas_and_schema ... ok
test db::tests::newer_database_is_refused ... ok
test repo::audit::tests::records_cannot_be_changed_or_deleted ... ok
test repo::capabilities::tests::crud ... ok
test repo::audit::tests::append_and_read ... ok
test repo::approvals::tests::crud ... ok
test repo::events::tests::crud ... ok
test repo::tasks::tests::ids_are_six_lowercase_alphanumerics ... ok
test repo::tasks::tests::app_command_task_without_agent ... ok
test repo::tasks::tests::id_collision_picks_another_id ... ok
test repo::tasks::tests::crud ... ok
test repo::tasks::tests::resolve_by_prefix ... ok
test repo::tasks::tests::unknown_kind_is_refused_by_the_schema ... ok
test repo::updates::tests::crud ... ok
test repo::tasks::tests::listing_and_filters ... ok
test repo::events::tests::ten_thousand_events_in_one_transaction_under_a_second ... ok
test db::tests::many_connections_open_a_new_database_at_once ... ok
test repo::events::tests::four_threads_write_events_at_once ... ok

test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

     Running unittests src/lib.rs (target/debug/deps/orkestar_craft-7523a06fe2178dec)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_proto-7fc99df5839287dd)

running 4 tests
test tests::defaults ... ok
test tests::terminal_states ... ok
test tests::names_round_trip ... ok
test tests::unknown_name_lists_allowed_values_in_serbian ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_testkit-36f1dcc6c5f0e4f6)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/xtask-019aa4a647edcba6)

running 11 tests
test layers::tests::cycles_terminate ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::architecture_graph_passes ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_craft

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_proto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo xtask layers
Slojevi (docs/ARHITEKTURA.md › Struktura repoa i slojevi)

crate                workspace zavisnosti
ork                  orkestar-core
orkestar-core        orkestar-proto
orkestar-craft       -
orkestar-proto       -
orkestar-testkit     -
xtask                -

OK: 6 crate-ova, nema prekršaja slojeva.

ci: sve provere su prošle
```
