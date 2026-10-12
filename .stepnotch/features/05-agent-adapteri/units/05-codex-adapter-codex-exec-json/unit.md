---
schema_version: 1
id: 69a934b2-c2af-457a-a738-acf94d438e70
slug: codex-adapter-codex-exec-json
title: Codex adapter (codex exec --json)
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    argv za novo pokretanje: `exec --json -C <cwd>` + flagovi režima +
    `--add-dir` za write_dirs + opcioni `-m`, `--output-schema` + `-` (prompt sa
    stdin-a)
  - >-
    Nastavak: `exec resume <thread_id> --json` + `-c sandbox_mode=…` (ili
    dangerous flag), proces se pokreće sa cwd = worktree
  - 'Fixture testovi: success, file-change, error, limit'
  - >-
    Utvrđeno je (i zapisano u komentaru) da li Codex sandbox dozvoljava čitanje
    foldera van workspace-a; ako ne, `read_dirs` dodaju `-c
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
`orkestar-agents::codex`:
1. `build_command(opts)`: kao u kriterijumima; dodaj `CODEX_FORCE_CHATGPT_ARGS` ako je podržano; uvod Orkestra (isti tekst kao za Claude) ide na početak prompta jer Codex nema flag za dodatni system prompt.
2. `read_dirs`: Codex nema read-only add-dir — putanje se navode u promptu; proveri čitanje van workspace-a malim eksperimentom u `read-only` režimu (troši zanemarljivo).
3. Parser:
   - `thread.started` → `SessionStarted` (thread_id)
   - `item.completed` `agent_message` → `Text`; `command_execution` started → `ToolCall { name: "shell", input: {command} }`, completed → `ToolResult` (ok = exit_code == 0, rep izlaza); `file_change` → `FileChange` po stavci; `mcp_tool_call` → `ToolCall`/`ToolResult`; `reasoning`, `todo_list` → ignoriši
   - `turn.completed` → `Usage` + `Done(ok)` sa `final_text` = poslednja agent_message
   - `turn.failed` / `error` → kroz `detect_limit`, inače `Error` + `Done { ok: false }`

## Details
`max_turns` za Codex nema flag — broji stavke komandi i prekini proces ako se pređe limit, isto kao Claude adapter.

## Out of scope
Runner.
