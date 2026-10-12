---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T11:47:52.720Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 4626
---

## cargo xtask ci

_✓ passed · 4626 ms_

```text
e_commented_file ... ok
test config::tests::per_app_settings ... ok
test db::tests::failed_transaction_rolls_back ... ok
test db::tests::open_sets_pragmas_and_schema ... ok
test db::tests::newer_database_is_refused ... ok
test repo::apps::tests::crud ... ok
test db::tests::migrations_are_idempotent ... ok
test repo::audit::tests::append_and_read ... ok
test repo::capabilities::tests::crud ... ok
test repo::audit::tests::records_cannot_be_changed_or_deleted ... ok
test repo::approvals::tests::crud ... ok
test repo::events::tests::crud ... ok
test repo::tasks::tests::ids_are_six_lowercase_alphanumerics ... ok
test repo::tasks::tests::app_command_task_without_agent ... ok
test repo::tasks::tests::id_collision_picks_another_id ... ok
test repo::tasks::tests::unknown_kind_is_refused_by_the_schema ... ok
test repo::tasks::tests::crud ... ok
test repo::updates::tests::crud ... ok
test repo::tasks::tests::resolve_by_prefix ... ok
test repo::tasks::tests::listing_and_filters ... ok
test repo::events::tests::ten_thousand_events_in_one_transaction_under_a_second ... ok
test db::tests::many_connections_open_a_new_database_at_once ... ok
test repo::events::tests::four_threads_write_events_at_once ... ok

test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

     Running unittests src/lib.rs (target/debug/deps/orkestar_craft-7523a06fe2178dec)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_daemon-e8de21cce7339bce)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/daemon.rs (target/debug/deps/daemon-0e44085644b7d43b)

running 7 tests
test a_stale_socket_is_removed ... ok
test pushes_reach_subscribed_clients ... ok
test a_second_daemon_refuses_to_start ... ok
test config_goes_through_the_daemon ... ok
test hello_status_and_permissions ... ok
test three_clients_at_once ... ok
test removing_the_socket_stops_the_daemon ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s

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

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s

     Running unittests src/lib.rs (target/debug/deps/orkestar_proto-bb62d2b6ef383185)

running 9 tests
test tests::defaults ... ok
test tests::agent_events_are_tagged_by_type ... ok
test ipc::tests::wire_format ... ok
test ipc::tests::pushes_and_responses_are_told_apart ... ok
test tests::terminal_states ... ok
test tests::unknown_name_lists_allowed_values_in_serbian ... ok
test tests::display_names_match_ids ... ok
test ipc::tests::every_push_round_trips ... ok
test tests::names_round_trip ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_testkit-bc78f1ee48dff8d1)

running 16 tests
test bundle::tests::quoting ... ok
test bundle::tests::plist_has_the_real_keys ... ok
test fake_craft::tests::bare_version_prints ... ok
test fake_craft::tests::mcp_connect_port_means_loopback ... ok
test fake_craft::tests::mistakes_are_reported_in_serbian ... ok
test fake_craft::tests::profiles_follow_the_docs ... ok
test fake_craft::tests::port_and_token_file_from_env ... ok
test fake_craft::tests::parses_serve_flags ... ok
test png::tests::known_checksums ... ok
test png::tests::base64_matches_rfc4648 ... ok
test fake_craft::tests::tokens ... ok
test fake_craft::mcp::tests::errors ... ok
test fake_craft::mcp::tests::handshake_and_listing ... ok
test png::tests::png_structure ... ok
test fake_craft::tests::every_app_has_a_fixture_with_open_and_export ... ok
test png::tests::large_images_use_several_stored_blocks ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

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
test at_most_sixteen_connections ... ok
test opening_saving_and_exporting_move_the_document_and_write_files ... ok
test mcp_forwards_tools_to_the_app ... ok
test mcp_authenticates_with_the_token_file ... ok
test app_quit_ends_the_process ... ok
test screenshots_are_small_pngs ... ok
test photocraft_requires_auth_on_every_connection ... ok
test photocraft_connection_limit_message ... ok
test an_overlong_line_closes_the_connection ... ok
test every_app_answers_with_its_fixture ... ok
test a_taken_port_leaves_the_app_running_without_a_channel ... ok
test idle_connections_are_closed ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.90s

     Running unittests src/main.rs (target/debug/deps/xtask-e6828e2bdf774651)

running 11 tests
test layers::tests::cycles_terminate ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok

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
ork                  orkestar-core, orkestar-daemon, orkestar-ipc, orkestar-proto
orkestar-core        orkestar-proto
orkestar-craft       -
orkestar-daemon      orkestar-core, orkestar-ipc, orkestar-proto
orkestar-ipc         orkestar-proto
orkestar-proto       -
orkestar-testkit     orkestar-proto
xtask                -

OK: 8 crate-ova, nema prekršaja slojeva.

ci: sve provere su prošle
```
