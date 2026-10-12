---
schema_version: 1
id: 08f510bd-b886-4311-93e1-e1565d057689
slug: prenos-izme-u-aplikacija
title: Prenos između aplikacija
order: 12
status: in_progress
plan: 04-faza-4-prenos-i-kombinacije
---

## Prenos između aplikacija

Prebacivanje ide preko foldera `~/Orkestar/razmena`: jedna aplikacija izvozi, druga uvozi ili postavlja u dokument. Komande za otvaranje/izvoz/uvoz su različite u svakoj aplikaciji, pa Orkestar ima mali adapter po aplikaciji (iz `docs/APLIKACIJE.md`) koji se pri radu proverava protiv `engine.commands` instalirane verzije. Ako komanda ne postoji, prenos radi agent.
