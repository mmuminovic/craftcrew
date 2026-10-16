---
schema_version: 1
iteration: 1
intent: initial
summary: Skill campaign-pack - popis najnovijih verzija, deliverables/<platform>/ izvezeni iz projekata pod finalnim imenima, source/ sa projektima, posteri, contact sheet (FigCraft/DesignCraft PDF) i README.md isporuke; ništa se ne briše ni ne piše preko; registrovan u BUILTIN.
created_at: '2026-10-16T13:40:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Kopije u deliverables/ se prave ponovnim izvozom iz projekata (agent u standard režimu nema shell za kopiranje binarnih fajlova; `transfer` pravi novi fajl sa generisanim imenom); acceptance je tražio „preko transfer/exporta“ — korišten je export."
  - "Skill nije isproban sa pravim agentom i aplikacijama."
---

## Šta je urađeno

- `skills/campaign-pack/SKILL.md`: popis onoga što je sesija napravila (najnovija verzija, šta
  nedostaje), struktura `deliverables/<platform>/`, `source/`, `review/`, `README.md`,
  `contact-sheet.pdf`; finalni fajlovi ponovo izvezeni iz projekata pod finalnim imenima bez `-vN`
  (FigCraft `file.export`, PhotoCraft `app.save`, VectorCraft `document.export`, EffectCraft render
  queue, FilmCraft `file.exportMedia`), zauzeto ime → stani i reci; projekti sačuvani u `source/`
  (`file.saveAs`), ništa se ne briše; posteri za video; contact sheet (FigCraft
  `file.exportFramesPdf` ili DesignCraft `file.exportPdf`); `README.md` po šablonu sa tabelom i
  „Missing“; provjera.
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
