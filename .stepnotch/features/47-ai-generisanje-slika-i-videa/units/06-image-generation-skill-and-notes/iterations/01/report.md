---
schema_version: 1
iteration: 1
intent: initial
summary: "New built-in skill image-generation; the template note, the picker's note, templates list, seven skills and agent.md now say what this computer can make (commit 03f0aa8)"
created_at: 2026-12-08T02:32:03Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The whole CLI suite (cargo test -p craftcrew --no-fail-fast) was not run for this unit, only the eight test files that touch templates, skills, sessions, the hand-off and generate_image; it is run after the merge of media-studio"
  - "skills::APPS line of image-generation is any app; change it if the skills engine wants it narrower"
  - "The 84 generator templates themselves were not reworded: their briefs still say to hand the prompts over, and the note above them says which part is made here"
---

## What was done

- **Skill `image-generation`** (`skills/image-generation/SKILL.md`, built in right after `video-prompts`, any app): when to
  generate and when to build in the apps, the call of `generate_image` (prompt, references, size, name), how many (8 a message
  unless the user chose otherwise), never text, a logo or the user's real product in a picture, never a key, how to look and
  choose (`image_info`), and what to do without a generator in order: build it (`render_html`, the apps), stock through
  `fetch_file`, hand the prompt over in `handoff.md` with the inbox `assets/takes/`.
- **Seven skills point to it** and no longer say CraftCrew cannot make a picture: `video-prompts`, `ai-commercial`,
  `product-scenes`, `storyboard`, `graphic-design`, `ad-creative`, `ugc-video`. Each names the tool and the skill in
  backticks (so it comes as a companion); `storyboard` and `product-scenes` also have it in `COMPANIONS`.
- **`templates::note(t, who, first, making)`** takes what can be made: `Making { pictures: Option<Pictures { by, per_message }> }`.
  With a generator the note of a `generator` brief says that stills are made here (by whom, how many this message may make, to
  read the skill first) and that clips, music and voices never are; without one it says everything is handed over. The hand-off
  lines are in both.
- **For people:** `TemplateInfo.generator_note` (filled by the daemon from the probe); the picker shows it under a generator
  template, `craftcrew templates list` prints it as the footnote of `*` and `templates show` in its head.
- **The daemon** (`daemon::generate::maker`, `making`): who makes pictures now (none when `images.generate` is false), the CLI
  asked at most every 30 s for it; for a task: none when it has no app, is read only or generating is off for the session.
  A message sent with a generator template also gets the skill `image-generation` (`runner::selected_skills`), unless the user
  turned the skill off.
- **`agent.md`:** item 5 (what `generate_image` is for and is not) and item 6 "Never a key" under "Material that makes it better".
- **Docs:** `templates/README.md` (how to write a generator brief that holds both ways), `docs/GUIDE.md` (paragraphs "Pictures
  from code" on `render_html`, as the manager asked, "Pictures from a prompt", "Video from a prompt is yours to make", the skill
  in the list, the generator templates), `docs/ARCHITECTURE.md` (AI generation › The texts follow the probe).

## Decisions

- The capability reaches the note as a value computed by the daemon, not read by core: core stays free of the probe.
- The picker gets the text from the daemon (`generator_note`); the UI crate holds only the fallback sentence. No new IPC method.
- `ai-commercial` already has four companions in `COMPANIONS`, so it names the skill in its text instead; the same for the
  other four. Only `storyboard` and `product-scenes` got the `COMPANIONS` line.
- Without a generator the skill still comes with a generator template: it is the one that says what to do then.
- The no-generator sentence keeps the words "CraftCrew makes no picture or video from a prompt", followed by "here (...)" and the
  three reasons, so the agent can tell the user which one it is.
- The line in the guide about ad-creative and the row `finals` of its phases table were reworded too (they said pictures are made
  elsewhere).

## Files

- New: `skills/image-generation/SKILL.md`.
- `crates/core/src/skills.rs` (BUILTIN, APPS, COMPANIONS, test `the_skills_know_that_a_picture_can_be_generated`),
  `crates/core/src/templates.rs` (`Making`, `Pictures`, `generator_note`, `NO_GENERATOR_NOTE`, `note`, tests),
  `crates/core/src/handoff.rs` (its test calls `note` in both states), `crates/core/src/prompts/agent.md`.
- `crates/proto/src/ipc.rs` (`TemplateInfo.generator_note`).
- `crates/daemon/src/{generate,templates,runner}.rs`.
- `crates/ui-egui/src/template_picker.rs` (note text only), `crates/ui-egui/src/demo.rs` (the new field).
- `apps/craftcrew/src/session_cmd.rs`, `apps/craftcrew/tests/generate_image.rs` (two new tests).
- `skills/{ad-creative,ai-commercial,graphic-design,product-scenes,storyboard,ugc-video,video-prompts}/SKILL.md`.
- `templates/README.md`, `docs/GUIDE.md`, `docs/ARCHITECTURE.md`.

## How it was verified

All in the worktree, in the foreground, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p <crate> --all-targets -- -D warnings` for craftcrew-proto, craftcrew-core, craftcrew-daemon, craftcrew,
  craftcrew-ui-egui: clean.
- `cargo test -p craftcrew-proto`, `-p craftcrew-core` (226 unit tests, among them the new skills test and
  `the_note_of_a_generator_brief_says_what_is_made_here`), `-p craftcrew-daemon`, `-p craftcrew-ui-egui`: no failure.
- `cargo test -p craftcrew --test generate_image`: 9 passed, among them
  `with_a_generator_a_templates_stills_are_made_here_and_the_texts_say_so` (the list, the terminal, the agent's note, the
  skill in the session folder, the session's own limit, turned off for the session, a read-only message, turned off in the
  settings) and `without_a_generator_a_templates_prompts_are_all_handed_over_and_the_texts_say_so` (no Codex on the computer).
- `cargo test -p craftcrew --test templates --test skills --test handoff --test sessions --test cli --test phases_cli`: all passed.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.

Criterion 3 is held by the test in `skills.rs`: it goes through every file of every built-in skill and fails on nine sentences
that deny pictures (for example "generated outside CraftCrew", "CraftCrew does not generate pictures").

## Not done

- The whole CLI suite was not run for this unit (see follow-ups).
- The built-in generator templates were not edited; that is the templates areas' text.
- Nothing here generates video: out of scope.
