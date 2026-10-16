---
schema_version: 1
iteration: 1
intent: initial
summary: Skill ux-review - UX/UI audit FigCraft dizajna, screenshotova ili proizvoda (pregled u stvarnoj veličini, prolazak kroz glavne zadatke, boje i veličine iz slojeva), 11 kriterija 1-5, problemi po ozbiljnosti sa popravkama, brze pobjede, ux-review-<name>.md; registrovan u BUILTIN.
created_at: '2026-10-16T19:45:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Skill nije isproban sa pravim agentom i FigCraft-om."
---

## Šta je urađeno

- `skills/ux-review/SKILL.md`: kontekst (tip, platforma, korisnici, zadaci; pravila tipa iz
  referenci `ui-screens`, design system iz `ui-design-system`), pregled svakog ekrana u stvarnoj
  veličini (FigCraft: `document.inspect` preko `app_call`, `app_screenshot` po frameu, boje i
  veličine iz `node.get`; screenshotovi otvoreni u FigCraft-u ili PhotoCraft-u), prolazak kroz
  glavne zadatke (`proto.preview`), provjera po kriterijima, ocjene sa dokazom, problemi po
  ozbiljnosti sa konkretnom popravkom, brze pobjede, `ux-review-<name>.md` i `review/`, bez
  izmjena dizajna osim na zahtjev (`-v2`).
- `skills/ux-review/reference.md`: 11 kriterija (Nielsenove heuristike sažete u 8, hijerarhija,
  pristupačnost sa WCAG AA, stanja, pravila platforme) sa opisom ocjene 5 i gdje gledati, skala
  ozbiljnosti, šablon izvještaja.
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
