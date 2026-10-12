---
schema_version: 1
iteration: 1
intent: initial
summary: "Ekran Zadaci kao istorija: rezime za danas (po agentu, po aplikaciji, procenat uspeha, broj pogodaka limita), filteri (aplikacija, agent, stanje, režim, period i datumi), pretraga po promptu, egui_extras tabela sa trajanjem, potezima i tokenima kako ih CLI prijavi (bez iznosa u dolarima) i straničenje; novi IPC tasks.history i tasks.stats sa lokalnim danima (jiff)"
created_at: 2026-10-12T19:25:59Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Iznos u dolarima se nigde ne čuva ni prikazuje: Claude parser čuva samo tokene i poteze (provereno grep-om, nema „cost“ u agents/daemon/proto osim komentara). Test u ork proverava da odgovor tasks.history ne sadrži „cost“ ni „usd“, a kittest da tabela nema „$“ ni „USD“."
  - "Zadaci koji rade: trajanje se računa do sada, ali se tabela osvežava samo na push zadatka (najviše jednom u sekundi), pa trajanje živog zadatka u tabeli ne otkucava svake sekunde."
  - "Prikaz detalja zadatka zadržao je levi spisak nedavnih zadataka; dugme „Svi zadaci“ vraća na istoriju."
  - "Grafikoni po danima su van opsega."
---

## Šta je urađeno

### Jezgro i daemon
- **`core::repo::search_tasks`** (`TaskQuery`):
  - filteri: aplikacija, agent, stanje, režim, od/do (`created_at`), tekst u promptu (LIKE sa escape-om, pa `%` i `_` znače sebe);
  - `offset` i `limit` (najviše 200), plus ukupan broj pogodaka.
- **`core::repo::task_stats(since)`:** ukupno, gotovo/neuspeh/otkazano/aktivno, po agentu i po aplikaciji (najviše prvo), i pogoci limita (događaji `limit_reached`).
- **IPC `tasks.history`:**
  - params: `{app?, agent?, state?, permission?, from?, to?, days?, query?, offset, limit}`;
  - `from`/`to` su lokalni dani (`GGGG-MM-DD`, `to` uključen), a `days` znači poslednjih N dana, danas uključen;
  - vraća `HistoryPage {total, offset, tasks: [HistoryRow {…TaskSummary, usage: {input_tokens, output_tokens, turns}, when: "12.10. 20:34"}]}`; vreme je lokalno, preko `jiff`.
- **IPC `tasks.stats`:** podrazumevano od početka današnjeg lokalnog dana.
- **Proto:** `TaskUsage`, `HistoryRow`, `HistoryPage`, `TaskStats::success_percent`.

### Ekran Zadaci (`history_view.rs`)
- **Bez otvorenog zadatka:**
  - kartice „Danas“ (gotovo · neuspeh · radi), „Po agentu“, „Po aplikaciji“, „Uspeh“ (gotovi od završenih) i „Limit pretplate“ (n×);
  - filteri (ComboBox za aplikaciju, agenta, stanje i režim; Sve / Danas / 7 dana / 30 dana / Datumi sa poljima od-do) i pretraga po promptu; svaka promena vraća na prvu stranu;
  - `egui_extras::TableBuilder`: Vreme, Prompt (link otvara zadatak), Aplikacije, Agent, Režim (crveni bedž za dangerous), Stanje u boji, Trajanje, Potezi, Tokeni (ulaz / izlaz, „12.400 / 830“), uz „—“ kad CLI ne kaže;
  - strane: „1–25 od 60“, Prethodna / Sledeća, „strana x / y“;
  - napomena da su tokeni i potezi kako ih CLI prijavi i da na pretplati zadatak nema svoj trošak.
- **Učitavanje:** ponovo, najviše jednom u sekundi, kad se filteri promene ili stigne push zadatka.

## Provera
- **`ui.screenshot`** (`--demo`): kartice, filteri, tabela sa bedžom i tokenima, strane. Usput ispravljen rezime koji je širio ekran i gurao tabelu van prozora.
- **ork test** `history_with_filters_pages_usage_and_todays_numbers` (pravi daemon, fake-agent):
  - filteri, pretraga bez obzira na velika i mala slova, dani i datumi, pogrešan datum, strane;
  - `usage` sa tokenima, bez „cost“ i „usd“;
  - `when` je lokalno vreme;
  - današnji brojevi po agentu i aplikaciji, 100 %.
- **core testovi:** filteri, LIKE escape, strane, statistika i limiti.
- **kittest `tests/history.rs`:**
  - rezime, tabela (tokeni, potezi, trajanje, bedž, bez „$“ i „USD“);
  - strane do poslednje, filter aplikacije (od prve strane), „Danas“ šalje `days: 1`, pretraga;
  - red otvara zadatak, a „Svi zadaci“ vraća nazad.
- **`tests/task_screen.rs`** otvara zadatak iz istorije.
- `cargo xtask ci`: sve provere su prošle.
