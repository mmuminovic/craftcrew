---
schema_version: 1
id: c383c91e-4292-44b2-8760-75532ae596cc
slug: recept-bolji-od-dva-sudija
title: 'Recept: bolji od dva + sudija'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `recipes/bolji-od-dva.yaml`: Claude i Codex paralelno u odvojenim
    worktree-ovima, provera za oba, sudija (read, vidi oba diff-a i rezultate
    provera) vraća JSON `{ winner: "a" | "b" | "merge", reasons, merge_plan? }`
  - >-
    Korisnik bira pobednika (CLI/UI); izbor „merge“ pravi novi zadatak koji
    spaja rešenja po planu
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
1. `recipes/bolji-od-dva.yaml`: koraci `a` (Claude) i `b` (Codex) bez međusobne zavisnosti, svaki `worktree: new`; `check_a`/`check_b` (`kind: run`, komanda provere projekta); `judge` zavisi od svih, `permission: read`, `read` obuhvata oba worktree-a, `output: json`.
2. `ork recipe pick <runId> a|b|merge` + akcija u API-ju: `a`/`b` označava pobednika (gubitnik ide u `discarded`), `merge` pravi novi zadatak.

## Details
Sudija je podesiv (`vars.judge`, podrazumevano Claude).

## Out of scope
Ne pravi novi mehanizam za merge — „merge“ izbor pokreće običan agent zadatak (`kind: "agent"`) u novom worktree-u sa oba diff-a i planom sudije u promptu.
