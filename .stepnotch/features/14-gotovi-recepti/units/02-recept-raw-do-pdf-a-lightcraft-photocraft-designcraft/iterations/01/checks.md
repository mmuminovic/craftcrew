---
schema_version: 1
iteration: 1
ran_at: '2026-10-13T06:27:21.744Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 797435
---

## cargo xtask ci

_✓ passed · 797435 ms_

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
     Running `target/debug/xtask ci`
$ cargo fmt --all --check
$ cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s
$ cargo test --workspace
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.33s
     Running unittests src/main.rs (target/debug/deps/ork-b5a3ec5ab65ce329)

running 8 tests
test approval_prompt::tests::answers ... ok
test run::tests::durations ... ok
test run::tests::agents ... ok
test transfer_cmd::tests::days_and_sizes ... ok
test approval_prompt::tests::the_question ... ok
test recipe_cmd::tests::vars_and_tables ... ok
test permission_args::tests::every_way_to_choose ... ok
test permission_args::tests::contradictions_are_errors ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/app.rs (target/debug/deps/app-daeac81b1f45373b)

running 6 tests
test a_closed_stdout_is_not_a_panic ... ok
test errors_are_reported_and_recorded ... ok
test call_inspect_and_screenshot_through_the_daemon ... ok
test photocraft_token_and_jobs ... ok
test an_app_restarted_on_another_port_is_reached_again ... ok
test the_window_is_raised_only_when_asked ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.05s

     Running tests/approvals.rs (target/debug/deps/approvals-ccac49e66961c084)

running 6 tests
test the_question_in_a_terminal ... ok
test denied_the_agent_is_told_and_nothing_happens ... ok
test allowed_the_call_goes_on ... ok
test always_for_this_task_covers_the_same_action_in_the_same_app ... ok
test an_approved_restart_brings_the_app_back_with_its_channel ... ok
test no_answer_in_time_is_a_refusal ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.05s

     Running tests/apps.rs (target/debug/deps/apps-c8d8fbfc216c5edd)

running 7 tests
test ork_apps_json ... ok
test ork_apps_lists_all_six ... ok
test an_app_outside_app_dirs_is_added_by_hand ... ok
test always_on_through_launchctl_and_again_at_daemon_start ... ok
test start_status_and_stop_through_the_daemon ... ok
test restart_needs_a_confirmation ... ok
test photocraft_token_and_unique_ports ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.58s

     Running tests/cli.rs (target/debug/deps/cli-c06db65cf474e0d9)

running 3 tests
test version_prints_package_version ... ok
test help_is_in_serbian ... ok
test unknown_argument_fails ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/commands.rs (target/debug/deps/commands-46dae0be2dfd82c5)

running 3 tests
test an_update_is_noticed_on_the_next_connection ... ok
test photocraft_commands_over_its_token ... ok
test commands_are_read_on_connecting_and_kept_per_version ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.67s

     Running tests/config.rs (target/debug/deps/config-f60a57ebe71af0e8)

running 5 tests
test unset_optional_setting ... ok
test without_overrides_home_folders_are_used ... ok
test invalid_value_is_refused_in_serbian ... ok
test first_call_creates_commented_config_and_workspace ... ok
test set_dangerous_then_get_keeps_comments ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/daemon.rs (target/debug/deps/daemon-77e6531de3aa6cc1)

running 8 tests
test conflicting_flags_are_refused ... ok
test foreground_status_and_stop ... ok
test ork_daemon_starts_it_explicitly ... ok
test a_stale_socket_is_cleaned_up ... ok
test a_second_daemon_refuses_to_start ... ok
test the_first_call_starts_the_daemon_and_later_calls_reuse_it ... ok
test three_clients_at_once ... ok
test many_first_calls_at_once_share_one_daemon has been running for over 60 seconds

[stepnotch] check timed out after 600000ms — killed.
test many_first_calls_at_once_share_one_daemon ... FAILED

failures:

---- many_first_calls_at_once_share_one_daemon stdout ----

thread 'many_first_calls_at_once_share_one_daemon' (5305917) panicked at apps/ork/tests/daemon.rs:135:30:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    many_first_calls_at_once_share_one_daemon

test result: FAILED. 7 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 787.74s

error: test failed, to rerun pass `-p ork --test daemon`
```
