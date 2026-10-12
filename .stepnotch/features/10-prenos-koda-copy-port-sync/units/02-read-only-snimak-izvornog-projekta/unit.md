---
schema_version: 1
id: 318bd144-76b1-4a35-8f34-f12ffaab0eb5
slug: read-only-snimak-izvornog-projekta
title: Read-only snimak izvornog projekta
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `createSourceSnapshot(project)` pravi `git worktree add --detach` u
    `~/.orkestar/snapshots/<projekat>/<sha>` i postavlja ga samo za čitanje
  - Pokušaj upisa u snimak pada (test)
  - >-
    Isti SHA ponovo koristi postojeći snimak; `ork gc` briše snimke nekorišćene
    7 dana
priority: normal
tags:
  - faza-3
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
Kod `port`/`sync` agent čita izvorni projekat. Čak i u dangerous režimu izvor ne sme da se ošteti — zato agent dobija read-only snimak umesto pravog foldera.

## What to do
1. `src/core/snapshot.ts`: kreiranje (`git worktree add --detach`), `chmod -R a-w` (osim `.git` pokazivača), evidencija poslednje upotrebe.
2. Integracija u `ork gc`.

## Details
U snimku nema `target/`, pa agenti ne treba da kompajliraju izvor (read-only to sprečava).

## Out of scope
Samo portovanje.
