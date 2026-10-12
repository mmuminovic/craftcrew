---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T16:04:31.952Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 55133
---

## cargo xtask ci

_✓ passed · 55133 ms_

```text
imeouts_and_bad_lines ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s

     Running unittests src/lib.rs (target/debug/deps/orkestar_proto-bb62d2b6ef383185)

running 10 tests
test tests::defaults ... ok
test tests::terminal_states ... ok
test tests::display_names_match_ids ... ok
test tests::permission_mode_labels ... ok
test tests::unknown_name_lists_allowed_values_in_serbian ... ok
test ipc::tests::wire_format ... ok
test tests::names_round_trip ... ok
test tests::agent_events_are_tagged_by_type ... ok
test ipc::tests::pushes_and_responses_are_told_apart ... ok
test ipc::tests::every_push_round_trips ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_testkit-d4bd68ee36d3a913)

running 29 tests
test bundle::tests::escaping ... ok
test fake_agent_run::tests::what_starts_a_task ... ok
test fake_agent::tests::states_in_a_file ... ok
test fake_agent_run::tests::calls_list ... ok
test fake_agent::tests::codex_states ... ok
test bundle::tests::plist_has_the_real_keys ... ok
test fake_craft::tests::bare_version_prints ... ok
test fake_agent::tests::claude_states ... ok
test fake_craft::tests::mcp_connect_port_means_loopback ... ok
test fake_craft::tests::mistakes_are_reported_in_serbian ... ok
test fake_craft::mcp::tests::handshake_and_listing ... ok
test fake_agent_run::tests::codex_mcp_servers_from_config_overrides ... ok
test fake_craft::mcp::tests::errors ... ok
test fake_agent_run::tests::streams_carry_the_results ... ok
test fake_craft::tests::parses_serve_flags ... ok
test fake_craft::tests::profiles_follow_the_docs ... ok
test png::tests::base64_matches_rfc4648 ... ok
test fake_craft::tests::tokens ... ok
test png::tests::known_checksums ... ok
test fake_agent_run::tests::claude_mcp_config_inline_and_from_a_file ... ok
test fake_craft::tests::port_and_token_file_from_env ... ok
test png::tests::png_structure ... ok
test fake_craft::tests::every_app_has_a_fixture_with_open_and_export ... ok
test releases::tests::fixtures_are_real_releases ... ok
test fake_craft::tests::app_and_version_from_the_bundle ... ok
test releases::tests::written_as_file_urls ... ok
test png::tests::large_images_use_several_stored_blocks ... ok
test releases::tests::a_fake_release_to_install ... ok
test bundle::tests::fake_launchctl_only_records ... ok

test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running unittests src/bin/fake-agent.rs (target/debug/deps/fake_agent-23db87aea340c7b9)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/bin/fake-craft.rs (target/debug/deps/fake_craft-89493bdadcf2267c)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/agent_fixtures.rs (target/debug/deps/agent_fixtures-e7bccf298d5356f5)

running 4 tests
test an_invented_field_is_caught ... ok
test every_fixture_is_there_and_is_jsonl ... ok
test the_fixtures_cover_the_events_the_adapters_read ... ok
test fixtures_use_only_fields_the_real_output_has ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/fake_agent.rs (target/debug/deps/fake_agent-53feea351d00e1c4)

running 6 tests
test a_missing_fixture_is_an_error ... ok
test mcp_calls_without_a_server_fail ... ok
test replays_as_codex_and_by_default_the_success_fixture ... ok
test codex_calls_the_mcp_server_from_its_config_overrides ... ok
test claude_calls_the_mcp_server_from_its_mcp_config ... ok
test replays_a_fixture_as_claude_and_records_what_it_got ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s

     Running tests/fake_craft.rs (target/debug/deps/fake_craft-ee08ab607d91a4af)

running 18 tests
test every_request_is_logged ... ok
test a_token_file_turns_auth_on_for_any_app ... ok
test a_line_that_is_not_a_request_closes_the_connection ... ok
test fake_app_bundle ... ok
test inspect_commands_and_execute ... ok
test photocraft_answers_bad_json_and_stays_open ... ok
test mcp_authenticates_with_the_token_file ... ok
test mcp_forwards_tools_to_the_app ... ok
test at_most_sixteen_connections ... ok
test opening_saving_and_exporting_move_the_document_and_write_files ... ok
test photocraft_requires_auth_on_every_connection ... ok
test app_quit_ends_the_process ... ok
test screenshots_are_small_pngs ... ok
test photocraft_connection_limit_message ... ok
test every_app_answers_with_its_fixture ... ok
test an_overlong_line_closes_the_connection ... ok
test a_taken_port_leaves_the_app_running_without_a_channel ... ok
test idle_connections_are_closed ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.91s

     Running unittests src/main.rs (target/debug/deps/xtask-eff19985eccaffa0)

running 16 tests
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::metadata_parsing ... ok
test layers::tests::architecture_graph_passes ... ok
test no_api::tests::agents_start_only_through_spawn_agent_process ... ok
test no_api::tests::api_client_packages_are_found_by_name ... ok
test no_api::tests::api_hosts_are_found_in_any_code_file ... ok
test no_api::tests::packages_come_from_metadata ... ok
test no_api::tests::the_walk_skips_build_output_and_non_code ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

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

   Doc-tests orkestar_proto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo xtask layers
Slojevi (docs/ARHITEKTURA.md › Struktura repoa i slojevi)

crate                workspace zavisnosti
ork                  orkestar-core, orkestar-craft (dev), orkestar-daemon, orkestar-ipc, orkestar-proto, orkestar-testkit (dev)
orkestar-agents      orkestar-proto, orkestar-testkit (dev)
orkestar-core        orkestar-craft, orkestar-proto
orkestar-craft       orkestar-proto, orkestar-testkit (dev)
orkestar-daemon      orkestar-agents, orkestar-core, orkestar-craft, orkestar-ipc, orkestar-proto, orkestar-testkit (dev)
orkestar-ipc         orkestar-proto
orkestar-proto       -
orkestar-testkit     orkestar-proto
xtask                orkestar-agents, orkestar-proto

OK: 9 crate-ova, nema prekršaja slojeva.
$ cargo xtask no-api
Samo pretplata (docs/ARHITEKTURA.md › Tvrda pravila, pravilo 2)

OK: 111 paketa i 122 fajlova koda, nema API zavisnosti.

ci: sve provere su prošle
```
