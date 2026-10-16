---
schema_version: 1
iteration: 1
intent: initial
summary: Skill brand-kit (SKILL.md + reference.md sa šemom brand.json), registrovan u BUILTIN; testovi skillova više ne zavise od broja ugrađenih.
created_at: '2026-10-16T11:30:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Skill nije isproban sa pravim agentom i aplikacijama (testovi provjeravaju samo format i alate)."
---

## Šta je urađeno

- `skills/brand-kit/SKILL.md`: kada se koristi (postoji `brand.json` → koristi ga; ne postoji →
  napravi ga prvi), koraci (materijal, verzije logotipa u VectorCraft/PhotoCraft, boje čitane
  preko `app_call` + `document.inspect` u VectorCraft/DesignCraft/FigCraft ili sa
  `app_screenshot` za raster, uloge boja u HEX, fontovi provjereni sa `app_commands` filter
  `"font"` i rezervni font umjesto izmišljenog, ton, pravila), `brand-sheet.png` kao provjera,
  kako ostali skillovi koriste `brand.json`, šta reći na kraju (šta je izmjereno, šta
  pretpostavljeno, šta nedostaje).
- `skills/brand-kit/reference.md`: šema i primjer `brand.json` (`colors` sa ulogama, `fonts`
  heading/body sa `fallback`, `logo` svijetla/tamna i puni/znak, `tone` sa `avoid` i `cta`,
  `rules` sa `clearspace` i `min_logo_px`, `assumptions`).
- Registrovan u `crates/core/src/skills.rs` › `BUILTIN`; `builtin()` sada vraća skillove po imenu
  (kao `load`).
- `docs/GUIDE.md` 6.8: spisak ugrađenih skillova.
- Testovi `the_users_skills_replace_built_in_ones` i `a_session_chooses_its_skills` više ne
  pretpostavljaju da postoji samo jedan ugrađeni skill.
