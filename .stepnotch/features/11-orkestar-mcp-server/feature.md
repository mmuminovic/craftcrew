---
schema_version: 1
id: 32d10333-9948-4b4c-be4d-2413e228d1c4
slug: orkestar-mcp-server
title: Orkestar MCP server
order: 11
status: pending
plan: 03-faza-3-prenos-koda-i-mcp-hub
---

## Orkestar MCP server

Orkestar se izlaže kao MCP server (`ork mcp`, stdio) koji se registruje u Claude Code i Codex. Tako svaka obična sesija bilo kog agenta može da vidi sve projekte, čita i pretražuje ih, pokreće zadatke i pita drugog agenta — npr. „pogledaj kako photocraft radi brush i reci Codexu da to uradi u lightcraft-u“. Implementacija je ručno pisan JSON-RPC 2.0, po uzoru na `vectorcraft/crates/mcp`.
