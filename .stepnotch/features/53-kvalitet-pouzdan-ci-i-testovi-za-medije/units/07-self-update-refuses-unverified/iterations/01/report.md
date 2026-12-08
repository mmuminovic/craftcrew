---
schema_version: 1
iteration: 1
intent: initial
summary: "CraftCrew's own update now refuses a release without SHA256SUMS.txt (before downloading anything), checks on macOS that the new app's signature verifies and carries the same Team ID as the installed one, and on Linux offers no command and says the update is done by hand; five new end-to-end tests and four unit tests cover it."
created_at: 2026-12-08T01:59:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Decision: an installed app without a Team ID (an unsigned build of one's own; every test app) has nobody to compare with, so the signer of the new app is not checked for it; the log says so. A release build is signed, so real users get the check."
  - "Decision: Linux is updated by hand (clear message) instead of an in-place update of the tar.gz: nothing runs on Linux from this machine, so an updater there could not be tested."
  - "The window's dialog for a release without a built app and without a command says \"download it from the release page\"; it does not show the daemon's longer Linux text (crates/ui-egui is outside this unit). The text is in the answer of updates.self_apply."
  - "The seven tests in apps/craftcrew/tests/self_update.rs are now marked macOS-only (they make the release zip with ditto). The three older ones were neither marked nor in the old Linux skip list, so they would have failed on Linux."
  - "No real update was run. The real codesign was run read-only on /Applications/CraftCrew.app and on a zipped and unzipped copy of it in the scratchpad."
---

## What was done

`crates/daemon/src/self_update.rs`

- **No sums, no install.** `update` refuses a release whose assets have no `SHA256SUMS.txt` before
  anything is downloaded: "this release has no SHA256SUMS.txt, so <package> cannot be verified and
  was not downloaded; nothing was changed. If you trust the release, install it by hand from its
  release page (<url>)". `download_checked` now reads the list first, so a list that does not name
  the package is refused without downloading the package either.
- **Signer (macOS).** After the version check and before the swap: if the installed app has a Team
  ID (`codesign -dv --verbose=2`, line `TeamIdentifier=`), the new app must pass
  `codesign --verify --deep --strict` and have the same Team ID. Three refusals, each ending in
  "nothing was changed": the signature does not verify (with codesign's last line), signed by
  another team (both teams named), not signed with a Developer ID. `CRAFTCREW_CODESIGN` replaces
  `/usr/bin/codesign` for tests, as `CRAFTCREW_CURL` does for curl.
- **The swap** is one function, `replace_app(target, new_app, aside)`: old app aside, new one in,
  old one back if the move in fails (and if even that fails, the message says where the old app
  is). A failed move aside used to leave the unpacked `.CraftCrew-update` folder behind; it is
  removed now.
- **Linux.** `without_a_built_app(system, tag, page)` decides, for each system, the command and the
  text of `updates.self_apply`. macOS keeps the `install.sh --ref <tag>` line. Linux gets no command
  (`SelfUpdate.command` is `None`) and the text "on Linux CraftCrew is updated by hand: download
  CraftCrew-linux-x64.tar.gz from the release page (<url>), unpack it and run
  ./CraftCrew/install.sh". Windows is as before, now with the page's address.

`install.sh`: on Linux it no longer ends with "CraftCrew runs on macOS"; it says that this script
builds the Mac app and names the Linux package and its own `install.sh` (and the Windows installer
on other systems). It still exits there.

Test kit: `fake_codesign(dir)` and `sign_fake_app(app, team, broken)` in
`crates/testkit/src/bundle.rs` (an app's "team" is the text of `Contents/_CodeSignature/team`).
The CLI test sandbox makes the stand-in and sets `CRAFTCREW_CODESIGN`, so no test runs the real
`codesign`.

Docs: the self-update paragraphs of `docs/ARCHITECTURE.md` and one sentence in `docs/GUIDE.md` say
the new rules (sums required, same signer, Linux by hand).

## Files

- `crates/daemon/src/self_update.rs`, `apps/craftcrew/tests/self_update.rs`, `install.sh`
- `crates/testkit/src/bundle.rs`, `crates/testkit/src/lib.rs` (the brief names
  `crates/testkit/src/releases.rs`; the stand-in program went beside the other stand-in programs,
  and the tests use `write_sums` from `releases.rs` instead of `/usr/bin/shasum`)
- `apps/craftcrew/tests/common/mod.rs` (two lines: the stand-in and its variable)
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md` (the self-update paragraphs only)

Commit `5884117` on `crew/quality`.

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- Criterion 1: `a_release_without_sums_is_refused` (end to end through the daemon): the update is
  still offered, `updates.self_apply` fails with the message above, the installed app is the old
  one, nothing is left beside it, and the curl log shows the package was never asked for. The same
  test covers a list that does not name the package.
- Criterion 2: unit test `without_a_built_app_each_system_says_what_to_do`: for Linux the command
  is `None` and the text has no `curl` and no `raw.githubusercontent.com`. `sh -n install.sh` ok.
  Nothing was run on Linux.
- Criterion 3, the three missing cases, all in `apps/craftcrew/tests/self_update.rs`:
  `a_release_without_sums_is_refused`, `a_zip_of_another_version_is_refused` (exact message "…
  holds CraftCrew 9.8.0, not 9.9.0; nothing was changed"), `a_swap_that_fails_leaves_the_old_app`
  (a leftover that cannot be removed is in the way: the update fails, the old app and its version
  stay, the unpacked new app is gone; with the way clear the same update then goes through).
  A fourth, `only_an_app_signed_by_the_same_team_is_put_in_place`: unsigned, another team, a broken
  signature are refused, the same team is installed.
  `cargo test -p craftcrew --test self_update`: 7 passed.
- Unit tests in the daemon: `cargo test -p craftcrew-daemon self_update`: 8 passed (4 new: the
  three systems, the refusal text, reading the Team ID from codesign's real output forms, the swap
  putting the old app back).
- The real `codesign`, by hand: `codesign -dv --verbose=2 /Applications/CraftCrew.app` prints
  `TeamIdentifier=39KMKDXSBT`; an unsigned throwaway app gives "code object is not signed at all"
  with exit 1 for both calls; signed ad hoc it prints `TeamIdentifier=not set`. A copy of the
  installed app zipped and unzipped with `ditto` (as a release is) still passes
  `codesign --verify --deep --strict` and keeps its Team ID.
- Criterion 4: `cargo fmt --all -- --check` clean; `cargo clippy -p craftcrew-daemon
  -p craftcrew-testkit -p craftcrew --all-targets -- -D warnings` clean; `cargo test
  -p craftcrew-daemon`: 71 passed, 2 ignored; `cargo test -p craftcrew --no-fail-fast`: 250 passed;
  `cargo test -p craftcrew-testkit`: 76 passed; `cargo xtask layers` and `cargo xtask no-api` OK.

## Not done

- No in-place update on Linux (see the decision above).
- Windows: the new "no sums" refusal applies there too (shared code), but the Windows path was not
  run; no signature check was added for Windows programs.
- Notarization of the new app is not checked (only the signature and the team).
- The end-to-end tests use the stand-in codesign; the path through the real one is checked only by
  hand, as described.
