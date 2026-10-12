---
schema_version: 1
id: c3fd7537-2858-46cb-aa7d-6a95d8b7fb64
slug: orkestar-kao-macos-aplikacija-app-i-dmg
title: Orkestar kao macOS aplikacija (.app i DMG)
order: 1
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`cargo xtask bundle` pravi `Orkestar.app` (sa ugrađenim `ork`) i DMG'
  - >-
    Aplikacija pokrenuta iz Finder-a pronalazi `claude` i `codex` (PATH iz login
    shell-a ili iz config-a)
priority: normal
tags:
  - kasnije
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Orkestar instaliran isto kao ArtCraft aplikacije.

## What to do
`cargo xtask bundle` po uzoru na `vectorcraft/xtask/src/bundle.rs` (samo čitanje); PATH pri startu preko `$SHELL -lc 'echo $PATH'` ili iz config-a.

## Details
Ikonica mora biti originalna.

## Out of scope
Potpisivanje i notarizacija.
