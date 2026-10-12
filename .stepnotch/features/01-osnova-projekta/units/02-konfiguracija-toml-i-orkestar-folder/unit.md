---
schema_version: 1
id: 52beed14-d85b-4aac-9f65-af51e9c9b559
slug: konfiguracija-toml-i-orkestar-folder
title: Konfiguracija (TOML) i ~/.orkestar folder
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Bez postojećeg `config.toml` prvi poziv pravi fajl sa podrazumevanim
    vrednostima i komentarima u `ORKESTAR_HOME` (ili `~/.orkestar`)
  - >-
    `ork config set default_permission dangerous` pa `ork config get
    default_permission` vraća `dangerous`, a komentari u fajlu ostaju
  - >-
    Neispravna vrednost (npr. `default_permission = "foo"`) se odbija uz poruku
    na srpskom koja navodi polje i dozvoljene vrednosti
  - Testovi koriste privremeni `ORKESTAR_HOME` i ne diraju pravi `~/.orkestar`
priority: normal
tags:
  - faza-1
  - osnova
estimate: null
depends_on: []
checks: []
---

## Context
Svi delovi Orkestra čitaju istu konfiguraciju i čuvaju podatke u `~/.orkestar/`. Režim dozvola (uključujući „Dangerously skip permissions“) mora moći da bude i globalni podrazumevani izbor korisnika. Craft repoi koriste TOML, pa i Orkestar.

## What to do
1. `orkestar-proto`: `AgentKind` (`claude`, `codex`) i `PermissionMode` (`read`, `standard`, `auto`, `dangerous`) sa serde `snake_case`, `FromStr` i `Display`.
2. `orkestar-core::paths`: `orkestar_home()` (= `ORKESTAR_HOME` ili `~/.orkestar`) i putanje `config.toml`, `orkestar.db`, `ork.sock`, `worktrees/`, `snapshots/`, `patches/`, `prompts/`, `recipes/`, `reports/`, `logs/`; folderi se prave po potrebi.
3. `orkestar-core::config::Config` (serde, `#[serde(default)]`):
   - `project_roots = ["~/Desktop/experiments"]` (tilda se proširuje)
   - `[concurrency]` `global = 3`, `per_project = 2`, `claude = 2`, `codex = 2`, `checks = 2`
   - `default_agent = "claude"`, `default_permission = "standard"`, `confirm_dangerous = true` (koristi ga samo UI), `max_turns = 40`, `min_free_disk_gb = 30`, `gc_after_days = 3`, `check_timeout_min = 20`, `use_sccache = true`, `merge_strategy = "squash"`
   - `standard_allowed_tools` = lista iz `docs/ARHITEKTURA.md`
   - `[projects.<ime>]` `tags`, `default_agent`, `default_permission`, `check_command`, `extra_allowed_tools`
   - `[mcp]` `allow_dangerous = false`, `allow_merge = false`, `default_permission = "standard"`, `max_depth = 2`
   - `[ui]` `control_port = 7990`
4. `load_config()` (pravi fajl sa komentarima ako ne postoji), `save`, `get(key)` i `set(key, value)` po tačkastoj putanji preko `toml_edit` (čuva komentare); posle `set` fajl se ponovo parsira u `Config` radi validacije, a greška vraća stari sadržaj.
5. CLI: `ork config get <ključ>`, `ork config set <ključ> <vrednost>`, `ork config path`.

## Details
Greške su tip iz `thiserror`; poruke korisniku na srpskom.

## Out of scope
`ork projects set` (poseban task).
