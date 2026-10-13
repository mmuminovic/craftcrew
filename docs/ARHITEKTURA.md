# Orkestar — arhitektura

Orkestar je lokalni program, napisan u **Rustu**, iz kog korisnik upravlja **zvaničnim
ArtCraft aplikacijama** (VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft,
FilmCraft) instaliranim iz DMG-a. Korisnik piše prompt, a **Claude Code** i **Codex**, preko
korisnikove mesečne pretplate, rade direktno u aplikacijama: pokreću komande, klikću, prave
snimke ekrana, prebacuju fajlove iz jedne aplikacije u drugu i izvršavaju recepte
(kombinacije kroz više aplikacija). Orkestar prati nova zvanična izdanja i instalira ih.

Interfejsi: nativna egui aplikacija `orkestar`, CLI `ork` i pozadinski proces `ork daemon`.
Orkestar je „sedma Craft aplikacija“: isti stack i konvencije kao ArtCraft repoi
(edition 2024, egui/eframe 0.36, `craft-ui`, `cargo xtask ci`).

## Tvrda pravila (ne krše se ni u jednom tasku)

1. **Kod ArtCraft aplikacija se ne menja.** Orkestar radi isključivo sa zvaničnim izdanjima
   (`github.com/storytold/<app>`) i kroz vrata koja ona već imaju: kontrolni kanal i MCP
   (`<app>-cli mcp`). Repoi u `~/Desktop/experiments/*craft` služe **samo kao dokumentacija**
   dok se Orkestar pravi (čitaju se, nikad ne menjaju); gotov Orkestar ih ne koristi.
2. **Samo mesečne pretplate, nikad API.** Agenti se pokreću isključivo kao lokalni CLI
   procesi `claude` (prijava `claude.ai` — Pro/Max) i `codex` (prijava „ChatGPT“ — Plus/Pro).
   Zabranjeni su crate-ovi za Anthropic/OpenAI API i bilo kakav HTTP poziv ka njihovim
   API-jima. Svaki agent proces dobija okruženje **bez** `ANTHROPIC_API_KEY`,
   `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_USE_BEDROCK`,
   `CLAUDE_CODE_USE_VERTEX`, `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `CODEX_API_KEY`. Pre
   pokretanja se proverava: `claude auth status --json` → `loggedIn: true` i
   `authMethod: "claude.ai"`; `codex login status` → „Logged in using ChatGPT“.
3. **Korisnik bira dozvole, uključujući „Dangerously skip permissions“.** Režim se bira po
   zadatku, po aplikaciji i globalno. Dangerous režim je potpuno podržan i nije zaključan —
   samo je jasno označen (crveni bedž) i upisan u audit log.
4. **Ništa se ne radi iza leđa korisniku.** Instalacija/ažuriranje aplikacije, ponovno
   pokretanje aplikacije koja je već otvorena (moguće nesačuvane izmene) i brisanje fajlova
   uvek traže potvrdu.
5. **Testovi ne troše pretplatu i ne diraju prave aplikacije.** Koriste `fake-agent` (lažni
   `claude`/`codex`) i `fake-craft` (lažna ArtCraft aplikacija sa kontrolnim kanalom) iz
   `orkestar-testkit`. Pravi pozivi samo u ručnom `cargo xtask smoke`.
6. **Nikad panic u isporučenom kodu** (kao u ArtCraft repoima): workspace lints zabranjuju
   `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` van testova;
   `unsafe_code = "deny"`.

## Kako Orkestar razgovara sa ArtCraft aplikacijama

```
Ti → orkestar (prozor) / ork (terminal)
       │ Unix socket ~/.orkestar/ork.sock (0600)
       ▼
   ork daemon ── GitHub storytold/<app>/releases (DMG + <app>-cli zip + SHA256SUMS.txt)
       │ pokreće: claude -p / codex exec (pretplata), cwd = ~/Orkestar/zadaci/<id>/
       ▼
   agent ── MCP (stdio) ──► ork mcp --task <id>  (tanak most ka daemon-u)
                               │
                  Orkestar MCP hub u daemon-u: dozvole, odobrenja, audit
                     │                                  │
     kontrolni kanal (JSON linije, 127.0.0.1)   zvanični <app>-cli mcp --connect (ako je instaliran)
                     ▼                                  ▼
          /Applications/<App>.app pokrenut sa --control <port>
```

- **Kontrolni kanal** postoji u svih 6 zvaničnih aplikacija: `<App>.app/Contents/MacOS/<exe>
  --control <port>` (ili `<APP>_CONTROL_PORT`), JSON linije na `127.0.0.1`:
  `{"id","method","params"}` → `{"id","ok","result"|"error"}`. Ključne metode:
  `engine.commands` (sve komande te verzije sa parametrima), `engine.execute`
  (pokreni komandu), `ui.inspect`, `ui.screenshot`, `ui.click`, `ui.key`, `ui.menu.invoke`.
  PhotoCraft traži token (`--control-token-file`, prvi zahtev `auth`). Neki zatvaraju
  neaktivnu vezu posle 30 s. Detalji po aplikaciji: `docs/APLIKACIJE.md`.
- **Greške u prenosu:** izmena se posle greške nikad ne šalje ponovo sama („operacija je
  možda izvršena — proveri dokument“). Čitanje sme jedan automatski pokušaj. Zahtev koji nije
  stigao do aplikacije prijavljuje se kao „zahtev nije poslat“. Pravila su u
  `docs/APLIKACIJE.md` § Kako Orkestar šalje zahteve.
- **Podrazumevani portovi:** vectorcraft 7979, designcraft 7979 (sudar — Orkestar dodeljuje
  drugi), lightcraft 7980, photocraft 7878, filmcraft 9876, effectcraft 9877.
- **Zvanični MCP** (`<app>-cli mcp --connect <port>` / `--bridge`) nije deo macOS `.app`;
  dolazi kao poseban `<app>-cli-<ver>-macos-universal.zip` u istom izdanju. Orkestar ga
  instalira u `~/.orkestar/bin/<app>/<ver>/` i prosleđuje njegove bogatije alate.
- **Agenti vide samo Orkestar MCP hub** (jedan MCP server `orkestar`, ograničen na aplikacije
  zadatka). Hub sprovodi režim dozvola, traži odobrenja i beleži svaki poziv.
- **Nove verzije:** Orkestar ne pamti šta koja verzija ume — pri povezivanju čita
  `engine.commands` i `tools/list`, pa su nove funkcije odmah dostupne agentima. Spisak se
  čuva po (aplikacija, verzija) i razvrstava na čitanje / izmenu / rizično
  (`ork app <app> commands`, `ork app <app> diff <stara> <nova>`; `docs/APLIKACIJE.md`
  § Kako Orkestar zna šta koja verzija ume).
- **Aplikacija otvorena iz Dock-a** nema kontrolni kanal; Orkestar je ponovo pokreće sa
  kanalom tek uz potvrdu.

## Režimi dozvola

| Režim | Agent (Claude / Codex) | Aplikacije (Orkestar MCP hub) |
|---|---|---|
| `read` — Samo čitanje | `--permission-mode plan` / `--sandbox read-only` | samo čitanje: `ui.inspect`, snimci, spisak komandi, pregled dokumenta |
| `standard` (podrazumevano) | `--permission-mode acceptEdits --permission-prompts none --disallowedTools Bash --allowedTools <lista>` / `--sandbox workspace-write` | sve komande; rizične traže odobrenje korisnika |
| `auto` — Automatski | `--permission-mode auto` / `--approve-for-me` (sam uključuje workspace-write sandbox; uz `--sandbox` Codex ga odbija) | sve komande; rizične se odbijaju bez pitanja |
| `dangerous` — **Dangerously skip permissions** | `--dangerously-skip-permissions` / `--dangerously-bypass-approvals-and-sandbox` | sve dozvoljeno, ništa se ne pita |

- `<lista>` za Claude u standard režimu: `Read Glob Grep Edit(//<home>/Orkestar/**)
  Write(//<home>/Orkestar/**) mcp__orkestar` (bez Bash-a).
- **Rizične radnje u aplikacijama:** gašenje aplikacije, zatvaranje dokumenta bez čuvanja,
  snimanje preko postojećeg fajla van `~/Orkestar`, brisanje fajlova, instalacija
  plug-in-ova. Tačna lista komandi po aplikaciji je u `docs/APLIKACIJE.md`.
- **Izbor režima:** izbor za zadatak (`--permissions`, `--read-only`, `--dangerously-skip-permissions`
  / `--yolo`) > korak recepta > `[apps.<app>].default_permission` > `default_permission`. Agent koji
  radi u više aplikacija bez izbora za zadatak dobija najstroži od njihovih režima, a hub u svakoj
  aplikaciji primenjuje njen. CLI ne traži potvrdu za dangerous (`confirm_dangerous` važi za
  desktop aplikaciju); svako pokretanje u tom režimu upisuje se u audit (`ork audit --dangerous`).
- `codex exec resume` nema `--sandbox` ni `--approve-for-me`; tada se šalje `-c sandbox_mode="…"`, a u
  auto režimu i `-c approvals_reviewer="auto_review"` (isto što postavlja `--approve-for-me`).

## Načini rada

- **Agent po aplikaciji:** isti prompt ide u svaku izabranu aplikaciju; svaka dobija svog
  agenta, rade istovremeno.
- **Jedan agent za sve:** jedan agent dobija alate svih izabranih aplikacija i sam ih
  kombinuje.
- **Recept:** sačuvan niz koraka (agent, komanda aplikacije, prenos) kroz više aplikacija.
- U jednoj aplikaciji sa prozorom radi jedan zadatak u isto vreme (`concurrency.per_app = 1`),
  jer dele isti prozor i dokument.
- **„Oba“** (`ork run --agent both [--input <fajl>]`, „Oba“ u prompt baru, recept
  `bolji-od-dva`): Claude i Codex rade isti zadatak istovremeno, svaki u svojoj **headless sesiji**
  zvaničnog `<app>-cli mcp` (VectorCraft `--headless`; VectorCraft, PhotoCraft i EffectCraft sa
  korenima za automatizaciju na folder zadatka), bez prozora i odvojeno od korisnikovih
  otvorenih dokumenata, nad svojom kopijom ulaznog fajla u folderu zadatka. Hub za takav zadatak
  šalje `app_execute`, `app_inspect`, `app_screenshot` i zvanične alate u sesiju; radnje
  prozora (`ui.*`, prenos) ne postoje. Headless zadaci ne zauzimaju aplikaciju u
  `concurrency.per_app`. Traži instaliran `<app>-cli` iz izdanja aplikacije; bez njega je „Oba“
  onemogućeno uz objašnjenje. `ork recipe pick <id> <korak>` otvara rezultat izabranog koraka
  (`rezultat.*` iz njegovog foldera) kao nov dokument u aplikaciji sa prozorom.

## Prenos između aplikacija

- `ork transfer <od> <do> --format <f> --as place|open` (IPC `transfer`, hub alat `transfer`)
  izvozi aktivni dokument izvorne aplikacije u `~/Orkestar/razmena/<dokument>-<vreme>.<format>`
  i postavlja ga u aktivni dokument odredišta (`place`) ili ga otvara kao novi (`open`), preko
  adaptera aplikacija (`orkestar_craft::adapters`, bez AI). Ime je po dokumentu iz `ui.inspect`,
  vreme UTC, a zauzeto ime dobija `-2`, `-3`…, pa prenos nikad ne piše preko drugog fajla.
- To je zadatak `kind = transfer`: svaki zahtev ide kroz politiku dozvola zadatka i beleži se
  kao događaj, a na kraju se pravi snimak odredišta u `zadaci/<id>/snimci/`. Zadato ime
  (`--name`) koje već postoji je rizično (snimanje preko postojećeg fajla, i u `~/Orkestar`).
- `--with-agent`, ili korak koji aplikacija ne ume bez AI (npr. postavljanje u PhotoCraft,
  format koji ne izvozi, komanda koje ta verzija nema), daje agent zadatak „jedan agent za sve“
  za obe aplikacije, sa uputstvom za prenos i proverom snimcima. Kad se to sazna tek u radu,
  prenos se završava kao neuspeh, a agent ga nastavlja (`parent`).
- Fajlove iz `razmena/` Orkestar sam nikad ne briše; `ork razmena clean --older-than <dani>`
  ih briše uz potvrdu (`--yes` u skriptama) i upisuje u audit (`razmena_clean`).

## Recepti (format)

- TOML (`orkestar-recipes`): `name`, `description`, `permission`, `[vars.<ime>]` (`description`,
  `default`) i `[[steps]]` sa `id`, `kind = "agent" | "app" | "transfer"`, `needs`, `permission`
  (i `dangerous`), `on_fail = "stop" | "continue"`, `foreach` (lista aplikacija ili
  `"installed"`) i poljima svoje vrste: agent `apps`, `mode`, `agent`, `prompt`; app `app`,
  `command`, `params`; transfer `from`, `to`, `format`, `as`. Polje druge vrste je greška.
- `kind = "summary"` (bez AI, bez aplikacija) pravi `rezime.md` u folderu prvog zadatka
  pokretanja: tabelu svih zadataka koraka iz `needs` (aplikacija, stanje, broj snimaka,
  poslednji snimak, završni tekst). Instance jednog `foreach` koraka rade istovremeno, a jedna
  neuspela ne zaustavlja ostale.
- Gotovi recepti su u `recipes/` (u binaru, `catalog::BUILTIN`): `isti-prompt-svuda`, `raw-do-pdf`.
- Šabloni u svim tekstovima: `{{vars.<ime>}}`, `{{steps.<id>.output}}`, `{{steps.<id>.files}}`
  (korak mora biti u `needs`, direktno ili preko drugog koraka) i `{{app}}` (samo uz `foreach`).
- Provera (`orkestar_recipes::check`) daje greške i upozorenja sa redom i kolonom. Greške su
  nepoznato polje ili vrednost, ciklus u `needs`, nepostojeći korak, nepoznat šablon ili
  promenljiva. Upozorenja: neinstalirana aplikacija (korak se preskače), prazan `foreach`,
  promenljiva koja se ne koristi.
- Izvršava ih daemon (`recipes.run|get|runs|resume|cancel`, tabele `recipe_runs` i
  `recipe_steps`):
  - korak počinje kad su mu `needs` gotovi, odmah, osim ako neka njegova aplikacija već ima
    `concurrency.per_app` koraka ovog pokretanja;
  - agent korak ide u red zadataka, app korak je `app_execute` huba (politika i odobrenja), a
    transfer korak je prenos;
  - režim izabran za pokretanje zamenjuje sve korake, inače važi režim koraka ili recepta (nivo
    „korak recepta“), pa podrazumevani;
  - zadatak koji čeka odobrenje drži ceo recept u `waiting_approval`;
  - zavisni od neuspelog (`on_fail = "stop"`) ili preskočenog koraka se preskaču;
  - `resume` ponovo pokreće samo korake koji nisu završeni kao gotovi.
- `ork recipe list | show | run [--var k=v] [--dry-run] | runs | resume`. Ugrađeni recepti su u
  binaru (`orkestar_recipes::catalog::BUILTIN`); korisnički u `~/.orkestar/recipes/` sa istim
  imenom ih zamenjuju.
- `recipes/schema.json` (JSON Schema, `cargo xtask recipe-schema`) služi za dopunjavanje u
  editoru: `#:schema ./schema.json` na vrhu recepta u `recipes/`.
- Ekran „Recepti“ u aplikaciji radi samo kroz daemon:
  - `recipes.list`: ugrađeni i korisnički recepti sa opisom, aplikacijama (i onima koje nisu
    instalirane), promenljivama, koracima, režimima i greškama;
  - `recipes.preview`: isto što i `--dry-run`, kao podaci;
  - `recipes.run` prima i `step_permissions` ({korak: režim}), koji se upisuju u kopiju izvora
    pokretanja kao `permission` koraka, pa važe kao „korak recepta“;
  - `recipes.validate {source}` i `recipes.save {key, source}`: provera sa redom i kolonom;
    čuva se u `~/.orkestar/recipes/<key>.toml` samo bez grešaka.
  - pokretanje se prati uživo: `recipes.get` daje i `plan` (koraci kako ih recept piše: `needs`,
    aplikacije, šta rade, režim i njegov izvor, agent), a push `RecipeStep` menja stanja. Graf
    se crta sam (`egui::Painter`), u slojevima po `needs` (korak bez `needs` stoji odmah pre
    prvog koji ga čeka); opasan režim ima crveni okvir. Klik na korak daje detalje i njegove
    zadatke. Kad korak vrati odluku sudije (`RecipeVerdict`, `{winner, reasons}`), ispod grafa su
    „Izaberi A“ / „Izaberi B“ (`recipes.pick`).

## Folderi

- `~/Orkestar/` — korisnikov radni prostor: `zadaci/<id>/` (radni folder agenta, rezultati,
  snimci), `razmena/` (fajlovi koji se prebacuju između aplikacija).
- `~/.orkestar/` — interno: `config.toml`, `orkestar.db`, `ork.sock`, `bin/` (zvanični
  `<app>-cli`), `tokens/` (0600), `stare-verzije/` (prethodne `.app` za vraćanje), `logs/`,
  `prompts/`. Za testove koren menja `ORKESTAR_HOME` (i `ORKESTAR_WORKSPACE` za `~/Orkestar`).

## Stack (Rust, edition 2024, rust-version 1.95, resolver 3)

- CLI: `clap` (derive). Greške: `thiserror`. Log: `log` + `env_logger`.
- `serde`, `serde_json`; konfiguracija i recepti u **TOML** (`toml`, `toml_edit`).
- Skladište: `rusqlite` (feature `bundled`). Paralelizam: `std::thread` + kanali (bez tokio).
- Vreme: unix ms bez date crate-a; jedino čitanje vremena resetovanja limita pretplate
  („resets 3pm (Europe/Belgrade)“) koristi `jiff` zbog baze vremenskih zona.
- Procesi: `std::process::Command` + `process_group(0)`; gašenje grupe i `statvfs` preko
  `rustix` (sigurni API). `Info.plist` preko `plist`.
- Mreža: kontrolni kanal preko `std::net::TcpStream` (samo loopback); GitHub izdanja i
  preuzimanja preko sistemskog `curl` (bez TLS crate-ova); DMG preko `hdiutil`.
- IPC: Unix socket JSON linije. MCP: ručno pisan JSON-RPC 2.0 preko stdio, po uzoru na
  `vectorcraft/crates/mcp`.
- UI: `eframe`/`egui` 0.36 + `craft-ui` (git rev isti kao u vectorcraft-u), `egui_extras`,
  `egui_kittest`; kontrolni kanal same Orkestar aplikacije `--control 7990` sa
  `ui.screenshot`, po uzoru na Craft aplikacije.
- Provera kvaliteta: `cargo xtask ci` = fmt + clippy `-D warnings` + testovi + `layers` +
  `no-api`.

## Struktura repoa i slojevi

```
crates/
  proto/     orkestar-proto    L0  tipovi: AgentKind, PermissionMode, TaskState, AgentEvent, IPC poruke
  craft/     orkestar-craft    L1  ArtCraft: otkrivanje .app, pokretanje, ControlClient, mogućnosti, izdanja i instalacija
  agents/    orkestar-agents   L1  claude/codex adapteri, env, auth, limiti, dozvole → flagovi
  ipc/       orkestar-ipc      L1  Unix socket okvir, klijent, server
  mcp/       orkestar-mcp      L1  MCP JSON-RPC: stdio server i klijent
  core/      orkestar-core     L2  config, db, runner i red, politika dozvola za aplikacije, MCP hub, prenos, audit
  recipes/   orkestar-recipes  L3  TOML recepti, DAG izvršavanje
  daemon/    orkestar-daemon   L4  ork daemon: drži sve veze sa aplikacijama i runner
  ui-egui/   orkestar-ui-egui  L5  ekrani i kontrole; zavisi SAMO od proto + ipc
  testkit/   orkestar-testkit      fake-agent, fake-craft, fixture-i
apps/
  ork/       CLI `ork` (uklj. `ork daemon`, `ork mcp`)
  orkestar/  desktop aplikacija (eframe)
xtask/       ci, layers, no-api, record-fixtures, smoke, bundle
recipes/     ugrađeni recepti (*.toml)
```

`cargo xtask layers`: ništa osim `orkestar-ui-egui` i `apps/orkestar` ne zavisi od
egui/eframe; `orkestar-ui-egui` ne zavisi od `orkestar-core`, a od crate-ova workspace-a
dostiže samo `orkestar-proto` i `orkestar-ipc`. Crate-ovi se dodaju u
workspace onda kada ih neki task prvi put treba. CLI je od prvog dana klijent daemon-a
(`ork` ga sam pokreće ako ne radi), jer daemon drži veze sa aplikacijama.

## Ključni tipovi (orkestar-proto)

```rust
pub enum AgentKind { Claude, Codex }
pub enum PermissionMode { Read, Standard, Auto, Dangerous }
pub enum TaskState { Queued, Running, WaitingApproval, Done, Failed, Limited, Cancelled }
pub enum CraftApp { VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft }

pub enum AgentEvent {
    SessionStarted { session_id: String },
    Text { text: String },
    ToolCall { name: String, input: serde_json::Value },
    ToolResult { name: Option<String>, ok: bool, summary: String },
    Screenshot { app: CraftApp, path: String },
    FileWritten { path: String },
    Usage { input_tokens: Option<u64>, output_tokens: Option<u64>, turns: Option<u32> },
    LimitReached { resets_at_ms: Option<i64>, raw: String },
    ApprovalNeeded { request_id: String, app: CraftApp, action: String },
    Error { message: String },
    Done { ok: bool, final_text: Option<String> },
}
```

Vreme se čuva kao unix milisekunde (`i64`).

## Faze

1. **Temelj i aplikacije (CLI)** — workspace, daemon, dokumentacija aplikacija, otkrivanje,
   pokretanje i upravljanje zvaničnim aplikacijama, ažuriranja.
2. **AI agenti** — samo pretplata, režimi dozvola, adapteri, Orkestar MCP hub, `ork run`.
3. **Desktop aplikacija (egui)** — ekrani iz skice: Aplikacije, Zadaci, Ažuriranja,
   Podešavanja, Audit, prompt bar.
4. **Prenos i kombinacije** — prebacivanje fajlova između aplikacija, TOML recepti, gotovi
   recepti, „Oba“ preko headless sesija, ekran „Recepti“ (lista, promenljive, režim po koraku,
   probno pokretanje, editor korisničkih recepata, graf pokretanja uživo).
