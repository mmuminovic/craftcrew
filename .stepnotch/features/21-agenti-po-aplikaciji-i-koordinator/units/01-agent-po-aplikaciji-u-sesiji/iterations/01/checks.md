---
schema_version: 1
iteration: 1
ran_at: '2026-10-16T21:51:02.160Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 766459
---

## cargo xtask ci

_✓ passed · 766459 ms_

```text
s ... ok
test the_marketing_recipes_follow_their_skills ... ok
test apps_not_installed_are_warnings_and_their_steps_are_skipped ... ok
test a_missing_step_and_a_circle_are_errors ... ok
test templates_are_checked ... ok
test the_schema_for_editors_is_current ... ok
test the_built_in_recipes_are_valid ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/lib.rs (target/debug/deps/craftcrew_testkit-221d085b6001b6fd)

running 29 tests
test fake_agent_run::tests::what_starts_a_task ... ok
test bundle::tests::escaping ... ok
test fake_agent::tests::states_in_a_file ... ok
test bundle::tests::plist_has_the_real_keys ... ok
test fake_agent_run::tests::streams_carry_the_results ... ok
test fake_agent::tests::codex_states ... ok
test fake_agent::tests::claude_states ... ok
test fake_agent_run::tests::calls_list ... ok
test fake_craft::tests::bare_version_prints ... ok
test fake_craft::tests::mcp_connect_port_means_loopback ... ok
test fake_craft::tests::mistakes_are_reported ... ok
test fake_agent_run::tests::codex_mcp_servers_from_config_overrides ... ok
test fake_craft::mcp::tests::handshake_and_listing ... ok
test fake_craft::tests::parses_serve_flags ... ok
test fake_craft::mcp::tests::errors ... ok
test fake_craft::tests::port_and_token_file_from_env ... ok
test fake_craft::tests::profiles_follow_the_docs ... ok
test png::tests::base64_matches_rfc4648 ... ok
test png::tests::known_checksums ... ok
test fake_craft::tests::tokens ... ok
test png::tests::png_structure ... ok
test fake_agent_run::tests::claude_mcp_config_inline_and_from_a_file ... ok
test releases::tests::fixtures_are_real_releases ... ok
test fake_craft::tests::every_app_has_a_fixture_with_open_and_export ... ok
test fake_craft::tests::app_and_version_from_the_bundle ... ok
test releases::tests::written_as_file_urls ... ok
test png::tests::large_images_use_several_stored_blocks ... ok
test bundle::tests::fake_launchctl_only_records ... ok
test releases::tests::a_fake_release_to_install ... ok

test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running unittests src/bin/fake-agent.rs (target/debug/deps/fake_agent-088b59663464c48c)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/bin/fake-craft.rs (target/debug/deps/fake_craft-31bdc4c8689803d4)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/agent_fixtures.rs (target/debug/deps/agent_fixtures-91cbbe253a1f267c)

running 4 tests
test an_invented_field_is_caught ... ok
test every_fixture_is_there_and_is_jsonl ... ok
test the_fixtures_cover_the_events_the_adapters_read ... ok
test fixtures_use_only_fields_the_real_output_has ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/fake_agent.rs (target/debug/deps/fake_agent-78b5d26e906d8ad5)

running 6 tests
test a_missing_fixture_is_an_error ... ok
test mcp_calls_without_a_server_fail ... ok
test replays_as_codex_and_by_default_the_success_fixture ... ok
test claude_calls_the_mcp_server_from_its_mcp_config ... ok
test codex_calls_the_mcp_server_from_its_config_overrides ... ok
test replays_a_fixture_as_claude_and_records_what_it_got ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.73s

     Running tests/fake_craft.rs (target/debug/deps/fake_craft-88d794ca2fdcd091)

running 18 tests
test a_token_file_turns_auth_on_for_any_app ... ok
test fake_app_bundle ... ok
test every_request_is_logged ... ok
test a_line_that_is_not_a_request_closes_the_connection ... ok
test inspect_commands_and_execute ... ok
test photocraft_answers_bad_json_and_stays_open ... ok
test mcp_authenticates_with_the_token_file ... ok
test at_most_sixteen_connections ... ok
test mcp_forwards_tools_to_the_app ... ok
test opening_saving_and_exporting_move_the_document_and_write_files ... ok
test photocraft_requires_auth_on_every_connection ... ok
test screenshots_are_small_pngs ... ok
test photocraft_connection_limit_message ... ok
test app_quit_ends_the_process ... ok
test an_overlong_line_closes_the_connection ... ok
test every_app_answers_with_its_fixture ... ok
test a_taken_port_leaves_the_app_running_without_a_channel ... ok
test idle_connections_are_closed ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.95s

     Running unittests src/lib.rs (target/debug/deps/craftcrew_ui_egui-5b741d967e975322)

running 21 tests
test settings_screen::tests::remaining_reads_well ... ok
test audit_screen::tests::utc_dates ... ok
test state::tests::screens_parse_by_id_and_label ... ok
test history_view::tests::numbers_read_well ... ok
test state::tests::pushed_tasks_are_upserted ... ok
test audit_screen::tests::records_read_well ... ok
test state::tests::connection_and_notice ... ok
test state::tests::badges_follow_doctor ... ok
test tasks_screen::tests::token_counts_at_a_glance ... ok
test task_detail::tests::the_stream_is_cut_where_the_app_changes ... ok
test tasks_screen::tests::the_context_and_the_cache ... ok
test tasks_screen::tests::what_a_task_took ... ok
test updates_screen::tests::ago_reads_well ... ok
test control::tests::clicks_become_egui_input ... ok
test notify::tests::what_is_told ... ok
test control::tests::state_and_set_screen ... ok
test control::tests::screenshot_is_a_png ... ok
test task_detail::tests::the_folder_and_texts ... ok
test thumbs::tests::a_missing_file_fails_once ... ok
test thumbs::tests::a_png_comes_back_smaller ... ok
test demo::tests::the_demo_is_the_sketch ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests/apps_screen.rs (target/debug/deps/apps_screen-8a10c876943352ee)

running 2 tests
test the_demo_shows_every_app_like_the_sketch ... ok
test actions_go_to_the_daemon_and_pushes_come_back ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s

     Running tests/folders.rs (target/debug/deps/folders-343b6beefd2da813)

running 1 test
test folders_chosen_shown_sent_and_cleared ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s

     Running tests/history.rs (target/debug/deps/history-e839fd54cb31f2bd)

running 1 test
test the_history_its_numbers_filters_and_pages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.27s

     Running tests/link.rs (target/debug/deps/link-aa3b68f88aa0368a)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-2b758409251ca179)

running 3 tests
test choices_and_reasons_not_to_send ... ok
test only_the_sessions_screen_has_a_prompt ... ok
test sending_standard_then_dangerous_with_its_question ... FAILED

failures:

---- sending_standard_then_dangerous_with_its_question stdout ----

thread 'sending_standard_then_dangerous_with_its_question' (1578204) panicked at crates/ui-egui/tests/prompt_bar.rs:42:9:
connected: PromptState {
    text: "",
    apps: {
        VectorCraft,
        PhotoCraft,
    },
    seeded: true,
    agent: None,
    permission: None,
    error: None,
    sending: false,
    confirming: false,
    dont_ask: false,
    folders: [],
    fresh: false,
}
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    sending_standard_then_dangerous_with_its_question

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.15s

error: test failed, to rerun pass `-p craftcrew-ui-egui --test prompt_bar`
```
