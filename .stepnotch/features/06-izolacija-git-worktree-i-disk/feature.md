---
schema_version: 1
id: 96932bdf-ad08-4942-8d1d-39ad9fca1746
slug: izolacija-git-worktree-i-disk
title: Izolacija (git worktree) i disk
order: 6
status: pending
plan: 01-faza-1-jezgro-cli
---

## Izolacija (git worktree) i disk

Svaki zadatak radi u svom git worktree-u (van ciljnog repoa, u `~/.orkestar/worktrees/`) na grani `ork/<id>-<slug>`, pa paralelni agenti ne smetaju jedni drugima, a `main` ciljnog projekta se ne menja dok korisnik ne izabere „Spoji“. Ciljni projekti su veliki Rust workspace-ovi (`target/` 20–29 GB), pa se disk mora čuvati.
