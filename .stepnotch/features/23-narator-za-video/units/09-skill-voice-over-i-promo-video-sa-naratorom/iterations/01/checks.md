---
schema_version: 1
iteration: 1
ran_at: '2026-10-18T14:37:42.661Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 815799
---

## cargo xtask ci

_✓ passed · 815799 ms_

```text
n_shown_sent_and_cleared ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s

     Running tests/history.rs (target/debug/deps/history-1c37254ee316faad)

running 1 test
test the_history_its_numbers_filters_and_pages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.30s

     Running tests/link.rs (target/debug/deps/link-b43725a8d14edecd)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

     Running tests/narrator_prompt.rs (target/debug/deps/narrator_prompt-dcf523f776bdfba6)

running 2 tests
test an_open_session_shows_and_changes_its_narrator ... ok
test a_new_session_sends_its_narrator_with_the_first_message ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s

     Running tests/narrator_settings.rs (target/debug/deps/narrator_settings-b0c6f27d51afc904)

[stepnotch] check timed out after 600000ms — killed.

running 3 tests
test the_demo_shows_both_providers ... ok
test the_section_draws_and_a_language_filters_the_voices ... ok
test the_elevenlabs_key_is_checked_masked_and_removed ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.58s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-89f2a3dc54057762)

running 3 tests
test choices_and_reasons_not_to_send ... ok
test only_the_sessions_screen_has_a_prompt ... ok
test sending_standard_then_dangerous_with_its_question ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s

     Running tests/recipe_run.rs (target/debug/deps/recipe_run-9f88ca30c856886d)

running 2 tests
test the_judges_decision_and_the_pick ... ok
test a_run_drawn_in_layers_and_live ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

     Running tests/recipes_screen.rs (target/debug/deps/recipes_screen-897c04c594d1abf0)

running 2 tests
test the_editor_shows_errors_and_saves ... ok
test list_choose_preview_and_run ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

     Running tests/safety.rs (target/debug/deps/safety-c2325620191637c7)

running 3 tests
test dangerous_runs_are_in_sight_and_stop_all_asks_first ... ok
test the_audit_screen ... ok
test notifications_only_when_turned_on_and_without_document_content ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

     Running tests/self_update.rs (target/debug/deps/self_update-011596ad9efa2f1b)

running 2 tests
test no_button_without_a_newer_release_and_the_command_without_a_built_app ... ok
test update_to_a_newer_release_and_restart ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.64s

     Running tests/sessions_screen.rs (target/debug/deps/sessions_screen-916bea8090339e1f)

running 6 tests
test two_answers_with_tables_do_not_share_an_id ... ok
test each_session_chooses_its_skills ... ok
test files_on_the_right_retry_a_failed_message_and_approve_at_the_bottom ... ok
test a_session_is_a_conversation ... ok
test an_agent_per_app_its_lanes_and_a_crews_message ... ok
test a_fresh_start_is_shown_and_can_be_asked_for ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s

     Running tests/settings_screen.rs (target/debug/deps/settings_screen-46250787d824ad21)

running 1 test
test every_setting_is_saved_through_the_daemon ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s

     Running tests/task_screen.rs (target/debug/deps/task_screen-d077e5c6fb3423d6)

running 2 tests
test the_demo_tasks_the_dangerous_badge_and_markdown ... ok
test the_task_screen_end_to_end ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.79s

     Running tests/transfer_screen.rs (target/debug/deps/transfer_screen-44c85905702a9f87)

running 2 tests
test a_tasks_file_as_the_source ... ok
test choose_transfer_and_see_the_destination ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.39s

     Running tests/updates_screen.rs (target/debug/deps/updates_screen-a5748aef9be033c2)

running 1 test
test updates_need_a_confirmation_and_show_their_progress ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s

     Running tests/window.rs (target/debug/deps/window-5fee1d13c0a5a901)

running 3 tests
test the_menu_switches_screens ... ok
test without_a_daemon_the_window_says_why ... ok
test connected_with_badges_and_running_tasks ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

     Running unittests src/main.rs (target/debug/deps/xtask-5a064d22a2431efc)

running 21 tests
test bundle::tests::finder_layout ... ok
test bundle::tests::the_plist_names_the_app_and_its_icon ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::cycles_terminate ... ok
test bundle::tests::options ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test no_api::tests::agents_start_only_through_spawn_agent_process ... ok
test no_api::tests::api_client_packages_are_found_by_name ... ok
test no_api::tests::api_hosts_are_found_in_any_code_file ... ok
test no_api::tests::packages_come_from_metadata ... ok
test layers::tests::ui_egui_reaches_only_proto_and_ipc_of_the_workspace ... ok
test bundle::tests::mounted_craftcrew_disks_are_found ... ok
test no_api::tests::the_walk_skips_build_output_and_non_code ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_agents

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_craft

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_daemon

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_ipc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_mcp

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_proto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_recipes

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_tts

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_ui_egui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
