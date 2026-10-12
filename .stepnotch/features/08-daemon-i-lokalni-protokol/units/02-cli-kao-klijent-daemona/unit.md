---
schema_version: 1
id: a547a222-ee4a-4f13-9781-fb0d8ccd958e
slug: cli-kao-klijent-daemona
title: CLI kao klijent daemona
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Kad daemon radi, `ork run/tasks/show/diff/merge/discard/continue/cancel` idu
    preko socket-a; kad ne radi, rade lokalno kao u Fazi 1
  - >-
    `ork run --detach` pokreće daemon ako treba i odmah vraća ID serije; `ork
    attach <serija|zadatak>` uživo prikazuje tok
  - Izlaz CLI-ja je isti u oba režima
priority: normal
tags:
  - faza-2
  - daemon
  - cli
estimate: null
depends_on: []
checks: []
---

## Context
Ako daemon radi, CLI ne sme pokretati sopstveni runner (dva reda bi se sudarala oko limita).

## What to do
1. Apstrakcija `Backend` (lokalni runner vs IPC klijent) za sve komande.
2. `--detach`, `ork attach`.

## Details
Otkrivanje daemona: postoji socket i `hello` uspeva.

## Out of scope
Desktop aplikacija.
