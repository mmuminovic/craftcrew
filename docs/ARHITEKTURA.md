# Orkestar — arhitektura

Lokalni orkestrator, napisan u **Rustu**, koji upravlja **Claude Code** i **Codex** agentima
nad više projekata odjednom: jedan prompt u N projekata, izolacija u git worktree-ovima,
prenos/portovanje koda između projekata, recepti (kombinacije Claude + Codex) i upravljanje
pokrenutim aplikacijama preko njihovog MCP-a. Interfejsi: CLI `ork`, nativna egui aplikacija
`orkestar` i MCP server (`ork mcp`). Orkestar je „sedma Craft aplikacija“: isti stack i
konvencije kao ArtCraft repoi (edition 2024, egui/eframe 0.36, `craft-ui`, `cargo xtask ci`).

## Tvrda pravila (ne krše se ni u jednom tasku)

1. **Samo mesečne pretplate, nikad API.** Agenti se pokreću isključivo kao lokalni
   CLI procesi `claude` (prijava `claude.ai` — Pro/Max) i `codex` (prijava „ChatGPT“ —
   Plus/Pro). Zabranjeni su crate-ovi za Anthropic/OpenAI API i bilo kakav HTTP poziv ka
   njihovim API-jima. Svaki child proces dobija okruženje **bez** `ANTHROPIC_API_KEY`,
   `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_USE_BEDROCK`,
   `CLAUDE_CODE_USE_VERTEX`, `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `CODEX_API_KEY`. Pre
   pokretanja se proverava: `claude auth status --json` → `loggedIn: true` i
   `authMethod: "claude.ai"`; `codex login status` → „Logged in using ChatGPT“.
2. **Ciljni repoi se ne menjaju bez korisnika.** Orkestar ništa ne dodaje u ciljne projekte
   (ni `CLAUDE.md`, ni `.gitignore`). Sav rad ide u worktree van repoa na grani
   `ork/<id>-<slug>`; spajanje u `main` je uvek eksplicitna akcija korisnika (izuzetak:
   zadatak koji je korisnik pokrenuo sa `--in-place`).
3. **Korisnik bira dozvole, uključujući „Dangerously skip permissions“.** Režim se bira
   po zadatku, kao podrazumevani po projektu i globalno. Dangerous režim je potpuno
   podržan i nije zaključan — samo je jasno označen (crveni bedž) i upisan u audit log.
4. **Testovi nikad ne troše pretplatu.** Adapteri se testiraju lažnim agentom (`fake-agent`
   binar iz `orkestar-testkit`) koji reprodukuje snimljene JSONL fixture-e.
5. **Nikad panic u isporučenom kodu** (kao u ArtCraft repoima): workspace lints zabranjuju
   `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` van testova;
   `unsafe_code = "deny"`.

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
`codex exec resume` nema `--sandbox`; tada se šalje `-c sandbox_mode="…"`.

## Pravila projekta za Claude bez CLAUDE.md

Codex sam čita `AGENTS.md`, a Claude Code čita `CLAUDE.md`. Za projekat koji ima
`AGENTS.md` a nema `CLAUDE.md` (trenutno `photocraft`), Claude adapter prosleđuje sadržaj
`AGENTS.md` preko `--append-system-prompt-file` — ciljni repo se ne dira. Claude čuva
dodati system prompt u sesiji, pa se pri `--resume` ne šalje ponovo.

## Stack (Rust, edition 2024, rust-version 1.95, resolver 3)

- CLI: `clap` (derive). Greške: `thiserror`. Log: `log` + `env_logger`.
- Serijalizacija: `serde`, `serde_json`; konfiguracija i recepti u **TOML** (`toml`,
  `toml_edit` za izmene koje čuvaju komentare).
- Skladište: `rusqlite` (feature `bundled`), fajl `~/.orkestar/orkestar.db`, WAL.
- Paralelizam: `std::thread` + kanali (bez tokio), kao u Craft aplikacijama.
- Procesi: `std::process::Command` + `process_group(0)`; gašenje grupe i `statvfs` preko
  `rustix` (sigurni API, jer je `unsafe_code` zabranjen).
- IPC: Unix socket `~/.orkestar/ork.sock` (prava 0600), JSON linije. Bez HTTP-a, bez tokena.
- UI: `eframe`/`egui` 0.36 + `craft-ui` (git rev isti kao u vectorcraft-u), `egui_extras`,
  `egui_kittest` za UI testove; kontrolni kanal `--control <port>` sa `ui.screenshot`
  po uzoru na `vectorcraft/crates/ui-egui/src/control.rs` (podrazumevani port 7990, da se
  ne sudara sa Craft aplikacijama na 7979).
- MCP: ručno napisan JSON-RPC 2.0 preko stdio, po uzoru na `vectorcraft/crates/mcp`
  (samo `serde_json` + `log`).
- Ostalo: `globset`, `escargot` (gradi `fake-agent` u testovima), `tempfile`, `proptest`.
- Provera kvaliteta: `cargo xtask ci` = `cargo fmt --check` + `cargo clippy --workspace
  --all-targets -- -D warnings` + `cargo test --workspace` + `cargo xtask layers` + test
  da nema API zavisnosti.

## Struktura repoa i slojevi

```
crates/
  proto/     orkestar-proto    L0  tipovi: AgentKind, PermissionMode, TaskState, AgentEvent, IPC poruke
  agents/    orkestar-agents   L1  adapteri (claude, codex), env, spawn, auth, limits, dozvole → flagovi
  core/      orkestar-core     L2  config, db, registry, selektori, worktree, snapshot, runner, red, provere, prenos, pretraga, audit
  recipes/   orkestar-recipes  L3  TOML recepti, DAG izvršavanje
  ipc/       orkestar-ipc      L1  Unix socket okvir, klijent i server (zavisi samo od proto)
  daemon/    orkestar-daemon   L4  ork daemon: drži runner, služi IPC
  mcp/       orkestar-mcp      L4  MCP server (ork mcp) + MCP klijent ka aplikacijama
  ui-egui/   orkestar-ui-egui  L5  ekrani i kontrole; zavisi SAMO od proto + ipc (tanak UI)
  testkit/   orkestar-testkit      fake-agent binar, privremeni git repoi, fixture-i
apps/
  ork/       CLI `ork` (uklj. `ork daemon`, `ork mcp`)
  orkestar/  desktop aplikacija (eframe)
xtask/       ci, layers, record-fixtures, smoke, bundle
recipes/     ugrađeni recepti (*.toml)
```

`cargo xtask layers` proverava da ništa ispod L5 ne zavisi od egui/eframe i da `ui-egui`
ne zavisi od `core`. Crate-ovi se dodaju u workspace onda kada ih neki task prvi put treba.

Podaci korisnika: `~/.orkestar/` (`config.toml`, `orkestar.db`, `ork.sock`, `worktrees/`,
`snapshots/`, `patches/`, `recipes/`, `reports/`, `logs/`). Za testove koren menja
promenljiva `ORKESTAR_HOME`.

## Ko izvršava zadatke

- **Faza 1:** `ork` pokreće runner u svom procesu.
- **Od Faze 2:** runner živi u pozadinskom procesu `ork daemon` (zadaci rade i kad se
  prozor zatvori). CLI, desktop aplikacija i `ork mcp` su klijenti preko Unix socket-a;
  aplikacija i CLI pokreću daemon ako ne radi.

## Ključni tipovi (orkestar-proto)

```rust
pub enum AgentKind { Claude, Codex }
pub enum PermissionMode { Read, Standard, Auto, Dangerous }
pub enum TaskState { Queued, Running, Checking, NeedsReview, Merged, Discarded, Failed, Limited, Cancelled }

pub enum AgentEvent {
    SessionStarted { session_id: String },
    Text { text: String },
    ToolCall { name: String, input: serde_json::Value },
    ToolResult { name: Option<String>, ok: bool, summary: String },
    FileChange { path: String, kind: FileChangeKind },
    Usage { input_tokens: Option<u64>, output_tokens: Option<u64>, turns: Option<u32> },
    LimitReached { resets_at_ms: Option<i64>, raw: String },
    Error { message: String },
    Done { ok: bool, final_text: Option<String> },
}
```

Vreme se čuva kao unix milisekunde (`i64`).

## Ciljni projekti

`~/Desktop/experiments/{designcraft,effectcraft,filmcraft,lightcraft,photocraft,vectorcraft}`
— ArtCraft paket, Rust Cargo workspace-ovi (`crates/`, `apps/`, `xtask/`), svi na `main`.

- Imaju crate-ove istog imena (`color`, `geom`, `engine`, `render`, `ui-egui`, `gpu`,
  `text`, `psd`, `pdf`, `svg`…) ali su to **nezavisne implementacije** (npr. `color`
  889 linija u lightcraft-u, 7358 u vectorcraft-u). Paketi se zovu `<projekat>-<crate>`
  (`photocraft-color`). Prenos zato znači **portovanje**, ne kopiranje.
- `target/` ima 20–29 GB po projektu → sccache, `cargo check`, brisanje `target/`
  napuštenih worktree-ova, limit paralelnih zadataka po projektu.
- Svi imaju `AGENTS.md`; `photocraft` nema `CLAUDE.md` (rešava se bez diranja repoa, gore).
- Svih 6 aplikacija ima kontrolni kanal (JSON linije na `127.0.0.1:<port>`, opisan u
  `docs/control-protocol.md`; uključuje se sa `--control <port>` ili `<APP>_CONTROL_PORT`) i
  `<app>-cli mcp` (headless ili povezan na pokrenutu aplikaciju). Podrazumevani portovi:
  vectorcraft 7979, designcraft 7979 (sudar), lightcraft 7980, photocraft 7878 (traži token,
  `--control-token-file`), filmcraft 9876, effectcraft 9877.

## Instalirane aplikacije (DMG)

Orkestar upravlja aplikacijama primarno kao **instaliranim `.app` paketima** iz
`/Applications` (ili `~/Applications`), bez koda i bez `cargo`-a: pokreće
`<App>.app/Contents/MacOS/<exe> --control <port>` sa jedinstvenim portom (i token fajlom za
PhotoCraft) i razgovara direktno preko kontrolnog protokola. macOS `.app` ne sadrži
`<app>-cli`; ako ga korisnik raspakuje iz release zip-a, Orkestar nudi i njegove MCP alate.
Aplikacija pokrenuta iz Dock-a nema kontrolni kanal, pa je Orkestar ponovo pokreće sa kanalom
tek uz potvrdu korisnika. Rad agenata na kodu (Faze 1–3) i dalje koristi izvorne repoe —
instalirana aplikacija dobija nove izmene tek sa novim release-om.

## Faze

1. **Jezgro (CLI)** — registar, samo-pretplata, dozvole, adapteri, worktree, `ork run`.
2. **Desktop aplikacija (egui)** — `ork daemon`, Unix socket, aplikacija sa uživo tokom,
   prompt barom i izborom dozvola, pregledom izmena i spajanjem.
3. **Prenos i MCP hub** — copy/port/sync, pretraga, Orkestar MCP, upravljanje instaliranim
   aplikacijama preko kontrolnog kanala.
4. **Recepti** — TOML DAG, unakrsni pregled, bolji od dva, prenos u sve, audit dupliranja.
