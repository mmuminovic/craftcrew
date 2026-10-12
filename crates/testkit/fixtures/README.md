# Fixture-i za testove

Testovi nikad ne pokreću prave `claude` / `codex` i ne troše pretplatu. Umesto njih radi
`fake-agent` (`crates/testkit/src/fake_agent.rs`, `fake_agent_run.rs`).

## Verzije

| CLI | verzija | snimljeno |
|---|---|---|
| Claude Code | 2.1.296 | 2026-10-12, `cargo xtask record-fixtures` |
| Codex | codex-cli 0.162.1 | 2026-10-12, `cargo xtask record-fixtures` |

Kad se CLI ažurira, ponovo pokreni `cargo xtask record-fixtures` (troši malo pretplate, nije deo
`ci`). Zatim pokreni `cargo test -p orkestar-testkit --test agent_fixtures`: ako novi izlaz nema
neko polje koje ručni fixture koristi, test to javlja.

## Folderi

- `real/` — stvarni izlaz na prompt „Odgovori samo: OK“, u privremenom folderu, read-only, bez
  MCP servera:
  - `claude -p --output-format stream-json --verbose --permission-mode plan --strict-mcp-config --mcp-config '{"mcpServers":{}}'`
  - `codex exec --json --sandbox read-only --skip-git-repo-check -`

  Home folder je zamenjen sa `~`, a privremeni folder sa `<cwd>`. U Claude `system/init` su
  korisnikovi spiskovi (`slash_commands`, `skills`, `plugins`, `capabilities`) ispražnjeni. Tačne
  komande i izlazni kodovi su u `real/versions.txt`.
- `claude/` — `--output-format stream-json`:
  - `success` — `system/init`, `assistant` (text), `rate_limit_event`, `result/success`;
  - `mcp-tools` — `assistant` sa `tool_use` `mcp__orkestar__app_execute` i `app_screenshot`, `user`
    sa `tool_result`, `result/success` (`num_turns` 3);
  - `max-turns` — `tool_result` sa `is_error`, `result/error_max_turns` (bez `result`, sa
    `errors: ["Reached maximum number of turns (2)"]`, kao u 2.1.296);
  - `limit` — `rate_limit_event` sa `status: "rejected"`, sintetička `assistant` poruka i
    `result/success` sa `is_error: true`, `api_error_status: 429` i tekstom
    „You've hit your session limit · resets 5pm (Europe/Belgrade)“.
- `codex/` — `exec --json`:
  - `success` — isto kao stvarni izlaz: `thread.started`, `turn.started`, `item.completed`
    (`agent_message`), `turn.completed` (`usage`);
  - `mcp-tools` — `reasoning`, `item.started` / `item.completed` za `mcp_tool_call` (`server`,
    `tool`, `arguments`, `result {content, structured_content}`, `error`, `status`), `agent_message`;
  - `error` — neuspeo `mcp_tool_call` (`status: "failed"`, `error.message`), `error`, `turn.failed`;
  - `limit` — `error` i `turn.failed` sa „You've hit your usage limit. … try again at Oct 14th,
    2026 3:05 PM.“.
- `limits/` — tekstovi poruka o limitu (`orkestar_agents::limits`).
- `craft/`, `releases/` — lažne ArtCraft aplikacije i izdanja.

Oblici koje „OK“ prompt ne pokazuje (`tool_use`/`tool_result`, `error_max_turns`, limit, Codex
`mcp_tool_call`/`reasoning`/`turn.failed`/`error`) uzeti su iz koda samih CLI-jeva iste verzije:
šema `result` poruke u `claude` 2.1.296 i imena polja `exec --json` događaja u `codex` 0.162.1.
Test `agent_fixtures` za svaku vrstu linije koja postoji i u `real/` proverava da ručni fixture ne
koristi polja kojih u stvarnom izlazu nema.

## `fake-agent`

Poziva se kao `claude` ili `codex` (symlink iz `fake_bin_dir()`); kao `fake-agent` bira ga `FAKE_AGENT_AS`.

| promenljiva | značenje |
|---|---|
| `FAKE_AUTH`, `FAKE_AUTH_CLAUDE`, `FAKE_AUTH_CODEX`, `FAKE_AUTH_FILE` | `subscription` \| `api` \| `none` za `auth status` / `login status` |
| `FAKE_FIXTURE` | JSONL koji `-p` / `exec` ispisuje (podrazumevano `<agent>/success.jsonl`) |
| `FAKE_DELAY_MS` | pauza pre svake linije |
| `FAKE_EXIT` | izlazni kod (podrazumevano 0) |
| `FAKE_STDERR` | tekst na stderr na kraju |
| `FAKE_ARGS_OUT` | dopisuje JSON red `{agent, argv, cwd, stdin, api_vars: {IME: prisutna}}` |
| `FAKE_MCP_CALLS` | `[{"tool", "arguments", "server"?}]`: pokreće MCP server iz `--mcp-config` (Claude) ili `-c mcp_servers.<ime>.command/args/env` (Codex), šalje `initialize` i `tools/call`, pa ispisuje odgovarajuće `tool_use`/`tool_result` odnosno `mcp_tool_call` događaje |
| `FAKE_AGENT_LOG` | svaki poziv: `{agent, args, api_vars}` |
| `FAKE_AGENT_VERSION` | verzija za `--version` |
