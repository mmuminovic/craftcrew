---
schema_version: 1
iteration: 1
ran_at: '2026-10-18T10:57:25.363Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 550757
---

## cargo xtask ci

_✗ failed (exit 1) · 550757 ms_

```text
. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.21s

     Running unittests src/main.rs (target/debug/deps/craftcrew_app-0c40dae643e84b21)

running 10 tests
test control_server::tests::http_request_closes_before_the_body_runs ... ok
test control_server::tests::a_request_before_junk_still_runs ... ok
test control_server::tests::line_at_the_limit_is_accepted ... ok
test tests::arguments ... ok
test control_server::tests::non_request_json_closes_the_connection ... ok
test control_server::tests::requests_are_answered_in_order_with_ids ... ok
test control_server::tests::tcp_connection_is_closed_after_junk ... ok
test daemon_start::tests::craftcrew_beside_the_app_first_then_path ... ok
test control_server::tests::extra_connections_are_refused ... ok
test control_server::tests::overlong_line_is_refused ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/craftcrew_core-c682ca59d1f0570d)

running 104 tests
test config::tests::keys_match_the_config_struct ... ok
test config::tests::default_file_is_the_default_config ... ok
test config::tests::existing_file_is_left_alone ... ok
test config::tests::first_load_creates_file_and_workspace ... ok
test config::tests::hand_edited_mistakes_are_reported_with_the_key ... ok
test config::tests::save_keeps_how_unchanged_values_are_written ... ok
test config::tests::set_keeps_trailing_comment_and_formats_values ... ok
test config::tests::invalid_values_are_refused_and_file_stays ... ok
test config::tests::set_refuses_to_write_a_file_that_would_not_load ... ok
test config::tests::set_rechecks_the_whole_file_before_writing ... ok
test config::tests::unknown_keys_and_apps_are_refused ... ok
test config::tests::set_keeps_comments ... ok
test db::tests::migrations_are_numbered_from_one_without_gaps ... ok
test config::tests::unknown_settings_in_the_file_are_kept ... ok
test db::tests::now_is_unix_milliseconds ... ok
test config::tests::set_accepts_toml_syntax ... ok
test hub::tests::app_commands_is_short_without_a_filter ... ok
test hub::tests::base64_matches_the_standard ... ok
test hub::tests::calls_are_checked ... ok
test hub::tests::no_apps_no_app_tools ... ok
test config::tests::save_merges_into_the_commented_file ... ok
test hub::tests::screenshots_are_numbered ... ok
test journal::tests::an_entry ... ok
test hub::tests::tools_name_only_the_tasks_apps ... ok
test config::tests::per_app_settings ... ok
test journal::tests::markers_need_their_own_line_and_an_id ... ok
test journal::tests::appended_with_the_header_once_and_the_users_notes_stay ... ok
test journal::tests::the_tail_is_the_newest_that_fit ... ok
test legacy::tests::not_while_the_old_daemon_runs ... ok
test config::tests::unset_brings_the_default_back ... ok
test legacy::tests::nothing_to_move_and_new_folders_win ... ok
test paths::tests::env_override_wins_over_home ... ok
test paths::tests::existing_home_is_made_private ... ok
test paths::tests::layout ... ok
test paths::tests::missing_home_is_an_error ... ok
test paths::tests::relative_override_becomes_absolute ... ok
test paths::tests::tilde_expansion ... ok
test journal::tests::the_files_of_a_message ... ok
test permissions::tests::counts ... ok
test permissions::tests::different_app_defaults_take_the_strictest ... ok
test permissions::tests::explicit_beats_recipe_step_beats_app_beats_global ... ok
test paths::tests::folders_are_created_on_demand ... ok
test policy::tests::batch_steps_both_shapes ... ok
test policy::tests::overwriting_on_purpose_is_risky_even_in_the_workspace ... ok
test policy::tests::paths_are_normalized_and_resolved ... ok
test policy::tests::write_targets_by_command_and_key ... ok
test config::tests::narration_settings ... ok
test db::tests::open_sets_pragmas_and_schema ... ok
test db::tests::failed_transaction_rolls_back ... ok
test db::tests::the_columns_of_tasks ... ok
test db::tests::newer_database_is_refused ... ok
test db::tests::migrations_are_idempotent ... ok
test repo::apps::tests::crud ... ok
test permissions::tests::the_banner_counts_running_dangerous_tasks ... ok
test permissions::tests::every_dangerous_run_is_recorded ... ok
test repo::approvals::tests::crud ... ok
test repo::audit::tests::records_cannot_be_changed_or_deleted ... ok
test legacy::tests::old_folders_and_paths_move ... ok
test repo::capabilities::tests::crud ... ok
test repo::events::tests::crud ... ok
test repo::audit::tests::append_and_read ... ok
test repo::history::tests::stats_by_agent_app_and_limits ... ok
test repo::recipes::tests::runs_and_steps ... ok
test repo::tasks::tests::ids_are_six_lowercase_alphanumerics ... ok
test repo::history::tests::filters_text_and_pages ... ok
test repo::releases::tests::checks_and_failures ... ok
test repo::tasks::tests::app_command_task_without_agent ... ok
test repo::tasks::tests::crud ... ok
test runner::tests::a_limited_agent_waits_and_the_other_goes_on ... ok
test runner::tests::a_session_with_a_journal ... ok
test runner::tests::a_session_works_in_one_folder ... ok
test repo::sessions::tests::a_session_holds_its_messages_in_order ... ok
test runner::tests::global_and_per_agent ... ok
test runner::tests::headless_instructions_name_the_copies ... ok
test runner::tests::headless_tasks_share_an_app ... ok
test runner::tests::material_is_listed_for_the_agent ... ok
test runner::tests::one_task_per_app ... ok
test repo::tasks::tests::id_collision_picks_another_id ... ok
test runner::tests::the_instructions ... ok
test skills::tests::a_path_out_of_the_folder_is_not_written ... ok
test skills::tests::copies_with_the_marker_and_keeps_what_is_not_ours ... ok
test skills::tests::every_built_in_skill_is_valid ... ok
test repo::tasks::tests::unknown_kind_is_refused_by_the_schema ... ok
test skills::tests::the_frontmatter ... ok
test skills::tests::the_index_for_codex ... ok
test time::tests::dates ... ok
test repo::tasks::tests::resolve_by_prefix ... ok
test transfer::tests::a_file_as_the_source ... ok
test transfer::tests::names_of_documents_and_files ... ok
test transfer::tests::names_never_collide ... ok
test skills::tests::the_users_skills_replace_built_in_ones ... ok
test transfer::tests::the_agent_is_told_what_to_do ... ok
test transfer::tests::open_documents_and_options ... ok
test transfer::tests::what_can_be_done_without_ai ... ok
test transfer::tests::stale_files_by_age ... ok
test repo::tasks::tests::listing_and_filters ... ok
test repo::events::tests::ten_thousand_events_in_one_transaction_under_a_second ... ok
test repo::tasks::tests::why_a_message_started_afresh ... ok
test repo::updates::tests::crud ... ok
test runner::tests::both_agents_headless ... ok
test runner::tests::per_app_and_single ... ok
test db::tests::many_connections_open_a_new_database_at_once ... ok
test repo::events::tests::four_threads_write_events_at_once ... ok
test transfer::tests::waiting_for_an_export ... ok

test result: ok. 104 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.60s

     Running tests/policy.rs (target/debug/deps/policy-ee770437e3ffd020)

running 4 tests
test the_mode_for_each_app ... ok
test reasons_say_what_and_why ... ok
test a_symlink_out_of_the_workspace_is_outside ... ok
test the_table ... FAILED

failures:

---- the_table stdout ----

thread 'the_table' (3799882) panicked at crates/core/tests/policy.rs:68:9:
assertion `left == right` failed: saving over another session: soundcraft engine.execute {"command":"session.save_as","params":{"path":"/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/.tmpXBqx6w/CraftCrew/song.scraft","replace":true}} in mode standard: Allow
  left: 'A'
 right: 'N'
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    the_table

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p craftcrew-core --test policy`
error: cargo test --workspace: exited with exit status: 101
```
