---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T13:17:18.366Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 40526
---

## cargo xtask ci

_✓ passed · 40526 ms_

```text
ignored; 0 measured; 0 filtered out; finished in 0.71s

     Running tests/manage.rs (target/debug/deps/manage-b7b0fca2fb2fdd67)

running 8 tests
test always_on_sets_and_removes_the_launchctl_variables ... ok
test apps_that_are_not_installed ... ok
test photocraft_gets_a_private_token_file ... ok
test start_runs_the_installed_app_with_its_channel_and_attaches_later ... ok
test an_app_without_channel_is_reported_and_restarted_only_when_confirmed ... ok
test stop_waits_for_the_user_and_only_force_kills ... ok
test ports_stay_unique_and_a_taken_port_moves ... ok
test stop_uses_each_apps_regular_quit ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.86s

     Running tests/scan.rs (target/debug/deps/scan-874346449b21a0cb)

running 3 tests
test search_order_configured_paths_and_cli ... ok
test installed_running_and_answering ... ok
test discovery_starts_and_stops_nothing ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.58s

     Running unittests src/lib.rs (target/debug/deps/orkestar_daemon-4dedb8f1985946d8)

running 2 tests
test updates::tests::when_to_ask_again ... ok
test app_calls::tests::reserved_names ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/daemon.rs (target/debug/deps/daemon-46532014d4085287)

running 8 tests
test a_second_daemon_refuses_to_start ... ok
test a_stale_socket_is_removed ... ok
test hello_status_and_permissions ... ok
test pushes_reach_subscribed_clients ... ok
test config_goes_through_the_daemon ... ok
test three_clients_at_once ... ok
test apps_list_scans_and_records_the_installed_apps ... ok
test removing_the_socket_stops_the_daemon ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s

     Running unittests src/lib.rs (target/debug/deps/orkestar_ipc-8ac4cabbd3045e1e)

running 9 tests
test frame::tests::blank_lines_and_a_last_line_without_newline ... ok
test frame::tests::round_trip ... ok
test server::tests::socket_path_limits ... ok
test frame::tests::overlong_line_is_an_error ... ok
test server::tests::stop_after_reply_and_closed_connections ... ok
test server::tests::requests_errors_and_permissions ... ok
test server::tests::concurrent_requests_on_one_client_and_many_clients ... ok
test server::tests::pushes_reach_subscribers_only ... ok
test server::tests::timeouts_and_bad_lines ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s

     Running unittests src/lib.rs (target/debug/deps/orkestar_proto-bb62d2b6ef383185)

running 9 tests
test tests::defaults ... ok
test tests::terminal_states ... ok
test tests::display_names_match_ids ... ok
test tests::unknown_name_lists_allowed_values_in_serbian ... ok
test tests::names_round_trip ... ok
test ipc::tests::wire_format ... ok
test tests::agent_events_are_tagged_by_type ... ok
test ipc::tests::pushes_and_responses_are_told_apart ... ok
test ipc::tests::every_push_round_trips ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_testkit-bc78f1ee48dff8d1)

running 20 tests
test fake_craft::tests::mcp_connect_port_means_loopback ... ok
test bundle::tests::escaping ... ok
test fake_craft::tests::parses_serve_flags ... ok
test bundle::tests::plist_has_the_real_keys ... ok
test fake_craft::tests::bare_version_prints ... ok
test fake_craft::tests::mistakes_are_reported_in_serbian ... ok
test fake_craft::mcp::tests::handshake_and_listing ... ok
test fake_craft::tests::port_and_token_file_from_env ... ok
test fake_craft::tests::profiles_follow_the_docs ... ok
test fake_craft::mcp::tests::errors ... ok
test fake_craft::tests::tokens ... ok
test png::tests::base64_matches_rfc4648 ... ok
test png::tests::known_checksums ... ok
test fake_craft::tests::app_and_version_from_the_bundle ... ok
test png::tests::png_structure ... ok
test fake_craft::tests::every_app_has_a_fixture_with_open_and_export ... ok
test releases::tests::fixtures_are_real_releases ... ok
test releases::tests::written_as_file_urls ... ok
test png::tests::large_images_use_several_stored_blocks ... ok
test bundle::tests::fake_launchctl_only_records ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running unittests src/bin/fake-craft.rs (target/debug/deps/fake_craft-7ed51b2472c3075d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/fake_craft.rs (target/debug/deps/fake_craft-b91f700f6b892278)

running 18 tests
test a_token_file_turns_auth_on_for_any_app ... ok
test every_request_is_logged ... ok
test a_line_that_is_not_a_request_closes_the_connection ... ok
test inspect_commands_and_execute ... ok
test fake_app_bundle ... ok
test photocraft_answers_bad_json_and_stays_open ... ok
test mcp_forwards_tools_to_the_app ... ok
test at_most_sixteen_connections ... ok
test mcp_authenticates_with_the_token_file ... ok
test opening_saving_and_exporting_move_the_document_and_write_files ... ok
test app_quit_ends_the_process ... ok
test screenshots_are_small_pngs ... ok
test photocraft_requires_auth_on_every_connection ... ok
test photocraft_connection_limit_message ... ok
test every_app_answers_with_its_fixture ... ok
test an_overlong_line_closes_the_connection ... ok
test a_taken_port_leaves_the_app_running_without_a_channel ... ok
test idle_connections_are_closed ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s

     Running unittests src/main.rs (target/debug/deps/xtask-e6828e2bdf774651)

running 11 tests
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::direct_ui_dependency_flagged ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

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

   Doc-tests orkestar_proto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo xtask layers
Slojevi (docs/ARHITEKTURA.md › Struktura repoa i slojevi)

crate                workspace zavisnosti
ork                  orkestar-core, orkestar-daemon, orkestar-ipc, orkestar-proto, orkestar-testkit (dev)
orkestar-core        orkestar-proto
orkestar-craft       orkestar-proto, orkestar-testkit (dev)
orkestar-daemon      orkestar-core, orkestar-craft, orkestar-ipc, orkestar-proto, orkestar-testkit (dev)
orkestar-ipc         orkestar-proto
orkestar-proto       -
orkestar-testkit     orkestar-proto
xtask                -

OK: 8 crate-ova, nema prekršaja slojeva.

ci: sve provere su prošle
```
