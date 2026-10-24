---
schema_version: 1
iteration: 1
intent: initial
summary: Skill companions — every visual skill brings `typography` into what the agent gets (folder, Codex and Gemini lists) unless `[skills] disabled` names it; core and integration tests; README and ARCHITECTURE
created_at: 2026-10-25T00:50:00+02:00
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The UI note 'added for promo-video' on the Sessions screen is not done (the brief made it optional). It would need a new field on the IPC answer (e.g. `SessionSummary` or `SkillInfo` with the companion and the skill that brought it). Today the companion is in what the agent gets and in the daemon log ('task …: skill typography added for promo-video'); the session's own choice stays as chosen."
  - "The companion list also covers `ad-creative`, `graphic-design` and `carousel`, which aren't in the brief's list. They were added after the draft was written and also put text on images. A test checks that every name in `COMPANIONS` is a built-in skill."
  - "Only targeted tests ran: `cargo test -p craftcrew-core skills` (8) and `cargo test -p craftcrew --test skills` (3); fmt and clippy are clean on core, daemon and craftcrew. The full `cargo xtask ci` is left to stepnotch's check."
---

## What I did
- **`crates/core/src/skills.rs`:**
  - `COMPANIONS: &[(&str, &[&str])]` gives these visual skills the companion `typography`: social-formats, ad-variants, ad-creative, app-store-assets, product-photo, promo-video, campaign-pack, brand-kit, graphic-design, carousel, ui-design-system, ui-screens, ux-review and creative-review.
  - `companions_of(name)`.
  - `with_companions(chosen, all, disabled) -> (skills, added: [(companion, by)])`:
    - adds each chosen skill's companions once, after the chosen ones;
    - takes them from `all`, so a user's `typography` replaces the built-in one;
    - skips a companion that `disabled` names or that doesn't exist (no error).
- **`crates/daemon/src/runner.rs` `selected_skills`:** when a session chose its skills, the chosen ones get their companions (and each added one is logged). Without a choice, every enabled skill is given as before, `typography` included unless disabled. The same list goes to `install` (Claude's folder), `install_in` (Gemini) and `index_text` (Codex).
- **Tests:**
  - `skills::tests::a_visual_skill_brings_typography`: `["promo-video"]` gives promo-video and typography; every visual skill brings it; it is not added when disabled; no duplicates (chosen already, or brought by two skills); `voice-over` brings nothing; the user's own `typography` is the one given; with no `typography` at all, nothing and no error; `index_text` lists it.
  - `every_built_in_skill_is_valid`: also checks that `COMPANIONS` names only built-in skills.
  - `apps/craftcrew/tests/skills.rs::a_visual_skill_brings_typography`: a session with only `promo-video` gets `typography/` in `.claude/skills/` (the session's choice stays `["promo-video"]`); Codex's instructions list `typography`; after `config set skills.disabled typography` it is no longer in the folder.
- **Docs:** `skills/README.md` (one item on companions) and `docs/ARCHITECTURE.md` › Skills (a "Companions" item).
