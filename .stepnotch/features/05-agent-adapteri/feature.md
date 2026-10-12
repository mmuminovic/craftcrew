---
schema_version: 1
id: f4e23501-b75e-441a-bf50-b76a8136b210
slug: agent-adapteri
title: Agent adapteri
order: 5
status: pending
plan: 01-faza-1-jezgro-cli
---

## Agent adapteri

Jedan interfejs za oba agenta. Adapteri pokreću lokalne CLI procese (`claude -p …`, `codex exec …`) preko `spawnAgentProcess` (očišćeno okruženje — samo pretplata) i prevode njihov JSON izlaz u normalizovane `AgentEvent` događaje iz `docs/ARHITEKTURA.md`. Testovi koriste lažne binare, nikad prave CLI-jeve.
