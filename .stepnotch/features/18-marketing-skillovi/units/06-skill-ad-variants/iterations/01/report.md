---
schema_version: 1
iteration: 1
intent: initial
summary: Skill ad-variants - kontrola a i varijante sa jednom promjenom (naslov, vizual, CTA, raspored, boja) i hipotezom, izrada u FigCraft-u (komponenta + override) ili PhotoCraft-u (grupe slojeva), imena _<varijanta>_ i variants.csv; registrovan u BUILTIN.
created_at: '2026-10-16T13:00:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Komande za komponente i varijante u FigCraft-u nisu imenovane u docs/APPS.md; skill ih traži preko `app_commands` (filter \"component variant\")."
  - "Skill nije isproban sa pravim agentom i aplikacijama."
---

## Šta je urađeno

- `skills/ad-variants/SKILL.md`: kontrola `a` (korisnikov oglas ili napravljen sa `brand-kit` i
  `social-formats`), redoslijed varijabli po vjerovatnom uticaju, 3–5 varijanti sa hipotezom, sve
  ostalo isto; izrada u FigCraft-u (master kao komponenta, instanca po varijanti sa overrideom,
  `file.export` po frameu) ili PhotoCraft-u (grupe slojeva, `app.save` kopija), svaka varijanta u
  svakoj veličini; imena `<campaign>_<platform>-<placement>_<variant>_<w>x<h>.<ext>`, primjer
  `variants.csv` (variant, file, changes, value, hypothesis), checklista (tačno jedna razlika,
  provjera jedna pored druge), preporuka šta prvo testirati.
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
