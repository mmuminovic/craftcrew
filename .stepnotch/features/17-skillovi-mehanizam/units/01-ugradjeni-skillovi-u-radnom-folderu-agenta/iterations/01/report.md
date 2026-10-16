---
schema_version: 1
iteration: 1
intent: initial
summary: Skillovi se kopiraju u radni folder agenta (.claude/skills) sa markerom; Claude ih smije koristiti, Codex dobija spisak; [skills] disabled, skills.list i Settings › Skills.
created_at: '2026-10-16T10:30:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "Na pravom Claude Code-u nije provjereno da `Skill` u `--allowedTools` uz `--permission-mode plan` (read) i `auto` radi kako treba; provjeriti u `cargo xtask smoke` na Macu."
  - "Codex ne učitava skillove sam (koliko je poznato): dobija samo spisak sa putanjama i čita SKILL.md preko svog sandboxa."
  - "Settings › Skills je pregledan samo kroz kittest (bez GPU-a na ovoj mašini nema snimka ekrana)."
---

## Šta je urađeno

- `skills/` u repou: `README.md` (format i pravila: bez skripti, samo CraftCrew alati) i prvi
  skill `skills/craftcrew-basics/SKILL.md`.
- `crates/core/src/skills.rs`: `BUILTIN` (sa `include_str!`), `Skill`, `parse_frontmatter`
  (`name` ≤ 64, mala slova/cifre/crtice; `description` ≤ 1024, u jednom redu), `load` (ugrađeni +
  `~/.craftcrew/skills/<ime>/`, korisnički istog imena zamjenjuje ugrađeni, neispravni se preskaču
  uz upozorenje i vraćaju kao problemi), `enabled`, `install` (marker `.craftcrew-managed`; svoje
  kopije osvježava, svoje neizabrane briše, tuđe ne dira, putanje van foldera ne piše),
  `index_text` za Codex. Novi `Dir::Skills` (`~/.craftcrew/skills`).
- Runner (`crates/daemon/src/runner.rs`): prije starta agenta `selected_skills` (svi minus
  `skills.disabled`; jedno mjesto za izbor po sesiji u sljedećem unitu) → `install` u folder
  zadatka/sesije; za Codex `## Skills` u instrukcijama. Greška kopiranja se loguje, zadatak ide dalje.
- `crates/agents/src/permissions.rs`: `Skill` u dozvoljenim alatima Claude-a u read, standard i
  auto (dangerous ionako dozvoljava sve); tabela u doc komentaru i `docs/ARCHITECTURE.md`.
- `prompts/agent.md`: jedan red o skillovima pod „How you work“.
- `[skills] disabled = []` u `Config`, `KEYS`, šablonu `config.toml`.
- IPC `skills.list` (`SkillInfo {name, description, builtin, enabled}`), Settings ekran sa
  sekcijom Skills (kvačica po skillu → `config.set skills.disabled`).
- Fajlovi: UI `list_files` već preskače foldere sa tačkom (`.claude`), a ostala listanja (CLI
  `show`, rezultati recepata, MCP) listaju samo fajlove u korijenu foldera, pa `.claude/` ne vide.
  Integracioni test to provjerava preko `craftcrew show`.
- Dokumentacija: `docs/ARCHITECTURE.md` (§ Skills, folderi), `docs/GUIDE.md` (6.7, nova 6.8,
  Settings, Where things are).

## Testovi

- `crates/core/src/skills.rs`: frontmatter, install (marker, tuđi folder ostaje, isključeni se briše,
  osvježavanje, putanje van foldera), korisnički zamjenjuje ugrađeni, indeks za Codex i
  `every_built_in_skill_is_valid` (frontmatter, ime = folder, fajlovi na koje upućuje postoje,
  samo postojeći CraftCrew alati u obliku `app_*`/`apps_*`) — kasniji skillovi ga prolaze sami.
- `apps/craftcrew/tests/skills.rs` (fake-agent): skillovi u folderu sesije sa markerom, `Skill`
  posle `--allowedTools`, korisnički skill stigne, isključeni nestane, ručno stavljen ostaje, Codex
  dobija `## Skills` sa putanjom; `skills.list`.
- `crates/ui-egui/tests/settings_screen.rs`: sekcija Skills i `skills.disabled`.
- Ažurirani: tabela dozvola, argv Claude-a, spisak metoda daemona, spisak foldera u `paths`.
