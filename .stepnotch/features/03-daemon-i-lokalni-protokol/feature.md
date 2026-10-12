---
schema_version: 1
id: 094a11ae-3b15-4028-b02f-75069775a10b
slug: daemon-i-lokalni-protokol
title: Daemon i lokalni protokol
order: 3
status: pending
plan: 01-faza-1-temelj-i-aplikacije-cli
---

## Daemon i lokalni protokol

`ork daemon` je pozadinski proces koji drži sve veze sa ArtCraft aplikacijama, red zadataka i istoriju. CLI, desktop aplikacija i `ork mcp` su klijenti preko Unix socket-a `~/.orkestar/ork.sock` (prava 0600) sa JSON linijama — bez HTTP-a i bez tokena. CLI sam pokreće daemon ako ne radi.
