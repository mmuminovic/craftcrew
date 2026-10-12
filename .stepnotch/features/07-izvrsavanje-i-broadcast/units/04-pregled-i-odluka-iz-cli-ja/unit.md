---
schema_version: 1
id: 324e76a9-7057-4a80-a039-5cc077fd11cc
slug: pregled-i-odluka-iz-cli-ja
title: Pregled i odluka iz CLI-ja
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork tasks`, `ork show`, `ork diff [--stat]`, `ork merge`, `ork discard`,
    `ork continue`, `ork cancel` rade nad privremenim repoima sa `fake-agent`
  - >-
    `ork merge --batch <id> --only-passing` spaja samo zadatke serije sa prošlom
    proverom
  - >-
    `ork continue <id> "<prompt>"` nastavlja ISTU sesiju (Claude `--resume`,
    Codex `exec resume`) u istom worktree-u
  - >-
    `ork review <id> --by codex|claude` pravi novi read-only zadatak u istom
    worktree-u koji pregleda diff i čuva tekst pregleda
priority: normal
tags:
  - faza-1
  - cli
estimate: null
depends_on: []
checks: []
---

## Context
Posle broadcast-a korisnik pregleda rezultate i odlučuje šta ide u main.

## What to do
1. `ork tasks [--state …] [--batch id] [--project p]` tabela.
2. `ork show <id>`: prompt, projekat, agent, režim (crveno ako je dangerous), stanje, vremena, završni tekst, statistika izmena, provera.
3. `ork diff <id> [--stat]` (boje u TTY-u).
4. `ork merge <id> [--squash|--merge]`, `ork merge --batch <id> [--only-passing]`, `ork discard <id>`.
5. `ork continue <id> "<prompt>" [PermissionArgs]` — podrazumevano isti režim kao ranije.
6. `ork cancel <id> | --all`.
7. `ork review <id> --by <agent>`: prompt za pregled sa diff-om, režim `read`, rezultat u `final_text` novog zadatka (`kind = review`, `parent_task_id`).
8. ID se može skratiti na jedinstveni prefiks.

## Details
Merge nikad ne koristi `--force` i nikad ne radi push.

## Out of scope
Desktop aplikacija.
