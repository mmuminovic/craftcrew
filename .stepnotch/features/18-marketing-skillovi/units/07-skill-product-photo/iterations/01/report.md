---
schema_version: 1
iteration: 1
intent: initial
summary: Skill product-photo - set u LightCraft-u (biblioteka u folderu sesije, referentna fotografija, kopiranje podešavanja, izvoz), pozadina, sjena, retuš i master PSD u PhotoCraft-u, kropovi po kanalu, contact sheet; originali se ne mijenjaju; registrovan u BUILTIN.
created_at: '2026-10-16T13:25:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Komande za kopiranje podešavanja u LightCraft-u i za selekciju objekta u PhotoCraft-u nisu imenovane u docs/APPS.md; skill ih traži preko `app_commands` (filteri \"sync copy settings preset\" i \"select subject mask\")."
  - "Skill nije isproban sa pravim agentom i aplikacijama."
---

## Šta je urađeno

- `skills/product-photo/SKILL.md`: pregled seta u LightCraft biblioteci u folderu sesije
  (`app.newLibrary`, `library.import` sa `mode: "copy"`), referentna fotografija i prava boja
  proizvoda, kopiranje podešavanja na ostale, izvoz (`app.export` sa `ids`, `format`, `dir`);
  u PhotoCraft-u (`app.open`) selekcija proizvoda, pozadina (bijela za shop, brend za mreže ili
  scena), kontaktna sjena, retuš bez mijenjanja proizvoda, master PSD (`app.save`); kropovi po
  kanalu (shop 2000×2000 ~85%, feed 1080×1350, story 1080×1920 u safe zoni, marketplace
  1000×1000); contact sheet (`export.contactSheet` ili FigCraft); imena
  `<product>_<channel>_<nn>.<ext>`, JPG ~85 sRGB; checklista; tabela na kraju.
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
