---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T11:37:42.283Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 2286
---

## cargo xtask ci

_✓ passed · 2286 ms_

```text
rbian ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s

     Running tests/config.rs (target/debug/deps/config-6f5c7a2b29d47208)

running 5 tests
test without_overrides_home_folders_are_used ... ok
test unset_optional_setting ... ok
test invalid_value_is_refused_in_serbian ... ok
test first_call_creates_commented_config_and_workspace ... ok
test set_dangerous_then_get_keeps_comments ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running unittests src/lib.rs (target/debug/deps/orkestar_core-0d4cb6ab56b2ea30)

running 45 tests
test config::tests::default_file_is_the_default_config ... ok
test config::tests::keys_match_the_config_struct ... ok
test config::tests::set_rechecks_the_whole_file_before_writing ... ok
test config::tests::first_load_creates_file_and_workspace ... ok
test config::tests::existing_file_is_left_alone ... ok
test config::tests::set_keeps_comments ... ok
test config::tests::save_keeps_how_unchanged_values_are_written ... ok
test config::tests::hand_edited_mistakes_are_reported_with_the_key ... ok
test config::tests::set_refuses_to_write_a_file_that_would_not_load ... ok
test config::tests::invalid_values_are_refused_in_serbian_and_file_stays ... ok
test db::tests::migrations_are_numbered_from_one_without_gaps ... ok
test config::tests::unknown_keys_and_apps_are_refused ... ok
test config::tests::set_accepts_toml_syntax ... ok
test db::tests::now_is_unix_milliseconds ... ok
test paths::tests::env_override_wins_over_home ... ok
test config::tests::unknown_settings_in_the_file_are_kept ... ok
test paths::tests::layout ... ok
test paths::tests::existing_home_is_made_private ... ok
test paths::tests::missing_home_is_an_error ... ok
test config::tests::set_keeps_trailing_comment_and_formats_values ... ok
test paths::tests::relative_override_becomes_absolute ... ok
test paths::tests::folders_are_created_on_demand ... ok
test config::tests::save_merges_into_the_commented_file ... ok
test config::tests::per_app_settings ... ok
test db::tests::open_sets_pragmas_and_schema ... ok
test db::tests::newer_database_is_refused ... ok
test db::tests::failed_transaction_rolls_back ... ok
test repo::audit::tests::records_cannot_be_changed_or_deleted ... ok
test db::tests::migrations_are_idempotent ... ok
test repo::capabilities::tests::crud ... ok
test repo::apps::tests::crud ... ok
test repo::approvals::tests::crud ... ok
test repo::events::tests::crud ... ok
test repo::audit::tests::append_and_read ... ok
test repo::tasks::tests::ids_are_six_lowercase_alphanumerics ... ok
test repo::tasks::tests::app_command_task_without_agent ... ok
test repo::tasks::tests::id_collision_picks_another_id ... ok
test repo::tasks::tests::crud ... ok
test repo::tasks::tests::unknown_kind_is_refused_by_the_schema ... ok
test repo::tasks::tests::resolve_by_prefix ... ok
test repo::updates::tests::crud ... ok
test repo::tasks::tests::listing_and_filters ... ok
test db::tests::many_connections_open_a_new_database_at_once ... ok
test repo::events::tests::ten_thousand_events_in_one_transaction_under_a_second ... ok
test repo::events::tests::four_threads_write_events_at_once ... ok

test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

     Running unittests src/lib.rs (target/debug/deps/orkestar_craft-7523a06fe2178dec)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_proto-bb62d2b6ef383185)

running 5 tests
test tests::defaults ... ok
test tests::display_names_match_ids ... ok
test tests::unknown_name_lists_allowed_values_in_serbian ... ok
test tests::names_round_trip ... ok
test tests::terminal_states ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_testkit-1d5f8b6eceb0436f)

running 16 tests
test bundle::tests::quoting ... ok
test bundle::tests::plist_has_the_real_keys ... ok
test fake_craft::tests::bare_version_prints ... ok
test fake_craft::tests::mcp_connect_port_means_loopback ... ok
test fake_craft::tests::mistakes_are_reported_in_serbian ... ok
test fake_craft::tests::parses_serve_flags ... ok
test fake_craft::tests::profiles_follow_the_docs ... ok
test fake_craft::tests::port_and_token_file_from_env ... ok
test fake_craft::tests::tokens ... ok
test fake_craft::mcp::tests::handshake_and_listing ... ok
test png::tests::known_checksums ... ok
test png::tests::base64_matches_rfc4648 ... ok
test png::tests::png_structure ... ok
test fake_craft::mcp::tests::errors ... ok
test fake_craft::tests::every_app_has_a_fixture_with_open_and_export ... ok
test png::tests::large_images_use_several_stored_blocks ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/bin/fake-craft.rs (target/debug/deps/fake_craft-dd7b2b20e0fe403e)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/fake_craft.rs (target/debug/deps/fake_craft-e0bdf1f5f41676df)

running 18 tests
test app_quit_ends_the_process ... ok
test every_request_is_logged ... ok
test a_token_file_turns_auth_on_for_any_app ... ok
test a_line_that_is_not_a_request_closes_the_connection ... ok
test inspect_commands_and_execute ... ok
test mcp_authenticates_with_the_token_file ... ok
test fake_app_bundle ... ok
test photocraft_answers_bad_json_and_stays_open ... ok
test mcp_forwards_tools_to_the_app ... ok
test at_most_sixteen_connections ... ok
test opening_saving_and_exporting_move_the_document_and_write_files ... ok
test screenshots_are_small_pngs ... ok
test photocraft_requires_auth_on_every_connection ... ok
test photocraft_connection_limit_message ... ok
test an_overlong_line_closes_the_connection ... ok
test every_app_answers_with_its_fixture ... ok
test a_taken_port_leaves_the_app_running_without_a_channel ... ok
test idle_connections_are_closed ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.89s

     Running unittests src/main.rs (target/debug/deps/xtask-e6828e2bdf774651)

running 11 tests
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok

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
orkestar-testkit     orkestar-proto
xtask                -

OK: 6 crate-ova, nema prekršaja slojeva.

ci: sve provere su prošle
```
