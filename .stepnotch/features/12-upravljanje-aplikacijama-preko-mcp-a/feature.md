---
schema_version: 1
id: 43c8b9bf-93cf-4777-8c42-516c6a6da08e
slug: upravljanje-aplikacijama-preko-mcp-a
title: 'Upravljanje aplikacijama (instalirane i iz koda)'
order: 12
status: pending
plan: 03-faza-3-prenos-koda-i-mcp-hub
---

## Upravljanje aplikacijama (instalirane i iz koda)

Svih 6 Craft aplikacija ima kontrolni kanal (JSON linije na 127.0.0.1, opisan u `docs/control-protocol.md` svakog repoa) i `<app>-cli mcp` (MCP server koji radi headless ili se povezuje na pokrenutu aplikaciju). Aplikacije instalirane iz DMG-a (na ovoj mašini `/Applications/VectorCraft.app` 0.9.0 i `/Applications/PhotoCraft.app` 0.7.0) imaju kontrolni kanal ugrađen, ali macOS `.app` ne sadrži `-cli` (on je poseban zip u release-u). Zato Orkestar primarno radi sa **instaliranim aplikacijama preko kontrolnog kanala — bez koda, bez `cargo`-a i bez CLI-ja** — a `-cli mcp` koristi samo ako ga nađe. Podrazumevani portovi: vectorcraft 7979, designcraft 7979 (sudar, Orkestar dodeljuje drugi), lightcraft 7980, photocraft 7878 (traži token), filmcraft 9876, effectcraft 9877.
