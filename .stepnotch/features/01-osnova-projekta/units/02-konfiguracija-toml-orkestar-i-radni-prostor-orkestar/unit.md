---
schema_version: 1
id: 69e5bf99-2deb-4695-8417-cc23b900f78f
slug: konfiguracija-toml-orkestar-i-radni-prostor-orkestar
title: 'Konfiguracija (TOML), ~/.orkestar i radni prostor ~/Orkestar'
order: 2
status: done
current_iteration: 1
unit_base: 5359d0a7e569471cb51f05f98ad540a50c7beb25
git_base: 5359d0a7e569471cb51f05f98ad540a50c7beb25
acceptance:
  - >-
    Bez postojećeg `config.toml` prvi poziv pravi fajl sa podrazumevanim
    vrednostima i komentarima u `ORKESTAR_HOME` (ili `~/.orkestar`), a radni
    prostor u `ORKESTAR_WORKSPACE` (ili `~/Orkestar`) sa `zadaci/` i `razmena/`
  - >-
    `ork config set default_permission dangerous` pa `ork config get
    default_permission` vraća `dangerous`, a komentari u fajlu ostaju
  - >-
    Neispravna vrednost se odbija uz poruku na srpskom koja navodi polje i
    dozvoljene vrednosti
  - Testovi koriste privremene `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE`
priority: normal
tags:
  - faza-1
  - osnova
estimate: null
depends_on: []
checks: []
---

## Context
Svi delovi Orkestra čitaju istu konfiguraciju. Interni podaci idu u `~/.orkestar/`, a ono što korisnik treba da vidi (rezultati zadataka, fajlovi za prebacivanje) u `~/Orkestar/`. Režim dozvola (uključujući „Dangerously skip permissions“) mora moći da bude i globalni podrazumevani izbor.

## What to do
1. `orkestar-proto`: `AgentKind` (`claude`, `codex`), `PermissionMode` (`read`, `standard`, `auto`, `dangerous`), `CraftApp` (`vectorcraft`, `photocraft`, `lightcraft`, `designcraft`, `effectcraft`, `filmcraft`), `RunMode` (`per_app`, `single`) sa serde `snake_case`, `FromStr`, `Display`.
2. `orkestar-core::paths`: `orkestar_home()` → `config.toml`, `orkestar.db`, `ork.sock`, `bin/`, `tokens/`, `stare-verzije/`, `cache/`, `logs/`, `prompts/`; `workspace_dir()` → `zadaci/`, `razmena/`, `snimci/`. Folderi se prave po potrebi; `~/.orkestar` sa pravima 0700.
3. `orkestar-core::config::Config` (serde, `#[serde(default)]`):
   - `app_dirs = ["/Applications", "~/Applications"]`, `install_dir = "/Applications"`
   - `[concurrency]` `global = 3`, `per_app = 1`, `claude = 2`, `codex = 2`
   - `default_agent = "claude"`, `default_mode = "per_app"`, `default_permission = "standard"`, `confirm_dangerous = true` (samo UI), `max_turns = 40`, `approval_timeout_s = 300`
   - `[apps.<ime>]` `control_port`, `token_file`, `automation_read_roots`, `automation_write_roots`, `default_permission`, `cli_path`
   - `[updates]` `check_every_hours = 6`, `release_url = "https://api.github.com/repos/storytold/{app}/releases/latest"` (u testovima lokalni `file://`), `keep_old_versions = 2`
   - `[ui]` `control_port = 7990`
4. `load_config()` (pravi fajl sa komentarima ako ne postoji), `save`, `get(key)` i `set(key, value)` po tačkastoj putanji preko `toml_edit` (čuva komentare); posle `set` validacija ponovnim parsiranjem, a greška vraća stari sadržaj.
5. CLI: `ork config get|set|path`.

## Details
Greške su tip iz `thiserror`; poruke korisniku na srpskom.

## Out of scope
Pokretanje aplikacija.
