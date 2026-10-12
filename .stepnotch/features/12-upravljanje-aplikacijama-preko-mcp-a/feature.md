---
schema_version: 1
id: 43c8b9bf-93cf-4777-8c42-516c6a6da08e
slug: upravljanje-aplikacijama-preko-mcp-a
title: Upravljanje aplikacijama preko MCP-a
order: 12
status: pending
plan: 03-faza-3-prenos-koda-i-mcp-hub
---

## Upravljanje aplikacijama preko MCP-a

designcraft, lightcraft i vectorcraft imaju `crates/mcp` (`<projekat>-mcp`) sa alatima za upravljanje samom aplikacijom (`file.open`, `app.export`, `develop.set`, `artboard.new`…), a Craft aplikacije imaju i kontrolni kanal (JSON linije na 127.0.0.1:7979). Orkestar ih registruje i prosleđuje, pa agenti i recepti mogu da rade i nad sadržajem, ne samo nad kodom.
