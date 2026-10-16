---
schema_version: 1
iteration: 1
intent: initial
summary: Skill ui-design-system - FigCraft design system iz brenda (varijable boja Light/Dark po semantičkim ulogama, stilovi teksta, razmaci, radijusi, sjene, komponente sa varijantama i stanjima), checklista WCAG AA i dodirnih površina; reference.md sa tokenima i spiskom komponenti; registrovan u BUILTIN.
created_at: '2026-10-16T19:00:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Imena FigCraft komandi (variable.createCollection, variable.addMode, variable.create, variable.set, variable.bind, variable.setMode, style.create, style.apply, component.create, component.addVariant, component.combineVariants, component.addProperty, instance.create, file.newFromTemplate) su iz FigCraft repoa 0.6.0 (crates/engine); parametri nisu provjereni na pravoj aplikaciji, zato skill traži provjeru sa app_commands."
  - "Skill nije isproban sa pravim agentom i FigCraft-om (FigCraft nije u smoke testu)."
---

## Šta je urađeno

- `skills/ui-design-system/SKILL.md`: kada (postoji `design-system.figcraft` → koristi i dopuni;
  ne postoji → napravi), koraci u FigCraft-u (šablon `design-system` ili prazan fajl; kolekcija
  `Color` sa modovima Light/Dark i varijablom po ulozi; stilovi teksta; varijable razmaka i
  radijusa i effect stilovi za sjene; komponente sa auto layoutom, varijantama i svojstvima, sve
  vezano za varijable i stilove; provjera oba moda; `design-system.figcraft` i
  `design-system.png`), pravilo da ekrani koriste samo instance i tokene, checklista (WCAG AA
  4.5:1 i 3:1, sva stanja i vidljiv fokus, dodirne površine 44 pt / 48 dp / 24 px, imena, bez
  sirovih boja).
- `skills/ui-design-system/reference.md`: uloge boja sa tipičnim Light/Dark vrijednostima,
  tipografska skala, razmaci na 4-pt mreži, radijusi, sjene, tabela komponenti (varijante,
  veličine, stanja).
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
