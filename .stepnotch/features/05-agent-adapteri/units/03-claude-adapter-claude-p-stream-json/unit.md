---
schema_version: 1
id: 44237bf9-742a-4606-ab87-b6279463f96b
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
    flagovi režima + `--add-dir` + opcioni `--model`, `--append-system-prompt`,
    `--json-schema`; prompt NIJE u argv nego na stdin-u
  - Nastavak sesije šalje `--resume <session_id>`
  - >-
    Fixture testovi: success, tool-use (tool_call + file_change + tool_result),
    max-turns (done ok=false), limit (limit_reached)
  - Lažni binar potvrđuje da proces nije dobio nijednu API promenljivu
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
`src/agents/claude.ts`:
1. `buildCommand(opts)`: kao u kriterijumima; `readDirs` i `writeDirs` → `--add-dir`; za `readDirs` dodaj `disallowedTools` pravila `Edit(//<apsolutna putanja>/**)` i `Write(//<apsolutna putanja>/**)` (dvostruka kosa crta = apsolutna putanja u Claude pravilima).
2. `maxTurns`: proveri da li instalirana verzija prihvata `--max-turns` (ne vidi se u `claude --help`, može biti skriven). Ako ga prihvata, koristi ga; ako ne, broji `assistant` poruke i prekini proces kad se pređe limit (`done ok=false`, greška „Dostignut limit poteza“).
3. Parser:
   - `system/init` → `session_started`
   - `assistant` text → `text`; `tool_use` → `tool_call`; za Edit/Write/MultiEdit/NotebookEdit dodatno `file_change` (`file_path` iz inputa)
   - `user` `tool_result` → `tool_result` (ok = !is_error, sažetak ≤ 300 znakova)
   - `result` → `usage` (num_turns, tokeni) + `done` (ok = `subtype === "success"` && !is_error, `finalText = result`); greške → `error` + `done(false)`; tekst greške ide kroz `detectLimit`
   - nepoznati tipovi se ignorišu (kompatibilnost unapred)

## Details
U `standard` režimu `--permission-prompts none` znači da se sve van liste dozvoljenih alata automatski odbija — to je očekivano.

## Out of scope
Codex adapter; pokretanje u worktree-u (to radi runner).
