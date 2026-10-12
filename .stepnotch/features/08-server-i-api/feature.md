---
schema_version: 1
id: 49fa82f1-51bb-46e2-8b40-be7c4578fd7b
slug: server-i-api
title: Server i API
order: 8
status: pending
plan: 02-faza-2-kontrolna-tabla
---

## Server i API

`ork serve` pokreće lokalni server (samo 127.0.0.1) koji drži jedan TaskRunner, nudi HTTP API i WebSocket stream događaja. CLI postaje klijent kad server radi. Sve i dalje radi samo preko pretplata (CLI procesi `claude`/`codex`).
