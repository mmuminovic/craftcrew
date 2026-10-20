---
schema_version: 1
id: 1ca6f44c-4e87-4a1a-87af-7920f985cd98
slug: gemini-adapter-agy
title: 'AgentKind::Gemini i adapter za Antigravity CLI (agy)'
order: 1
status: done
current_iteration: 1
unit_base: ff0d07f91479d8fdfc0b8c21db983cf602470227
git_base: ff0d07f91479d8fdfc0b8c21db983cf602470227
acceptance:
  - >-
    `AgentKind::Gemini` ("gemini") postoji u `craftcrew-proto`; `AgentKind::ALL`
    ga sadrži, a cijeli workspace se gradi (`cargo xtask ci` prolazi, `cargo
    xtask check-windows` čist)
  - >-
    `get_adapter(AgentKind::Gemini)` gradi komandu `agy -p --output-format
    stream-json …` s promptom samo na stdin-u; test provjerava zastavice za
    svaki režim dozvola, `--model`, nastavak (`--conversation <id>`) i
    `--add-dir`
  - >-
    Parser pretvara `init` / `step_update` / `result` linije (fixture u
    `crates/testkit/fixtures/gemini/`) u `SessionStarted`, `Text`, `ToolCall`,
    `ToolResult`, `Usage` i `Done`; neuspješan `result` daje `Error` i
    `Done{ok:false}`
  - >-
    `max_turns` se poštuje brojanjem završenih koraka alata (`stop_reason`), kao
    kod Codex-a, a `--print-timeout` ne prekida dugačke zadatke
  - >-
    Okruženje agenta nema Google ključeve (`GEMINI_API_KEY`, `GOOGLE_API_KEY`,
    `GOOGLE_APPLICATION_CREDENTIALS`, `GOOGLE_GENAI_USE_VERTEXAI`,
    `GOOGLE_CLOUD_PROJECT`, …); `is_billing` ih prepoznaje i test to provjerava
    po imenu
  - >-
    `auth::locate(Gemini)` nalazi `agy` (`~/.local/bin`, PATH, Windows
    `%LOCALAPPDATA%\agy\bin`), a `auth::check` daje prijavljen / nije prijavljen
    / nije instaliran bez trošenja pretplate u testovima
  - >-
    Prepoznavanje limita pretplate radi za Gemini (`limits::PATTERNS`), uz test
    na tekstu iz fixture-a
  - >-
    `fake-agent` pozvan kao `agy` odgovara fixture-ima (verzija, `-p`
    stream-json, prijava); `crates/testkit/fixtures/README.md` kaže odakle su
    linije
  - >-
    `docs/ARCHITECTURE.md` (pravilo 2, `AgentKind`, tabela dozvola, Platforme)
    opisuje Gemini/agy
priority: normal
tags:
  - agents
  - gemini
estimate: null
depends_on: []
checks: []
---

## Context
CraftCrew pokreće agente samo kao lokalne CLI procese preko mjesečne pretplate
(`docs/ARCHITECTURE.md`, pravilo 2). Danas postoje dva agenta: `claude -p` i `codex exec`. Ova
feature dodaje trećeg: **Gemini preko Antigravity CLI-ja `agy`**. To je Googleov nasljednik Gemini
CLI-ja i jedini način da se Gemini koristi s Google AI Pro/Ultra pretplatom: od 18. 6. 2026.
`gemini` CLI radi samo s API ključem, pa se **ne koristi**.

Ova jedinica dodaje samo varijantu u `craftcrew-proto` i adapter u `craftcrew-agents`, zajedno s
okruženjem, pronalaženjem binarnog fajla, prijavom, limitima, lažnim agentom i fixture-ima.
Povezivanje s runner-om, daemon-om, CLI-jem i aplikacijom radi sljedeća jedinica.

**`agy` na ovoj mašini nije instaliran.** Testovi ga ionako ne smiju koristiti (pravilo 5), pa se
sve radi prema dokumentaciji ispod i preko `fake-agent`-a. Ako ga korisnik u međuvremenu
instalira (`curl -fsSL https://antigravity.google/cli/install.sh | bash`, pa interaktivna prijava
`agy`), smiješ pokrenuti `agy --help` i `agy models` da potvrdiš zastavice. Pravi zadatak kroz
`agy -p` pokreni samo ako to korisnik izričito traži.

## What to do
1. **proto**: u `crates/proto/src/lib.rs` dodaj `AgentKind::Gemini = "gemini"` s doc-komentarom
   („Gemini: `agy` (Antigravity CLI), signed in with a Google AI Pro/Ultra account“). Popravi svaki
   iscrpni `match` u workspace-u (oko 40 fajlova: `grep -rn "AgentKind::Codex"`) najmanjom
   ispravnom promjenom. Ime za prikaz je „Gemini“. Fiksne liste za biranje agenta u UI-ju
   (`prompt_bar.rs`, Podešavanja) ostaju bez Gemini-ja: njih proširuje sljedeća jedinica, kad
   Gemini zadaci stvarno rade. Kroz runner Gemini zasad ne mora proći kraj-do-kraja.
2. **Adapter** `crates/agents/src/gemini.rs` (`GeminiAdapter`, registrovan u
   `adapter::get_adapter`). Modul počinje doc-komentarom s oblikom komande, kao `claude.rs` i
   `codex.rs`. Komanda:
   - `agy -p --output-format stream-json --print-timeout <dugo, npr. 24h>`: podrazumijevani
     `5m` bi prekidao zadatke, a CraftCrew već ima svoje gašenje i `max_turns`;
   - `[--conversation <session_id>]` za nastavak;
   - `[--model <m>]`;
   - `--add-dir <dir>` za `<workspace>/exchange`, `extra_dirs` i `read_dirs`;
   - zastavice dozvola (korak 3);
   - prompt **samo na stdin-u**. `-p` bez vrijednosti čita stdin; potvrdi u dokumentaciji ili
     `agy --help`. Ako `-p` mora dobiti tekst, prompt ide preko `--input-format stream-json` kao
     `{"event":"user","message":{"content":"…"}}` na stdin-u. Nikad ga ne stavljaj u argumente.
3. **Dozvole** (`crates/agents/src/permissions.rs`, `permission_args`):
   - `read` → `--mode plan --sandbox`;
   - `standard` → `--mode accept-edits --sandbox`;
   - `auto` → `--mode accept-edits`, uz ono što `agy` nudi za automatsko odobravanje, ako postoji;
   - `dangerous` → `--dangerously-skip-permissions`.

   Važno: u headless režimu `agy` alat koji traži odobrenje tiho odbije („soft-denied“, izlaz
   0). CraftCrew-ovi MCP alati (server `craftcrew`) moraju biti dozvoljeni bez pitanja u svakom
   režimu, jer hub sam provodi dozvole aplikacija. Iz dokumentacije
   (`https://antigravity.google/docs/cli/`, settings `permissions.allow`) nađi kako se to postiže
   po workspace-u: npr. `<cwd>/.agents/settings.json` ili ekvivalent, s pravilom za MCP server
   `craftcrew`. Taj fajl piše runner (sljedeća jedinica). Ovdje dodaj čistu funkciju
   `gemini::workspace_settings(mode) -> serde_json::Value` i test. Ako se ne može potvrditi,
   zapiši to u `follow_ups`.
4. **Parser** (`LineParser`), NDJSON s poljem `event`:
   - `init` → `SessionStarted{session_id: conversation_id}`;
   - `step_update`, `step_type: "agent_response"`: `text_delta` se skuplja, a kad stigne
     `state: "DONE"` → `Text`;
   - `step_update`, `step_type: "tool"`: `ACTIVE` → `ToolCall{name: tool_name,
     input: tool_info.parameters}`, a `DONE` → `ToolResult{name, ok: tool_info.error == null,
     summary: kratak output ili error.message}`;
   - `result` → `Usage{input_tokens, output_tokens, turns: num_turns, cache_read_tokens}`, pa
     `Done{ok: status == "SUCCESS", final_text: response}`;
   - `result` sa statusom koji nije `SUCCESS` → prvo `Error{message: error}` (i limit, ako je
     tekst limita), pa `Done{ok:false}`;
   - nepoznata linija → `log::debug!`.

   `max_turns`: `agy` nema `--max-turns`, pa parser broji završene korake alata i preko
   `stop_reason` traži gašenje porukom `adapter::turns_exceeded`, isto kao `codex.rs`.
   `context_tokens`: ako `step_update.usage` agentovog odgovora daje ulaz zadnjeg zahtjeva, uzmi
   njega; inače `None`.
5. **Okruženje** (`crates/agents/src/env.rs`): Google ključevi i preklopnici na API se uklanjaju.
   Dodaj ih u `REMOVED_VARS` i/ili u pravilo s prefiksom: `GEMINI_API_KEY`, `GOOGLE_API_KEY`,
   `GOOGLE_APPLICATION_CREDENTIALS`, `GOOGLE_GENAI_USE_VERTEXAI`, `GOOGLE_CLOUD_PROJECT`,
   `GOOGLE_CLOUD_LOCATION`, te općenito `GEMINI_*KEY|TOKEN|BASE_URL`. Ažuriraj modulski komentar.
6. **Pronalaženje i prijava** (`crates/agents/src/auth.rs`):
   - `bin_name(Gemini) = "agy"`, `display_name = "Gemini (Antigravity CLI)"`;
   - `locate` već gleda `~/.local/bin`; za Windows dodaj `%LOCALAPPDATA%\agy\bin`;
   - verzija iz `agy --version`;
   - `agy` nema dokumentovanu komandu za status prijave. Ako je `agy --help` pokaže, koristi je.
     Inače provjeri keš kredencijala (dokumentovana lokacija pod `~/.gemini/…`) bez čitanja
     tajne: `Unknown` i poruka „sign in by running `agy` once in a terminal“. Pokretanje bez
     prijave izlazi greškom „authentication required“; mapiraj je na `GEMINI_NOT_LOGGED_IN`.
   - API ključ se nikad ne prihvata kao prijava.
7. **Limiti** (`crates/agents/src/limits.rs`): obrasci za Gemini kvotu, npr. „quota“, „usage
   limit“, „rate limit“, „exhausted“ i vrijeme resetovanja ako ga tekst daje. Test na fixture
   tekstu.
8. **testkit**:
   - `fake-agent` pozvan kao `agy` (symlink kao za claude/codex):
     - `--version` → `agy 1.2.4` (`FAKE_AGENT_VERSION`);
     - `-p … --output-format stream-json` → linije iz `FAKE_FIXTURE_DIR` / `fixtures/gemini/`;
     - nema prijave (`FAKE_AGENT_STATE=gemini=none`) → izlaz 1 s „authentication required“;
   - fixture-i `crates/testkit/fixtures/gemini/` (`ok`, `mcp-tools`, `error`, `limit`) prave se
     tačno po šemi iz dokumentacije;
   - `fixtures/README.md` kaže da su sastavljeni iz dokumentacije
     (`https://antigravity.google/docs/cli/headless/`), a ne snimljeni.
9. **Dokumentacija**: u `docs/ARCHITECTURE.md` ažuriraj:
   - pravilo 2: treći CLI `agy` s Google AI Pro/Ultra, Google varijable koje se uklanjaju;
   - tabelu režima dozvola (kolona za Gemini);
   - `AgentKind` u Key types;
   - red „Finding `claude` / `codex`“ u Platformama;
   - opis crate-a `agents`.

## Details
- Šema `agy` stream-json (zvanična stranica headless):
  ```
  {"event":"init","conversation_id":"<id>","init":{"cwd":"…","tools":["…"],"permission_mode":"request-review","model":"…"}}
  {"event":"step_update","step_update":{"conversation_id":"<id>","step_index":4,"state":"DONE","step_type":"tool","tool_name":"run_command","tool_info":{"name":"run_command","parameters":{…},"output":"…","error":{"type":"…","message":"…"}},"usage":{…}}}
  {"event":"result","result":{"conversation_id":"<id>","status":"SUCCESS","response":"…","error":"…","duration_seconds":6.88,"num_turns":1,"usage":{"input_tokens":…,"output_tokens":…,"thinking_tokens":…,"cache_read_tokens":…,"total_tokens":…}}}
  ```
  - `step_type`: `user_input` | `agent_response` | `tool` | `checkpoint`; `state`: `ACTIVE` | `DONE`;
  - `status`: `SUCCESS`, `ERROR`, `CANCELED`, `INTERRUPTED`, `INVALID`, `WAITING`, `RUNNING`;
  - izlazni kodovi: 0 uspjeh (i tiho odbijen alat), 1 greška (npr. nepoznat `--model`), 2
    kontrolni zahtjevi.
- Ostale zastavice `agy` iz dokumentacije: `--effort low|medium|high` (koristi ga jedinica za
  effort, ne ova), `--agent`, `--continue`, `--json-schema`, `--mode accept-edits|plan`,
  `--sandbox`, `--add-dir`, `--dangerously-skip-permissions`, `--print-timeout`.
- Poznat problem: neke verzije `agy -p` ne ispišu ništa ili vise kad stdout nije terminal
  (issue `google-antigravity/antigravity-cli#318`). Adapter ostaje čist. Ako se to potvrdi na
  pravom `agy`, zaobilaznicu (pseudo-terminal preko `rustix`, bez `unsafe`) zapiši u `follow_ups`
  za runner; ne pravi je naslijepo.
- Nema `unwrap`/`expect`/`panic!`; eksterni JSON čitaj preko `.get()`/`as_str()`.
- Testovi: unit testovi u `gemini.rs` (komanda, parser na svakoj fixture liniji),
  `crates/agents/tests/permissions.rs` (Gemini red), `env.rs` testovi po imenu,
  `crates/testkit/tests/agent_fixtures.rs` i `fake_agent.rs` za `agy`.
- `xtask/src/no_api.rs`: dodaj Googleove API hostove (`generativelanguage.googleapis.com`,
  `aiplatform.googleapis.com`) u zabranjene i crate-ove `google-generativeai`/`gemini`
  klijenata, ako ih lista poznaje po imenu.

## Out of scope
- Pokretanje Gemini zadataka kroz runner/daemon, MCP konfiguracija u folderu zadatka,
  instrukcije i skillovi, `craftcrew run --agent gemini`, prompt bar i doctor: sljedeća jedinica.
- Izbor modela/effort-a i katalog modela: jedinice 03–05.
- `--agent both` s Gemini-jem („better of three“): nije dio ove feature.
- Snimanje pravih fixture-a (`cargo xtask record-fixtures`) za `agy`: samo `follow_ups`.
