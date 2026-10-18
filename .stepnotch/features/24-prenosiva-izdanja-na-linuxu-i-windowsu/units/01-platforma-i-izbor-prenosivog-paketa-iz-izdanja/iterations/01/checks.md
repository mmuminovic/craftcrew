---
schema_version: 1
iteration: 1
ran_at: '2026-10-18T22:55:39.672Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 976139
---

## cargo xtask ci

_✓ passed · 976139 ms_

```text
ft ... ok
test a_logo_with_nothing_open_stops_with_a_message ... ok
test a_logo_in_every_format_without_ai ... ok
test an_approval_holds_the_run_and_a_missing_app_is_skipped ... ok
test outputs_failures_and_resume ... ok
test the_recipes_screen_methods ... ok
test the_same_prompt_everywhere ... ok
test raw_to_pdf_through_three_apps ... ok
test a_diamond_in_order_parallel_where_the_apps_differ ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.13s

     Running tests/run.rs (target/debug/deps/run-25059392aab1b3db)

running 7 tests
test all_detach_and_the_prompt_from_stdin_or_a_file has been running for over 60 seconds
test codex_reaches_the_hub_of_this_craftcrew_home has been running for over 60 seconds
test ctrl_c_cancels_the_batch has been running for over 60 seconds
test dangerously_skip_permissions has been running for over 60 seconds
test errors_before_anything_runs has been running for over 60 seconds
test live_output_approvals_and_the_table has been running for over 60 seconds
test per_app_runs_side_by_side_and_single_takes_both_apps has been running for over 60 seconds
test errors_before_anything_runs ... ok
test ctrl_c_cancels_the_batch ... ok
test all_detach_and_the_prompt_from_stdin_or_a_file ... ok
test dangerously_skip_permissions ... ok
test codex_reaches_the_hub_of_this_craftcrew_home ... ok
test live_output_approvals_and_the_table ... ok
test per_app_runs_side_by_side_and_single_takes_both_apps ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 69.92s

     Running tests/runner.rs (target/debug/deps/runner-fd565400e086f8e0)

running 8 tests
test no_subscription_no_run ... ok
test tasks_running_when_the_daemon_went_down_are_marked_and_can_be_resumed ... ok
test before_the_agent_starts ... ok
test cancel_one_and_all ... ok
test only_the_apps_the_agent_uses_are_started ... ok
test an_app_without_its_channel_waits_for_the_users_approval ... ok
test limits_global_per_app_and_per_agent ... ok
test a_limited_agent_waits_and_goes_on_by_itself ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.90s

     Running tests/self_update.rs (target/debug/deps/self_update-4817508bf344f5df)

running 3 tests
test a_release_without_a_built_app_is_updated_from_its_source ... ok
test a_wrong_sha256_leaves_the_old_app ... ok
test a_newer_release_is_offered_and_put_in_place ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s

     Running tests/session_narrator.rs (target/debug/deps/session_narrator-81886d6d397981ab)

running 2 tests
test the_sessions_narrator_speaks_its_messages ... ok
test the_cli_chooses_a_sessions_narrator ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.57s

     Running tests/sessions.rs (target/debug/deps/sessions-7b230734a66a1ea0)

running 5 tests
test files_moved_between_apps_stay_in_the_session_folder ... ok
test an_agent_per_app_has_its_own_conversation ... ok
test every_message_is_in_the_session_journal ... ok
test a_conversation_grown_too_big_starts_afresh ... ok
test a_session_goes_on_in_one_folder_and_another_is_independent ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.97s

     Running tests/skills.rs (target/debug/deps/skills-0e2121e22afbb10b)

running 2 tests
test skills_reach_the_session_folder_and_both_agents ... ok
test a_session_chooses_its_skills ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.73s

     Running tests/tasks_cmd.rs (target/debug/deps/tasks_cmd-64b1eda76d6ffe9d)

running 6 tests
test continue_needs_a_finished_task_with_a_session ... ok
test the_events_of_a_task_in_order_and_after_one ... ok
test continue_resumes_the_same_session_in_the_same_folder ... ok
test history_with_filters_pages_usage_and_todays_numbers ... ok
test cancel_and_open ... ok
test tasks_show_and_attach ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.11s

     Running tests/transfer.rs (target/debug/deps/transfer-996dd2d3ab0d7c92)

running 6 tests
test an_agent_does_what_cannot_be_done_without_ai has been running for over 60 seconds
test cleaning_the_exchange_folder has been running for over 60 seconds
test photocraft_into_vectorcraft_without_ai has been running for over 60 seconds
test the_hub_tool has been running for over 60 seconds
test the_policy_holds_for_transfers has been running for over 60 seconds
test what_the_transfer_screen_is_offered_and_a_file_as_the_source has been running for over 60 seconds
test cleaning_the_exchange_folder ... ok
test what_the_transfer_screen_is_offered_and_a_file_as_the_source ... ok
test an_agent_does_what_cannot_be_done_without_ai ... ok
test the_policy_holds_for_transfers ... ok
test photocraft_into_vectorcraft_without_ai ... ok
test the_hub_tool ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 76.72s

     Running tests/tts.rs (target/debug/deps/tts-f95f069590950ad3)

running 7 tests
test without_afconvert_the_mp3_stays_with_a_note ... ok
test edge_speaks_into_a_wav_with_subtitles_and_never_over_a_file ... ok
test the_elevenlabs_key_is_checked_kept_masked_and_never_shown ... ok
test voices_are_kept_a_day_and_filtered_by_language ... ok
test previews_play_samples_and_stop_the_one_before ... ok
test the_hub_narrates_into_the_task_folder ... ok
test doctor_shows_the_narrator ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.14s

     Running tests/updates.rs (target/debug/deps/updates-ab427b0911f400b3)

running 5 tests
test nothing_known_yet_and_no_network ... ok
test the_portable_package_elsewhere ... FAILED
test a_new_release_and_a_failed_check ... ok
test a_stale_cache_is_checked_again ... ok
test all_eight_installed_and_latest ... ok

failures:

---- the_portable_package_elsewhere stdout ----

thread 'the_portable_package_elsewhere' (4861317) panicked at apps/craftcrew/tests/updates.rs:81:5:
assertion `left == right` failed: app          installed  latest  released    package  CLI  SHA256SUMS  state
VectorCraft  —          0.9.0   2026-10-11  no       no   yes         available, not installed
PhotoCraft   —          0.7.0   2026-10-11  no       no   yes         available, not installed
LightCraft   —          0.6.0   2026-10-11  no       no   yes         available, not installed
DesignCraft  —          0.6.0   2026-10-11  no       no   yes         available, not installed
EffectCraft  —          0.8.0   2026-10-11  no       no   yes         available, not installed
FilmCraft    —          0.6.0   2026-10-11  no       no   yes         available, not installed
FigCraft     —          0.6.0   2026-10-14  no       no   yes         available, not installed
SoundCraft   —          0.7.0   2026-10-14  no       no   yes         available, not installed

VectorCraft: no package for linux-riscv64 in VectorCraft v0.9.0
PhotoCraft: no package for linux-riscv64 in PhotoCraft v0.7.0
LightCraft: no package for linux-riscv64 in LightCraft v0.6.0
DesignCraft: no package for linux-riscv64 in DesignCraft v0.6.0
EffectCraft: no package for linux-riscv64 in EffectCraft v0.8.0
FilmCraft: no package for linux-riscv64 in FilmCraft v0.6.0
FigCraft: no package for linux-riscv64 in FigCraft v0.6.0
SoundCraft: no package for linux-riscv64 in SoundCraft v0.7.0
Just checked.

  left: "VectorCraft  —          0.9.0   2026-10-11  no       no   yes         available, not installed"
 right: "VectorCraft  0.9.0      0.9.0   2026-10-11  no       no   yes         latest"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    the_portable_package_elsewhere

test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s

error: test failed, to rerun pass `-p craftcrew --test updates`
```
