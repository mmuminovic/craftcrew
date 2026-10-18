---
schema_version: 1
iteration: 1
ran_at: '2026-10-18T11:27:54.755Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 587236
---

## cargo xtask ci

_✗ failed (exit 1) · 587236 ms_

```text
ltered out; finished in 4.33s

     Running tests/daemon.rs (target/debug/deps/daemon-803be98a9b6850f4)

running 8 tests
test conflicting_flags_are_refused ... ok
test foreground_status_and_stop ... ok
test craftcrew_daemon_starts_it_explicitly ... ok
test a_stale_socket_is_cleaned_up ... ok
test a_second_daemon_refuses_to_start ... ok
test many_first_calls_at_once_share_one_daemon ... ok
test the_first_call_starts_the_daemon_and_later_calls_reuse_it ... ok
test three_clients_at_once ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s

     Running tests/doctor.rs (target/debug/deps/doctor-b65e219c99ad82e6)

running 4 tests
test json_for_the_desktop_app ... ok
test api_key_and_signed_out_are_refused_with_what_to_do ... ok
test api_variables_in_the_shell_are_named_but_never_passed_on ... ok
test everything_on_the_subscription ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.44s

     Running tests/folders.rs (target/debug/deps/folders-00cc8716e353ac03)

running 2 tests
test a_folder_the_apps_cannot_read_is_refused ... ok
test the_agent_reads_and_the_apps_open_the_material ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.46s

     Running tests/hub.rs (target/debug/deps/hub-cc49565782d56944)

running 4 tests
test an_unknown_task_is_an_error ... ok
test every_tool_against_a_fake_app ... ok
test an_app_without_its_channel_is_not_restarted_behind_the_users_back ... ok
test every_call_goes_through_the_policy ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.32s

     Running tests/install.rs (target/debug/deps/install-11e228cafd72fcc1)

running 4 tests
test a_wrong_checksum_changes_nothing ... ok
test install_cli_takes_the_installed_versions_release ... ok
test update_all ... ok
test install_update_and_roll_back ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.51s

     Running tests/mcp_control.rs (target/debug/deps/mcp_control-eb0c6361f78fe3b9)

running 2 tests
test recipes_through_mcp ... ok
test a_task_handed_over_and_followed ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.18s

     Running tests/official_mcp.rs (target/debug/deps/official_mcp-88194124e2e39e31)

running 3 tests
test a_cli_from_another_release_is_not_used ... ok
test photocraft_cli_through_the_bridge_with_the_token ... ok
test vectorcraft_cli_tools_through_the_hub ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.48s

     Running tests/permissions.rs (target/debug/deps/permissions-100f28844d89babb)

running 3 tests
test contradicting_flags_are_refused ... ok
test the_audit_shows_dangerous_runs ... ok
test dangerous_can_be_chosen_everywhere ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.33s

     Running tests/recipes.rs (target/debug/deps/recipes-3947a269d569e2cf)

running 11 tests
test the_marketing_recipes_dry_run ... ok
test list_show_and_dry_run ... ok
test raw_to_pdf_without_lightcraft_and_designcraft ... ok
test a_logo_with_nothing_open_stops_with_a_message ... ok
test a_logo_in_every_format_without_ai ... ok
test an_approval_holds_the_run_and_a_missing_app_is_skipped ... ok
test outputs_failures_and_resume ... ok
test the_recipes_screen_methods ... ok
test the_same_prompt_everywhere ... ok
test raw_to_pdf_through_three_apps ... ok
test a_diamond_in_order_parallel_where_the_apps_differ ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.64s

     Running tests/run.rs (target/debug/deps/run-b15b9db4c1a743aa)

running 7 tests
test errors_before_anything_runs ... ok
test ctrl_c_cancels_the_batch ... ok
test all_detach_and_the_prompt_from_stdin_or_a_file ... ok
test codex_reaches_the_hub_of_this_craftcrew_home ... ok
test dangerously_skip_permissions ... ok
test live_output_approvals_and_the_table ... ok
test per_app_runs_side_by_side_and_single_takes_both_apps ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.50s

     Running tests/runner.rs (target/debug/deps/runner-d3e4875dcb4fa028)

running 8 tests
test no_subscription_no_run ... ok
test tasks_running_when_the_daemon_went_down_are_marked_and_can_be_resumed ... ok
test before_the_agent_starts ... ok
test cancel_one_and_all ... ok
test only_the_apps_the_agent_uses_are_started ... ok
test an_app_without_its_channel_waits_for_the_users_approval ... ok
test limits_global_per_app_and_per_agent ... ok
test a_limited_agent_waits_and_goes_on_by_itself ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.53s

     Running tests/self_update.rs (target/debug/deps/self_update-406e812ea64cc74e)

running 3 tests
test a_release_without_a_built_app_is_updated_from_its_source ... ok
test a_wrong_sha256_leaves_the_old_app ... ok
test a_newer_release_is_offered_and_put_in_place ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s

     Running tests/sessions.rs (target/debug/deps/sessions-3f83299d82431227)

running 5 tests
test files_moved_between_apps_stay_in_the_session_folder ... ok
test an_agent_per_app_has_its_own_conversation ... ok
test every_message_is_in_the_session_journal ... ok
test a_conversation_grown_too_big_starts_afresh ... ok
test a_session_goes_on_in_one_folder_and_another_is_independent ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.96s

     Running tests/skills.rs (target/debug/deps/skills-29d8e5b7922de22f)

running 2 tests
test skills_reach_the_session_folder_and_both_agents ... ok
test a_session_chooses_its_skills ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.83s

     Running tests/tasks_cmd.rs (target/debug/deps/tasks_cmd-0ab6af1572291cee)

running 6 tests
test continue_needs_a_finished_task_with_a_session ... ok
test the_events_of_a_task_in_order_and_after_one ... ok
test history_with_filters_pages_usage_and_todays_numbers ... ok
test continue_resumes_the_same_session_in_the_same_folder ... ok
test cancel_and_open ... ok
test tasks_show_and_attach ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.16s

     Running tests/transfer.rs (target/debug/deps/transfer-d043e0ac3885ca5f)

running 6 tests
test cleaning_the_exchange_folder ... ok
test what_the_transfer_screen_is_offered_and_a_file_as_the_source ... ok
test an_agent_does_what_cannot_be_done_without_ai ... ok
test photocraft_into_vectorcraft_without_ai ... ok
test the_policy_holds_for_transfers ... ok
test the_hub_tool ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.29s

     Running tests/tts.rs (target/debug/deps/tts-7310593363200aaf)

running 6 tests
test previews_play_samples_and_stop_the_one_before ... FAILED
test edge_speaks_into_a_wav_with_subtitles_and_never_over_a_file ... ok
test the_elevenlabs_key_is_checked_kept_masked_and_never_shown ... ok
test without_afconvert_the_mp3_stays_with_a_note ... ok
test voices_are_kept_a_day_and_filtered_by_language ... ok
test doctor_shows_the_narrator ... ok

failures:

---- previews_play_samples_and_stop_the_one_before stdout ----

thread 'previews_play_samples_and_stop_the_one_before' (3881005) panicked at apps/craftcrew/tests/tts.rs:245:5:
assertion `left == right` failed: 
  left: 0
 right: 2
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    previews_play_samples_and_stop_the_one_before

test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.51s

error: test failed, to rerun pass `-p craftcrew --test tts`
error: cargo test --workspace: exited with exit status: 101
```
