---
schema_version: 1
id: 37d89242-fb8c-4021-8075-df7be79dcb93
slug: rust-i-disk-zastita-sccache-prag-diska-ork-gc
title: 'Rust i disk zaštita (sccache, prag diska, ork gc)'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Novi worktree se odbija ako je slobodno manje od `minFreeDiskGb`, uz poruku
    koliko je slobodno
  - >-
    `RUSTC_WRAPPER=sccache` se postavlja agentima i proverama samo ako je
    `sccache` u PATH-u i `useSccache` je uključen
  - >-
    `ork gc --dry-run` ispravno navodi worktree-ove završenih zadataka starije
    od `gcAfterDays` i siroče-foldere; `ork gc` ih briše i ispisuje oslobođeni
    prostor
priority: normal
tags:
  - faza-1
  - git
  - rust
estimate: null
depends_on: []
checks: []
---

## Context
Svaki worktree koji pokrene `cargo` pravi sopstveni `target/` (više GB). Bez kontrole disk se brzo puni. `sccache` deli keš kompajliranja između svih worktree-ova i projekata (trenutno NIJE instaliran na ovoj mašini — `ork doctor` savetuje `brew install sccache`).

## What to do
1. Pre `worktree.create`: `fs.statfs` za volumen `~/.orkestar`; poređenje sa `config.minFreeDiskGb`.
2. `agentEnvForWorktree(project)`: dodaje `RUSTC_WRAPPER=sccache` po uslovu; `CARGO_TARGET_DIR` ostaje podrazumevan (unutar worktree-a).
3. `ork gc [--dry-run] [--older-than <dani>]`: worktree-ovi zadataka u stanjima merged/discarded/failed/cancelled stariji od praga; folderi u `worktrees/` kojih nema u bazi; `git worktree prune` u svim projektima; zbir oslobođenog prostora.

## Details
Limit od 2 zadatka po projektu sprovodi red zadataka (`config.concurrency.perProject`).

## Out of scope
Red zadataka.
