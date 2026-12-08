---
schema_version: 1
iteration: 1
intent: initial
summary: "Three new template categories (YouTube 6, Explainers and demos 7, Overlays and titles 6) and three new editing templates; assets/takes/ named in 75 templates and two skills; the last wait flags removed from five skills; commit c120647 on crew/ext-skills-media"
created_at: 2026-12-08T08:00:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "The note for a template in crates/core/src/templates.rs still says - Where the brief names takes/, it is that folder - which no built-in template does any more; the sentence is harmless for a user's own template and belongs to the owner of that file"
  - "Several templates name subfolders of the inbox (assets/takes/stills/, assets/takes/clips/, assets/takes/<scene>/), as they did before under takes/; whether the hand-off counts files in subfolders is for the owner of crates/core/src/handoff.rs to confirm"
  - "The template picker now has seventeen category chips; the UI area should look at how the row wraps"
  - "When apps-core is merged, the skills that say - the hub follows the export - can name app_wait; nothing in this branch names it"
---

## What was done

- **`templates/15-youtube/`** (category `YouTube`, 6): `youtube-video-package` (plan first),
  `youtube-chapters-description`, `youtube-intro-sting`, `youtube-end-screen`,
  `youtube-channel-kit` (plan first), `youtube-script-before-shoot` (plan first).
- **`templates/16-explainers-demos/`** (category `Explainers & demos`, 7):
  `demo-product-walkthrough` (plan first), `demo-feature-highlight`, `explainer-how-it-works`
  (plan first), `explainer-whiteboard` (plan first), `explainer-data-video` (plan first),
  `explainer-photo-slideshow`, `explainer-message-story`.
- **`templates/17-overlays/`** (category `Overlays & titles`, 6): `overlay-lower-thirds-set`,
  `overlay-logo-sting`, `overlay-word-captions-style`, `overlay-title-cards`, `overlay-reminders`,
  `overlay-stream-pack` (plan first).
- **`templates/14-video-editing/`**, three new files after the video agent's ten, none of his
  changed: `edit-talking-head-takes-and-inserts` (plan first; `talking-head-edit`,
  `broll-cutaways`, `captions`, `lower-thirds`), `edit-podcast-single-clip` (`shorts-cutdowns`),
  `edit-long-video-into-shorts` (plan first; `shorts-cutdowns`).
- All 22 follow `templates/README.md`: no fixed text (every name, word, fact and file is a field),
  the five sections in order, `## Phases` only with `plan_first: true`, checks the agent can verify
  itself, `handoff.md` for what only the user can do. Each names only built-in skills. None hands
  prompts to a tool, so none is marked `generator`.
- `templates/README.md`: the table has the new folders and counts; the row for `12-campaigns` that a
  merge had doubled is removed, `13-photo` stands before `14-video-editing`. `docs/GUIDE.md` 6.9:
  "about 260 of them in seventeen categories".
- **The manager's decision, takes:** `takes/` is now `assets/takes/` in 75 built-in templates (181
  mentions). In a template's list of the material folder the line reads "`assets/takes/` (in the
  session's folder, not in `{{MATERIAL_FOLDER}}`)", and `{{MATERIAL_FOLDER}}/takes/` became
  "`assets/takes/` in the session's folder". `skills/product-scenes/SKILL.md` (step 4 and the
  `prompts` phase) and `skills/storyboard/SKILL.md` say `assets/takes/` instead of "the material
  folder".
- **The manager's decision, the wait flag:** removed from `skills/spec-ad/reference.md`,
  `skills/promo-video/SKILL.md`, `skills/ai-commercial/SKILL.md`, `skills/broll-cutaways/SKILL.md`
  and `skills/ugc-video/SKILL.md`; each now says that the hub follows the export or render and
  answers when the file is there. The only mention left is the rule in `video-editing` that forbids
  it.

Decisions made without asking:

- The three editing templates do not repeat the video agent's `edit-talking-head-shorten-caption` and
  `edit-podcast-to-shorts`: mine are the cases of my skills (several takes with inserts, one chosen
  moment, any long video with scored candidates).
- "A story in messages" has no skill of its own; the template carries its rules (typing pause, reading
  time, a plain chat design that copies no messaging app, never shown as a real conversation).
- The reminders template (`overlay-reminders`) and the stream pack copy no platform's logo, button or
  alert, by the README's rule on other companies' marks.
- Sizes used as format facts: channel banner 2560 x 1440 with the middle 1546 x 423 (from
  `social-formats`), profile picture 800 x 800, watermark 150 x 150, thumbnail 1280 x 720.
- I did not merge media-studio into the branch: the message said to do it when told, and apps-core is
  not in yet. A trial `git merge-tree` of my branch with media-studio (a6a5a54) is clean.

## Files

- `templates/15-youtube/*.md` (6), `templates/16-explainers-demos/*.md` (7),
  `templates/17-overlays/*.md` (6), `templates/14-video-editing/11-…`, `12-…`, `13-…` (new)
- `templates/README.md`, `docs/GUIDE.md`
- 75 existing templates (only the takes folder's name)
- `skills/product-scenes/SKILL.md`, `skills/storyboard/SKILL.md`, `skills/spec-ad/reference.md`,
  `skills/promo-video/SKILL.md`, `skills/ai-commercial/SKILL.md`, `skills/broll-cutaways/SKILL.md`,
  `skills/ugc-video/SKILL.md`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`:
  clean (no Rust file changed in this unit).
- `cargo test -p craftcrew-core`: 219 pass, with `every_builtin_template_is_valid_and_unique`,
  `every_builtin_template_is_generic_and_follows_the_shape`,
  `a_builtin_that_hands_prompts_to_an_ai_tool_says_so` and the hand-off test that every skill
  describing a hand-off names `assets/takes/`. The generated list holds 257 templates, 22 of them new.
- `cargo test -p craftcrew --test templates` (2), `--test skills` (5), `--test handoff` (2),
  `--test session_narrator` (2): pass.
- `cargo xtask layers`, `cargo xtask no-api`: OK.
- A script over the 22 new files: name at most 80 characters, description at most 400, every skill a
  folder under `skills/`, no letter outside ASCII, none of the words that mark a generator brief.
- `grep` for the old folder name in `templates/`: none left outside `assets/takes/`.

## Not done

- Nothing was tried with an agent or in the apps.
- Intent cards on the home screen: out of scope by the brief.
- The full `cargo xtask ci` is the manager's.
