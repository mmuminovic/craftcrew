---
schema_version: 1
iteration: 1
intent: initial
summary: creative-review scores Typography as its own criterion (after Readability), Brand no longer scores fonts, the template has all criteria with a Typography example and concrete typography fixes, and SKILL.md checks for fallback fonts with the app's command when the file is CraftCrew's, else says it is an estimate; recipe comment and GUIDE list updated; recipes/schema.json regenerated so the recipe tests pass
created_at: 2026-10-24T22:55:00+02:00
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The brief assumed 9 criteria becoming 10, but `reference.md` already had 12 (Design, Copy and Specificity were added earlier). With Typography it has 13. The average and the template say 13. Criteria marked '(video)' or '(image, end card)' are left out where they don't apply, and the review says so. That rule is new; before, it was unclear what an image does with the video criteria."
  - "Pre-existing failure, not from this unit: `craftcrew-recipes` test `the_schema_for_editors_is_current` failed because `recipes/schema.json` lacked `gemini` in the step `agent` enum after the Gemini agent was added. I regenerated it with `cargo xtask recipe-schema` (one line added); no code changed."
  - "Only targeted tests ran: `cargo test -p craftcrew-core skills` (8), `cargo test -p craftcrew-recipes` (11 + 11), `cargo test -p craftcrew --test recipes` (11). The full `cargo xtask ci` is left to stepnotch's check."
---

## What I did
- **`skills/creative-review/reference.md`**
  - New criterion **7 Typography**, after Readability, criterion 1:
    - 5 means: the planned fonts with no fallback; at most two families; one dominant level of hierarchy; over footage Regular or heavier with an outline, shadow or panel; captions in one style; all caps with letter spacing; no lone word on a headline's last line and no stranded word at a line end;
    - Look at: text zoomed in (frames or `app_screenshot`), the app's missing-fonts check when the file is open in it (`typography` › Per app), and `brand.json`.
  - **Brand** now says "colors from `brand.json` (fonts as in Typography)", so fonts are scored only once (criterion 2).
  - The overall score is the average of the 13 criteria, leaving out the ones that don't apply and saying so.
  - Template (criterion 3): a Typography example row, the rule "one row per criterion, all 13 in order (n/a with the reason)", and a concrete typography fix example (font, weight, size, panel).
- **`skills/creative-review/SKILL.md`**
  - New step **3. Fonts**, criterion 4:
    - when the file is CraftCrew's and opens in its app, run that app's missing-fonts check (VectorCraft and FigCraft `text.missingFonts`, EffectCraft `file.findMissing {what: "fonts"}`, FilmCraft `graphics.fonts.used`; from `typography` › Per app, `docs/APPS.md` › Fonts) and compare with `brand.json`;
    - otherwise judge by the letter shapes on zoomed frames and write that it is an estimate.
  - Step 5 says typography fixes name the font, weight, size and where the panel goes.
  - The `description` now lists typography.
- **Alignment** (criterion 5):
  - `recipes/creative-audit.toml`: the header comment lists typography. The prompt says "score every criterion" and names no count, so it needed no change.
  - `docs/GUIDE.md`: the `creative-review` list of criteria includes typography.
  - `recipes/schema.json` regenerated (see follow-ups).
- Tests: `craftcrew-core skills` 8 passed; `craftcrew-recipes` passed; `craftcrew --test recipes` 11 passed.
