---
schema_version: 1
id: 178e6030-de9d-4986-b245-28a08532be11
slug: upravljanje-aplikacijama-preko-mcp-a
title: Upravljanje aplikacijama preko MCP-a
order: 12
status: pending
plan: 03-faza-3-prenos-koda-i-mcp-hub
---

## Upravljanje aplikacijama preko MCP-a

designcraft, lightcraft i vectorcraft imaju `crates/mcp` (`<projekat>-mcp`) sa alatima za upravljanje samom aplikacijom (`file.open`, `app.export`, `develop.set`, `artboard.new`…), sa stdio i SSE/HTTP transportom. Orkestar ih registruje i prosleđuje, pa agenti i recepti mogu da rade i nad sadržajem, ne samo nad kodom.
