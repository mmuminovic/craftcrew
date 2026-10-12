---
schema_version: 1
iteration: 1
intent: initial
summary: Nova desktop aplikacija orkestar (eframe 0.36, isti feature-i kao vectorcraft) i crate orkestar-ui-egui (egui + craft-ui na istom rev-u, zavisi samo od proto + ipc); prozor po skici sa gornjom trakom, bedževima pretplata, „Zaustavi sve“ i levim menijem; veza sa daemon-om u pozadinskoj niti koja ga sama pokreće i ponovo povezuje; kontrolni kanal --control na 127.0.0.1 (ui.state, ui.screenshot, ui.set, ui.click…); layers sada traži da ui-egui dostiže samo proto + ipc
created_at: 2026-10-12T17:36:29Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "cargo run -p orkestar ne pravi ork. Aplikacija traži ork pored svog binarnog fajla (target/debug, kasnije Orkestar.app/Contents/MacOS), pa na PATH-u. Ako ga nema, prozor kaže „napravi ga sa cargo build -p ork“. Bundle (Faza 3) treba da spakuje oba binarna fajla."
  - "Kad daemon nestane (i posle ork daemon --stop), aplikacija ga posle 3 s sama ponovo pokreće; tako kriterijum „ako daemon ne radi, aplikacija ga pokreće“ važi i dok radi. Ako to ne treba posle ručnog --stop, potrebno je posebno pravilo."
  - "Usput: posle smoke-a iz 10/04 u korisnikovom ~/.orkestar je ostao daemon (pid 24170, pokrenut 19:06:55). Pokrenuo ga je ork mcp iz Codex zadatka pre ispravke env_vars. Nije imao nijedan zadatak i zaustavljen je sa ork daemon --stop."
  - "Font je egui-jev podrazumevani; skica koristi IBM Plex Sans i Bricolage Grotesque. Fontovi i ikonice (craft-ui SvgIconSet) mogu da se dodaju uz prave ekrane."
  - "Bedževi pretplate posle gubitka veze zadržavaju poslednje stanje iz doctor-a dok se veza ne vrati."
---

## Šta je urađeno

### Crate-ovi
- **`crates/ui-egui` (`orkestar-ui-egui`)** zavisi od `orkestar-proto`, `orkestar-ipc`, `egui` 0.36, `craft-ui` (git `storytold/craft-libs`, rev `5c874d5…`, isti kao vectorcraft), `png` i `base64`. Za testove koristi `egui_kittest` i `tempfile`.
- **`apps/orkestar`**: `eframe` sa feature-ima kao `apps/vectorcraft/Cargo.toml`: `default_fonts`, `wayland`, `x11`; podrazumevani feature-i `wgpu` (`eframe/wgpu`) i `accessibility` (`eframe/accesskit`). Od jezgra koristi samo `Paths::from_env().socket()`.

### Prozor (`shell.rs`, `theme.rs`)
- **Tema:** boje `--w-*` iz skice. Primenjuju se kao u Craft aplikacijama: `Visuals::dark()` i `craft_ui::theme::WidgetPalette`.
- **Gornja traka:**
  - „Orkestar“;
  - bedževi „Claude · claude.ai“ i „Codex · ChatGPT“ iz `doctor`: zelena tačka kad je pretplata u redu, crveno „bez pretplate“ sa razlogom u tooltip-u, „…“ dok se proverava;
  - „SKIP PERMISSIONS · n“ kad radi dangerous zadatak;
  - „Zaustavi sve“ desno: `tasks.cancel_all`, aktivno samo kad je daemon povezan i nešto radi.
- **Levi meni:** Aplikacije, Zadaci, Prenos, Recepti, Ažuriranja, pa iza razdelnika Podešavanja i Audit. Stavke su `craft_ui::tabs::Tab` (pristupačnost, fokus) i imaju brojače (instalirane aplikacije, aktivni zadaci).
- **Sadržaj ekrana nije deo ovog unit-a:**
  - ekran pokazuje naslov;
  - bez daemon-a pokazuje karticu „Orkestar ne radi bez daemon-a“ sa razlogom;
  - donja statusna linija pokazuje stanje veze i poslednju grešku.

### Veza sa daemon-om (`link.rs`, `state.rs`)
- `DaemonLink` drži pozadinsku nit. Ona:
  - se povezuje (`hello`);
  - ako niko ne odgovara, pokreće daemon preko `Starter`-a iz aplikacije (`ork daemon`, `ork` pored aplikacije pa `PATH`) i čeka do 8 s;
  - se pretplaćuje, pa traži `tasks.list` i `apps.list`, a `doctor` na posebnoj vezi (do 90 s);
  - prosleđuje svaki push kao `LinkEvent` uz `ctx.request_repaint()`.
- Kad veza pukne: `Unavailable`, pa novi pokušaj (i pokretanje).
- `UiState::apply` je jedino mesto gde se stanje menja iz daemon-a, pa testovi prave bilo koje stanje bez daemon-a.
- `OrkestarApp::logic` (eframe `App::logic`) prazni vezu i kontrolni kanal i kad je prozor sakriven ili prekriven. Tako `ui.state` uvek odgovara; `ui.screenshot` čeka predstavljen frame (8 s).

### Kontrolni kanal (`control.rs`, `apps/orkestar/src/control_server.rs`)
- Sluša samo uz `--control <port>` (ili `ORKESTAR_CONTROL_PORT`) i samo na `127.0.0.1`.
- Server je preuzet iz vectorcraft-ovog `control_server.rs` (MIT/Apache) sa njegovim testovima: JSON linije, ograničena dužina linije i broj veza, HTTP ili smeće zatvara vezu.
- Metode (format `{"id","ok","result"|"error"}` kao u vectorcraft-u):
  - `ui.state` (alias `ui.inspect`);
  - `ui.screenshot {path?, data?, focus?}`: PNG, `pngBase64` uz `data` ili bez putanje;
  - `ui.set {screen}`, `ui.click`, `ui.move`, `ui.resize`, `ui.focus`.

### `cargo xtask layers`
Novo pravilo `ONLY`: od crate-ova workspace-a `orkestar-ui-egui` sme da dostigne samo `orkestar-proto` i `orkestar-ipc`, direktno ili preko drugih crate-ova, uključujući sopstvene dev/build zavisnosti. Pravilo ima testove; `docs/ARHITEKTURA.md` i USAGE su ažurirani. Na pravom grafu: `orkestar-ui-egui  orkestar-ipc, orkestar-proto`, „nema prekršaja“.

## Provera
- **Testovi:**
  - `tests/window.rs` (egui_kittest) renderuje ceo prozor bez daemon-a: naziv, oba bedža, onemogućeno „Zaustavi sve“, svih 7 stavki menija, poruka u ekranu i statusnoj liniji. Proverava i promenu ekrana klikom, kao i povezano stanje sa bedževima, SKIP PERMISSIONS i „Zaustavi sve“.
  - `tests/link.rs` koristi lažni daemon (`orkestar-ipc` Server): pokretanje, prvo stanje, push, zahtev, greška, gubitak i ponovno pokretanje, i rad bez starter-a.
  - Unit testovi pokrivaju stanje, kontrolne metode, PNG i base64, argumente i traženje `ork`-a.
- **Ručno:** `target/debug/orkestar --control 7990` sa privremenim `ORKESTAR_HOME`.
  - Aplikacija je sama pokrenula daemon (`pokrećem daemon: …/target/debug/ork daemon`).
  - `ui.state` je vratio „Povezano“ i bedževe Claude · claude.ai i Codex · ChatGPT.
  - `ui.screenshot` je dao PNG 1280×800 koji odgovara skici.
  - `ui.click` je prebacio na Zadatke.
  - Posle `ork daemon --stop` prozor je pokazao poruku, za ~3 s sam pokrenuo nov daemon (nov pid) i ponovo se povezao.
  - HTTP zahtev na port dobija grešku i zatvorenu vezu.
- `cargo xtask ci`: sve provere su prošle.
