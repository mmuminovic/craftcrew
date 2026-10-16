---
schema_version: 1
iteration: 1
intent: initial
summary: Skill promo-video - brief i script.md tabela, struktura hook/problem/proizvod/dokaz/CTA za 15/30/60 s, gradnja u EffectCraft i FilmCraft (titlovi iz .srt), checklista i isporuka MP4 + poster; registrovan u BUILTIN.
created_at: '2026-10-16T12:15:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Komande za tekstualne slojeve i animaciju u EffectCraft-u nisu imenovane u docs/APPS.md; skill ih traži preko `app_commands` (filter \"text layer key\")."
  - "Skill nije isproban sa pravim agentom i aplikacijama."
---

## Šta je urađeno

- `skills/promo-video/SKILL.md`: brief (proizvod, publika, poruka, CTA, platforme iz
  `social-formats`, brend iz `brand-kit`, materijal), `script.md` kao tabela, struktura 15 s
  (hook 0–2 s bez logo intro-a, problem, proizvod, dokaz, CTA i end card) i šta dodaju 30/60 s,
  pravila za tekst na ekranu; gradnja u EffectCraft (`file.newProject`, `comp.new`, `file.import`,
  `renderQueue.add` + `renderQueue.render`) i FilmCraft (`file.newSequence`, `file.import`,
  `timeline.place`, `captions.import` iz `.srt`, `file.exportMedia` sa `wait: true`), uz provjeru
  `app_commands`; ritam rezova i zvuk (−14 LUFS, radi i bez zvuka); checklista sa kadrovima na
  0/1/2/3 s i kraju; isporuka `<campaign>_<platform>-<placement>_<length>s_<w>x<h>.mp4`, poster
  PNG po verziji, sačuvan projekat; `creative-review` za dublju provjeru.
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
