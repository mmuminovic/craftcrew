---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T18:46:36.448Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 83040
---

## cargo xtask ci

_✓ passed · 83040 ms_

```text
ds_the_real_output_has ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/fake_agent.rs (target/debug/deps/fake_agent-00cd84790eb64753)

running 6 tests
test a_missing_fixture_is_an_error ... ok
test mcp_calls_without_a_server_fail ... ok
test replays_as_codex_and_by_default_the_success_fixture ... ok
test claude_calls_the_mcp_server_from_its_mcp_config ... ok
test codex_calls_the_mcp_server_from_its_config_overrides ... ok
test replays_a_fixture_as_claude_and_records_what_it_got ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s

     Running tests/fake_craft.rs (target/debug/deps/fake_craft-a2824af383c94def)

running 18 tests
test a_token_file_turns_auth_on_for_any_app ... ok
test every_request_is_logged ... ok
test fake_app_bundle ... ok
test a_line_that_is_not_a_request_closes_the_connection ... ok
test inspect_commands_and_execute ... ok
test photocraft_answers_bad_json_and_stays_open ... ok
test mcp_authenticates_with_the_token_file ... ok
test mcp_forwards_tools_to_the_app ... ok
test at_most_sixteen_connections ... ok
test opening_saving_and_exporting_move_the_document_and_write_files ... ok
test photocraft_requires_auth_on_every_connection ... ok
test screenshots_are_small_pngs ... ok
test photocraft_connection_limit_message ... ok
test app_quit_ends_the_process ... ok
test every_app_answers_with_its_fixture ... ok
test an_overlong_line_closes_the_connection ... ok
test a_taken_port_leaves_the_app_running_without_a_channel ... ok
test idle_connections_are_closed ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.94s

     Running unittests src/lib.rs (target/debug/deps/orkestar_ui_egui-90b1c830e4e93eb0)

running 13 tests
test state::tests::screens_parse_by_id_and_label ... ok
test state::tests::pushed_tasks_are_upserted ... ok
test state::tests::connection_and_notice ... ok
test task_detail::tests::the_stream_is_cut_where_the_app_changes ... ok
test state::tests::badges_follow_doctor ... ok
test updates_screen::tests::ago_reads_well ... ok
test control::tests::clicks_become_egui_input ... ok
test control::tests::screenshot_is_a_png ... ok
test task_detail::tests::the_folder_and_texts ... ok
test control::tests::state_and_set_screen ... ok
test thumbs::tests::a_png_comes_back_smaller ... ok
test thumbs::tests::a_missing_file_fails_once ... ok
test demo::tests::the_demo_is_the_sketch ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/apps_screen.rs (target/debug/deps/apps_screen-36fd57d11e95fb37)

running 2 tests
test the_demo_shows_every_app_like_the_sketch ... ok
test actions_go_to_the_daemon_and_pushes_come_back ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.39s

     Running tests/link.rs (target/debug/deps/link-cfc1bc391a2175b2)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-70502d07eae16c35)

running 2 tests
test choices_and_reasons_not_to_send ... ok
test sending_standard_then_dangerous_with_its_question ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s

     Running tests/task_screen.rs (target/debug/deps/task_screen-9b50b0ea6788335c)

running 2 tests
test the_demo_tasks_the_dangerous_badge_and_markdown ... ok
test the_task_screen_end_to_end ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s

     Running tests/updates_screen.rs (target/debug/deps/updates_screen-1121dc0355545a98)

running 1 test
test updates_need_a_confirmation_and_show_their_progress ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s

     Running tests/window.rs (target/debug/deps/window-dd97d633b0dea45a)

running 3 tests
test the_menu_switches_screens ... ok
test without_a_daemon_the_window_says_why ... ok
test connected_with_badges_and_running_tasks ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

     Running unittests src/main.rs (target/debug/deps/xtask-0cf76109496ada78)

running 17 tests
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::ui_egui_reaches_only_proto_and_ipc_of_the_workspace ... ok
test no_api::tests::api_client_packages_are_found_by_name ... ok
test no_api::tests::agents_start_only_through_spawn_agent_process ... ok
test no_api::tests::api_hosts_are_found_in_any_code_file ... ok
test no_api::tests::packages_come_from_metadata ... ok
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

   Doc-tests orkestar_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_ui_egui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo xtask layers
Slojevi (docs/ARHITEKTURA.md › Struktura repoa i slojevi)

crate                workspace zavisnosti
ork                  orkestar-core, orkestar-craft (dev), orkestar-daemon, orkestar-ipc, orkestar-mcp, orkestar-proto, orkestar-testkit (dev)
orkestar             orkestar-core, orkestar-ipc, orkestar-proto, orkestar-ui-egui
orkestar-agents      orkestar-proto, orkestar-testkit (dev)
orkestar-core        orkestar-craft, orkestar-mcp, orkestar-proto
orkestar-craft       orkestar-proto, orkestar-testkit (dev)
orkestar-daemon      orkestar-agents, orkestar-core, orkestar-craft, orkestar-ipc, orkestar-mcp, orkestar-proto, orkestar-testkit (dev)
orkestar-ipc         orkestar-proto
orkestar-mcp         -
orkestar-proto       -
orkestar-testkit     orkestar-proto
orkestar-ui-egui     orkestar-ipc, orkestar-proto
xtask                orkestar-agents, orkestar-proto

OK: 12 crate-ova, nema prekršaja slojeva.
$ cargo xtask no-api
Samo pretplata (docs/ARHITEKTURA.md › Tvrda pravila, pravilo 2)

OK: 475 paketa i 169 fajlova koda, nema API zavisnosti.

ci: sve provere su prošle
```
