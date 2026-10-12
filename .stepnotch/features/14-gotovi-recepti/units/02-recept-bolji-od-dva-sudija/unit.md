---
schema_version: 1
id: 5032bff1-9d09-43f6-9a36-690ab2faf4b5
slug: recept-bolji-od-dva-sudija
title: 'Recept: bolji od dva + sudija'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `recipes/bolji-od-dva.toml`: Claude i Codex paralelno u odvojenim
    worktree-ovima, provera za oba, sudija (read, vidi oba diff-a i rezultate
    provera) vraća JSON `{ winner: "a" | "b" | "merge", reasons, merge_plan? }`
  - >-
    `ork recipe pick <run_id> a|b|merge` (i IPC metoda): a/b označava pobednika
    (gubitnik ide u Discarded), merge pravi novi zadatak koji spaja rešenja po
    planu
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Isti zadatak rade oba agenta; bira se bolje rešenje.

## What to do
1. Recept: koraci `a` (Claude) i `b` (Codex) bez međusobne zavisnosti, svaki `worktree = "new"`; `check_a`/`check_b` (`kind = "run"`, komanda provere projekta); `judge` zavisi od svih, `permission = "read"`, `read` obuhvata oba worktree-a, `output = "json"`.
2. Komanda/metoda za izbor pobednika.

## Details
Sudija je podesiv (`vars.judge`, podrazumevano Claude). „merge“ pokreće običan agent zadatak u novom worktree-u sa oba diff-a i planom sudije u promptu.

## Out of scope
UI (ekran izvršavanja recepta).
