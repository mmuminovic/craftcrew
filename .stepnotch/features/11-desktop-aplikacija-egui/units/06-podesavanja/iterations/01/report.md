---
schema_version: 1
iteration: 1
intent: initial
summary: "Ekran Podešavanja: Pretplate (iz doctor-a: Claude preko claude.ai, Codex preko ChatGPT-a, verzije i putanje, limit pretplate po agentu, najviše zadataka po agentu, napomena da Orkestar ne koristi API ključeve), Globalno (agent, način rada, PermissionSelect sa dangerous, confirm_dangerous, paralelizam, max_turns, rok za odobrenja, interval provere izdanja, stare verzije, isolate_mcp) i Po aplikaciji (port, poseban režim, automation roots, kanal uvek uključen, novi PhotoCraft token); sve se odmah čuva u config.toml preko daemon-a"
created_at: 2026-10-12T18:58:39Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Nove IPC metode: config.all (ceo efektivni config), config.unset (vraća podrazumevano; core config::unset), apps.new_token (craft manage::new_token, upis u audit) i agents.limits (do kada je agent na limitu). Testirane su u testu daemon-a."
  - "Novi PhotoCraft token važi od sledećeg pokretanja aplikacije. Ako PhotoCraft radi, prozor kaže da ga treba ponovo pokrenuti, jer do tada Orkestar ne može da se poveže."
  - "„Kanal uvek uključen“ je dostupan za instalirane aplikacije (sve zvanične imaju promenljive za kanal u katalogu). Za neinstaliranu aplikaciju je onemogućen."
  - "Usput: posle dogradnje, daemon koji je ostao od starije verzije daje „nepoznata metoda“ za nove metode (isti broj protokola). Prozor to prikazuje kao grešku; bundle treba da drži ork i orkestar iste verzije, ili da se uvede provera verzije daemon-a."
  - "Polja sa brojevima čuvaju vrednost kad se prevlačenje završi ili se polje napusti. U kittest-u je provereno prevlačenje: accesskit Increment ne stiže do DragValue u kittest-u, pa taj put nije testiran."
---

## Šta je urađeno

### Daemon i jezgro
- **`config.all`:** `{path, config}`, ceo efektivni `Config`.
- **`config.unset {key}`:** `core::config::unset` briše ključ iz `config.toml` (komentari i ostalo ostaju), pa važi podrazumevano. Test `unset_brings_the_default_back`.
- **`apps.new_token {app}`:** nov token za aplikaciju sa tokenom (PhotoCraft); fajl 0600, upis u audit. Vraća i da li aplikacija radi.
- **`agents.limits`:** `[{agent, limited_until}]` iz runner-ovog `LimitTracker`-a.

### Ekran Podešavanja (`settings_screen.rs`)
- **Zaglavlje:** putanja do `config.toml`.
- **Pretplate:**
  - napomena „Orkestar ne koristi API ključeve: agenti rade samo preko tvoje pretplate (Claude Code preko claude.ai, Codex preko ChatGPT-a)“;
  - za svakog agenta: prijava i plan (ili problem), verzija i putanja CLI-ja, limit pretplate („nije dostignut“ ili „dostignut: zadaci čekaju (još 2 h 05 min)“) i „Najviše zadataka odjednom“ (`concurrency.claude|codex`).
- **Globalno:** agent (Claude/Codex), način rada, `PermissionSelect` (i „Dangerously skip permissions“), potvrda za dangerous, paralelizam ukupno i po aplikaciji, najviše koraka agenta, rok za odobrenja (s), provera izdanja (h) i broj starih verzija, „Samo Orkestrov hub“ (`isolate_mcp`).
- **Po aplikaciji:** sklopivo, instalirane otvorene:
  - port kanala, sa „Podrazumevani“ (unset);
  - poseban režim dozvola (uključen: `PermissionSelect`; isključen: `config.unset`);
  - automation roots za čitanje i pisanje (jedan folder po redu; prazno briše);
  - kanal uvek uključen (`apps.always_on`);
  - za PhotoCraft „Novi token“.
- **Čuvanje:** izbor se čuva odmah, a polje kad se napusti. Pored svakog polja stoji „Sačuvano: …“ ili greška. Posle svake izmene podešavanja se ponovo učitavaju, a prompt bar uzima nove podrazumevane vrednosti.
- **Kontrolni kanal:** nova metoda `ui.wheel` (pregled dužih ekrana preko `ui.screenshot`).

## Provera
- **`ui.screenshot`:** demo (sve tri sekcije, Codex na limitu) i pravi daemon u privremenom domu (prave verzije Claude 2.1.296 / max i Codex 0.162.1).
- **Živo:** klik na „Pitaj pre slanja…“ je upisao `confirm_dangerous = false` u `config.toml`, a prompt bar je to preuzeo.
- **kittest, `tests/settings_screen.rs`:** lažni daemon koji vodi config. Provereno je:
  - napomena, prijave i verzije, limiti;
  - checkbox, dangerous preko `PermissionSelect` (prompt bar ga prati) i agent;
  - broj prevlačenjem: nije sačuvan dok traje, sačuvan je posle;
  - PhotoCraft poseban režim isključen (`config.unset`);
  - VectorCraft uvek uključen (`apps.always_on`) i automation roots (`["/Users/ana/Slike"]`);
  - nov token sa porukom.
- **Testovi daemon-a i jezgra** za nove metode.
- `cargo xtask ci`: sve provere su prošle.
