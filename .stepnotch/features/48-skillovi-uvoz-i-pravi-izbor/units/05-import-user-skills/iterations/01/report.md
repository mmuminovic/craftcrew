---
schema_version: 1
iteration: 1
intent: initial
summary: "The user's skill libraries are listed (skills.discover, skills list --all, Settings › Your Claude skills with search and marks), a session may choose the text ones as copies without allowed-tools and hooks, skills import copies one into ~/.craftcrew/skills, and skills.preview backs the truthful Skills · auto wording."
created_at: 2026-12-08T02:15:25Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Settings lists the library skills but has no Import button: import is the CLI command (craftcrew skills import <id> [--as <name>]); a session chooses a library skill without importing it."
  - "The flags (names an API key, asks to sign in, sends usage data) come from a text scan for fixed phrases: a warning, not proof either way."
  - "skills.preview and the Skills · auto wording replace 'Skills · N' / 'Default skills' on the Sessions screen: docs/GUIDE.md and the kittest of the screen are updated; other areas' texts that quote the old chip name should follow."
---

## What was done

- **Libraries** (`crates/core/src/skill_sources.rs`, new): `[skills] sources` (empty by default) names folders of skills; `~/.claude/skills` is `claude`, `~/.agents/skills` is `agents`, any other folder its own name. `discover` lists every skill once as `<source>:<name>` (a pair that is one folder through a link is one entry with the other id in `also`) with description, licence, file count, kind and flags. Kind `text`: only `.md`, `.json`, `.csv`, `.txt` (and `LICENSE`/`NOTICE`/`COPYING`), no `allowed-tools` with `Bash`, no link out of the folder, at most 64 files of 1 MiB; else `needs programs` with the reason. Flags by text scan: names an API key (the names are listed), asks to sign in, sends usage data. Scans are cached per folder until its files change. The libraries are only read.
- **A session's choice**: `claude:<name>` / `agents:<name>` in `sessions.set_skills` and `--skills` (`builtin:<name>` forces the built-in). The copy in the working folder has CraftCrew's frontmatter only (`name`, `description`): `allowed-tools`, `hooks` and the rest are left out and reported in `left_out`. A name clash with a built-in or own skill gives the copy the name `<source>-<name>`, so both are there. Never given by default or as a companion. A chosen skill that is gone or no longer text is left out with a line in the task log; choosing one that cannot be given is refused with why.
- **IPC** (`crates/proto/src/skills.rs`, new; `crates/daemon/src/skills.rs`, new): `skills.discover`, `skills.import {id, name?}`, `skills.preview {apps, prompt, template, session?, skills?, default?}` (the manager's decision); the runner and the preview call the same `daemon::skills::pick`.
- **CLI**: `craftcrew skills list --all [--search]`, `skills import <id>… [--as <name>]`, `skills preview`; `session send --skills` takes library ids.
- **Window** (`crates/ui-egui/src/skills_view.rs`, new; the screens only call it): Settings › Skills says what "on" means (may be given for a message it fits; off: only when a session or a template names it) and has "Your Claude skills" — off until "Look in my skill folders", then per-folder counts, a search (name, words, kind, mark, key name) and a mark for the kind and each flag, hover with the reason. Sessions: "Skills · auto" with no choice — the panel shows what the message being written would get and why (`skills.preview`) — and "Skills · N" with one; "Show all N" lists every skill and the text skills of the libraries with a search; "Auto" goes back.
- Docs: `docs/ARCHITECTURE.md` › Skills, `docs/GUIDE.md` › 4 and 6.8 and the settings table, `skills/README.md`.

Decisions (no questions asked): a new core module instead of growing `skills.rs`; a session's library skill is given by reference (re-read each message), `skills import` is the copy that stays; an import refuses a taken name unless `--as`; library skills bring no companions; Settings lists but does not import; opening Settings or the panel asks `skills.discover` again; an older daemon without `skills.preview` leaves the panel with "…" instead of an error.

## Files

- New: `crates/core/src/skill_sources.rs`, `crates/proto/src/skills.rs`, `crates/daemon/src/skills.rs`, `apps/craftcrew/src/skills_cmd.rs`, `crates/ui-egui/src/skills_view.rs`, `crates/ui-egui/tests/skills_view.rs`
- Changed: `crates/core/src/{config,lib,skills}.rs`, `crates/proto/src/lib.rs`, `crates/daemon/src/{lib,methods,runner,sessions}.rs`, `crates/daemon/tests/daemon.rs`, `apps/craftcrew/src/{lib,session_cmd}.rs`, `apps/craftcrew/tests/skills.rs`, `crates/ui-egui/src/{demo,lib,sessions_screen,settings_screen,state}.rs`, `crates/ui-egui/tests/sessions_screen.rs`, `docs/ARCHITECTURE.md`, `docs/GUIDE.md`, `skills/README.md`
- Commit `2fe7dc5` on `crew/skills-engine`.

## How it was verified

- Criteria 1–3: `apps/craftcrew/tests/skills.rs::a_session_chooses_a_text_skill_of_the_users_library` (temporary home with `~/.claude/skills` and `~/.agents/skills`, fake agent): off by default; each skill once and the linked pair once; nothing of a library in a default message's folder; the chosen copy is exactly `name` + `description` + body, with its other file and `.craftcrew-managed`; the built-in `ad-creative` and `claude-ad-creative` side by side; taking the choice back removes the copies and the library is byte-for-byte as it was; `render-kit` (a `scripts/render.py`) is `needs programs` with the reason and refused as a choice and as an import; `voice-kit` is flagged with `ELEVENLABS_API_KEY`; then the CLI list, import (`--as`, a taken name refused) and preview. Seven unit tests in `skill_sources`.
- Criterion 4: `crates/ui-egui/tests/skills_view.rs::your_claude_skills_are_listed_and_searched` (the list, the marks, the search by name, word, kind and key, typed into the field, on and off) and `tests/sessions_screen.rs::each_session_chooses_its_skills` (auto with the preview and why, library text skills under "Show all", never one that needs programs).
- Screens looked at in `craftcrew-app --demo --control 7996` with a temporary home (Settings › Skills, the session panel folded and with "Show all"); the first look showed the library list only two rows tall inside the screen's scroll area, fixed with `min_scrolled_height`.
- Criterion 5: `cargo fmt --all -- --check`; `cargo clippy --all-targets -- -D warnings` for proto, core, ui-egui, daemon, craftcrew and craftcrew-app; `cargo test` for the same six crates (every test target of `craftcrew`, in four runs): all passed, neither known flaky test failed; `cargo xtask layers`, `cargo xtask no-api` OK. The full `cargo xtask ci` was not run (the manager's).

## Not done

- No Import button in the window (CLI only).
- Skills that need programs are only listed, as the unit says.
