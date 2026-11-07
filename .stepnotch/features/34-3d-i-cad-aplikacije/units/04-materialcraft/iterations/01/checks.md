---
schema_version: 1
iteration: 1
ran_at: '2026-11-07T17:16:29.758Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 269530
---

## cargo xtask ci

_✗ failed (exit 1) · 269530 ms_

```text
before ... ok
test srt::tests::sentences_end_subtitles ... ok
test srt::tests::slow_speech_splits_by_time ... ok
test srt::tests::timestamps_count_hours ... ok
test tests::errors_read_for_people ... ok
test key::tests::write_read_delete ... ok
test elevenlabs::tests::network_failures ... ok
test elevenlabs::tests::http_errors_read_for_people_without_the_key ... ok
test elevenlabs::tests::text_is_checked_before_anything_is_sent ... ok
test elevenlabs::tests::models_are_only_the_ones_that_speak ... ok
test elevenlabs::tests::synthesize_sends_the_settings_and_returns_pcm_with_words ... ok
test elevenlabs::tests::subscription_counts_characters ... ok
test elevenlabs::tests::voices_reads_every_page ... ok
test elevenlabs::tests::the_key_goes_only_through_stdin ... ok
test elevenlabs::tests::a_language_the_model_does_not_speak_is_left_out ... ok

test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s

     Running unittests src/lib.rs (target/debug/deps/craftcrew_ui_egui-e9a9b745eb87bc76)

running 32 tests
test audit_screen::tests::utc_dates ... ok
test apps_screen::tests::columns_and_badges ... ok
test sessions_screen::tests::days_group_the_list ... ok
test model_picker::tests::efforts_of_a_model ... ok
test history_view::tests::numbers_read_well ... ok
test settings_screen::tests::remaining_reads_well ... ok
test kit::tests::names_and_tones ... ok
test settings_screen::tests::narrator_numbers_read_well ... ok
test audit_screen::tests::records_read_well ... ok
test state::tests::badges_follow_doctor ... ok
test state::tests::pushed_tasks_are_upserted ... ok
test state::tests::connection_and_notice ... ok
test state::tests::screens_parse_by_id_and_label ... ok
test state::tests::who_did_it_and_with_what ... ok
test icons::tests::every_icon_flattens_inside_its_box ... ok
test tasks_screen::tests::token_counts_at_a_glance ... ok
test task_detail::tests::the_stream_is_cut_where_the_app_changes ... ok
test state::tests::another_agent_or_model_resets_what_does_not_fit ... ok
test tasks_screen::tests::the_context_and_the_cache ... ok
test tasks_screen::tests::what_a_task_took ... ok
test updates_screen::tests::ago_reads_well ... ok
test control::tests::screenshot_is_a_png ... ok
test notify::tests::what_is_told ... ok
test voice_picker::tests::voice_names ... ok
test theme::tests::mixing_and_fonts ... ok
test task_detail::tests::the_folder_and_texts ... ok
test control::tests::clicks_become_egui_input ... ok
test control::tests::state_and_set_screen ... ok
test thumbs::tests::a_png_comes_back_smaller ... ok
test thumbs::tests::a_missing_file_fails_once ... ok
test demo::tests::the_demo_is_the_sketch ... ok
test tasks_screen::tests::an_approval_of_a_command_not_reviewed_can_allow_it_for_good ... ok

test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/agent_setup.rs (target/debug/deps/agent_setup-f59d71065155f598)

running 1 test
test a_missing_cli_installs_with_one_click_and_a_sign_in_opens_a_terminal ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s

     Running tests/apps_screen.rs (target/debug/deps/apps_screen-12421dc9a9aecf48)

running 2 tests
test the_demo_shows_every_app_like_the_sketch ... ok
test actions_go_to_the_daemon_and_pushes_come_back ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s

     Running tests/folders.rs (target/debug/deps/folders-0a5bf11426b48276)

running 1 test
test folders_chosen_shown_sent_and_cleared ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s

     Running tests/history.rs (target/debug/deps/history-37cbe5be1afe7b3a)

running 1 test
test the_history_its_numbers_filters_and_pages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.47s

     Running tests/link.rs (target/debug/deps/link-45bfa07142b92860)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s

     Running tests/narrator_prompt.rs (target/debug/deps/narrator_prompt-f5e2670250b57709)

running 2 tests
test an_open_session_shows_and_changes_its_narrator ... ok
test a_new_session_sends_its_narrator_with_the_first_message ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s

     Running tests/narrator_settings.rs (target/debug/deps/narrator_settings-b632ac76958d7e2f)

running 3 tests
test the_demo_shows_both_providers ... ok
test the_section_draws_and_a_language_filters_the_voices ... ok
test the_elevenlabs_key_is_checked_masked_and_removed ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.38s

     Running tests/prompt_bar.rs (target/debug/deps/prompt_bar-c4c9f5c293cb050b)

running 4 tests
test choices_and_reasons_not_to_send ... ok
test only_the_sessions_screen_has_a_prompt ... ok
test sending_standard_then_dangerous_with_its_question ... ok
test a_model_and_an_effort_from_what_the_cli_offers ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s

     Running tests/recipe_run.rs (target/debug/deps/recipe_run-daab9ee8107284e0)

running 2 tests
test the_judges_decision_and_the_pick ... ok
test a_run_drawn_in_layers_and_live ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s

     Running tests/recipes_screen.rs (target/debug/deps/recipes_screen-0e4869cfcbebd027)

running 2 tests
test the_editor_shows_errors_and_saves ... ok
test list_choose_preview_and_run ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s

     Running tests/safety.rs (target/debug/deps/safety-a725a18f129106e6)

running 3 tests
test dangerous_runs_are_in_sight_and_stop_all_asks_first ... ok
test the_audit_screen ... ok
test notifications_only_when_turned_on_and_without_document_content ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s

     Running tests/self_update.rs (target/debug/deps/self_update-53e9162f32412e6f)

running 2 tests
test no_button_without_a_newer_release_and_the_command_without_a_built_app ... ok
test update_to_a_newer_release_and_restart ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.86s

     Running tests/sessions_screen.rs (target/debug/deps/sessions_screen-1c56a26ef95e06f7)

running 6 tests
test two_answers_with_tables_do_not_share_an_id ... ok
test files_on_the_right_retry_a_failed_message_and_approve_at_the_bottom ... ok
test each_session_chooses_its_skills ... ok
test a_fresh_start_is_shown_and_can_be_asked_for ... ok
test a_session_is_a_conversation ... ok
test an_agent_per_app_its_lanes_and_a_crews_message ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s

     Running tests/settings_screen.rs (target/debug/deps/settings_screen-c7549a2f14fb3a41)

running 2 tests
test every_setting_is_saved_through_the_daemon ... ok
test each_agent_s_default_model_and_effort ... FAILED

failures:

---- each_agent_s_default_model_and_effort stdout ----

thread 'each_agent_s_default_model_and_effort' (9914095) panicked at crates/ui-egui/tests/settings_screen.rs:41:9:
luna: {"agents.codex.effort": (true, "Saved: "), "agents.codex.model": (true, "Saved: gpt-6-luna")}
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    each_agent_s_default_model_and_effort

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.93s

error: test failed, to rerun pass `-p craftcrew-ui-egui --test settings_screen`
error: cargo test --workspace: exited with exit status: 101
```
