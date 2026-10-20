---
schema_version: 1
iteration: 1
git_base: ff0d07f91479d8fdfc0b8c21db983cf602470227
git_head: ff0d07f91479d8fdfc0b8c21db983cf602470227
files_changed: 46
captured_at: '2026-10-20T22:36:14.875Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 3
    deletions: 1
  - file: apps/craftcrew/tests/doctor.rs
    additions: 7
    deletions: 3
  - file: crates/agents/src/adapter.rs
    additions: 5
    deletions: 4
  - file: crates/agents/src/auth.rs
    additions: 126
    deletions: 12
  - file: crates/agents/src/env.rs
    additions: 65
    deletions: 8
  - file: crates/agents/src/lib.rs
    additions: 3
    deletions: 2
  - file: crates/agents/src/limits.rs
    additions: 13
    deletions: 1
  - file: crates/agents/src/permissions.rs
    additions: 36
    deletions: 7
  - file: crates/agents/src/run.rs
    additions: 6
    deletions: 1
  - file: crates/agents/tests/auth.rs
    additions: 35
    deletions: 2
  - file: crates/agents/tests/limits.rs
    additions: 1
    deletions: 0
  - file: crates/agents/tests/permissions.rs
    additions: 31
    deletions: 0
  - file: crates/core/src/config.rs
    additions: 3
    deletions: 1
  - file: crates/core/src/journal.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/runner.rs
    additions: 5
    deletions: 3
  - file: crates/daemon/tests/daemon.rs
    additions: 4
    deletions: 1
  - file: crates/proto/src/ipc.rs
    additions: 5
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 11
    deletions: 1
  - file: crates/testkit/fixtures/README.md
    additions: 29
    deletions: 6
  - file: crates/testkit/fixtures/limits/cases.json
    additions: 30
    deletions: 0
  - file: crates/testkit/src/fake_agent.rs
    additions: 44
    deletions: 10
  - file: crates/testkit/src/fake_agent_run.rs
    additions: 19
    deletions: 4
  - file: crates/testkit/src/spawn.rs
    additions: 4
    deletions: 4
  - file: crates/testkit/tests/agent_fixtures.rs
    additions: 74
    deletions: 1
  - file: crates/testkit/tests/fake_agent.rs
    additions: 38
    deletions: 0
  - file: crates/ui-egui/src/apps_screen.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/recipe_run.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/settings_screen.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 22
    deletions: 1
  - file: crates/ui-egui/src/tasks_screen.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/theme.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/tests/settings_screen.rs
    additions: 3
    deletions: 2
  - file: docs/ARCHITECTURE.md
    additions: 28
    deletions: 14
  - file: xtask/src/no_api.rs
    additions: 31
    deletions: 13
  - file: xtask/src/record.rs
    additions: 6
    deletions: 1
  - file: crates/agents/src/gemini.rs
    additions: 491
    deletions: 0
  - file: crates/agents/tests/gemini.rs
    additions: 124
    deletions: 0
  - file: crates/testkit/fixtures/gemini/error.jsonl
    additions: 3
    deletions: 0
  - file: crates/testkit/fixtures/gemini/limit.jsonl
    additions: 2
    deletions: 0
  - file: crates/testkit/fixtures/gemini/mcp-tools.jsonl
    additions: 10
    deletions: 0
  - file: crates/testkit/fixtures/gemini/ok.jsonl
    additions: 6
    deletions: 0
  - file: crates/testkit/fixtures/limits/gemini-auth-required.txt
    additions: 1
    deletions: 0
  - file: crates/testkit/fixtures/limits/gemini-quota.jsonl
    additions: 1
    deletions: 0
  - file: crates/testkit/fixtures/limits/gemini-rate-limit.txt
    additions: 1
    deletions: 0
  - file: crates/testkit/fixtures/limits/gemini-resource-exhausted.txt
    additions: 1
    deletions: 0
  - file: crates/testkit/fixtures/limits/gemini-tool-error.jsonl
    additions: 2
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+3 −1)
- `apps/craftcrew/tests/doctor.rs` (+7 −3)
- `crates/agents/src/adapter.rs` (+5 −4)
- `crates/agents/src/auth.rs` (+126 −12)
- `crates/agents/src/env.rs` (+65 −8)
- `crates/agents/src/lib.rs` (+3 −2)
- `crates/agents/src/limits.rs` (+13 −1)
- `crates/agents/src/permissions.rs` (+36 −7)
- `crates/agents/src/run.rs` (+6 −1)
- `crates/agents/tests/auth.rs` (+35 −2)
- `crates/agents/tests/limits.rs` (+1 −0)
- `crates/agents/tests/permissions.rs` (+31 −0)
- `crates/core/src/config.rs` (+3 −1)
- `crates/core/src/journal.rs` (+1 −0)
- `crates/core/src/runner.rs` (+5 −3)
- `crates/daemon/tests/daemon.rs` (+4 −1)
- `crates/proto/src/ipc.rs` (+5 −0)
- `crates/proto/src/lib.rs` (+11 −1)
- `crates/testkit/fixtures/README.md` (+29 −6)
- `crates/testkit/fixtures/limits/cases.json` (+30 −0)
- `crates/testkit/src/fake_agent.rs` (+44 −10)
- `crates/testkit/src/fake_agent_run.rs` (+19 −4)
- `crates/testkit/src/spawn.rs` (+4 −4)
- `crates/testkit/tests/agent_fixtures.rs` (+74 −1)
- `crates/testkit/tests/fake_agent.rs` (+38 −0)
- `crates/ui-egui/src/apps_screen.rs` (+1 −0)
- `crates/ui-egui/src/recipe_run.rs` (+1 −0)
- `crates/ui-egui/src/settings_screen.rs` (+1 −0)
- `crates/ui-egui/src/state.rs` (+22 −1)
- `crates/ui-egui/src/tasks_screen.rs` (+1 −0)
- `crates/ui-egui/src/theme.rs` (+2 −0)
- `crates/ui-egui/tests/settings_screen.rs` (+3 −2)
- `docs/ARCHITECTURE.md` (+28 −14)
- `xtask/src/no_api.rs` (+31 −13)
- `xtask/src/record.rs` (+6 −1)
- `crates/agents/src/gemini.rs` (+491 −0)
- `crates/agents/tests/gemini.rs` (+124 −0)
- `crates/testkit/fixtures/gemini/error.jsonl` (+3 −0)
- `crates/testkit/fixtures/gemini/limit.jsonl` (+2 −0)
- `crates/testkit/fixtures/gemini/mcp-tools.jsonl` (+10 −0)
- `crates/testkit/fixtures/gemini/ok.jsonl` (+6 −0)
- `crates/testkit/fixtures/limits/gemini-auth-required.txt` (+1 −0)
- `crates/testkit/fixtures/limits/gemini-quota.jsonl` (+1 −0)
- `crates/testkit/fixtures/limits/gemini-rate-limit.txt` (+1 −0)
- `crates/testkit/fixtures/limits/gemini-resource-exhausted.txt` (+1 −0)
- `crates/testkit/fixtures/limits/gemini-tool-error.jsonl` (+2 −0)
