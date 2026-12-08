---
schema_version: 1
iteration: 1
intent: initial
summary: "The loader reads folded, block and continued descriptions as one line, follows links that stay inside a skill, and skills.problems (IPC and `craftcrew skills list`) names every folder left out with the reason"
created_at: 2026-12-08T00:40:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The Settings screen does not show skills.problems yet (the brief asked for IPC and CLI); it belongs with the import UI of unit 05"
  - "A description longer than 1024 characters is still refused (the limits stay, as the brief says); unit 05 has to decide whether an imported skill is cut for the listing instead"
  - "crates/daemon/tests/daemon.rs lists every IPC method: each branch that adds a method edits the same array, expect a merge conflict there"
---

## What was done

- `parse_frontmatter` (`crates/core/src/skills.rs`) now reads the frontmatter through `top_level_keys`: a folded (`>`, `>-`,
  `>+`) or block (`|`, `|-`, `|2-`) scalar, a plain value that goes on over indented lines, a value that starts on the next
  line and a quoted value over two lines are each joined into one line with single spaces. The error "the description must be
  on one line" is gone; an empty scalar is "the frontmatter has no description". The 1024-character limit is checked on the
  joined text.
- Only keys at the left edge count (audit SKL-18, same function): a `name` or `description` under `metadata:` or inside a
  list item no longer replaces the skill's own, and `#` comment lines are skipped.
- Links (`collect_files`, `read_file`, `Roots`): the skill's folder may itself be a link (as before); a link inside the skill
  to a file or folder of the same skill is followed and its content is taken under the link's own path, once (links inside a
  linked folder are left out, so a circle ends). A link that leaves the skill's folder, or leads nowhere, refuses the whole
  skill with the reason ("<path> links to <target>, outside the skill's folder", "<path>: the link leads nowhere"). The
  agent's copy holds files, never links.
- `load` skips folders whose name starts with a dot (`.trash`, `.git`) instead of reporting them, and reports a top-level
  link to a skill that is gone.
- `skills.problems` (`crates/daemon/src/runner.rs` `skills_problems`, registered in `methods.rs`): the list `load` already
  made and every caller threw away. `craftcrew skills list` prints each as `⚠ not a skill: <folder>: <why>` on stderr, like
  `templates list` does for templates.
- Docs: `skills/README.md` (format, limits, links, problems), `docs/ARCHITECTURE.md` › Skills, `docs/GUIDE.md` › 6.8.
- Limits (64 files, 1 MiB, text only) and the `BUILTIN` / `COMPANIONS` lists are untouched.

## Files

- `crates/core/src/skills.rs` — parser, loader, links, three new tests, one old assertion changed
- `crates/daemon/src/runner.rs` — `skills_problems`
- `crates/daemon/src/methods.rs` — `skills.problems`
- `crates/daemon/tests/daemon.rs` — the method list gets `skills.problems`
- `apps/craftcrew/src/session_cmd.rs` — `skills list` prints the problems
- `apps/craftcrew/tests/skills.rs` — `a_folder_that_is_no_skill_is_named_with_the_reason`
- `skills/README.md`, `docs/ARCHITECTURE.md`, `docs/GUIDE.md`

No public type changed; `craftcrew-proto` was not touched (the method returns `Vec<String>`).

## How it was verified

All in `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/skills-engine`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check` → clean.
- `cargo clippy -p craftcrew-core -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings` → clean.
- `cargo test -p craftcrew-core` → 146 + 5 passed. New: `a_description_over_several_lines_is_one_line` (8 ways of writing the
  description, nested keys, the limit), `a_folder_left_out_is_named_with_the_reason`,
  `links_inside_a_skill_are_followed_and_none_leaves_it` (linked file, linked folder, a circle, a whole skill behind a link, a
  link out of the folder, a dangling link, a link to a skill that is gone; unix only).
- `cargo test -p craftcrew-daemon` → 29 + 8 passed (the first run failed in `hello_status_and_permissions`, which compares
  the full method list; fixed by adding the new method to it).
- `cargo test -p craftcrew --test skills` → 4 passed, with the new end-to-end test: a folded skill is listed by `skills.list`
  with its description on one line, `skills.problems` names the two broken folders with their reasons, and
  `craftcrew skills list` prints them on stderr.
- `cargo xtask layers` → "OK: 14 crates, no layer violations."; `cargo xtask no-api` → "OK: 513 packages and 359 code files,
  no API dependencies."

## Not done

- Not run against the user's real `~/.claude/skills` (the tests use temporary folders only), so the audit's "44 of 254 refused
  for a multi-line description" is fixed by construction and by the tests, not re-counted.
- `cargo xtask check-windows` was not run; the link test is `#[cfg(unix)]`, the code itself uses only `std`.
- The rest of the `craftcrew` integration suite was not run for this unit, only `--test skills`.
