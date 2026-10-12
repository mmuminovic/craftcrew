---
schema_version: 1
id: fa131a25-eaf9-444e-9d90-eec4e85a9a37
slug: claude-adapter-claude-p-stream-json-mcp-hub
title: 'Claude adapter (claude -p, stream-json, MCP hub)'
order: 3
status: done
current_iteration: 1
unit_base: f48e73ed8378e5b6ddb8cb75530fd7b6db3e7f03
git_base: f48e73ed8378e5b6ddb8cb75530fd7b6db3e7f03
acceptance:
  - >-
    argv: `-p --output-format stream-json --verbose` + flagovi režima +
    `--mcp-config <fajl>` (samo server `orkestar` → `ork mcp --task <id>`) +
    `--strict-mcp-config` + `--append-system-prompt-file` + `--add-dir
    ~/Orkestar/razmena` + opcioni `--model`; prompt na stdin-u
  - >-
    Nastavak sesije šalje `--resume <session_id>` i ne šalje ponovo
    `--append-system-prompt-file` (Claude ga čuva u sesiji)
  - >-
    Fixture testovi: success, mcp-tools (ToolCall/ToolResult; snimak ekrana →
    `Screenshot` događaj), max-turns (Done ok=false), limit (LimitReached)
  - '`fake-agent` potvrđuje da proces nije dobio nijednu API promenljivu'
priority: normal
tags:
  - faza-2
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Claude Code radi bez interfejsa (`claude -p`) sa korisnikovom pretplatom. U aplikacijama radi isključivo kroz Orkestar MCP hub; `--strict-mcp-config` sprečava da se učitaju korisnikovi drugi MCP serveri (podesivo: `isolate_mcp = true`).

## What to do
`orkestar-agents::claude`:
1. `build_command(opts)` po kriterijumima; MCP config je JSON fajl `~/.orkestar/prompts/<task>.mcp.json`: `{"mcpServers":{"orkestar":{"command":"<apsolutna putanja do ork>","args":["mcp","--task","<id>"]}}}`.
2. `max_turns`: proveri da li instalirana verzija prihvata `--max-turns` (ne vidi se u `--help`); ako ne, broji `assistant` poruke i prekini proces kad se pređe limit.
3. Parser: `system/init` → `SessionStarted`; `assistant` text → `Text`; `tool_use` → `ToolCall`; `user` `tool_result` → `ToolResult` (ok = !is_error, sažetak ≤ 300 znakova po granici znaka); rezultat alata `app_screenshot` sa putanjom → `Screenshot`; `result` → `Usage` + `Done`; greške kroz `detect_limit`; nepoznati tipovi se ignorišu.

## Details
Ako nije podešeno drugačije, model je podrazumevani model CLI-ja.

## Out of scope
Codex adapter.
