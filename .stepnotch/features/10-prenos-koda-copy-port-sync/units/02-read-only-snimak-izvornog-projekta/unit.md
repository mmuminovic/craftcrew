---
schema_version: 1
id: 27c65cbb-110d-4d00-bb43-1130ee615cbf
slug: read-only-snimak-izvornog-projekta
title: Read-only snimak izvornog projekta
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `create_source_snapshot(project)` pravi `git worktree add --detach` u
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
1. `orkestar-core::snapshot`: kreiranje (`git worktree add --detach`), uklanjanje prava upisa (`std::fs::set_permissions` rekurzivno, osim `.git` pokazivača), evidencija poslednje upotrebe.
2. Integracija u `ork gc` (pre brisanja vrati prava upisa).

## Details
U snimku nema `target/`, pa agenti ne kompajliraju izvor (read-only to sprečava).

## Out of scope
Samo portovanje.
