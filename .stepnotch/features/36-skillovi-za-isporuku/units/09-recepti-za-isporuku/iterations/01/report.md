---
schema_version: 1
iteration: 1
intent: initial
summary: "Four delivery recipes (pitch-deck, report-pack, proposal-pdf, product-render), tests, schema and docs; headless-only apps read the whole workspace so PdfCraft reaches earlier steps' files"
created_at: '2026-11-08T04:20:00.000Z'
criteria_met: [1, 2, 3]
follow_ups:
  - "The recipes were checked (`check`, dry runs through the existing tests) but not run with real agents and apps."
  - "Every step is an agent step in one app: the new apps' transfers without AI exist, but PdfCraft has none and the 3D chain needs judgement (label placement, shots), so files go through `{{steps.<id>.files}}` instead of transfer steps."
---

- `recipes/pitch-deck.toml` (DeckCraft deck → PdfCraft final PDF + email copy), `recipes/report-pack.toml` (GridCraft
  numbers from `input = {{vars.data}}` → DeckCraft deck charting exactly those numbers → PdfCraft combined PDF),
  `recipes/proposal-pdf.toml` (WordCraft proposal → PdfCraft), `recipes/product-render.toml` (SolidCraft model and
  MaterialCraft material in parallel → TextureCraft paint, label, GLB and renders → PhotoCraft finish). Each step is an
  agent in one app, `standard` mode, told which skill to follow but with enough in the prompt to work without it; the
  3D model step forbids `open_in_easyprint`, `send_to_slicer` and the agent chat.
- `craftcrew_recipes::catalog::BUILTIN` has the four; `recipes/schema.json` regenerated.
- Needed for these to work: a headless-only app (PdfCraft) now reads the whole workspace and writes only in its task
  folder (`official::headless_args_reading`, used by `headless_server` for `works_headless` apps), so a PdfCraft step
  reaches the PDFs earlier steps wrote in their own task folders. Test in `headless_arguments_per_app`.
- Tests: `crates/recipes/tests/recipes.rs` `the_delivery_recipes_follow_their_skills` (no errors, step ids, kinds,
  permission, the skill named in each prompt, `needs`); `apps/craftcrew/tests/recipes.rs` lists the new names.
- Docs: `docs/ARCHITECTURE.md` (built-in recipes, the read root of headless-only apps), `docs/GUIDE.md` (the recipes
  table and the new skills in the skills list).
