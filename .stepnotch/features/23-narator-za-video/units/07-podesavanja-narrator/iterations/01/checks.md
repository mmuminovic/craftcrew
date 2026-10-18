---
schema_version: 1
iteration: 1
ran_at: '2026-10-18T14:04:27.177Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 236401
---

## cargo xtask ci

_✓ passed · 236401 ms_

```text
_masked_and_removed ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-89f2a3dc54057762)

running 3 tests
test choices_and_reasons_not_to_send ... ok
test only_the_sessions_screen_has_a_prompt ... ok
test sending_standard_then_dangerous_with_its_question ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

     Running tests/recipe_run.rs (target/debug/deps/recipe_run-9f88ca30c856886d)

running 2 tests
test the_judges_decision_and_the_pick ... ok
test a_run_drawn_in_layers_and_live ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

     Running tests/recipes_screen.rs (target/debug/deps/recipes_screen-897c04c594d1abf0)

running 2 tests
test the_editor_shows_errors_and_saves ... ok
test list_choose_preview_and_run ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

     Running tests/safety.rs (target/debug/deps/safety-c2325620191637c7)

running 3 tests
test dangerous_runs_are_in_sight_and_stop_all_asks_first ... ok
test the_audit_screen ... ok
test notifications_only_when_turned_on_and_without_document_content ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

     Running tests/self_update.rs (target/debug/deps/self_update-011596ad9efa2f1b)

running 2 tests
test no_button_without_a_newer_release_and_the_command_without_a_built_app ... ok
test update_to_a_newer_release_and_restart ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.63s

     Running tests/sessions_screen.rs (target/debug/deps/sessions_screen-916bea8090339e1f)

running 6 tests
test two_answers_with_tables_do_not_share_an_id ... ok
test each_session_chooses_its_skills ... ok
test files_on_the_right_retry_a_failed_message_and_approve_at_the_bottom ... ok
test an_agent_per_app_its_lanes_and_a_crews_message ... ok
test a_session_is_a_conversation ... ok
test a_fresh_start_is_shown_and_can_be_asked_for ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s

     Running tests/settings_screen.rs (target/debug/deps/settings_screen-46250787d824ad21)

running 1 test
test every_setting_is_saved_through_the_daemon ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.45s

     Running tests/task_screen.rs (target/debug/deps/task_screen-d077e5c6fb3423d6)

running 2 tests
test the_demo_tasks_the_dangerous_badge_and_markdown ... ok
test the_task_screen_end_to_end ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.62s

     Running tests/transfer_screen.rs (target/debug/deps/transfer_screen-44c85905702a9f87)

running 2 tests
test a_tasks_file_as_the_source ... ok
test choose_transfer_and_see_the_destination ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

     Running tests/updates_screen.rs (target/debug/deps/updates_screen-a5748aef9be033c2)

running 1 test
test updates_need_a_confirmation_and_show_their_progress ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s

     Running tests/window.rs (target/debug/deps/window-5fee1d13c0a5a901)

running 3 tests
test the_menu_switches_screens ... ok
test without_a_daemon_the_window_says_why ... ok
test connected_with_badges_and_running_tasks ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running unittests src/main.rs (target/debug/deps/xtask-5a064d22a2431efc)

running 21 tests
test bundle::tests::finder_layout ... ok
test bundle::tests::options ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test bundle::tests::the_plist_names_the_app_and_its_icon ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test no_api::tests::api_client_packages_are_found_by_name ... ok
test no_api::tests::packages_come_from_metadata ... ok
test layers::tests::ui_egui_reaches_only_proto_and_ipc_of_the_workspace ... ok
test no_api::tests::agents_start_only_through_spawn_agent_process ... ok
test no_api::tests::api_hosts_are_found_in_any_code_file ... ok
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

$ cargo xtask layers
Layers (docs/ARCHITECTURE.md › Repo structure and layers)

crate                workspace dependencies
craftcrew            craftcrew-core, craftcrew-craft (dev), craftcrew-daemon, craftcrew-ipc, craftcrew-mcp, craftcrew-proto, craftcrew-recipes, craftcrew-testkit (dev)
craftcrew-agents     craftcrew-proto, craftcrew-testkit (dev)
craftcrew-app        craftcrew-core, craftcrew-ipc, craftcrew-proto, craftcrew-ui-egui
craftcrew-core       craftcrew-craft, craftcrew-mcp, craftcrew-proto
craftcrew-craft      craftcrew-proto, craftcrew-testkit (dev)
craftcrew-daemon     craftcrew-agents, craftcrew-core, craftcrew-craft, craftcrew-ipc, craftcrew-mcp, craftcrew-proto, craftcrew-recipes, craftcrew-testkit (dev), craftcrew-tts
craftcrew-ipc        craftcrew-proto
craftcrew-mcp        -
craftcrew-proto      -
craftcrew-recipes    craftcrew-proto
craftcrew-testkit    craftcrew-proto
craftcrew-tts        craftcrew-proto, craftcrew-testkit (dev)
craftcrew-ui-egui    craftcrew-ipc, craftcrew-proto
xtask                craftcrew-agents, craftcrew-proto, craftcrew-recipes

OK: 14 crates, no layer violations.
$ cargo xtask no-api
Subscription only (docs/ARCHITECTURE.md › Hard rules, rule 2)

OK: 510 packages and 258 code files, no API dependencies.

ci: all checks passed
```
