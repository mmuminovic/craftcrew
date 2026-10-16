---
schema_version: 1
id: 4b1aaa79-3dc7-4a5e-8931-e499859548b1
slug: skill-ux-review
title: Skill ux-review
order: 3
status: done
current_iteration: 1
unit_base: 3b70fb747fafad7b4f5a70dc1140079bfff00039
git_base: 3b70fb747fafad7b4f5a70dc1140079bfff00039
acceptance:
  - >-
    `skills/ux-review/SKILL.md` + `reference.md`: UX audit dizajna u FigCraft-u,
    screenshotova ili postojećeg proizvoda (slike iz materijala) — pregled
    svakog ekrana (`app_screenshot` / FigCraft `screenshot`, umanjeno na stvarnu
    veličinu uređaja), provjera toka kroz ključne zadatke
  - >-
    Kriteriji ocijenjeni 1–5 sa obrazloženjem po ekranu: Nielsenovih 10
    heuristika (sažeto), pristupačnost (WCAG AA kontrast, veličina teksta,
    dodirne površine, fokus/stanja), dosljednost sa design systemom, hijerarhija
    i čitljivost, tok i broj koraka, stanja (prazno/greška/učitavanje), pravila
    platforme (iz referenci `ui-screens`)
  - >-
    Izlaz `ux-review-<ime>.md` u folderu sesije: ocjene, top 5 problema po
    ozbiljnosti (ekran, element, šta, zašto, prijedlog), brze pobjede; original
    se ne mijenja dok korisnik ne kaže (onda `-v2`)
  - >-
    Registrovan u `BUILTIN`, prolazi test ispravnosti skillova; red u
    `docs/GUIDE.md` 6.8
priority: normal
tags:
  - skills
  - ui-ux
  - figcraft
estimate: null
depends_on:
  - ee34ca5e-a4d6-40df-a216-41b0b23ae4ee
checks:
  - bash .stepnotch/ci-linux.sh lint
  - bash .stepnotch/ci-linux.sh test
---

## Context
Treći UI/UX skill: audit interfejsa, kao `creative-review` za marketing kreative, ali za UI/UX.
Koristi pravila tipova iz `ui-screens` (referentni fajlovi) i design system iz `ui-design-system`
kao mjerilo kad postoje.

## What to do
1. `skills/ux-review/SKILL.md` prema acceptance 1 i 3.
2. `skills/ux-review/reference.md`: kriteriji sa opisom ocjene 5 i gdje gledati, skala ozbiljnosti
   (kritično / veliko / malo / kozmetika), šablon izvještaja.
3. Registracija u `BUILTIN` i red u `docs/GUIDE.md`.

## Details
- Format kao postojeći skillovi (`skills/README.md`): `skills/<name>/SKILL.md` sa frontmatterom
  `name` (= folder) i `description` u jednom redu (≤ 1024 znaka: šta radi i **kada** ga koristiti),
  referentni fajlovi relativnom putanjom; na engleskom, kratko i operativno.
- Bez skripti i spoljnih programa: samo CraftCrew alati (`apps_list`, `app_commands`, `app_execute`,
  `app_call`, `app_inspect`, `app_screenshot`, `app_ui`, `transfer`, `workspace_info`) i zvanični
  `figcraft__…` alati kad postoje (iz `figcraft-cli mcp`: `run_command`, `batch`, `create_node`,
  `set_properties`, `inspect_document`, `get_node`, `export`, `screenshot` …).
- FigCraft komande navoditi kao primjere iz `docs/APPS.md` › FigCraft i FigCraft-ovog `docs/mcp.md`
  (šabloni `template.list` / `file.newFromTemplate` sa `mobile-app`, `landing-page`, `dashboard`,
  `design-system`, `wireframe-kit`; `frame.create`, `layout.add`, `component.create`,
  `instance.create`, `node.set` sa auto layout svojstvima `layout`, `gap`, `padding`, `sizingH`/
  `sizingV`; varijable sa Light/Dark modom; prototip veze; Dev Mode `devStatus` i generisani kod;
  `file.export`), uvijek uz „prvo provjeri sa `app_commands`“.
- Fajlovi u folderu sesije (`workspace_info`); verzije `-v2`, nikad preko postojećeg fajla.
- Ako postoji `brand.json` (skill `brand-kit`), koristi ga.
- Registrovati u `crates/core/src/skills.rs` › `BUILTIN` (svaki fajl sa `include_str!`); postojeći
  test `every_built_in_skill_is_valid` provjerava frontmatter, fajlove na koje se upućuje i alate.
- Red u `docs/GUIDE.md` § 6.8 (spisak ugrađenih skillova).
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; nema API-ja; testovi bez pretplate i
  pravih aplikacija; nema `unwrap`/`expect`/`panic!` u isporučenom kodu; sve na engleskom.
- Provjere na ovoj mašini: `.stepnotch/ci-linux.sh lint` i `test` (macOS-only testovi preskočeni).
- Grana `skills-marketing`; commit, bez pusha.

## Out of scope
Izmjene dizajna (samo na zahtjev, kao nova verzija), marketing kreative (`creative-review`).
