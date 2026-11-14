---
schema_version: 1
id: 78b6e8e5-3399-4e7b-87ba-a560b54c5825
slug: daemon-plan-prvo-faze-jedna-po-jedna-approve-improve-decline
title: 'Daemon — plan prvo, faze jedna po jedna, Approve / Improve / Decline'
order: 3
status: done
current_iteration: 1
unit_base: 41fc46192d4d8655350a6b842c62a31cf1b64f66
git_base: 41fc46192d4d8655350a6b842c62a31cf1b64f66
acceptance:
  - >-
    Migracija dodaje `projects` i `phases`; `sessions.send` sa `plan_first`
    pravi projekat i plan task bez alata aplikacija
  - >-
    Plan se parsira i validira; nevažeći dobija jedan pokušaj ispravke, pa
    projekat `failed` s porukom; važeći → `plan_review` i `plan.md` u folderu
    sesije
  - >-
    `phases.get`, `phases.decide` (plan i faza: approve/improve/decline),
    `phases.start_next` i `phases.cancel` rade preko IPC-a
  - >-
    Faza je zasebna poruka s promptom iz `phase.md`, po defaultu svjež razgovor;
    u per_app sesiji ide traci ili koordinatoru
  - >-
    Izvještaj faze se upisuje u `phases/NN-<id>/report-v<K>.md`; nedostajući
    blok daje izvještaj sa not_done umjesto pada
  - >-
    Improve pravi novu iteraciju s komentarom; Decline premješta verzijske
    foldere u `_declined/` bez brisanja; verzije se ne sudaraju
  - >-
    Odobrena faza je zaključana heševima; promjena zaključanog fajla se
    prijavljuje u izvještaju sljedeće faze
  - >-
    Obična poruka u otvorenom projektu se odbija s jasnom porukom; svaka faza
    ima unos u `crew.md`
  - >-
    Integracioni testovi s fake-agent pokrivaju gore navedeno; GUIDE ažuriran;
    `cargo xtask ci` prolazi
priority: high
tags:
  - phases
  - daemon
  - sessions
estimate: null
depends_on: []
checks: []
---

## Context
CraftCrew sesija (`crates/daemon/src/sessions.rs`, `send`) danas pokreće jednu poruku
(jedan agent, traka aplikacije ili koordinator `crates/daemon/src/crew.rs`). Svaka
poruka dobija svoje verzijske foldere `<app>/v<K>/` (`crates/core/src/layout.rs`) i
unos u dnevnik `crew.md` (`crates/core/src/journal.rs`). Ovaj unit dodaje "projekat po
fazama" u sesiji: poruka s `plan_first` prvo pravi plan, pa se faze izvršavaju kao
zasebne poruke, svaka čeka odluku korisnika. Format plana i izvještaja je u
`craftcrew_proto::phases` (unit "Format plana i izvještaja faze") — koristi ga.

## What to do
1. Migracija `crates/core/src/migrations/017_phased_work.sql` (sljedeći slobodan broj):
   tabela `projects` (`id`, `session_id`, `task_id` plan taska, `state`:
   `planning|plan_review|running|phase_review|done|declined|cancelled|failed`,
   `auto_accept` INTEGER 0/1, `auto_next` INTEGER 0/1, `plan_json`, `created_at`,
   `updated_at`) i `phases` (`project_id`, `n` redni broj od 1, `phase_id`, `state`:
   `pending|running|review|approved|declined|failed|stale`, `iteration` od 0,
   `task_id` zadnje iteracije, `report_json`, `locked_json` heševi fajlova odobrene
   iteracije, `updated_at`). Funkcije u `crates/core/src/db.rs`/`repo` kao za sesije.
2. `SendParams` dobija `plan_first: bool`, `auto_accept: Option<bool>`,
   `auto_next: Option<bool>` (serde default). `plan_first` pravi projekat i plan task:
   poruka bez alata aplikacija (kao koordinator: `apps = []`, permission `read`), s
   uputstvom iz novog `crates/core/src/prompts/planner.md`: pročitaj zahtjev, materijal
   i skillove (`## Phases`), napiši `plan.md` u folder sesije (brief, faze s
   deliverable / review / done / apps / needs / preview, materijal koji fali,
   pretpostavke) i završi odgovor `craftcrew-plan` blokom; ne radi ništa u
   aplikacijama. Kviz (`craftcrew-questions`) je dozvoljen samo u planu i samo bez
   Auto-accept; s Auto-accept agent ne pita nego upiše pretpostavke.
3. Kad plan task završi: `parse_plan` + `validate_plan`; nevažeći → jedan nastavak
   razgovora s greškom ("The plan was not valid: … Answer with the corrected block
   only."), i dalje nevažeći → projekat `failed` s porukom. Važeći → `plan_review`.
4. Novi modul `crates/daemon/src/phases.rs` s IPC metodama (registracija u
   `methods.rs`): `phases.get {session}` → projekat sa fazama i izvještajima;
   `phases.decide {session, target: "plan" | <n>, decision: approve|improve|decline,
   comment?}`; `phases.start_next {session}`.
5. Pokretanje faze n: nova poruka sesije (koristi postojeći `insert_message`), prompt
   iz `crates/core/src/prompts/phase.md`: cijeli plan, ova faza (deliverable, review,
   done, preview), izvještaji odobrenih faza od kojih zavisi, pravilo "radi SAMO ovu
   fazu, ne diraj fajlove odobrenih faza (spisak putanja) — treba li promjena, napravi
   novu verziju i reci to", i obaveza da odgovor završi `craftcrew-phase` blokom
   (urađeno, NIJE urađeno, fajlovi, preview PNG-ovi u
   `work/previews/phase-NN/` ili verzijskom folderu). Aplikacije faze = `apps` iz plana
   (prazno: aplikacije poruke). U `per_app` sesiji faza s jednom aplikacijom ide toj
   traci, s više aplikacija koordinatoru (postojeći tok). Svaka faza po defaultu kreće
   svježim razgovorom (`fresh = true`, novi config `sessions.phase_fresh = true`) jer
   plan + izvještaji + `crew.md` nose kontekst.
6. Kad faza završi: `parse_report` (nema bloka → izvještaj sa `not_done: ["The agent
   did not report"]`), upiši `phases/NN-<id>/report-v<K>.md` (Markdown za čovjeka) i
   stanje `review`. Pad/otkazivanje taska → faza `failed`, projekat čeka.
7. Odluke:
   - Approve plana → `running` i start faze 1 (bez Auto-next: faza 1 se ipak pokreće,
     jer je odobrenje plana zahtjev za start).
   - Approve faze → `approved`, izračunaj sha256 svih fajlova iz njenih verzijskih
     foldera i `files` izvještaja u `locked_json`; sljedeća faza čeka
     `phases.start_next` (Auto-next je sljedeći unit).
   - Improve (komentar obavezan) → ista faza, `iteration + 1`, nova poruka s
     komentarom i prethodnim izvještajem; novi verzijski folderi (`-v2` se dobija
     prirodno kroz `<app>/v<K+1>/`).
   - Decline faze → njeni verzijski folderi se premještaju u
     `_declined/<app>/v<K>/` (ništa se ne briše), faza `declined`, korisnik bira
     Improve (ponovo od nule) ili kraj. Decline plana → `plan.md` u
     `_declined/plan-v<K>.md`, projekat `declined`, sesija slobodna.
8. Provjera zaključavanja poslije svake faze: ponovo heširaj zaključane fajlove;
   promjena → dodaj u izvještaj `notes` "Locked file changed: <path>" i ne odobravaj
   automatski (bitno za Auto-accept u sljedećem unitu).
9. Dok je projekat otvoren (nije `done/declined/cancelled/failed`), obična
   `sessions.send` poruka se odbija jasnom greškom ("the session is working in phases;
   approve, improve or decline phase N, or cancel the project"); `tasks.cancel` na
   tekućoj fazi otkazuje fazu; nova metoda `phases.cancel {session}` zatvara projekat.
10. Dnevnik: svaka faza piše svoj unos u `crew.md` s naslovom `## Phase NN <id> (vK)`
    i odlukom korisnika kad je donese.

## Details
- `layout::tidy` i `.craftcrew/versions/<app>.json`: premještena (odbijena) verzija
  ostaje upisana u mapi kao zauzeta (sljedeća poruka uzima sljedeći broj), da ne
  dođe do sudara s folderom u `_declined/`; dodaj test.
- `SessionInfo`/`SessionSummary` (`crates/proto/src/ipc.rs`) dobijaju
  `project: Option<ProjectInfo>` (serde default/skip) — tipovi `ProjectInfo`,
  `PhaseInfo` u `ipc.rs`, s izvještajem kao `craftcrew_proto::phases::PhaseReport`.
- Testovi: integracioni u `crates/daemon` sa `fake-agent` iz `craftcrew-testkit`
  (odgovori po pozivu: plan blok, izvještaj blok), `CRAFTCREW_HOME` i
  `CRAFTCREW_WORKSPACE` u privremenim folderima; bez stvarnih aplikacija i pretplate.
  Pokriti: važeći/nevažeći plan, approve/improve/decline plana i faze, pad faze,
  premještanje u `_declined/`, promjena zaključanog fajla, odbijanje obične poruke.
- Bez panike u isporučenom kodu; greške kao `Result<_, String>` kao u ostatku daemona.
- `docs/GUIDE.md` 6.7 Sessions: kratak odjeljak "Working in phases" (bez auto modova,
  njih dopisuje sljedeći unit).

## Out of scope
Auto-accept/Auto-next, ponovno pokretanje zavisnih faza i pregled poslije automatskog
prolaza (sljedeći unit); UI (unit "Desktop aplikacija"); CLI i MCP (unit "CLI i MCP");
`## Phases` u skillovima.
