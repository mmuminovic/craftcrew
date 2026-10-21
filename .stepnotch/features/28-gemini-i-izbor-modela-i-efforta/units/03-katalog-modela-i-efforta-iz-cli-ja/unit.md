---
schema_version: 1
id: e18fccda-98b0-48cf-946d-6ce06cb7882a
slug: katalog-modela-i-efforta-iz-cli-ja
title: 'Katalog modela i effort-a, pročitan iz svakog CLI-ja'
order: 3
status: done
current_iteration: 1
unit_base: 851c927a1af045e5f4f1a120dee22c5d4b30e674
git_base: 851c927a1af045e5f4f1a120dee22c5d4b30e674
acceptance:
  - >-
    `craftcrew-proto` ima `AgentModels {agent, models: [AgentModel {id, name,
    efforts, default_effort}], efforts, default_effort, source: cli|builtin,
    cli_version, error}` sa serde testom
  - >-
    Codex: modeli iz `codex debug models` (samo `visibility: "list"`, po
    `priority`), a svaki ima svoje efforte iz `supported_reasoning_levels` i
    `default_reasoning_level` (test na fixture JSON-u)
  - >-
    Claude: aliasi (fable/opus/sonnet/haiku) i efforti pročitani iz `claude
    --help`; kad tekst nije prepoznat, koristi se ugrađena lista uz `source:
    builtin` (test na oba slučaja)
  - >-
    Gemini: modeli iz `agy models` (red po model), efforti iz `agy --help` ili
    ugrađeni `low|medium|high`; `agy` koji nije instaliran daje `error`, ne pad
  - >-
    Daemon `agents.models {agent?, refresh?}` vraća katalog jednog ili sva tri
    agenta, keširan u `~/.craftcrew/cache/agents/<agent>-models.json` jedan dan
    i za verziju CLI-ja; `refresh` ga ponovo čita
  - >-
    `craftcrew agents models [claude|codex|gemini] [--refresh] [--json]`
    ispisuje tabelu model → efforti (podrazumijevani označen)
  - >-
    `fake-agent` odgovara na `codex debug models`, `claude --help` i `agy
    models` / `agy --help` (fixture-i), tako da testovi ne zovu prave CLI-jeve
  - >-
    `docs/ARCHITECTURE.md` ima odjeljak „Models and effort“ koji opisuje izvore
    i keš
priority: normal
tags:
  - agents
  - models
estimate: null
depends_on:
  - 1ca6f44c-4e87-4a1a-87af-7920f985cd98
checks: []
---

## Context
Korisnik želi birati model i effort za svakog od tri agenta (Claude Code, Codex, Gemini preko
`agy`) iz onoga što taj CLI **stvarno nudi**, a ne iz ručno održavane liste. Ova jedinica pravi
samo katalog: šta svaki CLI nudi, pročitano iz samog CLI-ja, keširano u daemon-u i dostupno preko
IPC-a i CLI-ja. Slanje izabranog modela i effort-a agentu, podrazumijevane vrijednosti i provjera
izbora dolaze u sljedećoj jedinici, a biranje u aplikaciji u jedinici poslije nje.

`AgentKind::Gemini` i `auth::locate(Gemini)` (binarni fajl `agy`) već postoje iz prve jedinice
ove feature.

## What to do
1. **Tipovi** u `crates/proto/src/ipc.rs`:
   ```rust
   pub struct AgentModel { pub id: String, pub name: String, pub efforts: Vec<String>, pub default_effort: Option<String> }
   pub struct AgentModels {
       pub agent: AgentKind,
       pub models: Vec<AgentModel>,      // in the CLI's order; empty: the CLI lists none
       pub efforts: Vec<String>,         // for a model the list does not name (a full Claude name)
       pub default_effort: Option<String>,
       pub source: CatalogSource,        // Cli | Builtin
       pub cli_version: Option<String>,
       pub error: Option<String>,        // e.g. "agy is not installed"
   }
   ```
2. **Čitanje** u novom modulu `crates/agents/src/models.rs`. Čiste funkcije parsiraju tekst i
   JSON, a funkcija s I/O pokreće CLI kroz isto očišćeno okruženje
   (`env::build_agent_env`) s timeout-om od ~20 s, kao `auth.rs`:
   - **Codex**: `codex debug models` → JSON `{"models":[{slug, display_name, visibility,
     priority, default_reasoning_level, supported_reasoning_levels:[{effort, description}]}]}`.
     Uzmi samo `visibility == "list"`, sortiraj po `priority`, a `id = slug`,
     `name = display_name`. Agent-level `efforts` je unija efforta svih modela, poredana
     low < medium < high < xhigh < max < ultra.
   - **Claude**: nema komande za listu. Iz `claude --help`:
     - `--model` opis („Provide an alias for the latest model (e.g. 'fable', 'opus', or
       'sonnet') or a model's full name“) → aliasi iz navodnika, plus `haiku` ako ga tekst
       spominje ili je u ugrađenoj listi;
     - `--effort` opis („(low, medium, high, xhigh, max)“) → efforti.

     Svaki alias dobija sve efforte. Ugrađena rezerva (`source: builtin`): aliasi
     `fable, opus, sonnet, haiku` i efforti `low, medium, high, xhigh, max`. Prilikom parsiranja
     help teksta spoji prelomljene redove.
   - **Gemini**: `agy models` → po jedan slug u redu (npr. `gemini-3.8-flash-high`); prazne redove
     i zaglavlja preskoči. Efforti iz `agy --help` (`--effort` opis) ili ugrađeni
     `low, medium, high`. Ako slug već nosi effort kao sufiks (`-low|-medium|-high`), taj model
     dobija prazne `efforts`: effort je u imenu i `--effort` se ne šalje. Ako `agy models` vrati
     drugačiji format (JSON ili tabelu), podrži ga i dodaj fixture.
   - CLI koji nije nađen ili je pao → `AgentModels` sa `error` i ugrađenim efortima, nikad panic.
3. **Daemon** (`crates/daemon/src/methods.rs`, blizu `agents.limits`), metoda
   `agents.models {agent?, refresh?}` → `Vec<AgentModels>`:
   - keš u `~/.craftcrew/cache/agents/<agent>-models.json` (`paths`), važi dan i dok je verzija
     CLI-ja ista;
   - `refresh: true` čita ponovo;
   - čitanje ide van glavnog lock-a, jer CLI može trajati sekundama.
4. **CLI** `craftcrew agents models [AGENT] [--refresh] [--json]` (novi top-level `agents`,
   `apps/craftcrew/src/main.rs`, `override_usage` i modulski doc-komentar na vrhu). Ispis po
   agentu:
   ```
   Codex (codex-cli 0.163.0, from the CLI)
     gpt-6.1-sol    GPT-6.1-Sol   low* medium high xhigh max ultra
     …
   Claude Code (2.1.305, from the CLI)
     fable opus sonnet haiku      low medium high* xhigh max   (or a full model name)
   Gemini (agy not installed)
   ```
   Podrazumijevani effort je označen `*`.
5. **testkit**: fixture-i `crates/testkit/fixtures/models/`:
   - `codex-debug-models.json`: skraćen pravi izlaz sa ove mašine (codex-cli 0.163.0), sa
     modelima `list` i `hide`;
   - `claude-help.txt`: pravi `claude --help` (2.1.305), samo relevantni redovi;
   - `agy-models.txt` i `agy-help.txt` prema dokumentaciji.

   `fake-agent` ih vraća na `codex debug models`, `claude --help`, `agy models` i `agy --help`.
6. **Dokumentacija**: `docs/ARCHITECTURE.md`, novi odjeljak „Models and effort“ (izvori po
   agentu, keš, `source: builtin`), i spisak IPC metoda ako postoji.

## Details
- Pravi Codex katalog na ovoj mašini (`codex debug models`) ima npr. `gpt-6.1-sol`
  (efforti low…ultra, podrazumijevani low), `gpt-6-sol` i `gpt-5.6-luna` (low…max), a
  `gpt-reserve` i `codex-auto-review` su `visibility: "hide"`. Ne hardkoduj ova imena u kodu,
  samo u fixture-ima.
- `claude --help` (2.1.305) ima redove:
  `--effort <level>  Effort level for the current session (low, medium, high, xhigh, max)` i
  `--model <model>  Model for the current session. Provide an alias for the latest model (e.g. 'fable', 'opus', or 'sonnet') or a model's full name.`
  Opis je prelomljen preko više redova.
- `agy` dokumentacija: `--model` prima slug iz `agy models`, `--effort` je `low|medium|high`.
- Kod u `craftcrew-agents` je L1 i ne zna za daemon. Keš i IPC su u daemon-u.
- Nema `unwrap`/`expect` van testova; eksterni JSON preko `.get()`.
- UI se ne mijenja u ovoj jedinici.

## Out of scope
- Slanje modela/effort-a agentu (`--effort`, `-c model_reasoning_effort`), `[agents.<agent>]` u
  `config.toml`, provjera izbora i popravka `--agent both`: jedinica 04.
- Birači u prompt baru i Podešavanjima: jedinica 05.
