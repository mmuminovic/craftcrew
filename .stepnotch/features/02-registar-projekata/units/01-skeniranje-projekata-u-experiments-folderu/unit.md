---
schema_version: 1
id: 769d0e15-c00c-49cb-876d-dd115f2b690c
slug: skeniranje-projekata-u-experiments-folderu
title: Skeniranje projekata u experiments folderu
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Test sa privremenim folderom (2 git repoa + 1 obični folder) pronalazi tačno
    2 projekta
  - >-
    Na ovoj mašini `ork projects scan` pronalazi svih 6 *craft projekata, a ne
    pronalazi sam `orkestar` repo
  - >-
    `ork projects list` pokazuje da photocraft nema CLAUDE.md i da designcraft,
    lightcraft i vectorcraft imaju MCP crate
  - Ponovno skeniranje čuva oznake koje je korisnik ručno dodao
priority: normal
tags:
  - faza-1
  - registar
estimate: null
depends_on: []
checks: []
---

## Context
Ciljni projekti su git repoi direktno u folderima iz `config.projectRoots` (podrazumevano `~/Desktop/experiments`). Crate-ovi istog imena postoje u više projekata, ali su nezavisne implementacije sa paketima `<projekat>-<crate>` (npr. `photocraft-color`) — registar to mora da zna da bi kasnije portovanje radilo.

## What to do
1. `src/core/registry.ts` → `scanProjects(roots)`: za svaki direktni podfolder sa `.git`:
   - `name` (ime foldera), `path`, trenutna grana, HEAD commit, `dirty` (`git status --porcelain`)
   - `hasClaudeMd`, `hasAgentsMd`
   - `isCargoWorkspace` (`Cargo.toml` sadrži `[workspace]`)
   - `crates`: za svaki folder u `crates/` → `{ dir, packageName }` (ime iz `crates/<x>/Cargo.toml`, ključ `name` u `[package]`)
   - `apps`: imena foldera u `apps/`
   - `hasMcpCrate`: postoji `crates/mcp`
   - automatske oznake: `rust`, `ima-mcp`, `bez-claude-md`
2. Preskoči sam Orkestar repo (uporedi realpath sa korenom ovog repoa).
3. Upis u tabelu `projects` (upsert po putanji); ručne oznake se čuvaju, automatske osvežavaju.
4. CLI: `ork projects scan`, `ork projects list [--json]` — tabela: ime, grana, čist/prljav, broj crate-ova, CLAUDE.md, AGENTS.md, MCP, oznake.

## Details
- Git pozivi isključivo preko `execFile('git', ['-C', path, ...])`, nikad shell.
- Ne čitaj `target/` (20–29 GB) — skeniranje mora biti brzo (< 2 s za 6 projekata).

## Out of scope
Ručna podešavanja po projektu i selektori (sledeći task).
