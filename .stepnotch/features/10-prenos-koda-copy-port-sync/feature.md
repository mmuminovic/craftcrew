---
schema_version: 1
id: 029a541f-0d89-4b48-81b5-54a06cdb5317
slug: prenos-koda-copy-port-sync
title: 'Prenos koda (copy, port, sync)'
order: 10
status: pending
plan: 03-faza-3-prenos-koda-i-mcp-hub
---

## Prenos koda (copy, port, sync)

Crate-ovi istog imena u ArtCraft projektima su nezavisne implementacije (npr. `color`: 889 linija u lightcraft-u, 7358 u vectorcraft-u), a paketi se zovu `<projekat>-<crate>`. Prenos zato ima tri nivoa: `copy` (deterministički, bez AI), `port` (agent prilagođava kod odredištu) i `sync` (isti popravak u više projekata). Izvor je uvek zaštićen read-only snimkom; odredište radi u worktree-u kao običan zadatak.
