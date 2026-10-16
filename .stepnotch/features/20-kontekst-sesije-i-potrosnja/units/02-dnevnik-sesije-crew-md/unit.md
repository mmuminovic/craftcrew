---
schema_version: 1
id: 8297084d-8c45-4ba9-93e2-d7e837341cd6
slug: dnevnik-sesije-crew-md
title: Dnevnik sesije crew.md
order: 2
status: done
current_iteration: 1
unit_base: d6f5a380177d1bef4167a98f0c095bc2418525fb
git_base: d6f5a380177d1bef4167a98f0c095bc2418525fb
acceptance:
  - >-
    Poslije svake poruke sesije (bilo kojeg krajnjeg stanja) daemon dopiše unos
    u `<folder sesije>/crew.md` sa markerom `<!-- craftcrew task <id> -->`,
    brojem poruke, vremenom, agentom, aplikacijama, stanjem, pitanjem,
    rezultatom i fajlovima
  - >-
    Fajlovi poruke: izmijenjeni od početka taska, bez foldera sa tačkom,
    `screenshots/` i `crew.md`, najviše 30
  - >-
    Agent koji ne nastavlja svoj razgovor dobija `## Session journal` sa unosima
    koje ne pamti (≤ 6000 znakova, najnoviji); sesija bez `crew.md` radi kao
    danas
  - >-
    Tekst koji korisnik dopiše u `crew.md` ostaje; greška pri pisanju dnevnika
    ne obara task
  - >-
    Unit testovi za modul `journal` i integracioni test sa `fake-agent` (dva
    unosa; drugi agent dobija dnevnik u system promptu)
  - >-
    `docs/ARCHITECTURE.md` i `docs/GUIDE.md` 6.7 ažurirani; `cargo xtask ci`
    prolazi
priority: high
tags:
  - sessions
  - context
estimate: null
depends_on: []
checks: []
---

## Context
Sesija je jedan folder (`~/CraftCrew/sessions/<id>/`) i niz poruka; svaka poruka je
agent task. Kad agent ne nastavlja svoj razgovor (druga vrsta agenta, ili kasnije svjež
start i agent po aplikaciji), on danas dobija samo kratak pregled ranijih poruka
(`craftcrew_core::runner::session_context`, `crates/core/src/runner.rs` oko linije 191:
pitanje i odgovor, najviše `SESSION_RECALLED` poruka). Treba zajednički, trajni
"globalni kontekst" sesije: ko je šta uradio, koje fajlove, sa kojim ishodom. Biće to
fajl `crew.md` u folderu sesije koji piše samo daemon (jedan pisac, bez trke), a čitaju
ga agenti i korisnik.

## What to do
1. Novi modul `crates/core/src/journal.rs` (izvesti iz `lib.rs`):
   - `pub const FILE: &str = "crew.md";`
   - `pub fn entry(n: usize, task: &Task, when: &str, files: &[String]) -> String` —
     jedan unos (format ispod).
   - `pub fn append(folder: &Path, entry: &str) -> std::io::Result<()>` — dopisuje na
     kraj; ako fajl ne postoji, prvo napiše zaglavlje.
   - `pub fn entries(text: &str) -> Vec<(String /*task id*/, String /*entry text*/)>` —
     čita unose po markeru (vidi format); tekst koji je korisnik dopisao van unosa se
     ignoriše, ali se ne briše.
   - `pub fn tail(text: &str, skip: &BTreeSet<String>, max_chars: usize) -> Option<String>`
     — najnoviji unosi čiji task id nije u `skip`, najviše `max_chars` (6000), uz
     napomenu "(N older entries left out)".
2. Daemon: kad se završi task koji ima `crew_session` (svako krajnje stanje: done,
   failed, cancelled, limited — u `crates/daemon/src/runner.rs`, odmah poslije
   `finish(...)`/u `run_task`), izračunati fajlove i dopisati unos. Greška pri pisanju
   se samo loguje (`log::warn!`), task ne pada zbog dnevnika.
3. Fajlovi poruke: fajlovi u folderu sesije čiji je `mtime >= task.started_at`,
   relativne putanje, bez foldera koji počinju tačkom (`.claude`, `.background`…), bez
   `crew.md` i bez `screenshots/`; sortirano, najviše 30 (pa "… and N more").
4. `session_context` (`crates/core/src/runner.rs`) dobija tekst dnevnika i skup task
   id-eva koje agent već "pamti" (taskovi iste agentske sesije, tj. isti `session_id` kao
   trenutni task). Dodaje odjeljak `## Session journal` sa `tail(...)` i rečenicom:
   "`crew.md` in the session folder is CraftCrew's journal of this session: who did
   what, with which files. Read it before you start; do not edit it." Kad unosa za
   preskočene poruke ima, raniji pregled pitanja/odgovora (`SESSION_RECALLED`) se za te
   poruke ne ponavlja; za stare sesije bez `crew.md` ostaje današnji pregled.
5. `crates/daemon/src/sessions.rs::context` čita `crew.md` iz `s.workdir` i prosljeđuje.
6. Testovi: unit testovi za `entry`/`entries`/`tail` (marker, korisnikov tekst između
   unosa ostaje, ograničenje dužine); integracioni test u
   `crates/daemon/tests/` sa `fake-agent`: dvije poruke u sesiji → `crew.md` ima dva
   unosa sa tačnim stanjima; poruka sa drugim agentom (`--agent codex` poslije claude)
   dobija dnevnik u svom system prompt fajlu (`~/.craftcrew/prompts/<task>.system.md`).
7. `docs/ARCHITECTURE.md` (odjeljak o sesijama) i `docs/GUIDE.md` 6.7: šta je `crew.md`
   i da ga CraftCrew samo dopisuje.

## Details
Format unosa (Markdown, čitljiv korisniku):
```markdown
<!-- craftcrew task fjepfc -->
## Message 3 · 14. 10. 16:01 · Claude · EffectCraft · done

**Asked:** Napravi u EffectCraftu vertikalni promo video … (≤ 300 znakova)

**Result:** … (final_text, ≤ 1200 znakova; za neuspjeh: "did not finish: <error ≤ 300>")

**Files:** `promo-v2.mp4`, `promo-v2-poster.png`
```
Zaglavlje novog fajla: `# Session journal` i rečenica "Written by CraftCrew after every
message. Agents read it; edit it only to add notes of your own."
- Vrijeme lokalno, istim helperom kao `HistoryRow.when`.
- Aplikacije iz `task.apps` (display name), agent iz `task.agent`.
- Folder sesije je već na listi fajlova u UI-ju; `crew.md` se tamo pojavljuje sam
  (folderi sa tačkom su skriveni, `crew.md` nije).
- Pravila iz `AGENTS.md` (ArtCraft kod se ne mijenja, nema API-ja, testovi sa
  `fake-agent`/`fake-craft` i privremenim `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`, bez
  panike u isporučenom kodu, sve na engleskom); `cargo xtask ci` mora proći (na Linuxu
  bez `craftcrew-app`); commit na `main`, bez pusha.

## Out of scope
Odluka kad početi svjež razgovor (sljedeći unit), agenti po aplikaciji i koordinator
(feature "Agenti po aplikaciji i koordinator"), sažeci koje piše model.
