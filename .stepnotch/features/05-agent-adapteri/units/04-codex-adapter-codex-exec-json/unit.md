---
schema_version: 1
id: 086b09bb-9f59-4e22-8e71-749c4791aa2d
slug: codex-adapter-codex-exec-json
title: Codex adapter (codex exec --json)
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    argv za novo pokretanje: `exec --json -C <cwd>` + flagovi režima +
    `--add-dir` za writeDirs + opcioni `-m`, `--output-schema` + `-` (prompt sa
    stdin-a)
  - >-
    Nastavak: `exec resume <thread_id> --json` + `-c sandbox_mode=…` (ili
    dangerous flag), proces se pokreće sa cwd = worktree
  - 'Fixture testovi: success, file-change, error, limit'
  - >-
    Utvrđeno je (i zapisano u komentaru) da li Codex sandbox dozvoljava čitanje
    foldera van workspace-a; ako ne, readDirs dodaju `-c
    'sandbox_permissions=["disk-full-read-access"]'`
priority: normal
tags:
  - faza-1
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Codex se pokreće bez interfejsa (`codex exec`) sa ChatGPT pretplatom. `--json` daje JSONL događaje.

## What to do
`src/agents/codex.ts`:
1. `buildCommand(opts)`: kao u kriterijumima; dodaj `CODEX_FORCE_CHATGPT_ARGS` ako je podržano (iz taska o čistom okruženju); `appendSystemPrompt` se dodaje na početak prompta (Codex nema poseban flag).
2. `readDirs`: Codex nema read-only add-dir — putanje se navode u promptu; proveri čitanje van workspace-a malim eksperimentom u `read-only` režimu (troši zanemarljivo).
3. Parser:
   - `thread.started` → `session_started` (thread_id)
   - `item.completed` `agent_message` → `text`; `command_execution` started → `tool_call {name:"shell", input:{command}}`, completed → `tool_result` (ok = exit_code === 0, rep izlaza); `file_change` → `file_change` po stavci; `mcp_tool_call` → `tool_call`/`tool_result`; `reasoning`, `todo_list` → ignoriši
   - `turn.completed` → `usage` + `done(ok)` sa `finalText` = poslednja agent_message
   - `turn.failed` / `error` → kroz `detectLimit`, inače `error` + `done(false)`

## Details
`maxTurns` za Codex nema flag — broji `turn`/stavke komandi i prekini proces ako se pređe limit, isto kao Claude adapter.

## Out of scope
Claude adapter; runner.
