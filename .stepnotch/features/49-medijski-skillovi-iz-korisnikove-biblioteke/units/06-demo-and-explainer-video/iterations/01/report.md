---
schema_version: 1
iteration: 1
intent: initial
summary: "Two new built-in skills: product-demo-video (only real screens, storyboard and draft before the finals) and explainer-video (every scene timed from the narration's files); on crew/ext-skills-media"
created_at: 2026-12-08T05:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "explainer-video and product-demo-video do not name the hub tools app_wait and transcribe, which are not in this branch yet; one sentence each can be added after the merge"
  - "Neither skill was tried with an agent or in EffectCraft; the first real demo should check the null-and-precomp rig and layer.timing with start"
---

## What was done

- `skills/product-demo-video/SKILL.md` (description 275 characters): only real screens (the user's
  recordings and screenshots, or FigCraft frames exported at twice the size); private data shown only
  when the user says so; the plan in `demo.md` (where it lives decides the depth, the storyline in one
  sentence, six or seven steps, a step table with a screen file per row, a voice that says what the
  screen cannot); narration first; a storyboard with the zoom region and the callout per step; the build
  in EffectCraft (a plain device frame, screens in their own composition on one null, the cursor and a
  click shown by what it causes, one zoom per step with the readable-region numbers, callouts with the
  rest dimmed) or in FilmCraft for recordings; rests after landings; two finals with and without music.
  Phases `plan`, `storyboard`, `draft`, `finals`.
- `skills/explainer-video/SKILL.md` (288 characters): one idea in one line; start where the viewer is;
  the scene table (at most about 19 spoken words a scene); the shapes of information; **narration first**:
  a clip per scene with its `.srt` and `.words.json`, every scene's length = the last word's `end_ms` plus
  300-500 ms, every reveal on the `start_ms` of the word that names it, all written into `timing.md`;
  devices that explain; the build in EffectCraft (styleframes approved first, markers per scene,
  nodes then lines then labels, a trim for a line that draws, the active part full and the rest
  dimmed); the whiteboard style as an option. Phases `script`, `narration`, `styleframes`, `draft`,
  `finals`.
- `crates/core/src/skills.rs`: both in `BUILTIN` (after `youtube-package`, the end of my block after
  `broll-cutaways`), in `COMPANIONS` (`typography`, `motion-direction`, `voice-over`, `captions`), in
  `APPS` (`product-demo-video`: EffectCraft and FilmCraft; `explainer-video`: EffectCraft) and in
  `WITH_PHASES`; new test `the_demo_and_the_explainer_keep_their_rules`.
- `skills/NOTICE.md`: video-shotcraft (Apache-2.0) for the demo skill and the explainer reference of
  HyperFrames (Apache-2.0) for the explainer. `docs/GUIDE.md`: two bullets and the license sentence.

Decisions made without asking:

- The sources `saas-demo-playbook`, `product-demo-video` (motion pack), `explainer-default`,
  `explainer-video`, `diagram-animation` and `whiteboard-animation` have no license: only their
  method and numbers were used, in my own words.
- `product-demo-video` is not given to FigCraft tasks by default (its `APPS` row has the two video
  apps), so UI design tasks do not get a video skill.
- Clicks are shown by the screen's answer, without rings: `motion-direction` lists click rings as
  a move that looks generated.
- A missing screen stops the step; the skill never tells the agent to redraw it.

## Files

- `skills/product-demo-video/SKILL.md`, `skills/explainer-video/SKILL.md` (new)
- `crates/core/src/skills.rs`, `skills/NOTICE.md`, `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 218 unit tests pass (`every_built_in_skill_is_valid`,
  `built_in_descriptions_are_short_and_say_first_what_they_are_for`,
  `the_frontmatter_of_a_built_in_skill_is_plain_yaml`, `a_skill_another_names_is_its_companion`,
  `the_demo_and_the_explainer_keep_their_rules`).
- `cargo test -p craftcrew --test skills` (5), `--test templates` (2), `--test session_narrator` (2);
  `cargo test -p craftcrew-daemon --lib runner` and `narration`: pass.
- `cargo xtask layers`, `cargo xtask no-api`: OK.
- Commands named, against the stored lists: EffectCraft 0.25.1 `comp.new`, `comp.addMarker`,
  `file.import`, `layer.timing` (`start`), `layer.newShape`, `layer.precompose`, `layer.newNull`,
  `layer.setParent`, `keys.set`, `keys.setEase`, `layer.addShapeItem` (`kind: "trim"`),
  `comp.saveFrameAs`, `renderQueue.add` (`resolution`), `renderQueue.render`; FilmCraft 0.20.1
  `clip.speedDuration`, `effects.setParam`, `graphics.newText`; FigCraft 0.18.1 `file.export`
  (`ids`, `format`, `scale`).

## Not done

- Not tried with an agent or in the apps.
- Video from code is out of scope, as the brief says.
