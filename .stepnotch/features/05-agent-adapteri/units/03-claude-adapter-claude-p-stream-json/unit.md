---
schema_version: 1
id: 020ba251-7111-4213-b17e-61c60dc73a17
slug: claude-adapter-claude-p-stream-json
title: 'Claude adapter (claude -p, stream-json)'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    argv za novo pokretanje: `-p --output-format stream-json --verbose` +
    flagovi režima + `--add-dir` + opcioni `--model`,
    `--append-system-prompt-file`, `--json-schema`; prompt NIJE u argv nego na
    stdin-u
  - >-
    Nastavak sesije šalje `--resume <session_id>` i NE šalje ponovo
    `--append-system-prompt-file` (Claude ga čuva u sesiji)
  - >-
    Fixture testovi: success, tool-use (ToolCall + FileChange + ToolResult),
    max-turns (Done ok=false), limit (LimitReached)
  - '`fake-agent` potvrđuje da proces nije dobio nijednu API promenljivu'
priority: normal
tags:
  - faza-1
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Claude Code se pokreće bez interfejsa (`claude -p`) sa korisnikovom pretplatom. Izlaz `stream-json` (uz obavezni `--verbose`) daje događaje u realnom vremenu.

## What to do
`orkestar-agents::claude`:
1. `build_command(opts)`: kao u kriterijumima; `read_dirs` i `write_dirs` → `--add-dir`; za `read_dirs` dodaj u `disallowed_tools` pravila `Edit(//<apsolutna putanja>/**)` i `Write(//<apsolutna putanja>/**)` (dvostruka kosa crta = apsolutna putanja u Claude pravilima).
2. `max_turns`: proveri da li instalirana verzija prihvata `--max-turns` (ne vidi se u `claude --help`, može biti skriven). Ako ga prihvata, koristi ga; ako ne, broji `assistant` poruke i prekini proces kad se pređe limit (`Done { ok: false }`, greška „Dostignut limit poteza“).
3. Parser:
   - `system/init` → `SessionStarted`
   - `assistant` text → `Text`; `tool_use` → `ToolCall`; za Edit/Write/MultiEdit/NotebookEdit dodatno `FileChange` (`file_path` iz inputa)
   - `user` `tool_result` → `ToolResult` (ok = !is_error, sažetak ≤ 300 znakova, seci po granici znaka)
   - `result` → `Usage` (num_turns, tokeni) + `Done` (ok = `subtype == "success"` && !is_error, `final_text = result`); greške → `Error` + `Done { ok: false }`; tekst greške ide kroz `detect_limit`
   - nepoznati tipovi se ignorišu (kompatibilnost unapred)

## Details
U `standard` režimu `--permission-prompts none` znači da se sve van liste dozvoljenih alata automatski odbija — to je očekivano.

## Out of scope
Pravila projekta bez CLAUDE.md (sledeći task); Codex adapter.
