---
schema_version: 1
id: 3408b3d9-22f7-405a-883e-dc50dbcaee07
slug: worktreemanager-kreiranje-diff-spajanje-odbacivanje
title: 'WorktreeManager: kreiranje, diff, spajanje, odbacivanje'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Na privremenom repou: create → izmena → autocommit → diff → merge (squash)
    završava u main, a main je netaknut pre merge-a
  - 'Konflikt pri spajanju se prekida i main ostaje nepromenjen, uz jasnu poruku'
  - Odbacivanje briše worktree folder i granu
  - Spajanje odbija da radi ako ciljni projekat ima nesačuvane izmene
priority: normal
tags:
  - faza-1
  - git
estimate: null
depends_on: []
checks: []
---

## Context
Izolacija omogućava da više agenata (i oba agenta nad istim zadatkom) rade istovremeno na istom projektu.

## What to do
`orkestar-core::worktree`:
1. `create(project, task_id, prompt, base_ref)` → putanja `~/.orkestar/worktrees/<projekat>/<task_id>`, grana `ork/<task_id>-<slug>` (slug iz prompta, ascii kebab ≤ 40), `git worktree add -b <grana> <putanja> <base>`; vrati base commit.
2. `autocommit(task)`: `git add -A` + commit „ork: <prva linija prompta>“ sa trailer-om `Orkestar-Task: <id>`; bez izmena — ništa.
3. `diff(task, stat)`: `git diff <base>...<grana>` (+ `--numstat`).
4. `merge(task, strategy)` (`squash` | `merge`, podrazumevano iz config-a) u trenutnu granu projekta; pri konfliktu sve vrati (`git merge --abort` / `git reset --merge`) i vrati grešku.
5. `discard(task)`: `git worktree remove --force` + `git branch -D`.
6. `list()`, `prune()` (`git worktree prune` u svim projektima).

## Details
Git preko `Command`, nikad shell. Worktree-ovi su van ciljnih repoa, pa se njihov `.gitignore` ne menja.

## Out of scope
Disk zaštita i sccache (sledeći task); `--in-place`.
