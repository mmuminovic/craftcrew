---
schema_version: 1
id: 564b4525-cfae-4523-84e3-25c6b638f314
slug: ugradjeni-skillovi-u-radnom-folderu-agenta
title: Ugrađeni skillovi u radnom folderu agenta
order: 1
status: done
current_iteration: 1
unit_base: 46cc58dc5ef681dc05fd8f7841693bb159080431
git_base: 46cc58dc5ef681dc05fd8f7841693bb159080431
acceptance:
  - >-
    `skills/` u repou i `crates/core/src/skills.rs`: ugrađeni skillovi ugrađeni
    u binarku (`include_str!`), korisnički iz `~/.craftcrew/skills/`; korisnički
    sa istim imenom zamjenjuje ugrađeni
  - >-
    Prije starta agenta (runner) izabrani skillovi se kopiraju u `<radni
    folder>/.claude/skills/<ime>/` sa markerom `.craftcrew-managed`; CraftCrew
    osvježava samo svoje kopije, tuđe skillove u folderu ne dira, a isključene
    svoje briše
  - >-
    Claude: `Skill` je u `--allowedTools` u režimima read/standard/auto (tabela
    u `crates/agents/src/permissions.rs` i `docs/ARCHITECTURE.md`); Codex:
    instrukcije dobijaju odjeljak `## Skills` sa imenom, opisom i putanjom do
    `SKILL.md` svakog skilla
  - >-
    Fajlovi u `.claude/` se ne prikazuju u spisku fajlova sesije/zadatka (UI)
    niti u rezultatima zadatka
  - >-
    Test sa `fake-agent`: skillovi stignu u folder sesije, Claude dobija `Skill`
    u dozvoljenim alatima, Codex dobija spisak u stdin-u; test koji za svaki
    ugrađeni skill provjerava frontmatter (`name` = folder, ≤ 64 znaka,
    `description` ≤ 1024) i da pominje samo postojeće CraftCrew alate
  - >-
    `config.toml`: `[skills] disabled = []` (imena isključena po defaultu), u
    `KEYS`, u šablonu konfiguracije i u Settings ekranu; `docs/ARCHITECTURE.md`
    (odjeljak Skills) i `docs/GUIDE.md`
priority: normal
tags:
  - skills
  - core
  - agents
estimate: null
depends_on: []
checks:
  - bash .stepnotch/ci-linux.sh lint
  - bash .stepnotch/ci-linux.sh test
---

## Context
CraftCrew pokreće agente kao `claude`/`codex` CLI u radnom folderu zadatka (za sesiju: folder sesije
`~/CraftCrew/sessions/<id>/`, vidi `docs/ARCHITECTURE.md` › Sessions). Claude Code sam učitava
projektne skillove iz `<cwd>/.claude/skills/<ime>/SKILL.md` i bira ih po opisu. Ovaj unit pravi
mehanizam; skillove same pišu uniti feature-a „Marketing skillovi“. Da bi mehanizam imao šta da
nosi i test imao šta da provjeri, ovaj unit dodaje jedan minimalni skill `craftcrew-basics`
(kako se radi kroz CraftCrew alate: `apps_list` → `app_commands` sa `filter` → `app_execute` →
`app_screenshot`, fajlovi u folderu sesije, `transfer` između aplikacija).

## What to do
1. Folder `skills/` u korijenu repoa (kao `recipes/`), sa `skills/README.md` (format, pravila: bez
   skripti, samo CraftCrew alati) i `skills/craftcrew-basics/SKILL.md`.
2. `crates/core/src/skills.rs`: `pub struct Skill { name, description, files: Vec<(String, String)> }`
   (relativna putanja → sadržaj), `BUILTIN` (statički spisak sa `include_str!` za svaki fajl),
   `load(paths) -> Vec<Skill>` (ugrađeni + korisnički iz `Dir`/`~/.craftcrew/skills/`, korisnički
   isto ime zamjenjuje ugrađeni; neispravan korisnički skill se preskače uz `log::warn!`),
   `parse_frontmatter`, `install(dir, &[Skill])` i `index_text(dir, &[Skill])` za Codex.
3. `install`: za svaki skill `<dir>/.claude/skills/<name>/` sa fajlovima i praznim markerom
   `.craftcrew-managed`; postojeći folder sa markerom se prepiše, bez markera ostaje (korisnikov);
   folder sa markerom čiji skill više nije izabran se briše. Greške pisanja se loguju i ne ruše
   zadatak (zadatak radi i bez skillova).
4. Runner (`crates/daemon/src/runner.rs`, gdje se slažu instrukcije i radni folder): prije starta
   agenta pozvati `install` za izabrane skillove (svi učitani minus `skills.disabled`; izbor po
   sesiji dolazi u sljedećem unitu — ovdje ostaviti jedno mjesto `selected_skills(task)`).
   Za Codex dodati `index_text` u instrukcije (kao `session_context`).
5. `crates/agents/src/permissions.rs`: `Skill` u `--allowedTools` za read/standard/auto (ne mijenja
   ništa drugo; dangerous ionako dozvoljava sve). Ažurirati tabelu u doc komentaru i
   `docs/ARCHITECTURE.md`.
6. UI: `list_files` (`crates/ui-egui/src/task_detail.rs`) preskače `.claude` (i ostale skrivene
   foldere); isto za fajlove u rezultatu zadatka gdje se listaju.
7. `crates/core/src/config.rs`: `[skills] disabled` (lista imena), `KEYS`, šablon, test
   `keys_match_the_config_struct`; Settings ekran prikazuje spisak sa kvačicama.

## Details
- `prompts/agent.md` ne mijenjati osim jednog reda pod „How you work“: „Skills in `.claude/skills`
  describe how to do common jobs well; use them when the task fits.“
- Testovi: `crates/core` jedinični (frontmatter, install: marker, tuđi folder ostaje, isključeni se
  briše), `apps/craftcrew/tests/` integracioni sa `fake-agent` (`FAKE_ARGS_OUT` daje argv i stdin;
  provjeriti `.claude/skills/craftcrew-basics/SKILL.md` u folderu sesije, `Skill` posle
  `--allowedTools`, za Codex `## Skills` u stdin-u). Test „svaki ugrađeni skill je ispravan“
  iterira `BUILTIN`, pa ga kasniji skillovi automatski prolaze.
- Imena alata za provjeru: iz `craftcrew_core::hub::tool_definitions` (`name` polja) — test traži
  `` `ime_alata` `` u tekstu i odbija nepoznata imena u obliku `app_*`/`apps_*`.
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; nema API-ja (samo `claude`/`codex` CLI);
  testovi koriste `fake-agent`/`fake-craft` i privremene `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`;
  nema `unwrap`/`expect`/`panic!` u isporučenom kodu; sav kod, tekst UI-ja i CLI-ja na engleskom.
- `cargo xtask ci` mora proći (na Linuxu `craftcrew-app` ne može da se izgradi: tamo
  `cargo test --workspace --exclude craftcrew-app`, clippy, `cargo xtask layers`, `cargo xtask no-api`).
- Rad je na grani `skills-marketing`; commit, bez pusha.

## Out of scope
Izbor skillova po sesiji (IPC, CLI, UI) — sljedeći unit. Sami marketing skillovi — feature 18.
