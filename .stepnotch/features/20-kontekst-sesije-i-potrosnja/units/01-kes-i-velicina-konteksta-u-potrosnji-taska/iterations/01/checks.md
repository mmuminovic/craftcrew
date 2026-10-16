---
schema_version: 1
iteration: 1
ran_at: '2026-10-16T20:45:15.169Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 906496
---

## cargo xtask ci

_✓ passed · 906496 ms_

```text
... ok
test state::tests::pushed_tasks_are_upserted ... ok
test audit_screen::tests::records_read_well ... ok
test state::tests::connection_and_notice ... ok
test tasks_screen::tests::token_counts_at_a_glance ... ok
test state::tests::badges_follow_doctor ... ok
test task_detail::tests::the_stream_is_cut_where_the_app_changes ... ok
test updates_screen::tests::ago_reads_well ... ok
test tasks_screen::tests::the_context_and_the_cache ... ok
test tasks_screen::tests::what_a_task_took ... ok
test notify::tests::what_is_told ... ok
test control::tests::clicks_become_egui_input ... ok
test control::tests::screenshot_is_a_png ... ok
test task_detail::tests::the_folder_and_texts ... ok
test control::tests::state_and_set_screen ... ok
test thumbs::tests::a_png_comes_back_smaller ... ok
test thumbs::tests::a_missing_file_fails_once ... ok
test demo::tests::the_demo_is_the_sketch ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/apps_screen.rs (target/debug/deps/apps_screen-8a10c876943352ee)

running 2 tests
test the_demo_shows_every_app_like_the_sketch ... ok
test actions_go_to_the_daemon_and_pushes_come_back ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s

     Running tests/folders.rs (target/debug/deps/folders-343b6beefd2da813)

running 1 test
test folders_chosen_shown_sent_and_cleared ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s

     Running tests/history.rs (target/debug/deps/history-e839fd54cb31f2bd)

running 1 test
test the_history_its_numbers_filters_and_pages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.23s

     Running tests/link.rs (target/debug/deps/link-aa3b68f88aa0368a)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-2b758409251ca179)

running 3 tests
test choices_and_reasons_not_to_send ... ok
test only_the_sessions_screen_has_a_prompt ... ok
test sending_standard_then_dangerous_with_its_question ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

     Running tests/recipe_run.rs (target/debug/deps/recipe_run-b9c0869eda9293b9)

running 2 tests
test the_judges_decision_and_the_pick ... ok
test a_run_drawn_in_layers_and_live ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

     Running tests/recipes_screen.rs (target/debug/deps/recipes_screen-527afc8a96975599)

running 2 tests
test the_editor_shows_errors_and_saves ... ok
test list_choose_preview_and_run ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

     Running tests/safety.rs (target/debug/deps/safety-a99179488d78c566)

running 3 tests
test dangerous_runs_are_in_sight_and_stop_all_asks_first ... ok
test the_audit_screen ... ok
test notifications_only_when_turned_on_and_without_document_content ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

     Running tests/sessions_screen.rs (target/debug/deps/sessions_screen-0eb70eb403adee17)

running 4 tests
test two_answers_with_tables_do_not_share_an_id ... ok
test each_session_chooses_its_skills ... ok
test files_on_the_right_retry_a_failed_message_and_approve_at_the_bottom ... ok
test a_session_is_a_conversation ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

     Running tests/settings_screen.rs (target/debug/deps/settings_screen-c983cf8a654fe730)

running 1 test
test every_setting_is_saved_through_the_daemon ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s

     Running tests/task_screen.rs (target/debug/deps/task_screen-73c179954036aa68)

running 2 tests
test the_demo_tasks_the_dangerous_badge_and_markdown ... ok
test the_task_screen_end_to_end ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s

     Running tests/transfer_screen.rs (target/debug/deps/transfer_screen-491036bc291588a3)

running 2 tests
test a_tasks_file_as_the_source ... ok
test choose_transfer_and_see_the_destination ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s

     Running tests/updates_screen.rs (target/debug/deps/updates_screen-70deafb6d01779e3)

running 1 test
test updates_need_a_confirmation_and_show_their_progress ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s

     Running tests/window.rs (target/debug/deps/window-f9c8fee453d40b9f)

running 3 tests
test the_menu_switches_screens ... ok
test without_a_daemon_the_window_says_why ... ok
test connected_with_badges_and_running_tasks ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running unittests src/main.rs (target/debug/deps/xtask-458907d1d39b230f)

running 20 tests
test bundle::tests::the_plist_names_the_app_and_its_icon ... ok
test bundle::tests::finder_layout ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test bundle::tests::options ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test no_api::tests::api_client_packages_are_found_by_name ... ok
test no_api::tests::api_hosts_are_found_in_any_code_file ... ok
test no_api::tests::agents_start_only_through_spawn_agent_process ... ok
test no_api::tests::packages_come_from_metadata ... ok
test layers::tests::ui_egui_reaches_only_proto_and_ipc_of_the_workspace ... ok
test no_api::tests::the_walk_skips_build_output_and_non_code ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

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

   Doc-tests craftcrew_ui_egui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
