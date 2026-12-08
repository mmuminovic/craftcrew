---
schema_version: 1
iteration: 1
intent: initial
summary: "Four new built-in skills: lower-thirds, logo-sting, data-video and photo-slideshow; commit 1255377 on crew/ext-skills-media"
created_at: 2026-12-08T06:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "With six new skills for EffectCraft, a task whose message matches no skill's words gets the single-app ones first by name (data-video, explainer-video, logo-sting) and promo-video or spec-ad may fall out of the seven; the order of ties in skills::choose is the skills engine's to weigh"
  - "No command was found that turns an imported vector logo into shape layers; logo-sting tells the agent to look for it with app_commands and gives tracing with shape.newPath as the other way"
  - "Whether FilmCraft keeps the alpha of a ProRes 4444 clip from EffectCraft was not tried; lower-thirds makes the agent check a frame over footage and names the way without alpha"
---

## What was done

- `skills/lower-thirds/SKILL.md` (297 characters in the description): the roster in `names.md` with the
  user's exact spelling; the design (two lines, its own backing, small, inside title-safe, the longest
  name decides); a timing table with an empty first and last frame and a still hold; the build in
  EffectCraft (a master, a composition per name with `project.duplicate` and `layer.setText`, check
  stills over a dark and a bright picture); the render with alpha; the green version for a tool without
  alpha; laying the clips over the cut in FilmCraft and checking a frame. Phases `design`, `motion`,
  `finals`.
  **Alpha in EffectCraft, checked in the command list first as the brief asks:** `renderQueue.add` and
  `renderQueue.setOutputModule` take `channels: rgb|rgba|alpha`, `format: prores` with
  `proresProfile: 4444|4444xq`, and `format: webm`; `comp.saveFrameAs` has `transparent`. So the skill
  renders with alpha, and still gives the path without it.
- `skills/logo-sting/SKILL.md` (253): the vector logo as material, one technique (draw-on, build-on or
  wipe), geometry never distorted, 2-5 s with at least 1 s of rest, the landing on the sound's hit, the
  build in EffectCraft, video, alpha and Lottie (`file.exportLottie` exists; the skill brings the file
  back with `file.importLottie` and compares a frame). Phases `concept`, `preview`, `finals`.
- `skills/data-video/SKILL.md` (285): every number on screen is in the source data; `data.md` with a row
  per figure (value, file and cell, formula, rounding); GridCraft for reading and computing; the chart
  for the question and honest axes; the still chart approved first; the reveal table (chart, bars, line,
  counter, ranking); computed sizes; the numbers read back from the exported frames. Phases `data`,
  `stills`, `draft`, `finals`.
- `skills/photo-slideshow/SKILL.md` (297): choosing and ordering, a contact sheet first, a different
  slow move on every neighbour, changes computed on the beat with one kind of change, three treatments
  for mixed shapes, the build in FilmCraft. Phases `plan`, `preview`, `finals`.
- `crates/core/src/skills.rs`: the four in `BUILTIN` (the end of my block), `COMPANIONS`
  (`typography`, `motion-direction`; `data-video` also `data-report`), `APPS` (`lower-thirds`:
  EffectCraft and FilmCraft; `logo-sting` and `data-video`: EffectCraft; `photo-slideshow`: FilmCraft),
  `WITH_PHASES`; new test `the_overlay_and_data_skills_keep_their_rules`.
- Pointers in my own skills: `youtube-package` names `logo-sting` for the sting, `talking-head-edit`
  names `lower-thirds`, `explainer-video` names `data-video`.
- `skills/NOTICE.md`: the data reference of HyperFrames (Apache-2.0) for `data-video`; the other three
  are written from scratch. `docs/GUIDE.md`: four bullets and the license sentence.

Decisions made without asking:

- The sources `lower-thirds`, `tiktok-lower-thirds`, `logo-animation`, `photo-slideshow`,
  `chart-animation` and `animated-infographic` have no license: method and numbers only, my own words.
- `data-video` is for EffectCraft only in `APPS`, so a spreadsheet task does not get a video skill; it
  brings `data-report` for the GridCraft part.
- A slideshow may dissolve between pictures, which `motion-direction` forbids between scenes; the
  skill says it is the one place where that is at home, and still allows one kind of change only.
- Name sizes in `lower-thirds` follow `typography`'s video table (56-80 px at 1920 x 1080).

## Files

- `skills/lower-thirds/SKILL.md`, `skills/logo-sting/SKILL.md`, `skills/data-video/SKILL.md`,
  `skills/photo-slideshow/SKILL.md` (new)
- `skills/youtube-package/SKILL.md`, `skills/talking-head-edit/SKILL.md`, `skills/explainer-video/SKILL.md`
- `crates/core/src/skills.rs`, `skills/NOTICE.md`, `docs/GUIDE.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 219 unit tests pass (the skill tests of the engine and
  `the_overlay_and_data_skills_keep_their_rules`).
- `cargo test -p craftcrew --test skills` (5), `--test templates` (2), `--test session_narrator` (2),
  `cargo test -p craftcrew-daemon --lib runner` and `narration`: pass.
- `cargo xtask layers`, `cargo xtask no-api`: OK.
- Every command id the four skills name is in the stored lists: EffectCraft 0.25.1 `comp.new`,
  `layer.newShape`, `layer.newText`, `text.fonts`, `layer.setTrackMatte`, `keys.set`, `keys.setEase`,
  `comp.saveFrameAs`, `project.duplicate`, `project.rename`, `layer.setText`, `renderQueue.add`,
  `renderQueue.render`, `file.import`, `shape.newPath`, `layer.addShapeItem`, `layer.sequence`,
  `comp.addMarker`, `layer.timing`, `file.exportLottie`, `file.importLottie`, `prop.setExpression`;
  FilmCraft 0.20.1 `file.newProject`, `file.newSequence`, `file.import`, `timeline.place`,
  `clip.fillFrame`, `effects.apply`, `effects.setParam`, `effects.setInterpolation`,
  `sequence.applyVideoTransition`, `graphics.newText`, `file.exportMedia`, `file.exportFrame`;
  GridCraft 0.19.1 `file.open`, `data.getData`, `sheet.read`.

## Not done

- Not tried with an agent or in the apps (see the follow-ups for the two points a first real job
  should check).
- No sound pack in the repo, as the brief says.
