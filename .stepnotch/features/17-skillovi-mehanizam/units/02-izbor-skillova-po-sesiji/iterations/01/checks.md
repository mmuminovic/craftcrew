---
schema_version: 1
iteration: 1
ran_at: '2026-10-16T15:46:57.839Z'
all_passed: true
checks:
  - command: bash .stepnotch/ci-linux.sh lint
    passed: true
    exit_code: 0
    duration_ms: 8674
  - command: bash .stepnotch/ci-linux.sh test
    passed: true
    exit_code: 0
    duration_ms: 112652
---

## bash .stepnotch/ci-linux.sh lint

_✓ passed · 8674 ms_

```text
Checking craftcrew-proto v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/proto)
    Checking craftcrew-testkit v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/testkit)
    Checking craftcrew-ipc v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/ipc)
    Checking craftcrew-agents v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/agents)
    Checking craftcrew-craft v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/craft)
    Checking craftcrew-recipes v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/recipes)
    Checking craftcrew-ui-egui v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/ui-egui)
    Checking xtask v0.1.0 (/home/mmuminovic/projects/craftcrew/xtask)
    Checking craftcrew-core v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/core)
    Checking craftcrew-daemon v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/daemon)
    Checking craftcrew v0.1.0 (/home/mmuminovic/projects/craftcrew/apps/craftcrew)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.65s
   Compiling craftcrew-proto v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/proto)
   Compiling craftcrew-agents v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/agents)
   Compiling craftcrew-recipes v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/recipes)
   Compiling xtask v0.1.0 (/home/mmuminovic/projects/craftcrew/xtask)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.73s
     Running `target/debug/xtask layers`
Layers (docs/ARCHITECTURE.md › Repo structure and layers)

crate                workspace dependencies
craftcrew            craftcrew-core, craftcrew-craft (dev), craftcrew-daemon, craftcrew-ipc, craftcrew-mcp, craftcrew-proto, craftcrew-recipes, craftcrew-testkit (dev)
craftcrew-agents     craftcrew-proto, craftcrew-testkit (dev)
craftcrew-app        craftcrew-core, craftcrew-ipc, craftcrew-proto, craftcrew-ui-egui
craftcrew-core       craftcrew-craft, craftcrew-mcp, craftcrew-proto
craftcrew-craft      craftcrew-proto, craftcrew-testkit (dev)
craftcrew-daemon     craftcrew-agents, craftcrew-core, craftcrew-craft, craftcrew-ipc, craftcrew-mcp, craftcrew-proto, craftcrew-recipes, craftcrew-testkit (dev)
craftcrew-ipc        craftcrew-proto
craftcrew-mcp        -
craftcrew-proto      -
craftcrew-recipes    craftcrew-proto
craftcrew-testkit    craftcrew-proto
craftcrew-ui-egui    craftcrew-ipc, craftcrew-proto
xtask                craftcrew-agents, craftcrew-proto, craftcrew-recipes

OK: 13 crates, no layer violations.
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
     Running `target/debug/xtask no-api`
Subscription only (docs/ARCHITECTURE.md › Hard rules, rule 2)

OK: 486 packages and 228 code files, no API dependencies.
```

## bash .stepnotch/ci-linux.sh test

_✓ passed · 112652 ms_

```text
0 ignored; 0 measured; 0 filtered out; finished in 0.77s

     Running unittests src/lib.rs (target/debug/deps/craftcrew_ui_egui-66a5c168b35cc288)

running 18 tests
test audit_screen::tests::utc_dates ... ok
test settings_screen::tests::remaining_reads_well ... ok
test state::tests::screens_parse_by_id_and_label ... ok
test history_view::tests::numbers_read_well ... ok
test updates_screen::tests::ago_reads_well ... ok
test task_detail::tests::the_stream_is_cut_where_the_app_changes ... ok
test state::tests::pushed_tasks_are_upserted ... ok
test audit_screen::tests::records_read_well ... ok
test task_detail::tests::the_folder_and_texts ... ok
test state::tests::badges_follow_doctor ... ok
test state::tests::connection_and_notice ... ok
test notify::tests::what_is_told ... ok
test control::tests::screenshot_is_a_png ... ok
test control::tests::clicks_become_egui_input ... ok
test control::tests::state_and_set_screen ... ok
test thumbs::tests::a_png_comes_back_smaller ... ok
test thumbs::tests::a_missing_file_fails_once ... ok
test demo::tests::the_demo_is_the_sketch ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/apps_screen.rs (target/debug/deps/apps_screen-72d5d851eed41c29)

running 2 tests
test the_demo_shows_every_app_like_the_sketch ... ok
test actions_go_to_the_daemon_and_pushes_come_back ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s

     Running tests/folders.rs (target/debug/deps/folders-edcc97af7bcfbe6a)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s

     Running tests/history.rs (target/debug/deps/history-70cd61ae3b6487ab)

running 1 test
test the_history_its_numbers_filters_and_pages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.24s

     Running tests/link.rs (target/debug/deps/link-4ec1c32a3139220f)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-7e0bc921b02652bf)

running 1 test
test only_the_sessions_screen_has_a_prompt ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.26s

     Running tests/recipe_run.rs (target/debug/deps/recipe_run-6f15599b0b97c356)

running 2 tests
test the_judges_decision_and_the_pick ... ok
test a_run_drawn_in_layers_and_live ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s

     Running tests/recipes_screen.rs (target/debug/deps/recipes_screen-331bc1067b6bc998)

running 2 tests
test the_editor_shows_errors_and_saves ... ok
test list_choose_preview_and_run ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

     Running tests/safety.rs (target/debug/deps/safety-a47d81cfa6aa02b6)

running 3 tests
test dangerous_runs_are_in_sight_and_stop_all_asks_first ... ok
test the_audit_screen ... ok
test notifications_only_when_turned_on_and_without_document_content ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/sessions_screen.rs (target/debug/deps/sessions_screen-dd168ed341b647a9)

running 4 tests
test two_answers_with_tables_do_not_share_an_id ... ok
test each_session_chooses_its_skills ... ok
test files_on_the_right_retry_a_failed_message_and_approve_at_the_bottom ... ok
test a_session_is_a_conversation ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

     Running tests/settings_screen.rs (target/debug/deps/settings_screen-29ed1bdc8a35ae3c)

running 1 test
test every_setting_is_saved_through_the_daemon ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s

     Running tests/task_screen.rs (target/debug/deps/task_screen-d07dcb38a61846ed)

running 2 tests
test the_demo_tasks_the_dangerous_badge_and_markdown ... ok
test the_task_screen_end_to_end ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s

     Running tests/transfer_screen.rs (target/debug/deps/transfer_screen-a0dfb5e5c19aae70)

running 2 tests
test a_tasks_file_as_the_source ... ok
test choose_transfer_and_see_the_destination ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s

     Running tests/updates_screen.rs (target/debug/deps/updates_screen-83bc70ea6e20e2de)

running 1 test
test updates_need_a_confirmation_and_show_their_progress ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s

     Running tests/window.rs (target/debug/deps/window-fa345e2ae7ef2bd2)

running 3 tests
test the_menu_switches_screens ... ok
test without_a_daemon_the_window_says_why ... ok
test connected_with_badges_and_running_tasks ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running unittests src/main.rs (target/debug/deps/xtask-daa5a41aa6ad7980)

running 19 tests
test bundle::tests::the_plist_names_the_app_and_its_icon ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test no_api::tests::api_hosts_are_found_in_any_code_file ... ok
test bundle::tests::options ... ok
test no_api::tests::api_client_packages_are_found_by_name ... ok
test no_api::tests::agents_start_only_through_spawn_agent_process ... ok
test no_api::tests::packages_come_from_metadata ... ok
test no_api::tests::the_walk_skips_build_output_and_non_code ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::ui_egui_reaches_only_proto_and_ipc_of_the_workspace ... ok

test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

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
