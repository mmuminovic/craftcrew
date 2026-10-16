---
schema_version: 1
id: e5c7dae7-6711-44d8-a76b-34b92e74832b
slug: skill-ui-design-system
title: Skill ui-design-system
order: 1
status: done
current_iteration: 1
unit_base: fc390c97ba8b115c3ac14e80ea9c13d4253d3d06
git_base: fc390c97ba8b115c3ac14e80ea9c13d4253d3d06
acceptance:
  - >-
    `skills/ui-design-system/SKILL.md` + `reference.md`: od `brand.json` (ili
    korisnikovih boja/fontova) napraviti u FigCraft-u design system: varijable
    boja sa Light i Dark modom (semantičke uloge: `bg`, `surface`, `text`,
    `text-muted`, `primary`, `on-primary`, `border`, `success`, `warning`,
    `danger`), stilove teksta (tipografska skala), skalu razmaka (4/8 pt) i
    radijuse
  - >-
    Osnovne komponente sa varijantama i stanjima: dugme (primary/secondary/ghost
    × default/hover/pressed/disabled × veličine), input
    (default/focus/error/disabled), checkbox/radio/switch, kartica, navigacija
    (top bar, tab bar, sidebar), modal, toast, prazno stanje; auto layout u
    svakoj; početak od šablona `design-system` (`file.newFromTemplate`) kad
    odgovara
  - >-
    Checklista: kontrast WCAG AA (4.5:1 tekst, 3:1 velike i UI elementi) u oba
    moda, dodirne površine ≥ 44 pt / 48 dp, sva stanja postoje, nazivi
    komponenti i varijanti dosljedni; izlaz `design-system.figcraft` +
    `design-system.png` pregled u folderu sesije
  - >-
    Registrovan u `BUILTIN`, prolazi test ispravnosti skillova; red u
    `docs/GUIDE.md` 6.8
priority: normal
tags:
  - skills
  - ui-ux
  - figcraft
estimate: null
depends_on: []
checks:
  - bash .stepnotch/ci-linux.sh lint
  - bash .stepnotch/ci-linux.sh test
---

## Context
Prvi od tri UI/UX skilla za FigCraft (FigCraft: frames, auto layout, komponente i varijante,
stilovi, varijable sa modovima, prototipovi, Dev Mode). `ui-screens` (sljedeći unit) gradi ekrane
od ovog design systema; `ux-review` ga ocjenjuje. Brend dolazi iz skilla `brand-kit` (`brand.json`).

## What to do
1. `skills/ui-design-system/SKILL.md`: kada se koristi, koraci (brend → tokeni → varijable i
   stilovi → komponente → pregled), kako se koristi u ekranima, checklista, šta reći na kraju.
2. `skills/ui-design-system/reference.md`: šema tokena (imena varijabli i uloge, Light/Dark),
   tipografska skala (npr. 12/14/16/20/24/32/40 sa visinom reda), razmaci, radijusi, sjene,
   spisak komponenti sa varijantama i stanjima, minimalne veličine.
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
Ekrani (unit `ui-screens`), audit (unit `ux-review`).
