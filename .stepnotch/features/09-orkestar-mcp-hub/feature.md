---
schema_version: 1
id: 5b9b91dd-ca95-49dc-8407-44b92d9147c4
slug: orkestar-mcp-hub
title: Orkestar MCP hub
order: 9
status: in_progress
plan: 02-faza-2-ai-agenti
---

## Orkestar MCP hub

Agenti vide samo jedan MCP server: `orkestar`. `ork mcp --task <id>` je tanak stdio most ka daemon-u, a hub u daemon-u nudi alate ograničene na aplikacije zadatka, sprovodi politiku dozvola, traži odobrenja i beleži svaki poziv. Ako je instaliran zvanični `<app>-cli`, hub prosleđuje i njegove bogatije alate. Implementacija je ručno pisan JSON-RPC 2.0, po uzoru na `vectorcraft/crates/mcp`.
