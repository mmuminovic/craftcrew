---
schema_version: 1
id: b972e8ea-8339-451c-954e-5de2c98b7f3a
slug: lazni-agent-fake-agent-i-fixture-i
title: Lažni agent (fake-agent) i fixture-i
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `fake-agent` (kao `claude` i kao `codex`) reprodukuje JSONL fixture iz
    `FAKE_FIXTURE` sa `FAKE_DELAY_MS` i `FAKE_EXIT`
  - >-
    `fake-agent` upisuje primljeni argv, cwd, stdin i prisustvo API promenljivih
    u `FAKE_ARGS_OUT` (JSON) radi provera u testovima
  - >-
    Postoje fixture-i claude/{success,tool-use,max-turns,limit}.jsonl i
    codex/{success,file-change,error,limit}.jsonl u `crates/testkit/fixtures/`
  - >-
    Fixture-i su upoređeni sa stvarnim izlazom instaliranih verzija (`cargo
    xtask record-fixtures`, read-only, pokrenuto jednom) i razlike su
    ispravljene
priority: normal
tags:
  - faza-1
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Testovi ne smeju trošiti pretplatu. Lažni agent se ponaša kao pravi CLI na nivou argv/stdin/stdout.

## What to do
1. Proširi `fake-agent` iz taska o proveri prijave (zadrži `auth status`/`login status`):
   - `-p` (claude) / `exec` (codex): pročitaj stdin, upiši `FAKE_ARGS_OUT`, emituj linije iz `FAKE_FIXTURE`, opciono napravi fajl `FAKE_WRITE_FILE=putanja:sadržaj` u cwd (simulacija izmene), izađi sa `FAKE_EXIT`.
2. Ručno napiši fixture-e:
   - Claude stream-json: `{"type":"system","subtype":"init","session_id":…}`, `{"type":"assistant","message":{"content":[{"type":"text",…},{"type":"tool_use","id","name","input"}]}}`, `{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id","content","is_error"}]}}`, `{"type":"result","subtype":"success"|"error_max_turns",…,"result","session_id","num_turns","usage"}`.
   - Codex `--json`: `thread.started` (`thread_id`), `turn.started`, `item.started`/`item.completed` (`agent_message`, `reasoning`, `command_execution`, `file_change`, `mcp_tool_call`, `todo_list`), `turn.completed` (`usage`), `turn.failed`, `error`.
3. `cargo xtask record-fixtures`: u privremenom git repou pokreni pravi `claude -p --output-format stream-json --verbose --permission-mode plan` i `codex exec --json --sandbox read-only` sa promptom „Odgovori samo: OK“ i snimi u `crates/testkit/fixtures/real/`. Pokreni ga jednom (troši zanemarljivo pretplate) i uskladi ručne fixture-e sa stvarnim formatom.

## Details
U `crates/testkit/fixtures/README.md` zabeleži verzije CLI-jeva sa kojima su fixture-i snimljeni.

## Out of scope
Parseri (sledeći taskovi).
