---
schema_version: 1
iteration: 1
intent: initial
summary: Skill app-store-assets - priča od 5-8 ekrana sa naslovima prednosti, izrada u FigCraft-u (frame po veličini, okvir uređaja, izvoz bez prozirnosti), feature graphic, app preview preko promo-video; reference.md sa veličinama App Store i Google Play; registrovan u BUILTIN.
created_at: '2026-10-16T12:45:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Veličine su iz poznatih zahtjeva App Store Connect i Play Console (stanje 2026-10), nisu provjerene na izvoru ovdje; skill traži od agenta da kaže koje je koristio i da korisnikove imaju prednost."
  - "Skill nije isproban sa pravim agentom i FigCraft-om."
---

## Šta je urađeno

- `skills/app-store-assets/SKILL.md`: plan seta (5–8 ekrana, jedan benefit po ekranu, naslov
  ≤ 6 riječi, samo prava UI aplikacije, brend iz `brand-kit`), izrada u FigCraft-u
  (`frame.create` po veličini, okvir uređaja, `file.import`/`file.placeImage`, veliki naslov,
  iPhone set pa iPad/Android kao novi raspored, feature graphic 1024×500, `file.export` po frameu,
  puna pozadina jer prozirnost nije dozvoljena, pregled umanjeno), app preview preko
  `promo-video`, imena `<platform>_<device>_<nn>.png` (i jezik), checklista, tabela na kraju.
- `skills/app-store-assets/reference.md`: App Store (iPhone 6.9" 1320×2868, 6.5", iPad 13",
  broj, format, app preview 886×1920) i Google Play (telefon, tableti, feature graphic, ikona
  512×512, promo video kao YouTube link).
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
