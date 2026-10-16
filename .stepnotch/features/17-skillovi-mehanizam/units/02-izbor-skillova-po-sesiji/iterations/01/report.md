---
schema_version: 1
iteration: 1
intent: initial
summary: Sesija bira svoje skillove (migracija 8, sessions.set_skills, skills uz sessions.send), CLI skills list i --skills, „Skills · N“ na Sessions ekranu.
created_at: '2026-10-16T11:10:00.000Z'
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "`SkillInfo` ima polje `enabled` (napravljeno u prethodnom unitu) umjesto `default_on` iz opisa unita; značenje je isto (uključen po defaultu)."
  - "Popover je izveden kao panel koji se otvara ispod zaglavlja (dugme „Skills · N“), ne kao plutajući prozor; viđen samo kroz kittest (bez GPU-a nema snimka)."
  - "Settings › Skills ne osvježava sam spisak skillova kad se doda korisnički skill dok je ekran otvoren (učita se pri sljedećem otvaranju Settings)."
---

## Šta je urađeno

- `crates/core/src/migrations/008_session_skills.sql`: `sessions.skills_json` (JSON lista, NULL =
  podrazumijevani). `Session.skills`, `set_session_skills` (+ test u `repo/sessions.rs`).
- `SessionSummary.skills` (serde default/skip) u proto.
- Daemon: `sessions.set_skills {id, skills}` (null → podrazumijevani; nepoznato ime → greška sa
  spiskom poznatih; push sesije), `sessions.send` prima `skills` (provjeri ih prije nego napravi
  novu sesiju i upiše ih prije poruke), `selected_skills`: izbor sesije ako postoji (može i
  isključeni skill), inače svi minus `skills.disabled`. Metoda u spisku metoda daemona.
- CLI: `craftcrew skills list [--json]` (on/off, built-in/yours, opis) i
  `craftcrew session send --skills a,b` (`none` = bez skillova); pomoć dopunjena primjerom.
- UI: `skills.list` se učitava sa spiskom sesija (`LinkEvent::Skills`); u zaglavlju otvorene
  sesije i iznad nove sesije dugme „Skills · N“ otvara panel sa kvačicom po skillu i „Default
  skills“; promjena otvorene sesije ide odmah kao `sessions.set_skills`, izbor nove sesije ide uz
  prvu poruku (`skills` u `sessions.send`) i poslije se vraća na podrazumijevane. Promjena
  `skills.disabled` u Settings osvježava spisak. Demo ima tri skilla.
- Dokumentacija: `docs/ARCHITECTURE.md` (§ Skills › Per session), `docs/GUIDE.md` (6.7, 6.8).

## Testovi

- `apps/craftcrew/tests/skills.rs::a_session_chooses_its_skills`: nepoznato ime odbijeno, izbor uz
  prvu poruku → samo taj skill u folderu, promjena važi od sljedeće poruke (i za isključeni skill),
  povratak na podrazumijevane, `craftcrew skills list`, `session send --skills none`.
- `crates/ui-egui/tests/sessions_screen.rs::each_session_chooses_its_skills`: nova sesija šalje
  izbor uz prvu poruku, otvorena sesija šalje `sessions.set_skills`.
- `repo/sessions.rs` test, spisak metoda daemona.
