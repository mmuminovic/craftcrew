---
schema_version: 1
iteration: 1
intent: initial
summary: Skill creative-review - audit slike/videa sa kadrovima u pravilnim razmacima, devet kriterija ocijenjenih 1-5, tri najvažnije izmjene i review-<fajl>.md po šablonu; registrovan u BUILTIN.
created_at: '2026-10-16T12:00:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "EffectCraft nema poznatu komandu sa parametrom vremena za `comp.saveFrameAs`; skill traži od agenta da komandu za pomjeranje vremena nađe sa `app_commands` (filter \"time frame\")."
  - "Skill nije isproban sa pravim agentom i aplikacijama."
---

## Šta je urađeno

- `skills/creative-review/SKILL.md`: svrha i pretpostavke (platforma, cilj, publika), `brand.json`
  i `social-formats` kao mjerilo; za sliku `app_screenshot` u punoj veličini i umanjeno na
  telefon; za video kadrovi u `review/` na 0, 1, 2, 3 s pa svake 2–3 s i zadnji (FilmCraft
  `file.exportFrame` sa `time`, EffectCraft pomjeranje vremena + `comp.saveFrameAs`), ocjene sa
  obrazloženjem po kadru/vremenu, tri konkretne izmjene po uticaju, `review-<fajl>.md`, original se
  ne mijenja (izmjene samo na zahtjev, kao `-v2`).
- `skills/creative-review/reference.md`: devet kriterija (hook, poruka, čitljivost sa kontrastom
  4.5:1, safe zone i format, tempo, bez zvuka, brend, CTA, tehnika) sa opisom ocjene 5 i gdje
  gledati; šablon izvještaja.
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
