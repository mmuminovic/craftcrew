---
schema_version: 1
iteration: 1
git_base: 5101fa97a431bff83df652d522648a73f3ce3922
git_head: 5101fa97a431bff83df652d522648a73f3ce3922
files_changed: 24
captured_at: '2026-10-12T14:50:50.435Z'
stats:
  - file: Cargo.lock
    additions: 3
    deletions: 0
  - file: crates/testkit/Cargo.toml
    additions: 1
    deletions: 0
  - file: crates/testkit/src/fake_agent.rs
    additions: 6
    deletions: 0
  - file: crates/testkit/src/lib.rs
    additions: 7
    deletions: 0
  - file: xtask/Cargo.toml
    additions: 2
    deletions: 0
  - file: xtask/src/main.rs
    additions: 5
    deletions: 0
  - file: crates/testkit/fixtures/README.md
    additions: 67
    deletions: 0
  - file: crates/testkit/fixtures/claude/limit.jsonl
    additions: 4
    deletions: 0
  - file: crates/testkit/fixtures/claude/max-turns.jsonl
    additions: 6
    deletions: 0
  - file: crates/testkit/fixtures/claude/mcp-tools.jsonl
    additions: 9
    deletions: 0
  - file: crates/testkit/fixtures/claude/success.jsonl
    additions: 4
    deletions: 0
  - file: crates/testkit/fixtures/codex/error.jsonl
    additions: 6
    deletions: 0
  - file: crates/testkit/fixtures/codex/limit.jsonl
    additions: 4
    deletions: 0
  - file: crates/testkit/fixtures/codex/mcp-tools.jsonl
    additions: 9
    deletions: 0
  - file: crates/testkit/fixtures/codex/success.jsonl
    additions: 4
    deletions: 0
  - file: crates/testkit/fixtures/real/claude.jsonl
    additions: 7
    deletions: 0
  - file: crates/testkit/fixtures/real/claude.stderr.txt
    additions: 0
    deletions: 0
  - file: crates/testkit/fixtures/real/codex.jsonl
    additions: 4
    deletions: 0
  - file: crates/testkit/fixtures/real/codex.stderr.txt
    additions: 0
    deletions: 0
  - file: crates/testkit/fixtures/real/versions.txt
    additions: 2
    deletions: 0
  - file: crates/testkit/src/fake_agent_run.rs
    additions: 563
    deletions: 0
  - file: crates/testkit/tests/agent_fixtures.rs
    additions: 112
    deletions: 0
  - file: crates/testkit/tests/fake_agent.rs
    additions: 183
    deletions: 0
  - file: xtask/src/record.rs
    additions: 135
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+3 −0)
- `crates/testkit/Cargo.toml` (+1 −0)
- `crates/testkit/src/fake_agent.rs` (+6 −0)
- `crates/testkit/src/lib.rs` (+7 −0)
- `xtask/Cargo.toml` (+2 −0)
- `xtask/src/main.rs` (+5 −0)
- `crates/testkit/fixtures/README.md` (+67 −0)
- `crates/testkit/fixtures/claude/limit.jsonl` (+4 −0)
- `crates/testkit/fixtures/claude/max-turns.jsonl` (+6 −0)
- `crates/testkit/fixtures/claude/mcp-tools.jsonl` (+9 −0)
- `crates/testkit/fixtures/claude/success.jsonl` (+4 −0)
- `crates/testkit/fixtures/codex/error.jsonl` (+6 −0)
- `crates/testkit/fixtures/codex/limit.jsonl` (+4 −0)
- `crates/testkit/fixtures/codex/mcp-tools.jsonl` (+9 −0)
- `crates/testkit/fixtures/codex/success.jsonl` (+4 −0)
- `crates/testkit/fixtures/real/claude.jsonl` (+7 −0)
- `crates/testkit/fixtures/real/claude.stderr.txt` (+0 −0)
- `crates/testkit/fixtures/real/codex.jsonl` (+4 −0)
- `crates/testkit/fixtures/real/codex.stderr.txt` (+0 −0)
- `crates/testkit/fixtures/real/versions.txt` (+2 −0)
- `crates/testkit/src/fake_agent_run.rs` (+563 −0)
- `crates/testkit/tests/agent_fixtures.rs` (+112 −0)
- `crates/testkit/tests/fake_agent.rs` (+183 −0)
- `xtask/src/record.rs` (+135 −0)
