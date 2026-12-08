#!/usr/bin/env bash
# `cargo xtask ci` for this Linux machine.
# craftcrew-app is left out here, as before (whether it builds on this machine was not checked
# again; `cargo xtask bundle --linux` cross-builds it). Tests that need a Mac (hdiutil, the macOS
# `script`, launchctl, the Mac's key names in labels) are marked in the code
# (`#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: …")]`), so nothing is skipped by
# name here. On the Mac run `cargo xtask ci`.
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
    # The full log goes to a file; the end repeats what failed (StepNotch keeps only the tail).
    log=target/ci-linux-test.log
    mkdir -p target
    set +e
    cargo test --workspace --exclude craftcrew-app --no-fail-fast > "$log" 2>&1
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
    # Every step, each one timed, the failed tests repeated at the end.
    cargo xtask ci --exclude craftcrew-app
    ;;
  skip)
    # The user runs the tests on the Mac (`cargo xtask ci`); nothing runs here.
    echo "Checks skipped: run \`cargo xtask ci\` on the Mac."
    ;;
esac
