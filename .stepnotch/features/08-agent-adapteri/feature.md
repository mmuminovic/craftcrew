---
schema_version: 1
id: 9af87166-ed4a-45e4-a5a5-a0846c0deccd
slug: agent-adapteri
title: Agent adapteri
order: 8
status: in_progress
plan: 02-faza-2-ai-agenti
---

## Agent adapteri

Jedan trait za oba agenta. Adapteri pokreću lokalne CLI procese (`claude -p …`, `codex exec …`) preko `spawn_agent_process` (očišćeno okruženje — samo pretplata), daju im Orkestar MCP hub kao jedini MCP server i prevode njihov JSON izlaz u `AgentEvent`. Testovi koriste `fake-agent`, nikad prave CLI-jeve.
