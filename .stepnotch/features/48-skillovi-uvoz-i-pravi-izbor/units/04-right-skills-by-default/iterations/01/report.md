---
schema_version: 1
iteration: 1
intent: initial
summary: "With no choice of its session a task gets the basics, the user's own skills, up to seven built-in ones for its apps and words and the few those name (at most eleven built-in, under 6,000 characters of descriptions) instead of all 33; companions come from what a skill's text names; every built-in description is at most 300 characters"
created_at: 2026-12-08T04:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "A skill added this wave by a content agent has no line in skills::APPS: it counts as one for any app, so by default it comes only when two words of the message fit it, when a template or session names it, or as a companion. Each needs its line (name -> apps) and a description of at most 300 characters; that is wave 2, unit 06"
  - "The UI still reads 'on' as 'the agent gets it': Sessions > 'Skills · N' and Settings > Skills show every enabled skill for a session with no choice, while a task now gets a part of them. A method that answers 'what would this message get' (apps, prompt, template -> names) and a line in the panel would close it; the runner logs the list for now"
  - "A session that chose every skill is given every skill, past the 6,000 characters (the choice is the user's); Claude's listing budget is set to 16,000 so they are still listed"
  - "SLASH_COMMAND_TOOL_CHAR_BUDGET reaching the claude process is covered by a unit test of the function and by reading the runner; the fake agent does not record its environment, so there is no end-to-end test of it"
  - "The words of a message only fit English descriptions: a message in another language gets the skills of its apps, in the order 'narrower first'"
  - "NOTICE.md is one file per skills folder through hard links (the skills say 'NOTICE.md next to this file', and their bodies were not mine to change this wave). In wave 2 the nine sentences could say 'in the skills folder' and the links could go"
---

## What was done

**Which skills a task gets** (`craftcrew_core::skills::choose`, called by `runner::selected_skills`):

- *Named*: the session's choice and the template's skills, whole, as before.
- *By default* (the session chose none): `CORE` (`craftcrew-basics`, unless the user turned it off); `voice-over` in a
  session with a narrator; the user's own skills; and, when no template names what is needed, up to 7 built-in skills for
  the task: those that share an app with it (new table `skills::APPS`, the apps each skill's work is done in) and those for
  any app that two or more of the prompt's words fit (words of the name and description, a small stop list, plural `s`
  off). Order: words that fit, then the task's apps it is for, then the fewer apps the closer.
- *Companions*: `skills::companions(skill, all)` reads them from the skill's files (every other skill's name in backticks,
  counted; `NOTICE.md` left out) and adds the old hand list `COMPANIONS`, which counts first. The most named come along,
  leaving out one for apps the task may not use: up to 11 built-in skills in all for a default choice, 4 beside a
  session's or a template's choice. `with_companions` and `companions_of(name)` are gone.
- Nothing the user turned off is added on CraftCrew's account; everything but the named ones and the core stops when the
  descriptions reach `LISTING_BUDGET` (6,000 characters).
- A FilmCraft task with "Cut a 15 second reel from these clips and burn in captions" gets 11 skills, 3,084 characters:
  craftcrew-basics, promo-video, broll-cutaways, voice-over, ai-commercial, ugc-video, social-formats, typography,
  ad-creative, creative-review, video-prompts. Before: 34 skills, 18,001 characters.

**Two things the narrower choice made necessary** (not in the brief, both in the unit's files):

- The tasks of one session share a skills folder and now get different skills, so one task's install would remove
  another running task's copies. `skills::install_held` returns a `Held` that the runner keeps until the task ends: a
  copy a running task was given is not removed by another task of the folder (the folder holds both sets while two run).
  `install_in` is `install_held` released at once.
- A crew's answer (`merge`) has no template of its own and would have removed the template's skills its coordinator
  planned with: `templates::skills_of` gives it the template of its message (`with_skills` is gone).
- The `## Narrator` section is decided by the skills chosen for the task, not by one that only came along as a
  companion (otherwise `brand-kit`, which names `promo-video` once, would turn the narrator on).

**Descriptions**: all 33 built-in `description` lines rewritten to at most 300 characters (longest 299, 9,183 in all,
before 18,001), what the skill is for first ("For a promo, teaser, ad, reel … : …"; `voice-over` starts "Only when the
user asks …"). Only the `description` line of each `SKILL.md` changed.

**Claude's listing budget**: `craftcrew_agents::env::skill_listing_budget` gives `SLASH_COMMAND_TOOL_CHAR_BUDGET=16000`
for Claude unless the user's environment has its own value; the runner adds it to the run's environment.

**NOTICE.md once per folder**: `<skills folder>/NOTICE.md` is written once and the `NOTICE.md` of each skill that carries
that text is a hard link to it (falls back to a copy when linking fails; a file of that name with another text is left
alone).

Docs: `docs/ARCHITECTURE.md` › Skills (new "Which ones a task gets", companions, copies), `docs/GUIDE.md` › 6.8,
`skills/README.md` (description rule, the `APPS` line, companions, NOTICE).

## Files

- `crates/core/src/skills.rs` — `CORE`, `APPS`, `apps_of`, `MAX_BUILTIN_DESCRIPTION`, `LISTING_BUDGET`, `DEFAULT_MOST`,
  `Request`, `Chosen`, `choose`, `companions`, `listing`, `install_held`, `Held`, `NOTICE_FILE`; 7 new tests, 1 rewritten
- `crates/daemon/src/runner.rs` — `selected_skills` (returns `Chosen`), the held install, the env variable
- `crates/daemon/src/templates.rs` — `skills_of` replaces `with_skills`
- `crates/agents/src/env.rs` — `SKILL_LISTING_VAR`, `SKILL_LISTING_BUDGET`, `skill_listing_budget`, a test
- `skills/*/SKILL.md` — the `description` line of all 33
- `apps/craftcrew/tests/skills.rs` — one assertion updated, new `a_task_gets_the_skills_of_its_apps_by_default`
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`, `skills/README.md`

## How it was verified

In the worktree, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- Criterion 1: core test `a_task_gets_the_skills_of_its_apps_by_default` (FilmCraft: fewer than 12, `craftcrew-basics`
  first, the video skills, none of another app; every app alone and all together with three prompts: at most 11, always
  the basics, none twice) and the end-to-end test of the same name in `apps/craftcrew/tests/skills.rs` (a FilmCraft
  session message through the daemon and the fake agent: fewer than 12 skill folders in `.claude/skills`, the basics
  among them, under 6,000 characters; the next message for CADCraft leaves its own and none of the video ones).
- Criterion 2: `a_skill_another_names_is_its_companion` — for every built-in skill an independent search for other
  skills' names in backticks must be within `companions`, and "the skill `x`" must be a skill; the test shows its check
  failing for a made-up reference (`names the skill \`no-such-skill\`, which does not exist`) and for a companion taken away.
- Criterion 3: `the_descriptions_of_one_task_stay_under_the_budget` — every app alone, all apps, and every built-in
  template with every skill it names (more than 100 templates, each with 17 app sets): under 6,000 and every named skill
  present. `built_in_descriptions_are_short_and_say_first_what_they_are_for`: each skill in `APPS` at most 300 characters.
- Also new: `the_default_choice_keeps_to_the_users_settings_and_the_template`, `a_running_tasks_skills_are_not_removed_by_another`,
  `the_notice_is_in_a_folder_once` (same inode, link count 3), `claude_gets_the_budget_for_its_skill_listing`.
- `cargo fmt --all -- --check` clean; `cargo clippy -p craftcrew-agents -p craftcrew-core -p craftcrew-daemon -p craftcrew
  --all-targets -- -D warnings` clean; `cargo check --workspace --all-targets` clean.
- `cargo test -p craftcrew-core` → 158 + 5; `-p craftcrew-daemon` → 29 + 8; `-p craftcrew-agents` → 78 and its 8
  integration suites, all passed.
- `cargo test -p craftcrew --test <t>` for all 36 integration suites (skills 5, templates 2, crew 10, gemini 6,
  session_narrator 2, both 5, run 7, runner 8, sessions 7, phases 14, phases_cli 2, recipes 11, tts 7, transfer 6,
  tasks_cmd 6, daemon 8, approvals 6, reviews 3, permissions 3, hub 4, agents_models 3, app 6, apps 9, apps_lifecycle 2,
  build 2, cli 3, commands 5, config 5, doctor 4, folders 3, headless_app 1, install 6, mcp_control 3, official_mcp 4,
  self_update 3, updates 5): all passed, `phases` on the first run. Three failed on the way and showed real effects,
  fixed in the code, not in the tests: `crew` (the answer task removed the template's skills), `session_narrator` (a
  companion turned the narrator on); `skills` needed its count of Codex's how-tos changed from 2 to 5.
- `cargo xtask layers`, `cargo xtask no-api` → OK.

## Not done

- No real agent was run (no subscription use): that Claude Code honours `SLASH_COMMAND_TOOL_CHAR_BUDGET` is from its
  documentation (code.claude.com/docs/en/skills), read during the audit.
- "The apps of the template": a template has no apps of its own, so its skills come whole and replace the fit by apps;
  the task's apps still decide which companions may come.
- The UI crate was not touched or tested (no type of `craftcrew-proto` changed); `cargo xtask check-windows` not run
  (`std::fs::hard_link` is the one new call that differs by platform, with a copy as the fallback).
- A user's own skill cannot name its apps yet (it is always given by default, within the budget); a frontmatter key for
  it belongs with the import in unit 05.
