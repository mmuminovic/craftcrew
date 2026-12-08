---
schema_version: 1
iteration: 1
intent: initial
summary: "Ten existing skills gained rules from the user's library (video never-ship list and gates in creative-review, delivery rows and video checks, a brand motion block, the price move, the loop seam, the motif, the narrated deck, GLB sizes, the sound cue map and licence table); commit c8ddfb6 on crew/ext-skills-media"
created_at: 2026-12-08T03:30:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The existing skills still tell agents to send wait true on exports (for example step 7 of broll-cutaways); the contract says the hub follows exports itself, so whoever owns that change should sweep the skills after the merge"
  - "The Mixkit licence terms could not be read online today (the page loads them separately); the two Mixkit rows come from the library skill's note of 13 Oct 2026 and the skill tells the agent to check the page before the final"
  - "No tool in the craft apps compresses a finished GLB or makes a WebM; both are named as limits in the skills"
---

## What was done

Each addition, where it went and its source (all under `~/.claude/skills/`):

| Skill | Addition | Source and how it was used |
|---|---|---|
| `creative-review` | `reference.md` › Video: never ship, and the gates: 12 never-ship items (each caps a named criterion at 2) and 10 gates measured on the export (end hold at most 1.4 s, last shot at most a quarter of the film, reading time words ÷ 3 + 0.5 s, first frame, no hole of more than 3 frames, one hero, readable proof, statements, flashing); a Gates table in the review template; one bullet in step 2 of `SKILL.md` | `motionmaxxing` (Apache-2.0) and `cinetic` (MIT): adapted, entry in `skills/NOTICE.md`; the flashing limit from `video-delivery-specs` (no license: the number only) |
| `social-formats` | `reference.md` › Broadcast, public screens and web heroes (three rows with FilmCraft's export parameters, the broadcaster's sheet wins, one master for several shapes); one sentence in step 1 | `video-delivery-specs` (no license): numbers and method in my own words |
| `delivery-handoff` | `reference.md` › Video: check before hand-over, and › Video names and what goes with a video (flags `captioned`, `clean`, `textless`, `broadcast`); one checklist line. Only my own sections, appended at the end | `video-delivery-specs` (no license): rewritten |
| `broll-cutaways` | cutaway, panel or nothing decided per line; a graphic that builds may lead its word by about six frames; the plan row and one checklist line follow | `motion-broll` and `talking-head-b-roll` (no usable license): the idea only |
| `brand-kit` | a `motion` block in `brand.json` (character, durations, ease by role, overshoot, logo, sound, source) and › Motion in the reference; `motion-direction` step 1 reads it | `brand-motion-guidelines` (no license): the idea of named durations and curves; structure and values are mine |
| `promo-video` | `hooks.md` › The price move (was → now) and › The loop seam; two rows in the edit-grammar table | `promo-video` of the motion pack, `short-form-video`, `explainer-engaging` (no license): rewritten |
| `spec-ad` | `reference.md` › The mark as the motif and › With a voice-over: the voice first; two pointers in the plan | `motion-spot` (no license) and one line from `motionmaxxing` (the name's first association) |
| `pitch-deck` | `reference.md` › The deck as a narrated video (nine steps, the voice owns the clock); one pointer in step 6 | `presentation-video` (no license): rewritten for DeckCraft, `narrate` and FilmCraft |
| `product-3d` | `reference.md` › GLB sizes (four targets: file, triangles, largest texture); the checklist line no longer says "under ~10 MB" | `threejs-agents-model-optimizer` (MIT by its frontmatter, no license file): the size numbers only |
| `music-for-video` | `reference.md` › Cue map (11 moments, the sound and where it sits; one sound per cue; mix order voice > effects > music; the agent cannot hear, so it names five moments to listen to) and › Downloaded sounds and their licences (five sources); a pointer and one checklist line | `sound-effects` (code license unknown): rewritten. No sound file was added to the repo |

Also, so that one rule reads the same everywhere:

- `skills/typography/reference.md`: the reading time of on-screen text is now words ÷ 3 + 0.5 s with a floor
  of 1.5 s for a line no voice says (it said 1.5 s + 0.3 s a word, which contradicted the gate the brief
  sets). `skills/motion-direction/reference.md` names the same floor.
- `crates/core/src/skills.rs`: new test `the_video_review_has_its_list_and_gates` (the section, the three
  thresholds, the same numbers in `motion-direction` and `typography`, the cue map and licence sections).
- `skills/NOTICE.md`: the video part of `creative-review` under my section; a sentence that the other
  additions restate facts and methods without copying. `docs/GUIDE.md`: the `creative-review` bullet and
  the license sentence.

Each skill keeps its structure: the details are in reference files, the `SKILL.md` files got one to
three sentences. `broll-cutaways` has no reference file, so its addition is one bullet in an existing
section.

## Files

- `skills/creative-review/SKILL.md`, `skills/creative-review/reference.md`
- `skills/social-formats/SKILL.md`, `skills/social-formats/reference.md`
- `skills/delivery-handoff/SKILL.md`, `skills/delivery-handoff/reference.md`
- `skills/broll-cutaways/SKILL.md`
- `skills/brand-kit/SKILL.md`, `skills/brand-kit/reference.md`
- `skills/promo-video/SKILL.md`, `skills/promo-video/hooks.md`
- `skills/spec-ad/SKILL.md`, `skills/spec-ad/reference.md`
- `skills/pitch-deck/SKILL.md`, `skills/pitch-deck/reference.md`
- `skills/product-3d/SKILL.md`, `skills/product-3d/reference.md`
- `skills/music-for-video/SKILL.md`, `skills/music-for-video/reference.md`
- `skills/motion-direction/SKILL.md`, `skills/motion-direction/reference.md`, `skills/typography/reference.md`
- `skills/NOTICE.md`, `docs/GUIDE.md`, `crates/core/src/skills.rs`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 146 unit tests pass, among them `every_built_in_skill_is_valid` and the
  new `the_video_review_has_its_list_and_gates`.
- `cargo test -p craftcrew --test skills` (3 pass) and `--test templates` (2 pass).
- `cargo xtask layers` and `cargo xtask no-api`: OK.
- Every app command the additions name is in the stored command lists: FilmCraft 0.20.1
  `file.exportMedia` (`format: "prores"`, `proresProfile`, `loudnessLufs`, `bitrateKbps`, `audio`),
  `sequence.inspect`, `file.exportFrame`, `timeline.place`; EffectCraft 0.25.1 `shape.newPath`,
  `layer.addShapeItem` (`kind: "trim"`), `prop.setExpression`; DeckCraft 0.18.1 `file.export` (`format`,
  `all`, `width`), `slide.notes`; SoundCraft 0.20.1 `file.import_audio`; TextureCraft's
  `file.exportTextures` (`size`) and `resolution` are as `docs/APPS.md` lists them.
- Licence table: Pixabay's licence summary page was read today (free use, no credit, no passing on of the
  file by itself). Freesound and Kenney rows are the CC0 terms.

## Not done

- Not tried with an agent or in the apps.
- The Mixkit terms were not confirmed online today (see follow-ups).
- From my audit's wider list, not in this unit's brief and left out: video variants from a table in
  `promo-video`, and the two or three named mix variants in `music-for-video`.
- An expression on a text layer's source in EffectCraft (the counting price) was not tried; the skill
  gives text keys as the sure way and the expression only "when the installed version takes one".
- No sound files were added, as the brief says.
