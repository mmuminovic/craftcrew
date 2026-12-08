---
schema_version: 1
iteration: 1
intent: initial
summary: Conversion screens reference in ui-screens, store listing text reference in app-store-assets, the template campaign-product-hunt-launch and the launch sizes in social-formats; each new file is listed in BUILTIN and linked from its SKILL.md. Commit b18f263 on crew/ext-skills-marketing.
created_at: 2026-12-08T00:45:11Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Product Hunt's limits are not all confirmed by the platform's own pages: the gallery size (1270 x 760) and the minimum of two images are on its help page; the tagline (60 characters) and the thumbnail (240 x 240) come from the two source skills and third-party guides; for the description its own pages give 260 and 500. The template and the reference use the safer 260 and tell the user to confirm on the submission form."
  - "The sources mention founder-skills' `cro-optimization`; I did not use it, so it is not credited. Founder-skills is credited only for the Product Hunt plan."
  - "Found while checking links: `skills/pdf-delivery/reference.md` is in `BUILTIN` but `pdf-delivery/SKILL.md` never links it (an agent may never read it). Not my area and not changed."
  - "The store sizes already in `skills/app-store-assets/reference.md` (iPhone 6.9 inch at 1320 x 2868) differ from the size in the `aso` source (1260 x 2736). I left the existing sizes alone; the image or apps area should confirm them in App Store Connect's current table."
---

## What was done

- **`skills/ui-screens/conversion.md`** (new). Rules for all five screens (one decision, value before the ask,
  honest ways out, the doubt answered at the button, every state), then per screen what it must have in order, the
  common mistakes and three ideas worth testing: pricing page, paywall (with when it appears and three kinds),
  popup / modal / banner / slide-in (which form for which goal, size, closing, frequency, consent, search
  engines), signup, first run. It says that prices, plans, limits and proof come from the user's material.
- **`skills/app-store-assets/listing.md`** (new). Apple's and Google's character limits per field and which fields
  search reads; what goes where; one message per screenshot (a table for frames 1 to last, 3–6 words a line,
  readable at 200 px); what gets a listing rejected or demoted, per store; the format of the delivered
  `listing.md` with a count beside every line; checks.
- **`templates/12-campaigns/11-campaign-product-hunt-launch.md`** (new, id `campaign-product-hunt-launch`,
  `plan_first: true`, six phases): the listing text with counted limits, the thumbnail, a five-image gallery, a
  45 s demo from real screen recordings, the link preview, announcement cards, posts and emails, and a run sheet
  for the day in `handoff.md`. Everything specific is a field. It forbids asking for votes in any text or image and
  never redraws the platform's logo or badges.
- **`skills/social-formats/reference.md`**: a new table "Launch and listing pages" (Product Hunt thumbnail,
  gallery and demo, the link preview, a repository social preview, a LinkedIn personal cover).
- **Wiring.** `ui-screens/SKILL.md` links `conversion.md`; `app-store-assets/SKILL.md` has a new section "The
  listing's text" linking `listing.md` and a checklist line. In `crates/core/src/skills.rs` both files are in
  their skills' file lists, and both skills now carry `NOTICE.md` (their new files point to it). A new test,
  `a_reference_file_is_linked_from_its_skill`, checks the reference files of this wave (`copywriting`,
  `web-images`, `ui-screens/conversion.md`, `app-store-assets/listing.md`): in the file list, linked from
  `SKILL.md`, and `NOTICE.md` present where a file refers to it.
- `skills/NOTICE.md` (my section): three entries (conversion, listing, the launch template and sizes).
  `templates/README.md`: the count of the category, 10 to 11. `docs/GUIDE.md`: two bullets extended, attribution.

## Decisions

- "A/B testing as a job" is out of scope, so each screen has three ideas worth testing and nothing on how to run
  a test.
- The template says `Product Hunt` by name, as other templates name the platform they are made for; the product,
  the maker, the audience, the offer, the channels and both languages are fields.
- The sources' advice on building a "support list" for votes is left out and replaced by the platform-safe rule
  (ask for a visit and feedback).

## Files

- `skills/ui-screens/conversion.md`, `skills/app-store-assets/listing.md`,
  `templates/12-campaigns/11-campaign-product-hunt-launch.md` (new)
- `skills/ui-screens/SKILL.md`, `skills/app-store-assets/SKILL.md`, `skills/social-formats/reference.md`,
  `skills/NOTICE.md`, `templates/README.md`, `docs/GUIDE.md`, `crates/core/src/skills.rs`

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core --all-targets -- -D warnings`: no warnings.
- `cargo test -p craftcrew-core`: 145 unit tests and 5 policy tests passed. Among them the skills tests
  (`every_built_in_skill_is_valid`, the new `a_reference_file_is_linked_from_its_skill`) and the templates tests
  (`every_builtin_template_is_valid_and_unique`: the new file is compiled in and names only built-in skills;
  `every_builtin_template_is_generic_and_follows_the_shape`: fields, section order, six phases, English, nothing
  of one job; `a_builtin_that_hands_prompts_to_an_ai_tool_says_so`).
- A first run failed the link rule by design of my own text (a parenthesis ending in a file name in
  `app-store-assets/SKILL.md` and in `NOTICE.md`); I reworded the three places and the tests pass.
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK.
- `cargo test -p craftcrew-daemon --lib templates` compiles and runs (no test of that name there); I found no
  test outside `craftcrew-core` that counts templates or skills.
- The template's numbers add up: the demo's parts are 3 + 5 + 27 + 5 + 5 = 45 s.
- Product Hunt's sizes and limits were looked up on the web once (see follow-ups).

## Not done

- No agent ran the template or the skills (that would spend the subscription), and nothing was made in an app.
- The full `cargo xtask ci` was not run (the manager runs it after the merge).
