---
schema_version: 1
iteration: 1
intent: initial
summary: Ugrađeni recepti resize-for-platforms (FigCraft, skill social-formats) i creative-audit ({{vars.app}}, standard, skill creative-review), sa testovima strukture i dry run-a i dokumentacijom.
created_at: '2026-10-16T14:00:00.000Z'
criteria_met: [1, 2, 3]
follow_ups:
  - "Odstupanje od unita: resize-for-platforms koristi samo FigCraft (ne FigCraft + PhotoCraft), a creative-audit jednu aplikaciju iz `{{vars.app}}` (podrazumijevano FilmCraft) umjesto četiri. Razlog: korak recepta se preskače čim jedna od njegovih aplikacija nije instalirana, pa bi korak sa više aplikacija rijetko radio."
  - "creative-audit je u standard režimu, ne read: izvoz kadrova piše u folder zadatka, a read režim to ne dozvoljava (unit je to i predvidio)."
  - "Recepti nisu pokrenuti sa pravim agentom i aplikacijama; provjereni su validacijom i dry run-om."
---

## Šta je urađeno

- `recipes/resize-for-platforms.toml`: varijable `source` (obavezna), `campaign`, `platforms`
  (podrazumijevano feed, reel, story, TikTok, YouTube thumbnail, LinkedIn); jedan agent korak u
  FigCraft-u (`mode = "single"`) koji koristi skill `social-formats` (i `brand-kit`), frame po
  formatu sa novim rasporedom, safe zone, izvoz u folder zadatka kao
  `{{vars.campaign}}_<platform>-<placement>_<w>x<h>.<ext>`, screenshot svakog formata, tabela.
- `recipes/creative-audit.toml`: varijable `file` (obavezna), `app` (podrazumijevano `filmcraft`)
  i `placement`; jedan agent korak u `{{vars.app}}`, `permission = "standard"`, skill
  `creative-review`, kadrovi u `review/`, ocjene, tri izmjene, `review-<file name>.md`, original
  se ne mijenja.
- Oba u `crates/recipes/src/catalog.rs` › `BUILTIN`; prompt nosi dovoljno i bez skilla.
- Testovi: `crates/recipes/tests/recipes.rs::the_marketing_recipes_follow_their_skills`
  (struktura, skill u promptu, obavezne varijable), postojeći `the_built_in_recipes_are_valid`
  (bez grešaka i upozorenja, isto kao na disku), `apps/craftcrew/tests/recipes.rs::the_marketing_recipes_dry_run`
  (dry run bez preskakanja kad su FigCraft i FilmCraft instalirani, režim Standard, ništa nije
  pokrenuto); spisak imena recepata u postojećem testu dopunjen. `recipes/schema.json` se nije
  promijenio (`cargo xtask recipe-schema`).
- Dokumentacija: `docs/GUIDE.md` (§ 8 Recipes: tabela i primjeri), `docs/ARCHITECTURE.md`
  (ugrađeni recepti i pravilo o preskakanju koraka).
