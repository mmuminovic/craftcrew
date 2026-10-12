---
schema_version: 1
id: 2bf0ac77-3ea6-4ffb-a47f-8f56ee340dd9
slug: motor-recepata
title: Motor recepata
order: 13
status: pending
plan: 04-faza-4-recepti-i-kombinacije
---

## Motor recepata

Recept je TOML fajl sa koracima (agent, projekat, režim dozvola — uključujući „Dangerously skip permissions“ po koraku, prompt ili shell komanda), zavisnostima i prosleđivanjem izlaza između koraka. Ugrađeni recepti su u `recipes/`, korisnički u `~/.orkestar/recipes/`. Izvršava ih `orkestar-recipes` u daemonu.
