---
schema_version: 1
id: 4d0edbe4-2a89-4399-9f1c-b6f390dbde25
slug: rezim-in-place-bez-worktree-a
title: Režim --in-place (bez worktree-a)
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - 'Zadatak sa `in_place` radi direktno u folderu projekta, bez nove grane'
  - 'Odbija se ako projekat ima nesačuvane izmene, osim uz `--force-dirty`'
  - >-
    U jednom projektu može raditi samo jedan in-place zadatak; kombinacija sa
    `--agent both` je zabranjena
  - >-
    „Odbaci“ za in-place zadatak radi `git stash push -u -m "ork discard <id>"`
    (može se povratiti)
priority: normal
tags:
  - faza-1
  - git
estimate: null
depends_on: []
checks: []
---

## Context
Za brze sitnice korisnik može da preskoči worktree. To je jedini režim u kome agent radi direktno u ciljnom repou, i samo kad ga korisnik izričito izabere.

## What to do
1. Opcija `in_place` u specifikaciji zadatka; runner preskače `worktree::create`.
2. Diff = `git diff` + nepraćeni fajlovi u projektu (u odnosu na HEAD pri startu).
3. „Spoji“ za in-place = označi zadatak kao prihvaćen (korisnik sam commit-uje) ili opcioni `ork commit <id>`.
4. „Odbaci“ = stash kao u kriterijumu.

## Details
Kombinacija in-place + dangerous je dozvoljena (korisnikov izbor), uz jaču poruku iz `danger_banner`.

## Out of scope
Prikaz u aplikaciji.
