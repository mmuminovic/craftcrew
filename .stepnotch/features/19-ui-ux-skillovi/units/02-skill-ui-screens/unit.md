---
schema_version: 1
id: ee34ca5e-a4d6-40df-a216-41b0b23ae4ee
slug: skill-ui-screens
title: Skill ui-screens
order: 2
status: done
current_iteration: 2
unit_base: 470f559aa43487c609021cac798959f4bc6ea82e
git_base: 470f559aa43487c609021cac798959f4bc6ea82e
acceptance:
  - >-
    `skills/ui-screens/SKILL.md`: tok od briefa do handoffa u FigCraft-u — brief
    (proizvod, korisnici, glavni zadaci), korisnički tokovi i spisak ekrana,
    wireframe (šablon `wireframe-kit` ili sivi blokovi), hi-fi ekrani od design
    systema (`ui-design-system`) sa auto layoutom i instancama komponenti, sva
    stanja (prazno, učitavanje, greška, uspjeh), responsive/veličine, prototip
    (veze između ekrana), Dev Mode handoff (`devStatus: readyForDev`,
    anotacije), izvoz PNG po ekranu i `flows.png`
  - >-
    Referentni fajlovi po tipu proizvoda, svaki sa veličinama/breakpointima,
    obaveznim ekranima i obrascima, i čestim greškama: `website.md` (landing,
    marketing site: 1440/1024/768/390, hero, sekcije, CTA, footer), `web-app.md`
    (SaaS/dashboard: navigacija, tabele, filteri, gustina, prazna stanja),
    `desktop-app.md` (macOS i Windows konvencije, prozori, meniji, prečice),
    `mobile-app.md` (iOS HIG i Material 3: 393×852 / 412×915, safe area, tab
    bar, gestovi, 44 pt / 48 dp), `ecommerce.md` (lista proizvoda, stranica
    proizvoda, korpa, checkout, povjerenje), `productivity.md` (liste, editori,
    prečice, onboarding, sinhronizacija)
  - >-
    SKILL.md kaže koji referentni fajl pročitati za koji tip (samo onaj koji
    treba) i upućuje na sve preko relativnih putanja; imena izlaza
    `<product>_<flow>_<nn>-<screen>_<w>x<h>.png`; checklista (dosljednost,
    stanja, kontrast, dodirne površine, tekst iz stvarnog sadržaja a ne lorem
    ipsum gdje je moguće)
  - >-
    Registrovan u `BUILTIN` (svi fajlovi), prolazi test ispravnosti skillova;
    red u `docs/GUIDE.md` 6.8
priority: normal
tags:
  - skills
  - ui-ux
  - figcraft
estimate: null
depends_on:
  - e5c7dae7-6711-44d8-a76b-34b92e74832b
checks:
  - bash .stepnotch/ci-linux.sh lint
  - bash .stepnotch/ci-linux.sh test
---

## Context
Glavni UI/UX skill: ekrani i tokovi za website, web app, desktop app, mobile app, e-commerce i
productivity aplikacije u FigCraft-u. Isti postupak za sve tipove; pravila svakog tipa su u
zasebnom referentnom fajlu da agent čita samo ono što mu treba. Koristi design system iz skilla
`ui-design-system` (ako ga nema, napravi ga prvo tim skillom), brend iz `brand-kit`.

## What to do
1. `skills/ui-screens/SKILL.md` prema acceptance 1 i 3.
2. Šest referentnih fajlova prema acceptance 2.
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
- Veličine uređaja i konvencije platformi napisati kao „as of 2026-10“ uz uputu da agent kaže šta
  je pretpostavio.
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; nema API-ja; testovi bez pretplate i
  pravih aplikacija; nema `unwrap`/`expect`/`panic!` u isporučenom kodu; sve na engleskom.
- Provjere na ovoj mašini: `.stepnotch/ci-linux.sh lint` i `test` (macOS-only testovi preskočeni).
- Grana `skills-marketing`; commit, bez pusha.

## Out of scope
Design system (`ui-design-system`), audit (`ux-review`), kod aplikacije (skill dizajnira, ne
programira; Dev Mode kod je samo za handoff).
