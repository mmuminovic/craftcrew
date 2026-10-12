# Orkestar — arhitektura

Lokalni orkestrator koji upravlja **Claude Code** i **Codex** agentima nad više projekata
odjednom: jedan prompt u N projekata, izolacija u git worktree-ovima, prenos/portovanje
koda između projekata, recepti (kombinacije Claude + Codex) i upravljanje pokrenutim
aplikacijama preko njihovog MCP-a. Interfejsi: CLI `ork`, web kontrolna tabla, MCP server.

## Tvrda pravila (ne krše se ni u jednom tasku)

1. **Samo mesečne pretplate, nikad API.** Agenti se pokreću isključivo kao lokalni
   CLI procesi `claude` (prijava `claude.ai` — Pro/Max) i `codex` (prijava „ChatGPT“ —
   Plus/Pro). Zabranjeno: `@anthropic-ai/sdk`, `@anthropic-ai/claude-agent-sdk`,
   `openai`, `@openai/codex-sdk` ili bilo koji HTTP poziv ka Anthropic/OpenAI API-ju.
   Svaki child proces dobija okruženje **bez** `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`,
   `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`,
   `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `CODEX_API_KEY`. Pre pokretanja se proverava:
   `claude auth status --json` → `loggedIn: true` i `authMethod: "claude.ai"`;
   `codex login status` → „Logged in using ChatGPT“. Ako nije tako, zadatak se ne pokreće.
2. **`main` ciljnih projekata se nikad ne menja bez korisnika.** Sav rad ide u worktree
   na grani `ork/<id>-<slug>`; spajanje je uvek eksplicitna akcija korisnika
   (izuzetak: zadatak koji je korisnik pokrenuo sa `--in-place`).
3. **Korisnik bira dozvole, uključujući „Dangerously skip permissions“.** Režim se bira
   po zadatku, kao podrazumevani po projektu i globalno. Dangerous režim je potpuno
   podržan i nije zaključan — samo je jasno označen (crveni bedž) i upisan u audit log.
4. **Testovi nikad ne troše pretplatu.** Adapteri se testiraju lažnim (`fake`) binarima
   koji reprodukuju snimljene JSONL fixture-e. Pravi pozivi samo u ručnom smoke testu.

## Režimi dozvola

| Režim | Claude (`claude -p …`) | Codex (`codex exec …`) |
|---|---|---|
| `read` — samo čitanje | `--permission-mode plan` | `--sandbox read-only` |
| `standard` (podrazumevano) | `--permission-mode acceptEdits --permission-prompts none --allowedTools <lista>` | `--sandbox workspace-write` |
| `auto` | `--permission-mode auto` | `--sandbox workspace-write --approve-for-me` |
| `dangerous` — **Dangerously skip permissions** | `--dangerously-skip-permissions` | `--dangerously-bypass-approvals-and-sandbox` |

`<lista>` za standard: `Read Edit Write Glob Grep Bash(cargo check:*) Bash(cargo test:*)
Bash(cargo clippy:*) Bash(cargo fmt:*) Bash(cargo build:*) Bash(git status:*)
Bash(git diff:*) Bash(git log:*)` + dodatno po projektu iz konfiguracije.
Napomena: `codex exec resume` nema `--sandbox`; tada se šalje `-c sandbox_mode="…"`.

## Stack

- TypeScript (strict), Node 24, ESM. Bez nativnih zavisnosti.
- CLI: `commander`. Validacija: `zod`. Recepti: `yaml`.
- Skladište: ugrađeni `node:sqlite` (`DatabaseSync`), fajl `~/.orkestar/orkestar.db`.
- Server: `fastify` + `@fastify/websocket`, sluša samo na `127.0.0.1`, lokalni token.
- Web: Vite + React + Tailwind u `web/` (npm workspace).
- MCP: `@modelcontextprotocol/sdk` (stdio).
- Testovi: `vitest`. Lint/format: `biome`. `npm run check` = tsc + biome + vitest.

## Struktura repoa

```
src/
  core/      config, db, registry, worktree, runner, queue, transfer, recipes
  agents/    adapter.ts (interfejs), claude.ts, codex.ts, permissions.ts, env.ts, auth.ts
  cli/       ork komande (commander)
  server/    HTTP API + WebSocket
  mcp/       Orkestar MCP server + proksi ka MCP-u aplikacija
web/         kontrolna tabla
recipes/     ugrađeni recepti (YAML)
test/        fixtures/ (snimljeni JSONL), fake-bin/ (lažni claude/codex)
```

Podaci korisnika: `~/.orkestar/` (`config.json`, `orkestar.db`, `worktrees/`, `recipes/`,
`logs/`). Za testove se koren menja promenljivom `ORKESTAR_HOME`.

## Ključni tipovi

```ts
type AgentKind = 'claude' | 'codex';
type PermissionMode = 'read' | 'standard' | 'auto' | 'dangerous';
type TaskState = 'queued' | 'running' | 'checking' | 'needs_review' | 'merged'
  | 'discarded' | 'failed' | 'limited' | 'cancelled';

type AgentEvent =
  | { type: 'session_started'; sessionId: string }
  | { type: 'text'; text: string }
  | { type: 'tool_call'; name: string; input: unknown }
  | { type: 'tool_result'; name?: string; ok: boolean; summary: string }
  | { type: 'file_change'; path: string; kind: 'add' | 'update' | 'delete' }
  | { type: 'usage'; inputTokens?: number; outputTokens?: number; turns?: number }
  | { type: 'limit_reached'; resetsAt?: string; raw: string }
  | { type: 'error'; message: string }
  | { type: 'done'; ok: boolean; finalText?: string };
```

## Ciljni projekti

`~/Desktop/experiments/{designcraft,effectcraft,filmcraft,lightcraft,photocraft,vectorcraft}`
— ArtCraft paket, Rust Cargo workspace-ovi (`crates/`, `apps/`, `xtask/`), svi na `main`.

- Imaju crate-ove istog imena (`color`, `geom`, `engine`, `render`, `ui-egui`, `gpu`,
  `text`, `psd`, `pdf`, `svg`…) ali su to **nezavisne implementacije** (npr. `color`
  889 linija u lightcraft-u, 7358 u vectorcraft-u). Paketi se zovu `<projekat>-<crate>`
  (`photocraft-color`). Prenos zato znači **portovanje**, ne kopiranje.
- `target/` ima 20–29 GB po projektu → disk se mora čuvati (sccache, `cargo check`,
  brisanje `target/` napuštenih worktree-ova, limit paralelnih zadataka po projektu).
- Svi imaju `AGENTS.md`; `photocraft` nema `CLAUDE.md`.
- `designcraft`, `lightcraft`, `vectorcraft` imaju `crates/mcp` (`<projekat>-mcp`) sa
  alatima za upravljanje aplikacijom (`file.open`, `app.export`, `develop.set`…).

## Faze

1. **Jezgro (CLI)** — registar, samo-pretplata, adapteri, dozvole, worktree, broadcast.
2. **Kontrolna tabla** — server, uživo stream, prompt bar sa izborom dozvola, diff i merge.
3. **Prenos i MCP hub** — copy/port/sync, pretraga, Orkestar MCP, proksi ka aplikacijama.
4. **Recepti** — YAML DAG, unakrsni review, best-of-2, prenos u sve, audit dupliranja.
