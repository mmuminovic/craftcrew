---
schema_version: 1
id: 44fd9d30-bc79-4c54-b771-cab1b49b78fd
slug: model-i-effort-po-agentu-kroz-cli
title: 'Model i effort po agentu — config, CLI, zadaci i popravka `--agent both`'
order: 4
status: done
current_iteration: 1
unit_base: ab3cb307c0e7ff8fb96356819ae4d61d923f445b
git_base: ab3cb307c0e7ff8fb96356819ae4d61d923f445b
acceptance:
  - >-
    `AgentRunOptions.effort` postoji; Claude dobija `--effort <e>`, Codex `-c
    model_reasoning_effort="<e>"` (i u `exec resume`), Gemini `--effort <e>`;
    bez effort-a nema zastavice (testovi komandi)
  - >-
    Migracija 014 dodaje `tasks.effort`; `TaskSummary`/detalji zadatka imaju
    `effort`, a nastavak (`continue`) i sljedeća poruka sesije istom agentu ga
    nasljeđuju kao model
  - >-
    `config.toml` ima `[agents.claude]`, `[agents.codex]`, `[agents.gemini]` sa
    `model = ""` i `effort = ""` (komentari); `craftcrew config set
    agents.codex.effort high` radi
  - >-
    Redoslijed: izbor zadatka > `[agents.<agent>]` > podrazumijevani CLI-ja;
    zadatak bez izbora ne šalje zastavicu (test)
  - >-
    `craftcrew run`, `craftcrew session send` i `craftcrew continue` primaju
    `--effort <e>` pored `--model <m>`; IPC (`tasks.enqueue`, `sessions.send`,
    MCP `run_task`) prima `effort`
  - >-
    Effort koji izabrani model ne podržava (po katalogu iz `agents.models`)
    odbija se prije pokretanja porukom sa dozvoljenim vrijednostima; nepoznat
    model kod Codex-a/Gemini-ja daje upozorenje, kod Claude-a je dozvoljeno puno
    ime
  - >-
    `--agent both`: goli `--model`/`--effort` se odbija sa objašnjenjem;
    `--model claude=opus --model codex=gpt-6-sol` (i isto za `--effort`) daje
    svakom agentu svoj, a bez izbora svaki uzima svoj `[agents.<agent>]` (test u
    `apps/craftcrew/tests/both.rs` sa `FAKE_AGENT_LOG`)
  - '`sessions.coordinator_model` ima par `sessions.coordinator_effort`'
  - >-
    `docs/ARCHITECTURE.md` (Models and effort, Working modes › Both, Sessions)
    opisuje pravila
priority: normal
tags:
  - agents
  - models
estimate: null
depends_on:
  - e18fccda-98b0-48cf-946d-6ce06cb7882a
  - 30339450-ece3-4ad0-b068-1fd064e1e4b0
checks: []
---

## Context
CraftCrew ima tri agenta: Claude Code (`claude -p`), Codex (`codex exec`) i Gemini (`agy -p`,
Antigravity CLI). Model se danas može zadati samo za cijeli zadatak (`craftcrew run --model`,
`AgentRunOptions.model`, kolona `tasks.model`). Effort ne postoji nigdje. Prethodna jedinica je
dodala katalog `agents.models` (`AgentModels` po agentu: modeli, efforti po modelu,
podrazumijevani, `source`).

Ova jedinica dovodi model i effort do agenta:
- podrazumijevane vrijednosti po agentu u `config.toml`;
- izbor po zadatku iz CLI-ja i IPC-a;
- provjera izbora prema katalogu;
- popravka greške: `--agent both --model opus` danas šalje isti model i Codex-u, pa Codex pada
  (`crates/core/src/runner.rs:75` pravi oba zadatka sa istim `spec.model`).

## What to do
1. **Adapteri** (`crates/agents/src/adapter.rs`, `claude.rs`, `codex.rs`, `gemini.rs`): dodaj
   `pub effort: Option<String>` u `AgentRunOptions` (default `None`).
   - Claude: `--effort <e>` pored `--model`.
   - Codex: `-c model_reasoning_effort="<e>"`, i za `codex exec` i za `codex exec resume`. Ime
     ključa provjeri na `codex exec --help` / config dokumentaciji, a vrijednosti su one iz
     `supported_reasoning_levels`.
   - Gemini: `--effort <e>`. Izuzetak je model čiji slug već nosi effort (katalog daje prazne
     `efforts`); tada se `--effort` ne šalje.

   Ažuriraj doc-komentare s oblikom komande na vrhu modula i testove komandi.
2. **Baza**: migracija `crates/core/src/migrations/014_task_effort.sql`
   (`ALTER TABLE tasks ADD COLUMN effort TEXT`), registrovana u `db.rs`. `set_task_options`
   (danas model i max_turns) dobija effort. `TaskSummary`/detalji zadatka i
   `repo/tasks.rs` čitaju `effort`. Nastavak (`crates/daemon/src/runner.rs` oko reda 652)
   kopira effort kao model.
3. **Config** (`crates/core/src/config.rs`):
   ```toml
   # Model and effort each agent uses when a task does not choose: empty is the CLI's own default.
   # `craftcrew agents models` lists what each CLI offers.
   [agents.claude]
   model = ""
   effort = ""
   [agents.codex]
   model = ""
   effort = ""
   [agents.gemini]
   model = ""
   effort = ""
   ```
   Uz to `sessions.coordinator_effort = ""` pored `coordinator_model`. Svi ključevi idu u listu
   za `config set` (tekst). Nepoznat effort u config-u ne ruši čitanje config-a; provjerava se
   pri slanju zadatka.
4. **Razrješavanje** na jednom mjestu (npr. `craftcrew_core::runner::agent_choice(task, config)`
   ili gdje runner već postavlja `opts.model = task.model`, `crates/daemon/src/runner.rs:524`):
   - model = zadatak > `[agents.<agent>].model` > ništa;
   - effort = zadatak > `[agents.<agent>].effort` > ništa.

   U zadatku se čuva ono što je korisnik izabrao, a razrješava se pri pokretanju, da promjena
   config-a važi za zadatke u redu.
5. **Provjera** prije stavljanja u red (daemon, `tasks.enqueue` i `sessions.send`), prema
   katalogu iz `agents.models` (keš; ako ga nema, preskoči uz `log::info!`):
   - effort koji model ne podržava → greška „gpt-6-luna does not support effort ultra; choose
     one of: low, medium, high, xhigh, max“;
   - model kojeg nema u listi → za Codex i Gemini upozorenje u odgovoru (`warnings`), ne greška
     (CLI zna i skrivene modele); za Claude je puno ime uvijek dozvoljeno.
6. **CLI i IPC**:
   - `--effort <E>` za `craftcrew run`, `craftcrew session send` i `craftcrew continue`, pored
     `--model`;
   - pomoćni tekst: „see `craftcrew agents models`“;
   - IPC parametri `effort` u `EnqueueParams` (`methods.rs:499`), `sessions.send` i
     `retry_request` (`crates/ui-egui/src/sessions_screen.rs:130`, da „Retry“ zadrži effort);
   - MCP `run_task` i `continue_task` (`apps/craftcrew/src/mcp_control.rs:69`, `241`): `effort`
     u šemi i u listi ključeva.
7. **`--agent both`** (`apps/craftcrew/src/run.rs`, `crates/core/src/runner.rs:75`):
   - `--model` i `--effort` postaju ponovljivi i primaju `agent=value`;
   - goli `--model opus` uz `both` → greška „with --agent both, give each agent its own:
     --model claude=opus --model codex=gpt-6-sol (or set [agents.<agent>] model)“;
   - `TaskSpec` dobija mapu po agentu, pa svaki od dva zadatka dobija svoj model i effort;
   - bez izbora svaki uzima `[agents.<agent>]`;
   - isto važi za `agent=` oblik kad agent nije `both`: ime mora biti taj agent.
8. **Sesije** (`crates/daemon/src/sessions.rs:485`): effort se nasljeđuje kao model, ali samo od
   poruke istom agentu (razgovor koji se nastavlja). Kad poruka prelazi na drugog agenta, model i
   effort prethodnog se **ne** prenose. Provjeri da to danas važi i za model; ako ne važi,
   popravi. Koordinator koristi `coordinator_effort` (prazno: effort poruke).
9. **Dokumentacija**: `docs/ARCHITECTURE.md` › Models and effort (redoslijed izbora, zastavice
   po CLI-ju, provjera), Working modes › Both, Sessions (nasljeđivanje), Key types (`TaskSummary`).

## Details
- Postojeći kod: `apps/craftcrew/src/main.rs:168` (`--model`, „Claude `--model`, Codex `-m`“),
  `apps/craftcrew/src/run.rs:44` i `143`, `crates/agents/src/claude.rs:80`,
  `crates/agents/src/codex.rs:86`, `crates/daemon/src/crew.rs:60` (`Brief.model`, dodaj
  effort), `crates/daemon/src/sessions.rs:321/350/360/362/400`.
- Testovi:
  - komande po adapteru;
  - `config` (šablon, `set`, čitanje);
  - migracija (`db.rs` testovi);
  - `apps/craftcrew/tests/both.rs`: dva zadatka, svaki sa svojim `--model`/`--effort` u
    `FAKE_AGENT_LOG`;
  - `apps/craftcrew/tests/sessions.rs`: effort se nasljeđuje istom agentu, a ne drugom;
  - provjera efforta sa katalogom iz fixture-a.
- Lažni CLI-jevi: `fake-agent` već odgovara na `codex debug models` / `claude --help` /
  `agy models`.
- Nema `unwrap`/`expect` van testova.

## Out of scope
- Birači modela i effort-a u aplikaciji (prompt bar, Podešavanja › Agents, prikaz u zadatku):
  jedinica 05.
- „Both“ sa Gemini-jem kao trećim.
- Recepti: polje `effort` u `[[steps]]` agent koraka nije dio ove jedinice (`follow_ups` ako
  zatreba).
