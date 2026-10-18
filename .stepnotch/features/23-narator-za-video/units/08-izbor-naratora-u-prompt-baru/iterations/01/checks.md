---
schema_version: 1
iteration: 1
ran_at: '2026-10-18T14:19:43.700Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 281791
---

## cargo xtask ci

_✗ failed (exit 1) · 281791 ms_

```text
rds_what_it_got ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s

     Running tests/fake_craft.rs (target/debug/deps/fake_craft-56fd40bd26ecbc8f)

running 18 tests
test a_token_file_turns_auth_on_for_any_app ... ok
test every_request_is_logged ... ok
test fake_app_bundle ... ok
test a_line_that_is_not_a_request_closes_the_connection ... ok
test inspect_commands_and_execute ... ok
test mcp_authenticates_with_the_token_file ... ok
test photocraft_answers_bad_json_and_stays_open ... ok
test mcp_forwards_tools_to_the_app ... ok
test opening_saving_and_exporting_move_the_document_and_write_files ... ok
test app_quit_ends_the_process ... ok
test screenshots_are_small_pngs ... ok
test photocraft_requires_auth_on_every_connection ... ok
test photocraft_connection_limit_message ... ok
test an_overlong_line_closes_the_connection ... ok
test every_app_answers_with_its_fixture ... ok
test at_most_sixteen_connections ... ok
test a_taken_port_leaves_the_app_running_without_a_channel ... ok
test idle_connections_are_closed ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s

     Running unittests src/lib.rs (target/debug/deps/craftcrew_tts-ec4f0d501a35b42d)

running 49 tests
test audio::tests::system_tools ... ok
test audio::tests::other_chunks_are_skipped ... ok
test audio::tests::a_half_sample_is_dropped ... ok
test audio::tests::a_streamed_wav_counts_what_it_holds ... ok
test audio::tests::bad_files_never_panic ... ok
test edge::tests::dates ... ok
test edge::tests::messages ... ok
test audio::tests::pcm_becomes_a_wav_with_its_duration ... ok
test edge::tests::bad_input_is_refused_before_connecting ... ok
test edge::tests::rate_and_pitch ... ok
test edge::tests::splitting_text ... ok
test edge::tests::the_token_of_a_known_time ... ok
test edge::tests::voice_names ... ok
test edge::tests::text_is_escaped_and_cleaned ... ok
test edge::tests::a_turn_without_audio_is_an_error ... ok
test edge::tests::synthesize_returns_the_mp3_and_the_words ... ok
test edge::tests::xml_and_text ... ok
test elevenlabs::tests::helpers ... ok
test edge::tests::a_second_403_is_an_error_about_the_client_version ... ok
test edge::tests::a_403_is_tried_once_more_by_microsofts_clock ... ok
test edge::tests::long_text_is_spoken_in_parts_with_moved_times ... ok
test edge::tests::connection_failures ... ok
test edge::tests::a_refused_voice_list_points_to_the_client_version ... ok
test edge::tests::voices_and_languages_from_the_list ... ok
test audio::tests::to_wav_runs_afconvert ... ok
test key::tests::an_empty_key_is_refused ... ok
test audio::tests::to_wav_reports_a_failing_or_missing_afconvert ... ok
test elevenlabs::tests::models_are_only_the_ones_that_speak ... ok
test key::tests::masked_shows_only_the_last_four ... ok
test srt::tests::a_comma_ends_a_long_line_only ... ok
test srt::tests::a_word_longer_than_the_line_stands_alone ... ok
test srt::tests::long_text_never_passes_the_limits ... ok
test srt::tests::nothing_gives_an_empty_file ... ok
test srt::tests::one_word ... ok
test srt::tests::punctuation_words_join_the_word_before ... ok
test srt::tests::sentences_end_subtitles ... ok
test srt::tests::slow_speech_splits_by_time ... ok
test srt::tests::timestamps_count_hours ... ok
test tests::errors_read_for_people ... ok
test key::tests::an_open_file_is_tightened_when_replaced ... ok
test elevenlabs::tests::text_is_checked_before_anything_is_sent ... ok
test key::tests::write_read_delete ... ok
test elevenlabs::tests::subscription_counts_characters ... ok
test elevenlabs::tests::synthesize_sends_the_settings_and_returns_pcm_with_words ... ok
test elevenlabs::tests::voices_reads_every_page ... ok
test elevenlabs::tests::network_failures ... ok
test elevenlabs::tests::the_key_goes_only_through_stdin ... ok
test elevenlabs::tests::http_errors_read_for_people_without_the_key ... ok
test elevenlabs::tests::a_language_the_model_does_not_speak_is_left_out ... ok

test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.66s

     Running unittests src/lib.rs (target/debug/deps/craftcrew_ui_egui-94f889a256272ac4)

running 23 tests
test audit_screen::tests::utc_dates ... ok
test settings_screen::tests::remaining_reads_well ... ok
test history_view::tests::numbers_read_well ... ok
test state::tests::screens_parse_by_id_and_label ... ok
test state::tests::pushed_tasks_are_upserted ... ok
test state::tests::connection_and_notice ... ok
test audit_screen::tests::records_read_well ... ok
test state::tests::badges_follow_doctor ... ok
test tasks_screen::tests::token_counts_at_a_glance ... ok
test settings_screen::tests::narrator_numbers_read_well ... ok
test task_detail::tests::the_stream_is_cut_where_the_app_changes ... ok
test updates_screen::tests::ago_reads_well ... ok
test tasks_screen::tests::the_context_and_the_cache ... ok
test tasks_screen::tests::what_a_task_took ... ok
test notify::tests::what_is_told ... ok
test voice_picker::tests::voice_names ... ok
test control::tests::clicks_become_egui_input ... ok
test task_detail::tests::the_folder_and_texts ... ok
test control::tests::state_and_set_screen ... ok
test control::tests::screenshot_is_a_png ... ok
test thumbs::tests::a_png_comes_back_smaller ... ok
test thumbs::tests::a_missing_file_fails_once ... ok
test demo::tests::the_demo_is_the_sketch ... ok

test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/apps_screen.rs (target/debug/deps/apps_screen-8e23567d18766a50)

running 2 tests
test the_demo_shows_every_app_like_the_sketch ... ok
test actions_go_to_the_daemon_and_pushes_come_back ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s

     Running tests/folders.rs (target/debug/deps/folders-21a598810ced77d7)

running 1 test
test folders_chosen_shown_sent_and_cleared ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s

     Running tests/history.rs (target/debug/deps/history-1c37254ee316faad)

running 1 test
test the_history_its_numbers_filters_and_pages ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.23s

     Running tests/link.rs (target/debug/deps/link-b43725a8d14edecd)

running 2 tests
test without_a_starter_it_only_says_why ... ok
test starts_the_daemon_forwards_pushes_and_reconnects ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

     Running tests/narrator_prompt.rs (target/debug/deps/narrator_prompt-dcf523f776bdfba6)

running 2 tests
test an_open_session_shows_and_changes_its_narrator ... ok
test a_new_session_sends_its_narrator_with_the_first_message ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running tests/narrator_settings.rs (target/debug/deps/narrator_settings-b0c6f27d51afc904)

running 3 tests
test the_section_draws_and_a_language_filters_the_voices ... FAILED
test the_demo_shows_both_providers ... ok
test the_elevenlabs_key_is_checked_masked_and_removed ... ok

failures:

---- the_section_draws_and_a_language_filters_the_voices stdout ----

thread 'the_section_draws_and_a_language_filters_the_voices' (4271704) panicked at crates/ui-egui/tests/narrator_settings.rs:239:5:
assertion `left == right` failed
  left: Object {"key": String("narration.edge.voice"), "value": String("hr-HR-GabrijelaNeural")}
 right: Object {"key": String("narration.edge.language"), "value": String("hr-HR")}
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    the_section_draws_and_a_language_filters_the_voices

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.60s

error: test failed, to rerun pass `-p craftcrew-ui-egui --test narrator_settings`
error: cargo test --workspace: exited with exit status: 101
```
