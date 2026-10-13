---
schema_version: 1
iteration: 1
ran_at: '2026-10-13T07:21:01.237Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 116276
---

## cargo xtask ci

_✓ passed · 116276 ms_

```text
by_id_and_label ... ok
test state::tests::pushed_tasks_are_upserted ... ok
test audit_screen::tests::records_read_well ... ok
test state::tests::connection_and_notice ... ok
test history_view::tests::numbers_read_well ... ok
test updates_screen::tests::ago_reads_well ... ok
test task_detail::tests::the_stream_is_cut_where_the_app_changes ... ok
test state::tests::badges_follow_doctor ... ok
test notify::tests::what_is_told ... ok
test task_detail::tests::the_folder_and_texts ... ok
test control::tests::clicks_become_egui_input ... ok
test control::tests::screenshot_is_a_png ... ok
test control::tests::state_and_set_screen ... ok
test thumbs::tests::a_png_comes_back_smaller ... ok
test thumbs::tests::a_missing_file_fails_once ... ok
test demo::tests::the_demo_is_the_sketch ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/apps_screen.rs (target/debug/deps/apps_screen-558ab61ee80e06a3)

running 2 tests
test the_demo_shows_every_app_like_the_sketch ... ok
test actions_go_to_the_daemon_and_pushes_come_back ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s

     Running tests/history.rs (target/debug/deps/history-7214cb3d517db915)

running 1 test
test the_history_its_numbers_filters_and_pages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.28s

     Running tests/link.rs (target/debug/deps/link-3d04fcf83c2b8ebb)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-d7953bc32ce28448)

running 3 tests
test both_agents_when_the_apps_cli_is_there ... ok
test choices_and_reasons_not_to_send ... ok
test sending_standard_then_dangerous_with_its_question ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/recipes_screen.rs (target/debug/deps/recipes_screen-932f4cf85d92fd3f)

running 2 tests
test the_editor_shows_errors_and_saves ... ok
test list_choose_preview_and_run ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

     Running tests/safety.rs (target/debug/deps/safety-d387be11afbdfc9a)

running 3 tests
test dangerous_runs_are_in_sight_and_stop_all_asks_first ... ok
test the_audit_screen ... ok
test notifications_only_when_turned_on_and_without_document_content ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s

     Running tests/settings_screen.rs (target/debug/deps/settings_screen-dfd7994c59cea8b1)

running 1 test
test every_setting_is_saved_through_the_daemon ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s

     Running tests/task_screen.rs (target/debug/deps/task_screen-909660eb6a67b64d)

running 2 tests
test the_demo_tasks_the_dangerous_badge_and_markdown ... ok
test the_task_screen_end_to_end ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s

     Running tests/transfer_screen.rs (target/debug/deps/transfer_screen-ac2270ca7301c41c)

running 2 tests
test a_tasks_file_as_the_source ... ok
test choose_transfer_and_see_the_destination ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s

     Running tests/updates_screen.rs (target/debug/deps/updates_screen-5e691364b76cda9f)

running 1 test
test updates_need_a_confirmation_and_show_their_progress ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s

     Running tests/window.rs (target/debug/deps/window-4a7215eed1418a22)

running 3 tests
test the_menu_switches_screens ... ok
test without_a_daemon_the_window_says_why ... ok
test connected_with_badges_and_running_tasks ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

     Running unittests src/main.rs (target/debug/deps/xtask-82bc5422b61fcf24)

running 17 tests
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::architecture_graph_passes ... ok
test no_api::tests::agents_start_only_through_spawn_agent_process ... ok
test no_api::tests::api_client_packages_are_found_by_name ... ok
test no_api::tests::api_hosts_are_found_in_any_code_file ... ok
test layers::tests::metadata_parsing ... ok
test no_api::tests::packages_come_from_metadata ... ok
test layers::tests::ui_egui_reaches_only_proto_and_ipc_of_the_workspace ... ok
test no_api::tests::the_walk_skips_build_output_and_non_code ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_agents

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_craft

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_daemon

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_ipc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_mcp

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_proto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_recipes

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_ui_egui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo xtask layers
Slojevi (docs/ARHITEKTURA.md › Struktura repoa i slojevi)

crate                workspace zavisnosti
ork                  orkestar-core, orkestar-craft (dev), orkestar-daemon, orkestar-ipc, orkestar-mcp, orkestar-proto, orkestar-recipes, orkestar-testkit (dev)
orkestar             orkestar-core, orkestar-ipc, orkestar-proto, orkestar-ui-egui
orkestar-agents      orkestar-proto, orkestar-testkit (dev)
orkestar-core        orkestar-craft, orkestar-mcp, orkestar-proto
orkestar-craft       orkestar-proto, orkestar-testkit (dev)
orkestar-daemon      orkestar-agents, orkestar-core, orkestar-craft, orkestar-ipc, orkestar-mcp, orkestar-proto, orkestar-recipes, orkestar-testkit (dev)
orkestar-ipc         orkestar-proto
orkestar-mcp         -
orkestar-proto       -
orkestar-recipes     orkestar-proto
orkestar-testkit     orkestar-proto
orkestar-ui-egui     orkestar-ipc, orkestar-proto
xtask                orkestar-agents, orkestar-proto, orkestar-recipes

OK: 13 crate-ova, nema prekršaja slojeva.
$ cargo xtask no-api
Samo pretplata (docs/ARHITEKTURA.md › Tvrda pravila, pravilo 2)

OK: 486 paketa i 208 fajlova koda, nema API zavisnosti.

ci: sve provere su prošle
```
