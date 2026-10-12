---
schema_version: 1
id: 64e0f92e-388e-4197-a660-d371df9650d2
slug: lazni-agent-fake-agent-i-fixture-i
title: Lažni agent (fake-agent) i fixture-i
order: 2
status: done
current_iteration: 1
unit_base: 5101fa97a431bff83df652d522648a73f3ce3922
git_base: 5101fa97a431bff83df652d522648a73f3ce3922
acceptance:
  - >-
    `fake-agent` (kao `claude` i kao `codex`) reprodukuje JSONL fixture iz
    `FAKE_FIXTURE` sa `FAKE_DELAY_MS` i `FAKE_EXIT`, i upisuje argv, cwd, stdin
    i prisustvo API promenljivih u `FAKE_ARGS_OUT`
  - >-
    `fake-agent` može i stvarno da pozove MCP server iz svoje `--mcp-config` /
    `-c mcp_servers…` konfiguracije (`FAKE_MCP_CALLS` = lista poziva), da bi e2e
    testovi prošli kroz pravi Orkestar MCP hub
  - >-
    Fixture-i: claude/{success,mcp-tools,max-turns,limit}.jsonl i
    codex/{success,mcp-tools,error,limit}.jsonl u `crates/testkit/fixtures/`
  - >-
    Fixture-i su upoređeni sa stvarnim izlazom (`cargo xtask record-fixtures`,
    read-only, pokrenuto jednom) i razlike su ispravljene
priority: normal
tags:
  - faza-2
  - agenti
estimate: null
depends_on: []
checks: []
---

## Context
Testovi ne smeju trošiti pretplatu. Lažni agent se ponaša kao pravi CLI na nivou argv/stdin/stdout, a po potrebi i stvarno zove MCP alate.

## What to do
1. Proširi `fake-agent` (zadrži `auth status`/`login status`): reprodukcija fixture-a, beleženje argumenata, opciono pozivanje MCP servera (pokreni komandu iz konfiguracije, `initialize`, pa `tools/call` iz `FAKE_MCP_CALLS`) i emitovanje odgovarajućih događaja.
2. Fixture-i:
   - Claude stream-json: `system/init` (`session_id`), `assistant` (text + `tool_use` sa imenom `mcp__orkestar__app_execute`), `user` (`tool_result`), `result` (`success`/`error_max_turns`, `result`, `num_turns`, `usage`).
   - Codex `--json`: `thread.started`, `turn.started`, `item.started`/`item.completed` (`agent_message`, `mcp_tool_call`, `reasoning`), `turn.completed` (`usage`), `turn.failed`, `error`.
3. `cargo xtask record-fixtures`: u privremenom folderu pravi `claude -p --output-format stream-json --verbose --permission-mode plan` i `codex exec --json --sandbox read-only` sa promptom „Odgovori samo: OK“ → `crates/testkit/fixtures/real/`. Pokreni jednom (zanemarljiv trošak pretplate).

## Details
U `crates/testkit/fixtures/README.md` zabeleži verzije CLI-jeva.

## Out of scope
Parseri.
