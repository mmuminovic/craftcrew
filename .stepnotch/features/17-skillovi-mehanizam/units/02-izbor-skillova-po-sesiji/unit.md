---
schema_version: 1
id: 12e095e7-5d30-42fe-b475-1fabaaf28aaf
slug: izbor-skillova-po-sesiji
title: Izbor skillova po sesiji
order: 2
status: done
current_iteration: 1
unit_base: 1ccc35afa68ca8f451f271006cf26d1c47319cc9
git_base: 1ccc35afa68ca8f451f271006cf26d1c47319cc9
acceptance:
  - >-
    Migracija `008_session_skills.sql`: `sessions.skills` (JSON lista ili NULL =
    podrazumijevani iz konfiguracije); `Session` i `SessionSummary` ga nose
  - >-
    IPC `skills.list` (ime, opis, ugrađen/korisnički, uključen po defaultu) i
    `sessions.set_skills {id, skills}`; `sessions.send` prima opcioni `skills`
    za novu sesiju; runner koristi izbor sesije
  - >-
    CLI: `craftcrew skills list [--json]` i `craftcrew session send --skills
    a,b`
  - >-
    Sessions ekran: u zaglavlju sesije dugme „Skills · N“ sa popoverom (kvačica
    po skillu, opis na hover); za novu sesiju izbor ide uz prvu poruku;
    `egui_kittest` test
  - >-
    Integracioni test: sesija sa izabranim skillovima dobija samo njih u
    `.claude/skills/`, promjena izbora važi od sljedeće poruke; `docs/GUIDE.md`
    (Sessions › Skills)
priority: normal
tags:
  - skills
  - ui
  - cli
estimate: null
depends_on:
  - 564b4525-cfae-4523-84e3-25c6b638f314
checks:
  - bash .stepnotch/ci-linux.sh lint
  - bash .stepnotch/ci-linux.sh test
---

## Context
Prethodni unit kopira skillove u radni folder agenta (svi minus `skills.disabled`), sa jednim
mjestom `selected_skills(task)` u runneru. Korisnik želi da po sesiji bira koje skillove agent ima
(npr. samo `brand-kit` i `promo-video` za video kampanju).

## What to do
1. `crates/core/src/migrations/008_session_skills.sql` (registrovati u `db.rs`, ažurirati test sa
   spiskom kolona/tabela), `repo/sessions.rs`: `Session.skills: Option<Vec<String>>`,
   `set_session_skills`.
2. `crates/proto/src/ipc.rs`: `SkillInfo { name, description, builtin, default_on }`,
   `SessionSummary.skills: Option<Vec<String>>` (serde default/skip).
3. Daemon: `skills.list`, `sessions.set_skills` (nepoznato ime → greška sa spiskom poznatih),
   `sessions.send` sa `skills` za novu sesiju; dodati metode u `methods.rs` i u test spiska metoda.
   `selected_skills(task)`: izbor sesije ako postoji, inače podrazumijevani.
4. CLI (`apps/craftcrew/src/`): `skills list`, `session send --skills`.
5. UI (`crates/ui-egui`, samo `craftcrew-proto` + `craftcrew-ipc`): stanje skillova u `UiState`
   (učitano sa `skills.list`), dugme i popover na Sessions ekranu (`sessions_screen.rs`), akcija
   `SetSessionSkills`; za novu sesiju izbor se šalje uz `sessions.send`. Demo (`demo.rs`) dobija
   primjer.

## Details
- Promjena izbora važi od sljedeće poruke (trenutna se ne prekida).
- Kittest kao `crates/ui-egui/tests/sessions_screen.rs` (lažni daemon preko `craftcrew_ipc::Server`).
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; nema API-ja (samo `claude`/`codex` CLI);
  testovi koriste `fake-agent`/`fake-craft` i privremene `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`;
  nema `unwrap`/`expect`/`panic!` u isporučenom kodu; sav kod, tekst UI-ja i CLI-ja na engleskom.
- `cargo xtask ci` mora proći (na Linuxu `craftcrew-app` ne može da se izgradi: tamo
  `cargo test --workspace --exclude craftcrew-app`, clippy, `cargo xtask layers`, `cargo xtask no-api`).
- Rad je na grani `skills-marketing`; commit, bez pusha.

## Out of scope
Sadržaj skillova (feature 18).
