---
schema_version: 1
iteration: 1
intent: initial
summary: "Prompt bar na dnu prozora (čipovi instaliranih aplikacija, „instaliraj“ za ostale, Jedan agent za sve / Agent po aplikaciji, Claude / Codex / „Oba“ onemogućeno do Faze 4, zajednički PermissionSelect sa 4 režima) šalje tasks.enqueue preko IPC-a; dangerous crveno uokviruje traku i, uz confirm_dangerous, traži potvrdu u egui::Modal sa „Ne pitaj ponovo“ (config.set); ⌘ Enter šalje; prazan prompt ili bez aplikacija daje poruku; posle slanja poruka „Poslato: …“ i otvara se zadatak"
created_at: 2026-10-12T18:07:03Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "„Otvaranje zadatka“ za sada prebacuje na ekran Zadaci i pamti open_task, a placeholder piše „Otvoren zadatak <id>.“. Sam prikaz zadatka stiže sa ekranom Zadaci."
  - "Dok korisnik ne izabere režim, prompt ne šalje permission, pa daemon primenjuje podrazumevani režim po aplikaciji ([apps.<app>].default_permission). Traka prikazuje globalni podrazumevani. Ako bi neka aplikacija imala dangerous kao svoj podrazumevani, potvrda se ne bi pojavila; prikaz efektivnog režima po aplikaciji (permissions.resolve) ostaje za kasnije."
  - "Usput (ispravljeno): pri proveri formata config.get u ovom unit-u pokrenuo sam `cargo run -p ork -- config get` bez privremenog ORKESTAR_HOME. To je pokrenulo daemon u korisnikovom ~/.orkestar. Nije imao zadatke i odmah je zaustavljen (ork daemon --stop); config.toml nije menjan (samo čitanje)."
  - "Font: ▾ i ↩ nisu u egui-jevom podrazumevanom fontu, pa se koriste ⏷ i „⌘ Enter“ (Ctrl+Enter van macOS-a)."
---

## Šta je urađeno

### `PermissionSelect` (`crates/ui-egui/src/permission_select.rs`)
- Zajednička kontrola za prompt bar, a kasnije i za Prenos i Recepte: dugme sa `PermissionMode::label_sr()` i meni (`egui::Popup::menu`).
- Redosled: Samo čitanje, Standardno, Automatski, Dangerously skip permissions. Svaki režim ima opis (`description_sr`); dangerous je crven.
- Tooltip za dangerous, na stavci i na izabranom dugmetu: „Claude: `--dangerously-skip-permissions`, Codex: `--dangerously-bypass-approvals-and-sandbox`; u aplikacijama se ništa ne pita.“

### `PromptBar` (`crates/ui-egui/src/prompt_bar.rs`)
- Panel na dnu prozora, iznad statusne linije:
  - višeredno polje;
  - čipovi instaliranih aplikacija (sve izabrane kad se prvi put saznaju; klik uključuje ili isključuje), a neinstalirane kao „DesignCraft · instaliraj“, koje vode na ekran Aplikacije;
  - segmenti „Jedan agent za sve | Agent po aplikaciji“ i „Claude | Codex | Oba“. „Oba“ je onemogućeno sa objašnjenjem o Fazi 4, istim kao u `ork run`;
  - `PermissionSelect` i „Pošalji  ⌘ Enter“.
- **Podrazumevane vrednosti** iz `config.toml` (`default_agent`, `default_mode`, `default_permission`, `confirm_dangerous`): link ih čita preko `config.get` pri povezivanju.
- **Slanje:**
  - ⌘ Enter je preuzet pre polja, pa nije nov red;
  - prazan prompt daje „Napiši šta agent treba da uradi.“, a nijedna aplikacija „Izaberi bar jednu instaliranu aplikaciju.“;
  - inače `tasks.enqueue {prompt, apps, mode, agent, permission?}`;
  - odgovor (`LinkEvent::Sent`): „Poslato: zadatak … (VectorCraft · Claude)“, prazno polje, ekran Zadaci sa `open_task`; greška ostaje u traci.
- **Dangerous:**
  - traka ima crveni okvir od 2 px, crveno dugme i crvenu napomenu šta CLI-jevi dobijaju;
  - uz `confirm_dangerous` otvara se `egui::Modal` „Pokrenuti bez ikakvih pitanja?“ sa „Ne pitaj ponovo“ (`config.set confirm_dangerous false`), „Pošalji bez pitanja“ i „Otkaži“.
- **Kontrolni kanal:** `ui.prompt {text?, apps?, mode?, agent?, permission?, send?}`, a `ui.state` sadrži stanje prompta. Demo ima prompt iz skice.

## Provera
- **`ui.screenshot`** (`--demo --control 7990`), uporedivo sa skicom:
  - traka sa čipovima, segmentima i „Standardno ⏷“;
  - posle `ui.prompt {permission: dangerous}`: crveni okvir i napomena;
  - otvoren meni režima (`ui.click`) sa opisima;
  - modal potvrde posle slanja u dangerous režimu.
- **kittest, `tests/prompt_bar.rs`:**
  - izbori i razlozi: čipovi, četiri „· instaliraj“, segmenti, „Oba“ onemogućeno, obe poruke o grešci, ⌘ Enter bez novog reda, „Daemon nije povezan.“, čip neinstalirane vodi na Aplikacije;
  - lažni daemon preko pravog `DaemonLink`-a, standardno slanje: tačni params, bez permission dok nije izabran, „Poslato: …“, otvoren zadatak;
  - dangerous slanje: Agent po aplikaciji, Codex, tooltip, napomena; ⌘ Enter otvara pitanje bez slanja, Otkaži ne šalje ništa; „Ne pitaj ponovo“ plus potvrda daje `permission: "dangerous"` i `config.set confirm_dangerous false`; zadaci imaju dangerous; sledeće slanje ide bez pitanja.
- `tests/apps_screen.rs` je prilagođen: imena aplikacija i agenata sada postoje i kao čipovi.
- `cargo xtask ci`: sve provere su prošle.
