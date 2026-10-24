---
schema_version: 1
id: 5bd201d6-1e19-47d3-8df3-f2b1763c8c33
slug: sta-je-novo-posle-azuriranja
title: 'Šta je novo posle ažuriranja i odobrenje za nove, nepregledane komande'
order: 4
status: done
current_iteration: 1
unit_base: 218d256aa9dce6f23d2655b13283c12fa30e9fd6
git_base: 218d256aa9dce6f23d2655b13283c12fa30e9fd6
acceptance:
  - >-
    Čim nova verzija ima sačuvanu listu (posle instalacije ili prve konekcije),
    daemon sam napravi `CommandsDiff` prema prethodnoj verziji (`from_version`
    ažuriranja, ili najnovijoj nižoj sačuvanoj) i sačuva sažetak uz verziju;
    poređenje se ponovi kad headless listu (`source = "cli"`) zamijeni puna
    (`"app"`)
  - >-
    Audit zapis ažuriranja (ili novi zapis `commands_diff`) sadrži broj novih,
    uklonjenih i izmijenjenih komandi i id-jeve sumnjivih novih komandi
  - >-
    Nova komanda je „nepregledana i sumnjiva“ kad: nije postojala u prethodnoj
    verziji, pravila je razvrstavaju kao izmjenu samo po podrazumijevanoj
    vrijednosti (`basis` = nepoznato), a njen id ili `params` sadrže sumnjivu
    riječ (lista u kodu, s testom); test na stvarnim podacima: iz PhotoCraft
    0.12.0 → 0.15.1 `layer.layerStyle.contours.delete` je sumnjiva, a
    `tools.nextBrush` i `layerComp.reorder` nisu
  - >-
    U režimu Standard poziv nepregledane sumnjive komande traži odobrenje
    (razlog: „<App> wants to use `<id>`, new in <version> and not reviewed
    yet“); u Auto se odbija; u Read only kao i do sada; u „Dangerously skip
    permissions“ se dozvoljava bez pitanja. Važi i za korake `command.batch` i
    za MCP alate koji pokreću komandu po id-u (`command_run`, …)
  - >-
    Korisnik pregleda komandu jednom: `craftcrew app <app> review <id> --as
    edit|risky` (i `craftcrew app <app> unreviewed` za spisak), dugmad na ekranu
    Ažuriranja, i „Allow always for this command“ u odobrenju; odluka se čuva po
    (aplikacija, id komande) u novoj tabeli i važi i za buduće verzije
  - >-
    `craftcrew updates` i ekran Ažuriranja za svaku aplikaciju ažuriranu u
    posljednjih N dana pokazuju „Novo u <verzija>: X novih, Y uklonjenih, Z
    izmijenjenih; K čeka pregled“ s listom; desktop dobija obavještenje
    (`notify.rs`) kad ažuriranje donese sumnjive komande
  - >-
    Uklonjena komanda koju politika ili `capabilities.rs::documented` navode
    (dokumentovane rizične komande) prikazuje se kao upozorenje u izvještaju
    („documented risky command `x` no longer exists in <App> <v>“)
  - >-
    Testovi bez pravih aplikacija (fixture liste dvije verzije, `fake-craft`,
    privremeni `CRAFTCREW_HOME`); `egui_kittest` test za prikaz na ekranu
    Ažuriranja; snimak ekrana pregledan preko `ui.screenshot`
  - >-
    `docs/APPS.md` § How CraftCrew knows what each version can do i
    `docs/ARCHITECTURE.md` § Permission modes opisuju nepregledane komande
  - '`cargo xtask ci` i `cargo xtask check-windows` prolaze'
priority: normal
tags:
  - capabilities
  - policy
  - updates
  - ui
estimate: null
depends_on:
  - 546da535-11fe-43eb-9ab2-169cb267eec9
checks: []
---

## Context
CraftCrew čuva listu komandi po (aplikacija, verzija) u tabeli `capabilities`, a prethodna
jedinica dodaje kolonu `source` (`"cli"` headless odmah posle instalacije, `"app"` puni
`engine.commands` iz pokrenute aplikacije) i povlačenje odmah posle `install`/`update`/`rollback`.
Poređenje dvije verzije već postoji: `crates/craft/src/capabilities.rs::diff` →
`CommandsDiff { app, old, new, added, removed, changed: Vec<CommandChange{old,new}> }`
(`crates/proto/src/ipc.rs`), CLI `craftcrew app <app> diff <old> <new>`
(`crates/daemon/src/commands.rs::diff_versions`). Ali niko ga ne pokreće sam: 24. 10. 2026.
korisnik je posle ažuriranja svih 8 aplikacija ručno tražio da se provjeri šta je novo.

Razvrstavanje komandi (`capabilities::classify`) ide redom: dokumentovane komande iz
`docs/APPS.md` (`documented(app)`), pravila po imenu (`by_name`), inače **izmjena** (`basis`
nepoznato). Ručna provjera je pokazala rupu: PhotoCraft 0.15.1 je donio
`layer.layerStyle.contours.delete` (briše sačuvanu konturu) i `contours.load {mode:"replace"}`, a
pravila su ih proglasila izmjenama, pa ih agent u Standard režimu zove bez odobrenja. Te dvije
konkretne komande popravlja jedinica 02; ova jedinica pravi **opšti mehanizam** da se takve komande
ubuduće uhvate same, bez dopisivanja koda za svaku novu verziju.

Politika (`crates/core/src/policy.rs`): `Policy::decide(mode, app, call, class: Option<&Classification>)`
dobija klasifikaciju iz liste instalirane verzije (`crates/core/src/hub.rs::classification`, red
~660, preko `HubBackend`), ali korake `command.batch` razvrstava direktno sa `classify(app, step)`.
`decide_one`: Dangerous → Allow; Read → samo čitanje; Standard/Auto: izmjena Allow, rizično →
`NeedsApproval` (Standard) / `Deny` (Auto). Odobrenja: `crates/daemon/src/approvals.rs`, „allow for
the rest of the task“ već postoji. Rizici: `Risk` u `crates/proto/src/lib.rs:260`.

Stvarni podaci za testove (24. 10. 2026.):
- VectorCraft 0.14.0 → 0.16.0: 31 nova, 0 uklonjenih, 52 izmijenjene (npr. novo
  `variable.loadLibrary`, `window.panel.collapse`, `file.newWithoutDialog`, `type.ruby`).
- PhotoCraft 0.12.0 → 0.15.1: 11 novih (`layer.layerStyle.contours.{delete,list,load,new,save}`,
  `layer.xmpMetadata`, `layerComp.reorder`, `tools.{first,last,next,previous}Brush`), 0 uklonjenih,
  28 izmijenjenih.
- FigCraft 0.9.0 → 0.10.0: iste. EffectCraft, FilmCraft, SoundCraft: iste (po headless listi).
  DesignCraft 0.11.0 → 0.12.0: 6 novih (`layout.moveColumnGuide`, `guide.moveBy`,
  `view.lockColumnGuides`, …). LightCraft: samo izmijenjeni `params`.
Izvuci fixture iz `~/.craftcrew/craftcrew.db` (`select commands_json from capabilities where
app='photocraft' and version in ('0.12.0','0.15.1')`), skrati na potrebne komande i stavi u
`crates/testkit/fixtures/craft/`.

## What to do
1. **Sažetak razlika**: u `crates/daemon/src/commands.rs` funkcija koja posle `store(...)` za novu
   verziju nađe prethodnu (prvo `from_version` posljednjeg zapisa u `updates` za tu aplikaciju, inače
   najnovija sačuvana verzija niža po semver-u — `releases.rs` ima poređenje) i izračuna `diff`.
   Sačuvaj sažetak (nova tabela ili kolona `diff_json` uz `capabilities`, migracija `016_*.sql`):
   `{previous, added:[id], removed:[id], changed:[id], suspicious:[id], removed_documented:[id]}`.
   Ponovi kad `"cli"` listu zamijeni `"app"`.
2. **Sumnjive nove komande**: `capabilities::suspicious(info: &CommandInfo) -> bool`:
   `basis` je podrazumijevani (konstanta `UNKNOWN`), a id (razbijen na segmente i camelCase riječi)
   ili tekst `params` sadrži neku od riječi: `delete`, `remove`, `replace`, `reset`, `clear`,
   `wipe`, `erase`, `purge`, `overwrite`, `restore`, `load`, `import`, `move`, `rename`, `sync`,
   `publish`, `upload`, `share`, `send`, `install`, `run`, `exec`. Kalibriši listu na stvarnim
   podacima iznad tako da ne bude previše lažnih pozitiva (zapiši u izvještaj koliko ih ima po
   aplikaciji za navedene verzije).
3. **Pregled**: tabela `command_reviews (app TEXT, command TEXT, verdict TEXT CHECK (verdict IN
   ('edit','risky')), reviewed_at INTEGER, PRIMARY KEY (app, command))` u istoj migraciji;
   repo funkcije u `crates/core/src/repo/`.
4. **Politika**: komanda je „nepregledana“ ako je u `suspicious` sažetka instalirane verzije (ili
   bilo koje verzije posle posljednjeg pregleda) i nema red u `command_reviews`. Za nju klasifikacija
   postaje `Risky` s novim `Risk::Unreviewed = "unreviewed"` (imperativ za pitanje: „use a command
   new in this version that you have not reviewed“) — ili obrazloži zašto je bolji postojeći rizik.
   `verdict='risky'` → `Risky` (s `Risk::Files` ili kako pravila kažu), `'edit'` → `Modify`.
   Primijeni na jednom mjestu koje koriste i obični pozivi, i koraci `command.batch`
   (`policy.rs` ~red 152 danas zove `classify` direktno — proslijedi lookup), i MCP alati koji
   pokreću komandu po id-u (`hub.rs`). Dangerous ostaje `Allow` bez izuzetka (`AGENTS.md`: taj
   režim je funkcija koju korisnik želi, ne smije se sakriti ni ograničiti).
5. **Odobrenje**: u pitanju za odobrenje dodaj izbor „Allow always for this command“ koji upiše
   `verdict='edit'` (CLI `craftcrew approve <id> --always-command`, dugme u prozoru odobrenja).
   „Deny“ ne upisuje ništa.
6. **CLI**: `craftcrew app <app> unreviewed` (spisak s verzijom u kojoj se pojavila i razlogom
   — koja riječ), `craftcrew app <app> review <id> --as edit|risky`, `craftcrew app <app> review
   --reset <id>`. `craftcrew updates` ispod svake aplikacije s nedavnim ažuriranjem: jedna linija
   „New in 0.15.1: 11 new, 0 removed, 28 changed; 2 waiting for review“.
7. **Audit**: u `install::apply` (ili kad se sažetak izračuna) zapis `commands_diff` s brojevima i
   `suspicious`; pregled komande upisuje `command_review` u audit.
8. **Desktop** (`crates/ui-egui`, koji zavisi samo od `craftcrew-proto` i `craftcrew-ipc`): na
   ekranu Ažuriranja (`updates_screen.rs`) red aplikacije dobija oznaku „N new · K to review“;
   klik otvara listu (novo / uklonjeno / izmijenjeno; sumnjive na vrhu s dugmadima „Edit“ / „Risky“).
   `notify.rs`: obavještenje kad ažuriranje donese sumnjive komande. Novi IPC metodi u
   `craftcrew-proto` (`app.whats_new`, `app.review`). Dizajn prati skicu
   https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB i postojeći `kit.rs`/`theme.rs`.
   Pogledaj rezultat: `cargo run -p craftcrew-app -- --control 7990`, pošalji
   `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` i pročitaj PNG.
9. **Uklonjene dokumentovane komande**: ako `removed` sadrži komandu koju `documented(app)` ili
   `PARAM_RULES` u `policy.rs` navode, upozorenje u sažetku, CLI-ju i na ekranu.
10. Dokumentacija: `docs/APPS.md` § How CraftCrew knows what each version can do (sažetak, sumnjive,
    pregled) i `docs/ARCHITECTURE.md` § Permission modes (nepregledane komande po režimima).

## Details
- Sav tekst u UI-ju i CLI-ju na engleskom (`AGENTS.md`).
- Bez `unwrap`/`expect`/`panic!` izvan testova; indeksiranje `.get()`.
- Testovi ne koriste prave aplikacije ni pretplatu; `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` u temp
  folderima.
- Ako sažetak nema prethodnu verziju (prva instalacija), nema „sumnjivih“ — sve komande prve
  verzije su poznate po pravilima kao i danas.
- Rollback na stariju verziju: sažetak za nju je u odnosu na verziju s koje se vraća samo
  informativno; pregledi ostaju.

## Out of scope
- Samo povlačenje liste posle instalacije i kolona `source` (jedinica 03 — preduslov).
- Konkretna pravila za PhotoCraft konture (jedinica 02).
- Promjene na klijentu kanala (jedinica 01) i osvježavanje opisa aplikacija u `docs/APPS.md`
  (jedinica 05).
