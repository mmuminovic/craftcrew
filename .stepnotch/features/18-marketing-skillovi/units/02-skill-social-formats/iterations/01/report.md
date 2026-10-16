---
schema_version: 1
iteration: 1
intent: initial
summary: Skill social-formats (postupak jedan master → svi formati, safe zone, checklista) i reference.md sa dimenzijama, safe zonama i postavkama izvoza po platformi; registrovan u BUILTIN.
created_at: '2026-10-16T11:45:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Dimenzije i safe zone su iz opšte poznatih preporuka platformi (stanje 2026-10), nisu provjerene na izvoru ovdje; skill traži da agent u sažetku kaže koje je koristio i da korisnikova novija specifikacija ima prednost."
  - "Skill nije isproban sa pravim agentom i aplikacijama."
---

## Šta je urađeno

- `skills/social-formats/SKILL.md`: koji formati, `brand.json` ako postoji, jedan master pa svaki
  format kao poseban frame/dokument sa novim rasporedom (FigCraft `frame.create` + `file.export`
  po frameu, VectorCraft artboardi, PhotoCraft `file.new`, EffectCraft `comp.new` + render queue,
  FilmCraft `file.newSequence` + `file.exportMedia`, uz provjeru `app_commands`), safe zone,
  pregled svakog formata `app_screenshot`-om, imena
  `<campaign>_<platform>-<placement>_<w>x<h>.<ext>` i `-v2`, checklista, tabela na kraju.
- `skills/social-formats/reference.md` (as of 2026-10): vertikalni video i stories (Reels, Stories,
  TikTok, Shorts, Facebook Reels) sa safe zonama i zajedničkom safe zonom, feed formati (Instagram
  4:5/1:1 uz napomenu o 3:4 mreži profila, Facebook, LinkedIn, X, Pinterest), horizontalni video i
  YouTube thumbnail, coveri (Facebook, LinkedIn, X, YouTube banner) sa safe zonama, postavke izvoza
  za slike i video (H.264, 30 fps, bitrate, AAC, −14 LUFS, titlovi).
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
