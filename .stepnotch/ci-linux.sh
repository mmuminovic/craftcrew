#!/usr/bin/env bash
# `cargo xtask ci` for this Linux machine (checks of the plan "Marketing skillovi").
# craftcrew-app does not build on Linux (notify-rust needs dbus), and some tests need macOS tools
# (hdiutil, macOS `script`, ⌘ labels); those are skipped here. On the Mac run `cargo xtask ci`.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH" CARGO_NET_GIT_FETCH_WITH_CLI=true
cd "$(dirname "$0")/.."
case "${1:-all}" in
  lint)
    cargo fmt --all --check
    cargo clippy --workspace --exclude craftcrew-app --all-targets -- -D warnings
    cargo xtask layers
    cargo xtask no-api
    ;;
  test)
    # macOS only: hdiutil (install), macOS `script` (approvals), codex login, ⌘ in UI labels.
    skip=(
      the_question_in_a_terminal
      a_wrong_checksum_changes_nothing
      install_cli_takes_the_installed_versions_release
      install_update_and_roll_back
      update_all
      each_step_is_told
      no_rights_for_the_install_dir_is_said_plainly
      a_running_app_is_asked_to_quit_and_never_killed
      a_fake_release_to_install
      a_binary_named_codex_is_started_with_the_chatgpt_login
      choices_and_reasons_not_to_send
      folders_chosen_shown_sent_and_cleared
      sending_standard_then_dangerous_with_its_question
      # Linux only: the fake launchctl is executed while a parallel test still has it open for
      # writing ("Text file busy"); fine on macOS.
      always_on_sets_and_removes_the_launchctl_variables
    )
    args=()
    for s in "${skip[@]}"; do args+=(--skip "$s"); done
    # The full log goes to a file; the end repeats what failed (StepNotch keeps only the tail).
    log=target/ci-linux-test.log
    mkdir -p target
    set +e
    cargo test --workspace --exclude craftcrew-app --no-fail-fast -- "${args[@]}" > "$log" 2>&1
    code=$?
    set -e
    tail -n 30 "$log"
    if [ "$code" -ne 0 ]; then
      echo "---- failed tests (full log: $log) ----"
      grep -E "^test .* FAILED$|panicked at" "$log" || true
    fi
    exit "$code"
    ;;
  all)
    "$0" lint
    "$0" test
    ;;
  skip)
    # The user runs the tests on the Mac (`cargo xtask ci`); nothing runs here.
    echo "Checks skipped: run \`cargo xtask ci\` on the Mac."
    ;;
esac
