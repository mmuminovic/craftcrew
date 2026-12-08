---
schema_version: 1
iteration: 1
intent: initial
summary: "The Antigravity sign-in check now asks the CLI (`agy usage --json`) instead of trusting its folder, both real signed-out error texts map to GEMINI_NOT_LOGGED_IN, a signed-out agy never gets a run, and fake-agent answers `agy usage`."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Record a real signed-in `agy` run (stream-json with hub tools) with the user's consent; every other Gemini fixture is still written from the docs (AGT-03)."
  - "`agy usage --json` returns the weekly quota (`command.data.groups[].buckets[].remaining_fraction`, `reset_time`): it could feed the limit tracker and the Agents screen."
  - "The sign-in check takes about 4 s on the real agy (network); doctor runs the three agents in parallel, so it is not slower overall, but a cache for the UI may be worth it."
---
## What was done
- `crates/agents/src/auth.rs`: the Gemini check is now `gemini_check`: (1) `settings.json` choosing an API key -> `ApiKey` (unchanged rule, now `gemini_api_key`); (2) no `~/.gemini/antigravity-cli/` at all -> `NotLoggedIn` without asking (agy never ran there); (3) `agy --help` must name the `usage` subcommand, otherwise `Unknown` with the new `GEMINI_CANNOT_BE_ASKED` (an agy before 1.5 could take the word `usage` for a prompt, so it is never sent); (4) `agy usage --json` is judged by `gemini_usage_login`: any sign-in error text -> `NotLoggedIn`, exit 0 with `status: "SUCCESS"` (or no readable `status`) -> `Subscription`, anything else -> `Unknown` with what agy said. The folder alone no longer proves a sign-in.
- `is_gemini_auth_error` now knows every wording found: "authentication required" (subcommands and stderr of a run), "authentication failed or timed out" (the `result` line of a run), "please sign in" (`agy usage`) and "not logged into Antigravity" (its log); "proxy authentication required" is not one.
- `AuthCache::forget` / `auth::forget_pass`: `run.rs::finish` drops the 5-minute pass when a run ends with `GEMINI_NOT_LOGGED_IN`, so the next task is checked instead of started (a signed-out run waits 60 s for a browser sign-in).
- The parser (`gemini.rs`) and the runner (`run.rs`) needed no new branches: both already go through `is_gemini_auth_error`; they now match the real texts. One `Error` event is sent, not two.
- `fake-agent` (`crates/testkit/src/fake_agent.rs`): answers `agy usage [--json]` (signed in: the recorded JSON, exit 0; `none`: the real stderr line, exit 1); its `--help` lists the subcommands; a signed-out run now prints what the real one printed (the recorded `result` line on stdout, the sign-in text on stderr, exit 1) instead of an invented "Error: authentication required" with empty stdout.
- Fixtures: `gemini/signed-out.jsonl` (recorded, agy 1.5.25, empty home) and `models/agy-usage.json` (recorded signed-in answer); `agent_fixtures` allows the real field `finished_reason`; README updated.
- `docs/ARCHITECTURE.md` hard rule 2 describes the new check.

## Files
- crates/agents/src/auth.rs, gemini.rs (doc + test), run.rs
- crates/agents/tests/auth.rs, tests/gemini.rs
- crates/testkit/src/fake_agent.rs, tests/fake_agent.rs, tests/agent_fixtures.rs
- crates/testkit/fixtures/gemini/signed-out.jsonl, fixtures/models/agy-usage.json, fixtures/models/agy-help.txt, fixtures/README.md
- apps/craftcrew/tests/gemini.rs (outside the listed files: its second case now also asserts that no run starts when agy is signed out)
- docs/ARCHITECTURE.md (hard rule 2)

## How it was verified
- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-agents -p craftcrew-testkit -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-agents -p craftcrew-testkit`: all pass (agents lib 78, tests/auth 6, tests/gemini 8, testkit 36 + 5 + 7 + 18, ...). New or changed tests: `gemini_answers`, `gemini_auth_errors`, `a_pass_is_trusted_for_the_ttl_and_a_failure_never` (forget), `not_signed_in_says_what_to_do` (recorded fixture -> `GEMINI_NOT_LOGGED_IN`), `gemini_signed_in_signed_out_with_an_api_key_and_not_installed` (folder present + signed out -> `NotLoggedIn`; only `--version`, `--help`, `usage --json` are ever called), `an_agy_that_cannot_be_asked_and_an_answer_that_says_nothing`, `not_signed_in_says_how_to_sign_in`, `a_sign_in_on_stderr_alone_is_the_same_error`, `agy_usage_is_the_sign_in_question`.
- `cargo test -p craftcrew-daemon`: 29 + 8 pass. `cargo test -p craftcrew --test gemini --test doctor --test agents_models`: 6 + 4 + 3 pass (the daemon refuses a signed-out agy before any run: `runs` stays empty).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- Real CLI, no prompt sent: `agy usage --json` in an empty temporary HOME (with a stub `open` first on PATH) exited 1 in about 1 s with "Error: Please sign in to view account usage. Launch the CLI without arguments to sign in." and opened nothing; in the real home it exited 0 in about 4 s with `status: "SUCCESS"` and the quota groups (agy is signed in on this machine). `agy --help` of 1.5.25 lists `usage` under "Available subcommands".

## Not done
- No real `agy` run was started (out of scope; it needs the user's consent). The signed-out stdout/stderr used in the fixture were recorded during the audit, from the one accidental empty-prompt run.
- `craftcrew doctor` was not run against the real CLIs from the worktree (it would talk to the user's daemon); the real check is covered by the direct `agy usage --json` and `agy --help` observations above plus the fake.
- The full `cargo xtask ci` and the UI crate tests were not run (the UI does not depend on the agents crate; the manager runs ci after the merge).
