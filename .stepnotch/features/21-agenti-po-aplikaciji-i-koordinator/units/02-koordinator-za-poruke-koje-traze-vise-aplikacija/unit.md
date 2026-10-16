---
schema_version: 1
id: f736558b-d4ba-46d1-951f-c2ad37924ef7
slug: koordinator-za-poruke-koje-traze-vise-aplikacija
title: Koordinator za poruke koje traže više aplikacija
order: 2
status: done
current_iteration: 1
unit_base: 94254d9c358347e6dc43c675bb1a77601c6ed1f5
git_base: 94254d9c358347e6dc43c675bb1a77601c6ed1f5
acceptance:
  - >-
    U `per_app` sesiji poruka sa ≥ 2 aplikacije (ili bez imenovane) pokreće
    koordinatora bez alata aplikacija; poruka za jednu aplikaciju ide pravo
    traci
  - >-
    Plan iz ```json bloka se validira (id-evi, aplikacije, `needs`, ciklusi, 1–8
    koraka); nevažeći plan dobija jedan pokušaj ispravke, pa poruka failed sa
    objašnjenjem
  - >-
    Koraci se izvršavaju kao taskovi traka (`crew_role = step`, `batch_id` =
    koordinator) po zavisnostima, nezavisni paralelno; prompt koraka nosi
    rezultate `needs` koraka
  - >-
    Pad koraka preskače zavisne korake; merge nastavlja koordinatorov razgovor i
    daje konačan odgovor poruke
  - >-
    Sesija je zauzeta dok traje bilo koji task poruke; otkazivanje poruke
    otkazuje sve njene taskove; svaki korak upisuje svoj unos u `crew.md`
  - >-
    `fake-agent` podržava različite odgovore po pozivu; integracioni testovi za
    zavisne, nezavisne, nevažeće i neuspjele planove; dokumentacija; `cargo
    xtask ci` prolazi
priority: normal
tags:
  - sessions
  - agents
  - coordinator
estimate: null
depends_on: []
checks: []
---

## Context
U `per_app` sesiji (unit "Agent po aplikaciji u sesiji") svaka aplikacija ima svog
agenta i svoj razgovor, a poruka sa više aplikacija se zasad odbija. Ovaj unit dodaje
koordinatora: kratak agentski poziv BEZ alata aplikacija koji vrati plan (koraci po
aplikaciji sa zavisnostima), daemon izvrši korake preko traka aplikacija, pa
koordinator (nastavljajući svoj razgovor) složi konačan odgovor. Koordinator se
pokreće samo za poruke sa ≥ 2 aplikacije ili bez imenovane aplikacije; poruka za jednu
aplikaciju ide pravo njenoj traci (bez dodatnog poziva modela).

## What to do
1. Migracija (sljedeći slobodan broj, očekivano `011_crew_roles.sql`):
   `tasks.crew_role TEXT` (NULL | `coordinator` | `step` | `merge`). Taskovi jedne
   poruke se grupišu preko postojećeg `tasks.batch_id` = id koordinatorovog taska.
   `Task` nosi `crew_role`; `TaskInfo`/`TaskSummary` takođe (serde default/skip).
2. Prompt `crates/core/src/prompts/coordinator.md` (uz postojeći `agent.md`): uloga,
   dozvoljene aplikacije, pravila (koraci kratki i samostalni, svaki u jednoj
   aplikaciji, fajlovi se predaju preko foldera sesije s tačnim imenima, najviše 8
   koraka, ništa ne raditi sam) i tačan izlaz: jedan ` ```json ` blok
   `{"steps": [{"id": "logo", "app": "vectorcraft", "prompt": "…", "needs": []}],
   "note": "…"}`.
3. `sessions.send` u `per_app` sesiji sa ≥ 2 aplikacije (ili praznom listom = sve
   instalirane): pravi koordinatorov task (`crew_role = coordinator`, isti agent kao
   poruka, permission `read`, `apps = []` tako da hub ne daje alate aplikacija — ako
   `apps_json` ne smije biti prazan ili `material`/scheduler ne podnose praznu listu,
   riješiti to eksplicitno i testirati), system prompt = `coordinator.md` + dnevnik
   (`crew.md`) + spisak fajlova foldera + dozvoljene aplikacije.
4. Novi modul `crates/daemon/src/crew.rs`: kad koordinator završi, parsira plan iz
   `final_text` (zadnji ` ```json ` blok) i validira: `id` jedinstveni, `app` iz
   dozvoljenih, `needs` postoje, nema ciklusa, 1–8 koraka, `prompt` nije prazan.
   Nevažeći plan → jednom nastaviti koordinatorov razgovor sa greškom ("The plan was
   not valid: … Answer with the corrected JSON only."); i dalje nevažeći → poruka
   failed sa objašnjenjem u `error`.
5. Izvršenje: svaki korak je task trake (`crew_role = step`, `batch_id` = koordinator,
   `apps = [app]`, nastavak/svjež start po pravilima trake). Prompt koraka = prompt iz
   plana + "This is step <id> of message N; the whole plan: …" + rezultati `needs`
   koraka (`final_text`, ≤ 1500 znakova svaki) + fajlovi koje su napravili. Koraci bez
   međusobne zavisnosti idu paralelno (postojeća ograničenja schedulera:
   `concurrency.*`, jedan task po aplikaciji sa prozorom). Za redoslijed iskoristiti
   `craftcrew_recipes::plan` ako se uklapa, inače mala topološka obrada u `crew.rs`.
   Korak koji padne: koraci koji zavise od njega se ne pokreću (stanje `cancelled` sa
   razlogom "skipped: step <id> failed"), ostali nezavisni završavaju.
6. Spajanje: kad su svi koraci završeni, task `crew_role = merge` nastavlja
   koordinatorov razgovor (`--resume` njegove sesije) sa rezultatima svih koraka i
   traži konačan odgovor korisniku. `final_text` poruke = odgovor merge taska.
7. Sesija je zauzeta dok bilo koji task poruke (`batch_id`) nije završen; otkazivanje
   poruke (`tasks.cancel` na koordinatoru) otkazuje sve njene taskove.
8. Dnevnik: svaki korak i merge dopisuju svoj unos (postojeći mehanizam), unos koraka
   nosi "step <id> of message N".
9. Config `sessions.coordinator_model` (prazno = isti model kao poruka) — za jeftiniji
   model koordinatora.
10. `fake-agent` treba različite odgovore za koordinatora i korake: dodati u
    `crates/testkit` izbor fixturea po sadržaju prompta ili redoslijedu (npr.
    `FAKE_FIXTURE_DIR` sa `NN.jsonl` i brojačem u fajlu), dokumentovati u
    `fake_agent_run.rs`.
11. Testovi: plan sa dva koraka gdje drugi zavisi od prvog → redoslijed, trake,
    prompt drugog sadrži rezultat prvog, merge daje konačan odgovor; dva nezavisna
    koraka u različitim aplikacijama → oba se pokreću bez čekanja jedan na drugog;
    nevažeći plan → jedan pokušaj ispravke pa failed; pad koraka → zavisni preskočeni;
    poruka za jednu aplikaciju u `per_app` sesiji ne pravi koordinatora.
12. `docs/ARCHITECTURE.md` (sesije, crew) i `docs/GUIDE.md` 6.7.

## Details
- Koordinator ne vidi screenshotove ni alate aplikacija: mali, jeftin kontekst.
- Granica svježeg starta važi i za koordinatorov razgovor (isti `fresh_after_tokens`).
- Odobrenja (approvals) i režimi dozvola koraka rade kao za svaki task (hub).
- Pravila iz `AGENTS.md` (ArtCraft kod se ne mijenja, nema API-ja, testovi sa
  `fake-agent`/`fake-craft` i privremenim `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`, bez
  panike u isporučenom kodu, eksterni podaci se indeksiraju sa `.get()`, sve na
  engleskom); `cargo xtask ci` mora proći; commit na `main`, bez pusha.

## Out of scope
Prikaz plana i koraka u UI-ju (sljedeći unit), direktna komunikacija agenata (samo
preko dnevnika i rezultata koraka), single sesije (ostaju jedan agent za sve).
