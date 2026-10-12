---
schema_version: 1
id: f3aeb7f2-ed5a-4a20-86b3-c54538b682d1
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
  - >-
    Konflikt pri spajanju se prekida (`git merge --abort`/reset) i main ostaje
    nepromenjen, uz jasnu poruku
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
`src/core/worktree.ts`:
1. `create({ project, taskId, prompt, baseRef = "HEAD" })` → putanja `~/.orkestar/worktrees/<projekat>/<taskId>`, grana `ork/<taskId>-<slug>` (slug iz prompta, ascii kebab ≤ 40), `git worktree add -b <grana> <putanja> <base>`; vrati i base commit.
2. `autocommit(task)`: `git add -A` + commit „ork: <prva linija prompta>“ sa trailer-om `Orkestar-Task: <id>`; ako nema izmena, ništa.
3. `diff(task, { stat? })`: `git diff <base>...<grana>` (+ `--numstat` za statistiku).
4. `merge(task, { strategy: "squash" | "merge" })` (podrazumevano iz `config.mergeStrategy`): u trenutnu granu projekta; pri konfliktu sve vrati i vrati grešku.
5. `discard(task)`: `git worktree remove --force` + `git branch -D`.
6. `list()`, `prune()` (`git worktree prune` u svim projektima).

## Details
Sve preko `execFile('git', …)`. Worktree-ovi su van ciljnih repoa, pa u njima ne treba menjati `.gitignore`.

## Out of scope
Disk zaštita i sccache (sledeći task); `--in-place`.
