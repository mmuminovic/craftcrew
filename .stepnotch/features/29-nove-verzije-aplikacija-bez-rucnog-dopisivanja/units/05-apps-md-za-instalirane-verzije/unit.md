---
schema_version: 1
id: 49dfd17a-955d-4722-9aa3-d98e53649105
slug: apps-md-za-instalirane-verzije
title: >-
  docs/APPS.md za instalirane verzije (VC 0.16, PC 0.15.1, LC 0.13, DC 0.12, EC
  0.16, FC 0.12, FigCraft 0.10, SC 0.12.1)
order: 5
status: done
current_iteration: 1
unit_base: 21e12bff9714567bd3cabcea8bd959b5ef2b6892
git_base: 21e12bff9714567bd3cabcea8bd959b5ef2b6892
acceptance:
  - >-
    Tabela verzija u § How to read the sources navodi za svaku aplikaciju
    tag/verziju po kojoj je dokument osvježen i instaliranu verziju (VectorCraft
    0.16.0, PhotoCraft 0.15.1, LightCraft 0.13.0, DesignCraft 0.12.0,
    EffectCraft 0.16.0, FilmCraft 0.12.0, FigCraft 0.10.0, SoundCraft 0.12.1), s
    izvorom
  - >-
    LightCraft: zatvaranje neaktivnih konekcija posle 5 min s greškom bez `id`
    opisano je u § Connection limits, tački 2 § Where the code differs i u
    sekciji LightCraft › Control channel / Notes, s izvorom
    (`lightcraft/docs/control-protocol.md` v0.13.0, `control_server.rs`
    `IDLE_TIMEOUT`)
  - >-
    PhotoCraft: #8680 (strožije provjere foldera za data-set izvoz, PSD/PSB
    izvoz povezanih smart objekata kao piksela, ponovno iscrtavanje povezanih
    fajlova, zabrana dodavanja polja `__export`/`__replaceSaved`/`__diskChanged`
    kroz `ui.dialog.set`/`ui.dialog.open`), `document.pixel` i
    `document.sampleColor` sada vraćaju četiri broja 0..1, `app.save` dobija
    `quality` i `jpegFormat`, novi replace prompt `__replaceSaved` — opisano u
    PhotoCraft sekciji s izvorima
  - >-
    VectorCraft: `--automation-read-root`/`--automation-write-root` smiju se
    navesti više puta (#3546), `vectorcraft-cli run --commands FILE|-`;
    FilmCraft: Cmd-Q pita za čuvanje (#2006), a metoda/komanda `app.quit` se
    nisu promijenile (provjereno u `crates/ui-egui/src/control.rs` v0.12.0);
    SoundCraft: `mix.send` odbija nepoznat bus; DesignCraft: nove komande za
    vodilice (`guide.moveBy`, `layout.moveColumnGuide`, `view.lockColumnGuides`,
    …)
  - >-
    Sekcije „Releases“ i § How CraftCrew checks official releases navode da
    izdanja od 22./23. 10. 2026. nemaju FreeBSD aarch64, a da su svi paketi koje
    CraftCrew koristi (DMG, CLI zip, `SHA256SUMS.txt`, Linux tar.gz, Windows
    MSI/portable zip) prisutni
  - >-
    Svaka nova tvrdnja ima izvor (putanja u repou na tagu, PR broj ili URL
    izdanja); tvrdnje koje više ne važe su ispravljene ili označene, ne obrisane
    bez traga
  - >-
    Test koji provjerava da je svaka dokumentovana komanda u svojoj sekciji
    (`crates/craft/src/capabilities.rs`) i dalje prolazi; `cargo xtask ci`
    prolazi
priority: low
tags:
  - docs
estimate: null
depends_on: []
checks: []
---

## Context
`docs/APPS.md` je dokument iz kojeg su građeni pokretanje aplikacija, klijent kanala, politika
dozvola, MCP hub i `fake-craft`. Pisan je po repozitorijima na HEAD-u od 11.–15. 10. 2026.
(VectorCraft 0.9.0, PhotoCraft 0.7.0, LightCraft/DesignCraft/FilmCraft 0.6.0, EffectCraft 0.8.0,
FigCraft 0.6.0, SoundCraft 0.7.0). Korisnik je 24. 10. 2026. kroz CraftCrew ažurirao sve na:
VectorCraft 0.16.0, PhotoCraft 0.15.1, LightCraft 0.13.0, DesignCraft 0.12.0, EffectCraft 0.16.0,
FilmCraft 0.12.0, FigCraft 0.10.0, SoundCraft 0.12.1. Ručna provjera tog dana (release notes,
`docs/control-protocol.md` i `docs/mcp.md` između tagova, `<app>-cli --help`, MCP `tools/list`,
liste komandi) je pokazala da ništa nije pokvareno, ali da dokument zaostaje.

Lokalni repozitoriji `~/Desktop/experiments/*craft` su na starim commit-ima i **ne smiju se
mijenjati, pull-ovati ni u njima pokretati cargo** (`AGENTS.md`). Novo stanje čitaj sa GitHub-a bez
mijenjanja lokalnih repoa:
- `https://raw.githubusercontent.com/storytold/<app>/v<verzija>/<putanja>` (npr.
  `.../lightcraft/v0.13.0/docs/control-protocol.md`);
- release notes: `curl -fsSL -H "User-Agent: craftcrew"
  https://api.github.com/repos/storytold/<app>/releases?per_page=40` (60 zahtjeva na sat bez
  prijave; `gh` nije instaliran);
- ili `git clone --depth 1 --branch v<verzija>` u privremeni folder van `~/Desktop/experiments`.

## What to do
1. Preuzmi i uporedi `docs/control-protocol.md`, `docs/mcp.md` (i `docs/agents.md` gdje postoji)
   između verzije koju dokument opisuje i instalirane; pročitaj release notes za sve verzije između.
   Već poznate razlike (24. 10. 2026.):
   - **VectorCraft** 0.14 → 0.16: root flagovi više puta (#3546, „a path inside any of its
     folders being allowed“; ranije duplikat zaustavlja start); `run --commands FILE|-` (#3147);
     `window.panel.collapse`; Save panel lista `ai`/`ait`; `docs/mcp.md` samo dodaci
     (`inspect_document` vraća `color` artboarda, nove sekcije 3D lighting presets, Kashidas,
     Character Direction).
   - **PhotoCraft** 0.12 → 0.15.1: #8680 (vidi acceptance), `document.pixel`/`document.sampleColor`
     → floats 0..1, `app.save {quality, jpegFormat}`, `__replaceSaved` replace prompt, `channel.options`,
     Camera Raw `ui.demosaic` i `rawDefaults.demosaic`, `ui.gpu.simulateLoss {destroy}`; #7242
     (env za automation folders računa se kao flag u odluci o jednoj instanci — Windows/Linux);
     `--control 0` loguje stvarni port (#6468); MCP stdio: ne-UTF-8 linija daje parse error (#8318).
   - **LightCraft** 0.11 → 0.13: idle close 5 min (#2027) s greškom bez id-a; `export {fit:
     "widthHeight"}`; Import album picker (`albumPicker:import-album`, …); `crop.set` odbija premali
     crop (#1968); Windows: socket konekcije se ne klonira (#1991).
   - **DesignCraft** 0.11 → 0.12: komande za vodilice i column guides, uvoz InDesign prečica
     (`shortcuts.import` je već rizičan po imenu), jezički podmeni na macOS-u.
   - **EffectCraft** 0.14 → 0.16, **FigCraft** 0.9 → 0.10, **SoundCraft** 0.11 → 0.12.1:
     bez promjena protokola i komandi; SoundCraft `mix.send` odbija nepoznat bus (#829).
   - **FilmCraft** 0.10 → 0.12: Cmd-Q pita (#2006), `file.exportMedia` u CLI-ju čeka fajl (#2388);
     metoda `app.quit` i komanda `app.quit` nepromijenjene.
   - **Sva izdanja** od 22./23. 10. 2026.: nema FreeBSD aarch64 (storytold/craft-common-actions#39).
2. Ažuriraj tabelu verzija na vrhu, zbirnu tabelu, § Common protocol (metode), § Connection limits,
   § Where the code differs, § Risky actions (samo ako se nešto promijenilo — npr. PhotoCraft
   replace prompt), i sekcije aplikacija (Control channel, Document commands, Risky actions,
   `<app>-cli mcp`, Releases, Notes).
3. Gdje je provjera rađena kroz `~/.craftcrew/bin/<app>/<verzija>/<app>-cli --help` ili headless
   `mcp` `tools/list`, navedi to kao izvor („checked with vectorcraft-cli 0.16.0 --help,
   2026-10-24“). VectorCraft `mcp` pokreći samo s `--headless` (inače se spaja na pokrenutu
   aplikaciju na 7979).
4. Ako nađeš komandu koju `documented(app)` u `capabilities.rs` navodi, a koje više nema, ili čiji
   je uslov drugačiji, zapiši to u izvještaj kao follow-up (ne mijenjaj politiku u ovoj jedinici).
5. `cargo xtask ci`.

## Details
- Stil dokumenta: svaka tvrdnja s izvorom (putanja:red ili sekcija), engleski, kratke stavke.
- Ne mijenjaj kod osim ako test dokumenta to traži (npr. naziv sekcije); pravila politike
  mijenjaju druge jedinice.
- Ne pokreći aplikacije iz `/Applications` niti im mijenjaj dokumente.

## Out of scope
- Rečenice o tome kako CraftCrew klijent reaguje na zatvorenu konekciju (jedinica 01 ih piše uz
  kod; ovdje samo ponašanje LightCraft-a).
- Pravila za PhotoCraft konture (jedinica 02), tok povlačenja komandi posle instalacije
  (jedinica 03) i „šta je novo“/pregled komandi (jedinica 04) — njihove dijelove dokumenta pišu
  te jedinice.
