---
schema_version: 1
id: 30339450-ece3-4ad0-b068-1fd064e1e4b0
slug: gemini-kroz-runner-cli-i-aplikaciju
title: 'Gemini zadaci kroz runner, CLI, sesije i aplikaciju'
order: 2
status: done
current_iteration: 1
unit_base: f2c6ecea5cf13618b147568325802b5216094395
git_base: f2c6ecea5cf13618b147568325802b5216094395
acceptance:
  - >-
    `craftcrew run "…" --agent gemini --apps vectorcraft` sa lažnim `agy`
    (`fake-agent`) završi zadatak kao `done`, s događajima, finalnim tekstom i
    usage-om (test u `apps/craftcrew/tests/`)
  - >-
    Folder Gemini zadatka dobija MCP konfiguraciju sa CraftCrew hubom kao
    serverom `craftcrew` (`<cwd>/.agents/mcp_config.json` ili lokacija koju
    `agy` stvarno čita) i workspace podešavanja dozvola iz
    `gemini::workspace_settings`; test provjerava sadržaj
  - >-
    Gemini dobija CraftCrew instrukcije na početku prompta nove sesije i `##
    Skills` sa putanjama do `SKILL.md`, kao Codex
  - >-
    `craftcrew session send --agent gemini` radi, a sljedeća poruka istom agentu
    nastavlja razgovor preko `--conversation <id>` (test sa `FAKE_AGENT_LOG`)
  - >-
    `default_agent = "gemini"` i `[concurrency] gemini = 1` u `config.toml` (sa
    komentarom), `craftcrew config set default_agent gemini` radi
  - >-
    Prije pokretanja se provjerava prijava
    (`auth::assert_subscription(Gemini)`); bez prijave zadatak pada s jasnom
    porukom „sign in by running `agy` once“, a ne visi
  - >-
    `craftcrew doctor` ima red za Gemini (instaliran/verzija/prijava; nije
    instaliran je upozorenje, ne greška)
  - >-
    Prompt bar u aplikaciji ima „Gemini“ pored „Claude“ i „Codex“, Podešavanja ›
    default agent i concurrency nude Gemini (`egui_kittest`), a screenshot preko
    `--control 7990` to potvrđuje
  - >-
    `docs/ARCHITECTURE.md` (dijagram, Sessions, Skills, Material folders) i
    `docs/GUIDE.md` (ako opisuje agente) spominju Gemini
priority: normal
tags:
  - agents
  - gemini
estimate: null
depends_on:
  - 1ca6f44c-4e87-4a1a-87af-7920f985cd98
checks: []
---

## Context
Prethodna jedinica je dodala `AgentKind::Gemini` i adapter `crates/agents/src/gemini.rs` za
Antigravity CLI `agy`. Adapter gradi komandu, parsira stream-json, uklanja Google ključeve iz
okruženja i nalazi `agy`. Sada Gemini treba stvarno raditi zadatke: kroz runner u daemon-u, iz
CLI-ja, u sesijama i u desktop aplikaciji, isto kao Claude i Codex. Agent radi samo preko
CraftCrew MCP huba (`craftcrew mcp --task <id>`), koji provodi dozvole aplikacija.

`agy` na ovoj mašini vjerovatno nije instaliran. Testovi ionako koriste samo `fake-agent` (pozvan
kao `agy`) i `fake-craft`, sa `CRAFTCREW_HOME` / `CRAFTCREW_WORKSPACE` u privremenim folderima.

## What to do
1. **Runner** (`crates/daemon/src/runner.rs`, priprema opcija oko reda 490–530, gdje se postavljaju
   `mcp_config_path`, `mcp_hub` i `instructions`):
   - za `AgentKind::Gemini` upiši u radni folder zadatka (ili sesije) MCP konfiguraciju sa jedinim
     serverom `craftcrew`:
     `{"mcpServers": {"craftcrew": {"command": "<craftcrew apsolutno>", "args": ["mcp", "--task", "<id>"]}}}`.
     Format i lokaciju (`.agents/mcp_config.json` po workspace-u) potvrdi u dokumentaciji
     Antigravity CLI-ja. Ako `agy` ima zastavicu za MCP konfiguraciju, prednost ima zastavica.
   - upiši i workspace podešavanja dozvola iz `craftcrew_agents::gemini::workspace_settings(mode)`;
   - fajlove piši kao privatne (`craftcrew_craft::process` helperi, 0600) i označi ih kao
     CraftCrew-ove, kao kod skillova (`.craftcrew-managed`), da se ne pregaze korisnikovi fajlovi;
   - `isolate_mcp`: ako `agy` ne može isključiti globalni `~/.gemini/config/mcp_config.json`,
     zapiši to u `docs/ARCHITECTURE.md` i u `doctor` (upozorenje kad taj fajl ima servere).
     Nikad ne diraj korisnikov globalni fajl.
2. **Instrukcije i skillovi**: Gemini dobija CraftCrew instrukcije kao Codex, na početku prompta
   nove sesije (`opts.instructions`). Skillove dobija preko `## Skills` (ime, opis, putanja do
   `SKILL.md`): proširi uslov `agent == AgentKind::Codex` u runner-u oko reda 499. Ako `agy` čita
   skillove iz `.agents/skills/` (provjeri dokumentaciju), kopiraj ih i tamo, s istim pravilima
   kao `.claude/skills/` (`crates/core/src/skills.rs`).
3. **Material folders**: Gemini dobija `--add-dir` za `read_dirs`. Ako `--add-dir` u `agy` daje
   pravo pisanja, uradi kao kod Codex-a (bez `--add-dir`, samo lista u instrukcijama) i zapiši
   odluku u `docs/ARCHITECTURE.md` › Material folders.
4. **Prijava**: prije pokretanja `auth::assert_subscription(AgentKind::Gemini)`, kao za ostale.
   Greška „authentication required“ iz `agy` (izlaz 1) postaje `Error` s porukom kako se
   prijaviti, pa zadatak `failed`.
5. **Konfiguracija** (`crates/core/src/config.rs`):
   - `default_agent` prima `gemini`; komentar u šablonu kaže `claude | codex | gemini`;
   - `[concurrency] gemini = 1` s komentarom „Gemini (Antigravity CLI) agents“ (polje u
     `Concurrency`, red 124 u `crates/core/src/runner.rs`);
   - `craftcrew config set` ključevi.
6. **CLI** (`apps/craftcrew/src/main.rs`, `run.rs`, `session_cmd.rs`, `mcp_control.rs`):
   - `--agent claude|codex|gemini|both`, s ažuriranim pomoćnim tekstom i `override_usage`;
   - MCP alat `run_task` prihvata `gemini`;
   - `--agent both` ostaje Claude + Codex.
7. **Doctor** (`craftcrew doctor`, `DoctorReport`): red za Gemini (putanja, `agy --version`,
   prijava). Nije instaliran → upozorenje, uz komandu za instalaciju
   `curl -fsSL https://antigravity.google/cli/install.sh | bash`.
8. **Aplikacija** (`crates/ui-egui`, samo proto + ipc):
   - prompt bar (`prompt_bar.rs`, red 82): `segmented` sa tri agenta;
   - Podešavanja: default agent i concurrency;
   - prikaz zadatka i istorije: ime „Gemini“.

   Testovi `egui_kittest` (`crates/ui-egui/tests/prompt_bar.rs`, `settings_screen.rs`). Pokreni
   `cargo run -p craftcrew-app -- --control 7990`, pošalji
   `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` i pogledaj PNG.
9. **Dokumentacija**: `docs/ARCHITECTURE.md` (dijagram „runs: claude -p / codex exec / agy -p“,
   Sessions, Skills, Material folders, Permission modes) i `docs/GUIDE.md`, ako postoji odjeljak
   o agentima.

## Details
- Sesije (`crates/daemon/src/sessions.rs`): poruka nastavlja razgovor zadnje poruke istom
  agentu preko `session_id`. Za Gemini je to `conversation_id` iz `init`, a adapter ga šalje kao
  `--conversation <id>`. `agy` možda veže razgovor za folder, kao Claude, pa folder sesije ostaje
  isti.
- Usage: Gemini `result.usage` ima `input_tokens`, `output_tokens`, `thinking_tokens`,
  `cache_read_tokens`. `context_tokens` je `None`, osim ako ga adapter zna. Tada se svježi
  početak sesije dešava samo na `fresh`, kao kod Codex-a; zapiši to u ARCHITECTURE › Sessions.
- `limits`: `LimitReached` za Gemini ide u postojeći `Limited` tok (`runner.limits`, red 116).
- Testovi: `apps/craftcrew/tests/` (pogledaj kako `sessions.rs`, `tasks_cmd.rs` i `both.rs` prave
  lažne agente: symlink `fake-agent` kao `agy` na PATH-u testa ili preko `bin` override-a);
  `FAKE_AGENT_LOG` provjerava argumente (`--conversation`, `--add-dir`, bez prompta u
  argumentima).
- Nema `unwrap`/`expect` van testova; folder i putanje preko postojećih helpera.

## Out of scope
- Izbor modela i effort-a (katalog, zastavice, config po agentu, UI birači): jedinice 03–05.
- `--agent both` sa tri agenta i recept „better-of-three“.
- Pravi `agy` u testovima; ručni `cargo xtask smoke` za Gemini dolazi tek ako korisnik to
  zatraži (`follow_ups`).
