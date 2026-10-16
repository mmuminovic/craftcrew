---
schema_version: 1
id: 0f09abd8-7ea8-4e5e-8b5d-8814b6c90998
slug: agent-po-aplikaciji-u-sesiji
title: Agent po aplikaciji u sesiji
order: 1
status: done
current_iteration: 1
unit_base: 83d6048ba5a8295d357b37cd85f2cc4aa29e30cc
git_base: 83d6048ba5a8295d357b37cd85f2cc4aa29e30cc
acceptance:
  - >-
    Migracija `sessions.mode` (`single` | `per_app`, podrazumijevano `single`);
    `SessionSummary.mode` i `SessionSummary.agents` (trake sa app, agent, brojem
    poruka, zadnjim taskom, `context_tokens`, stanjem)
  - >-
    U `per_app` sesiji poruka za jednu aplikaciju nastavlja razgovor svoje trake
    (isti agent, `apps == [app]`), sa pravilom svježeg starta po traci; task ima
    samo tu aplikaciju i hub daje samo njene alate
  - >-
    Poruka sa više aplikacija u `per_app` sesiji se odbija jasnom porukom (dok
    koordinator ne postoji)
  - Agent trake dobija rečenicu o svojoj ulozi i dnevnik sa unosima drugih traka
  - >-
    IPC `sessions.set_mode`, `sessions.send {mode}`; CLI `session send --per-app
    --app`, `session mode`, `session agents [--json]`
  - >-
    Integracioni testovi: nastavak po traci, odvojene trake, alati samo jedne
    aplikacije, odbijanje više aplikacija, `agents` u sažetku; dokumentacija;
    `cargo xtask ci` prolazi
priority: normal
tags:
  - sessions
  - agents
  - cli
estimate: null
depends_on: []
checks: []
---

## Context
Danas sesija ima jednog agenta za sve aplikacije: poruka nastavlja razgovor zadnje
poruke istog agenta (`crates/daemon/src/sessions.rs::send`), a task dobija sve
aplikacije koje poruka imenuje (prazno = sve instalirane). Hub agentu daje alate samo za
`task.apps` (`crates/daemon/src/hub.rs`, `HubTask { apps: task.apps.clone(), … }`), pa
agent po aplikaciji automatski ima manji i stabilan skup alata (što pomaže kešu, jer su
alati na početku keširanog prefiksa). Ovaj unit uvodi režim sesije "agent per app":
svaka aplikacija ima svoju "traku" (lane) — svoj agentski razgovor koji se nastavlja
samo porukama za tu aplikaciju. Zajednički kontekst daje dnevnik `crew.md` (unit
"Dnevnik sesije crew.md"), a granica konteksta (unit "Svjež start…") važi po traci.

## What to do
1. Migracija (sljedeći slobodan broj, očekivano `010_session_mode.sql`):
   `sessions.mode TEXT NOT NULL DEFAULT 'single'` (`single` | `per_app`). `Session`
   (`crates/core/src/repo/sessions.rs`) nosi `mode`; setter `set_session_mode`.
2. `crates/proto/src/ipc.rs`: enum `SessionMode { Single, PerApp }` (serde
   `snake_case`), `SessionSummary.mode` (serde default `Single`), i
   `SessionSummary.agents: Vec<SessionAgent>` (serde default, skip ako prazno) gdje je
   `SessionAgent { app: CraftApp, agent: AgentKind, messages: u32, last_task: String,
   context_tokens: Option<u64>, state: Option<TaskState> }` — po jedan za svaku traku
   (`per_app`), izračunat iz taskova sesije.
3. `sessions.send` u `per_app` sesiji:
   - poruka mora imati tačno jednu aplikaciju (`p.apps.len() == 1`); inače greška
     "This session has an agent per app: name one app for this message (several apps
     need the coordinator)". (Unit "Koordinator…" kasnije mijenja ovo pravilo za više
     aplikacija.)
   - `previous` = zadnji task sesije sa istim agentom, `apps == [app]` i `session_id`;
     pravilo svježeg starta (`fresh_after_tokens`, `fresh`) važi za tu traku.
   - task ima `apps = [app]`, pa hub daje samo alate te aplikacije.
4. `session_context` za `per_app` sesiju dodaje: "You are the <App> agent of this
   session. Other agents work in the other apps; the session journal (`crew.md`) says
   what they did and which files they made. Work only in <App>. When you need
   something from another app, say so in your answer." Dnevnik se daje sa unosima koje
   ova traka ne pamti (unosi drugih traka i svježih početaka).
5. IPC `sessions.set_mode {id, mode}` (u `methods.rs` i testu spiska metoda); nova
   sesija preko `sessions.send {mode}`; promjena važi od sljedeće poruke; prelazak
   `per_app → single` nastavlja zadnju poruku istog agenta kao danas.
6. CLI: `craftcrew session send --per-app --app vectorcraft "…"` (nova sesija u tom
   režimu), `craftcrew session mode <id> single|per-app`, `craftcrew session agents
   <id> [--json]` (tabela: app, agent, messages, context, state).
7. Testovi (integracioni, `fake-agent` + `fake-craft`, `FAKE_ARGS_OUT`): dvije poruke za
   VectorCraft → druga ima `--resume` sa sesijom prve; poruka za PhotoCraft između njih
   → svoj novi razgovor (bez `--resume`), a druga VectorCraft poruka i dalje nastavlja
   VectorCraft traku; `hub.list` za PhotoCraft task sadrži samo PhotoCraft alate; poruka
   sa dvije aplikacije u `per_app` sesiji → greška; `SessionSummary.agents` ima dvije
   trake sa tačnim brojem poruka.
8. `docs/ARCHITECTURE.md` (sesije) i `docs/GUIDE.md` 6.7 (režim, CLI).

## Details
- Jedna poruka po sesiji odjednom ostaje (postojeća provjera `busy`).
- Skillovi sesije važe za sve trake (bez izbora po aplikaciji u ovom unitu).
- Postojeći `--mode per_app` za `craftcrew run` (paralelni nezavisni agenti) se ne
  dira; to je druga stvar.
- Pravila iz `AGENTS.md` (ArtCraft kod se ne mijenja, nema API-ja, testovi sa
  `fake-agent`/`fake-craft` i privremenim `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`, bez
  panike u isporučenom kodu, sve na engleskom); `cargo xtask ci` mora proći (na Linuxu
  bez `craftcrew-app`); commit na `main`, bez pusha.

## Out of scope
Poruke sa više aplikacija i koordinator (sljedeći unit), UI za režim i trake (unit
"Sessions ekran: agenti sesije"), izbor skillova po aplikaciji.
