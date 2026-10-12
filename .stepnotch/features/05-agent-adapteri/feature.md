---
schema_version: 1
id: f45e030b-d4e9-494a-bd01-1db9c07ddbc2
slug: agent-adapteri
title: Agent adapteri
order: 5
status: pending
plan: 01-faza-1-jezgro-cli
---

## Agent adapteri

Jedan trait za oba agenta. Adapteri pokreću lokalne CLI procese (`claude -p …`, `codex exec …`) preko `spawn_agent_process` (očišćeno okruženje — samo pretplata) i prevode njihov JSON izlaz u `AgentEvent` iz `orkestar-proto`. Testovi koriste `fake-agent`, nikad prave CLI-jeve.
