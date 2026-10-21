---
schema_version: 1
id: 5c53757e-5baa-4176-a69c-6ce1fe914e7a
slug: biraci-modela-i-efforta-u-aplikaciji
title: Birači modela i effort-a u aplikaciji
order: 5
status: done
current_iteration: 1
unit_base: 27a7fab396950ccd36cbc91a19a2cc7039f94104
git_base: 27a7fab396950ccd36cbc91a19a2cc7039f94104
acceptance:
  - >-
    Prompt bar pored izbora agenta (Claude / Codex / Gemini) ima birač modela i
    birač effort-a, sa listama iz `agents.models` za izabranog agenta; prva
    stavka je „Default (<vrijednost iz Podešavanja ili CLI-ja>)“
  - >-
    Birač effort-a nudi samo efforte izabranog modela; promjena modela vraća
    effort koji model ne podržava na „Default“; model bez efforta (Gemini slug
    sa effort-om u imenu) sakriva birač
  - Claude birač dozvoljava i upis punog imena modela (polje „Other…“)
  - >-
    `sessions.send` šalje `model` i `effort` samo kad nisu „Default“; „Retry“ ih
    zadržava (`egui_kittest` test sa uhvaćenim IPC zahtjevom)
  - >-
    Podešavanja › Agents: za svakog od tri agenta podrazumijevani model i effort
    (`config.set agents.<agent>.model|effort`), status CLI-ja (verzija, prijava,
    „not installed“) i dugme „Refresh models“ (`agents.models {refresh:true}`)
  - >-
    Detalji zadatka i poruke u sesiji pokazuju agenta, model i effort (npr.
    „Codex · gpt-6-sol · high“)
  - >-
    Katalog se učitava kad se birač prvi put otvori, a greška (CLI nije
    instaliran) se prikazuje u biraču, ne ruši ekran
  - >-
    Screenshot preko `--control 7990` (`ui.screenshot`) pokazuje prompt bar sa
    biračima i Podešavanja › Agents; izgled prati postojeći stil (`craft-ui`)
priority: normal
tags:
  - ui
  - models
estimate: null
depends_on:
  - 44fd9d30-bc79-4c54-b771-cab1b49b78fd
checks: []
---

## Context
CraftCrew ima tri agenta: Claude Code, Codex i Gemini (Antigravity CLI `agy`). Daemon ima:
- katalog `agents.models {agent?, refresh?}` → `Vec<AgentModels>` (`craftcrew-proto`:
  `AgentModels {agent, models: [AgentModel {id, name, efforts, default_effort}], efforts,
  default_effort, source, cli_version, error}`);
- podrazumijevane vrijednosti po agentu u `config.toml` (`[agents.<agent>] model`, `effort`);
- IPC parametre `model` i `effort` u `sessions.send` i `tasks.enqueue`;
- `effort` u `TaskSummary`.

Iz CLI-ja se sve to već može birati. Ova jedinica daje isti izbor u desktop aplikaciji. UI je
tanak: `crates/ui-egui` zavisi samo od `craftcrew-proto` i `craftcrew-ipc`, a sve ide kroz daemon.

## What to do
1. **Stanje** (`crates/ui-egui/src/state.rs`):
   - katalog po agentu (`Option<AgentModels>`), učitan jednom kad treba;
   - izbor u prompt baru: `prompt.model: Option<String>`, `prompt.effort: Option<String>`;
     `None` je „Default“.

   Promjena agenta briše model i effort. Promjena modela briše effort koji novi model ne
   podržava.
2. **Prompt bar** (`crates/ui-egui/src/prompt_bar.rs`, red ~82 gdje je `segmented` za agente):
   - desno od agenta kompaktan birač modela;
   - stavke: „Default (<config ili CLI>)“, pa modeli iz kataloga (`name`, a `id` u hover-u);
   - za Claude i „Other…“, s tekstualnim poljem za puno ime;
   - zatim birač effort-a, sa efortima modela ili, za model kojeg nema u listi, efortima agenta;
   - podrazumijevani effort modela označen „(default)“;
   - birač se sakriva kad model nema efforta;
   - greška kataloga se prikaže u padajućoj listi („agy is not installed — `craftcrew doctor`“),
     a ostaje samo „Default“.
3. **Slanje** (`sessions.send`): `model` i `effort` se šalju samo kad nisu `None`.
   `sessions_screen::retry_request` već šalje model; dodaj `effort`, ako to prethodna jedinica
   nije uradila.
4. **Podešavanja › Agents** (`crates/ui-egui/src/settings_screen.rs`), novi odjeljak ili proširen
   postojeći za agente. Za Claude Code, Codex i Gemini:
   - status (verzija, prijava, „not installed“ sa komandom za instalaciju, iz postojećih
     status/doctor podataka);
   - „Default model“ i „Default effort“: isti birači, upisuju
     `config.set agents.<agent>.model|effort`, a prazno je „CLI default“;
   - „Refresh models“ → `agents.models {agent, refresh: true}`.

   Postojeći „default agent“ i concurrency nude tri agenta.
5. **Prikaz**: kartica/detalji zadatka (`tasks_screen.rs`, `history_view.rs`) i zaglavlje poruke
   u sesiji (`sessions_screen.rs`) pokazuju „<Agent> · <model> · <effort>“, kad su postavljeni.
6. **Demo podaci** (`crates/ui-egui/src/demo.rs`): katalog za sva tri agenta, da ekrani izgledaju
   stvarno u demo režimu i u testovima.
7. **Testovi** `egui_kittest`:
   - `crates/ui-egui/tests/prompt_bar.rs`: izbor modela/effort-a, reset pri promjeni agenta i
     modela, poslani parametri;
   - `settings_screen.rs`: upis u config;
   - `sessions_screen.rs`: retry zadržava effort.

   Onda pokreni `cargo run -p craftcrew-app -- --control 7990`, pošalji
   `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}`, otvori PNG i
   provjeri izgled prompt bara i Podešavanja.

## Details
- Skica dizajna: https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB. Prati postojeće kontrole
  (`segmented`, padajuće liste sa filterom kao u `voice_picker.rs`, do 200 stavki).
- Prompt bar je uzak. Birači su kompaktni, a na uskom prozoru prelaze u drugi red umjesto da
  istiskuju „Send“.
- Katalog se ne traži pri svakom crtanju: jedan zahtjev po agentu, dok ne stigne odgovor ili
  „Refresh“.
- Tekst u UI-ju je na engleskom.
- Nema `unwrap`/`expect` van testova.

## Out of scope
- Bilo kakva promjena daemon-a, adaptera ili config šeme (prethodne jedinice). Ako nešto
  nedostaje u IPC-u, dodaj najmanje potrebno i zapiši u izvještaj.
- Ekran recepata (effort po koraku recepta).
- „Both“ iz aplikacije (ostaje samo u CLI-ju i receptima).
