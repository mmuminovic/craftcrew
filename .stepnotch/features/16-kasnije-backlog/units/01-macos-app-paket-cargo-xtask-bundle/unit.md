---
schema_version: 1
id: 5ec2ef34-d1e6-452b-b04e-a89ad0144e72
slug: macos-app-paket-cargo-xtask-bundle
title: macOS .app paket (cargo xtask bundle)
order: 1
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `cargo xtask bundle` pravi `Orkestar.app` sa ikonicom i ugrađenim `ork`
    binarom
  - >-
    Aplikacija pokrenuta iz Finder-a pronalazi `claude` i `codex` (PATH iz login
    shell-a)
priority: normal
tags:
  - kasnije
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Orkestar kao prava macOS aplikacija u Applications/Dock-u, kao ostale Craft aplikacije.

## What to do
1. `cargo xtask bundle` po uzoru na `vectorcraft/xtask/src/bundle.rs` (samo čitanje).
2. Aplikacije pokrenute iz Finder-a nemaju PATH iz shell-a — pri startu učitaj PATH preko `$SHELL -lc 'echo $PATH'` ili ga podesi u config.toml.

## Details
Ikonica mora biti originalna (bez tuđih asseta).

## Out of scope
Potpisivanje i notarizacija.
