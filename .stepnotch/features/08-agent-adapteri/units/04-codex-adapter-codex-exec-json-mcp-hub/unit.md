---
schema_version: 1
id: 8b9318ee-e723-4f04-b81a-35e2f84c4295
slug: codex-adapter-codex-exec-json-mcp-hub
title: 'Codex adapter (codex exec --json, MCP hub)'
order: 4
status: done
current_iteration: 1
unit_base: 2dac2b7fc3db7b7a63125d0dcba8129caf894531
git_base: 2dac2b7fc3db7b7a63125d0dcba8129caf894531
acceptance:
  - >-
    argv: `exec --json -C <folder zadatka> --add-dir ~/Orkestar/razmena` +
    flagovi režima + `-c mcp_servers.orkestar.command="<ork>"` + `-c
    mcp_servers.orkestar.args=["mcp","--task","<id>"]` + opcioni `-m` + `-`
    (prompt sa stdin-a); uputstvo Orkestra je na početku prompta
  - >-
    Nastavak: `exec resume <thread_id> --json` + `-c sandbox_mode=…` (ili
    dangerous flag) + ista MCP konfiguracija, proces se pokreće sa cwd = folder
    zadatka
  - 'Fixture testovi: success, mcp-tools, error, limit'
  - >-
    Sintaksa `-c mcp_servers…` je potvrđena na instaliranom Codex-u (npr. `codex
    mcp list` sa istim `-c` prikazuje server) i zapisana u komentar
priority: normal
tags:
  - faza-2
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Codex radi bez interfejsa (`codex exec`) sa ChatGPT pretplatom; MCP server se zadaje kroz `-c` konfiguraciju, bez menjanja korisnikovog `~/.codex/config.toml`.

## What to do
`orkestar-agents::codex`:
1. `build_command(opts)` po kriterijumima; `CODEX_FORCE_CHATGPT_ARGS` ako je podržano.
2. Parser: `thread.started` → `SessionStarted`; `agent_message` → `Text`; `mcp_tool_call` → `ToolCall`/`ToolResult` (+ `Screenshot` za `app_screenshot`); `turn.completed` → `Usage` + `Done` sa poslednjom porukom; `turn.failed`/`error` → kroz `detect_limit`, inače `Error` + `Done { ok: false }`.
3. `max_turns`: broji stavke i prekini proces ako se pređe limit.

## Details
Ako `-c` za `mcp_servers` ne radi na ovoj verziji, alternativa je privremeni `CODEX_HOME` sa kopijom korisnikove prijave — tada obavezno proveri da prijava ostaje ChatGPT i zapiši odluku.

## Out of scope
Runner.
