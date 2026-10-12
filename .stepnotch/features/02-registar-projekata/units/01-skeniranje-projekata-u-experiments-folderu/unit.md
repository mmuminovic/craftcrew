---
schema_version: 1
id: bbbf2657-a792-4f1b-a6a2-109eda7d2594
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
  - >-
    Ponovno skeniranje čuva oznake koje je korisnik ručno dodao; skeniranje
    ništa ne menja u ciljnim repoima
priority: normal
tags:
  - faza-1
  - registar
estimate: null
depends_on: []
checks: []
---

## Context
Ciljni projekti su git repoi direktno u folderima iz `project_roots`. Crate-ovi istog imena postoje u više projekata, ali su nezavisne implementacije sa paketima `<projekat>-<crate>` (npr. `photocraft-color`) — registar to mora da zna da bi portovanje radilo.

## What to do
1. `orkestar-core::registry::scan_projects(roots)`: za svaki direktni podfolder sa `.git`:
   - `name`, `path`, trenutna grana, HEAD commit, `dirty` (`git status --porcelain`)
   - `has_claude_md`, `has_agents_md`
   - `is_cargo_workspace` (`Cargo.toml` ima `[workspace]`, parsiraj `toml` crate-om)
   - `crates`: za svaki folder u `crates/` → `{ dir, package_name }` (iz `crates/<x>/Cargo.toml`, `[package] name`)
   - `apps`: imena foldera u `apps/`
   - `has_mcp_crate`: postoji `crates/mcp`
   - automatske oznake: `rust`, `ima-mcp`, `bez-claude-md`
2. Preskoči sam Orkestar repo (uporedi kanonske putanje).
3. Upsert u tabelu `projects` po putanji; ručne oznake se čuvaju, automatske osvežavaju.
4. CLI: `ork projects scan`, `ork projects list [--json]` — tabela: ime, grana, čist/prljav, broj crate-ova, CLAUDE.md, AGENTS.md, MCP, oznake.

## Details
- Git isključivo preko `std::process::Command::new("git").arg("-C").arg(path)…`, nikad shell.
- Ne čitaj `target/` (20–29 GB) — skeniranje mora biti brzo (< 2 s za 6 projekata).

## Out of scope
Ručna podešavanja po projektu i selektori (sledeći task).
