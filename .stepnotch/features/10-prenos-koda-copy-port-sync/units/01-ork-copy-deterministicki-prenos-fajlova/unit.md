---
schema_version: 1
id: 7816cbe2-6682-4a6e-b84e-87d61fe796a4
slug: ork-copy-deterministicki-prenos-fajlova
title: 'ork copy: deterministički prenos fajlova'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork copy photocraft:assets/icons/*.svg vectorcraft:assets/icons` pravi
    zadatak sa worktree-om odredišta, kopira, commit-uje i čeka pregled
  - >-
    Uvek se isključuju .git/, target/, .env*, *.pem, *.key, id_*, fajlovi veći
    od 10 MB i fajlovi koje git ne prati
  - >-
    Postojeći fajl u odredištu se preskače osim uz `--overwrite`, i to se navodi
    u izveštaju
  - Rezultat se spaja/odbacuje kao bilo koji drugi zadatak
priority: normal
tags:
  - faza-3
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
Prenos asseta, fixture-a i dokumentacije ne treba AI — mora biti brz i predvidiv.

## What to do
1. Migracija: tabela `transfers(id, task_id, mode, src_project, src_spec, dst_project, dst_spec, details_json, created_at)`.
2. `ork copy <src>:<putanja|glob> <dst>[:<folder>] [--overwrite] [--rename od=do]`: spisak fajlova preko `git ls-files -z` u izvoru + `globset`; kopiranje u worktree odredišta; autocommit; zadatak `kind = copy` → `NeedsReview`.
3. IPC metoda `copy` za aplikaciju.

## Details
Craft repoi imaju pravilo da svaki asset ima red u `ASSETS.md` — u izveštaju zadatka napomeni korisniku da proveri `ASSETS.md` odredišta kada kopira assete.

## Out of scope
AI portovanje.
