# Ručne provere sa pravim aplikacijama

Automatski testovi rade samo sa lažnim `.app` paketima (`orkestar-testkit`) i nikad ne pokreću
prave aplikacije (`AGENTS.md`). Ovde se beleže ručne provere sa aplikacijama instaliranim u
`/Applications`.

## Kako se proverava, a da se ne dira korisnikov rad

- Proverava se samo aplikacija koja **ne radi**. Ako korisnik radi u njoj, samo se zabeleži
  stanje; njegova aplikacija se ne zatvara i ne pokreće ponovo.
- `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE` pokazuju na privremeni folder, pa se pravi
  `~/.orkestar` i `~/Orkestar` ne prave. `HOME` ostaje pravi, da bi se našao `/Applications`.
- Aplikacija dobija izolovan profil (`VECTORCRAFT_CONFIG_DIR` na privremeni folder kroz
  okruženje daemon-a, odnosno `open --env`). Tako se ne diraju korisnikova podešavanja,
  `Data Recovery` i biblioteke.
- `launchctl setenv` se odmah poništava (`ork apps always-on … --off`, `launchctl unsetenv`).
- Na kraju se proverava da aplikacija ne radi i da nema ostavljenih promenljivih.

## 2026-10-12 — VectorCraft 0.9.0: pokretanje sa kanalom, zatvaranje, `always-on`

Okruženje: macOS 27.0.1, `/Applications/VectorCraft.app` 0.9.0. Pre provere VectorCraft nije
radio, a port 7979 je bio slobodan.

```sh
S=$(mktemp -d)
ork() { env ORKESTAR_HOME=$S/h ORKESTAR_WORKSPACE=$S/w VECTORCRAFT_CONFIG_DIR=$S/vc-profile ork "$@"; }
```

### 1. Pokretanje sa kanalom, prikačinjanje, regularno zatvaranje

```
$ ork apps status vectorcraft
VectorCraft: ne radi
  verzija:  0.9.0
  putanja:  /Applications/VectorCraft.app
  kanal:    7979 (ne odgovara)
  vectorcraft-cli: nije instaliran
$ ork apps start vectorcraft
VectorCraft pokrenut sa kanalom na portu 7979 (pid 27654)
$ ps -axww -o pid=,command= | grep VectorCraft.app/Contents/MacOS
27654 /Applications/VectorCraft.app/Contents/MacOS/VectorCraft --control 7979 --automation-read-root /Users/<korisnik> --automation-write-root <S>/w
$ ork apps status vectorcraft
VectorCraft: radi sa kanalom
  …
  pid:      27654
  kanal:    7979 (odgovara)
$ ork apps start vectorcraft
VectorCraft već radi sa kanalom na portu 7979 (pid 27654); Orkestar ga koristi
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
```

U `~/.orkestar/logs/apps/vectorcraft.log` VectorCraft je zabeležio:
- `control server listening on 127.0.0.1:7979`;
- `control channel confined to the automation roots: read Some("/Users/<korisnik>"), write Some("<S>/w")`;
- na kraju `quitting`.

### 2. Aplikacija otvorena bez kanala (kao iz Dock-a) i potvrđeno ponovno pokretanje

`open -a` pokreće aplikaciju preko LaunchServices, kao Dock i Finder: bez argumenata i bez
okruženja ljuske.

```
$ open --env VECTORCRAFT_CONFIG_DIR=<S>/vc-profile -a /Applications/VectorCraft.app
$ ork apps status vectorcraft
VectorCraft: radi bez kontrolnog kanala (`ork apps restart vectorcraft` ga pokreće sa kanalom)
  …
  pid:      27705
  kanal:    7979 (ne odgovara)
$ ork apps start vectorcraft
greška: VectorCraft radi bez kontrolnog kanala (pid 27705); `ork apps restart vectorcraft` ga zatvara (moći ćete da sačuvate izmene) i pokreće sa kanalom
$ ork apps restart vectorcraft < /dev/null
greška: VectorCraft radi bez kontrolnog kanala (pid 27705). Zatvoriću ga regularno (moći ćete da sačuvate izmene) i pokrenuti sa kanalom. Nastaviti?
potrebna je potvrda: pokrenite u terminalu ili dodajte --yes
$ ork apps restart vectorcraft --yes
VectorCraft ponovo pokrenut sa kanalom na portu 7979 (pid 27769)
```

Bez kanala, regularno zatvaranje ide preko macOS-a:

```
osascript -e 'if application "/Applications/VectorCraft.app" is running then' \
          -e 'ignoring application responses' \
          -e 'tell application "/Applications/VectorCraft.app" to quit' \
          -e 'end ignoring' -e 'end if'
```

VectorCraft (pid 27705) se zatvorio, a nova instanca je pokrenuta sa kanalom. Nije bilo
otvorenih dokumenata, pa nije bilo ni pitanja za čuvanje.

### 3. `launchctl setenv` uključuje kanal i pri otvaranju iz Dock-a

Prvo direktna provera, pre koda:

```
$ launchctl setenv VECTORCRAFT_CONTROL_PORT 7979
$ launchctl setenv VECTORCRAFT_CONFIG_DIR <T>/vc-profile
$ open -a /Applications/VectorCraft.app
(proces 17944: /Applications/VectorCraft.app/Contents/MacOS/VectorCraft — bez argumenata)
$ launchctl unsetenv VECTORCRAFT_CONTROL_PORT; launchctl unsetenv VECTORCRAFT_CONFIG_DIR
port 7979 otvoren posle ~2 s
→ {"id":1,"method":"ui.inspect","params":{}}
← {"id":1,"ok":true,"result":{"activeDocument":null,"background":[],…,"documents":[],…}}
→ {"id":2,"method":"app.quit","params":{}}
← {"id":2,"ok":true,"result":null}      (VectorCraft se odmah zatvorio, port 7979 zatvoren)
```

Zatim kroz `ork`:

```
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
$ ork apps always-on vectorcraft
VectorCraft: kanal se uključuje i kad se aplikacija otvori iz Dock-a ili Finder-a (port 7979).
Važi od sledećeg otvaranja; aplikacija koja već radi mora da se ponovo pokrene. Daemon to obnavlja posle restarta računara.
  launchctl setenv VECTORCRAFT_CONTROL_PORT 7979
  launchctl setenv VECTORCRAFT_AUTOMATION_READ_ROOT /Users/<korisnik>
  launchctl setenv VECTORCRAFT_AUTOMATION_WRITE_ROOT <S>/w
$ open --env VECTORCRAFT_CONFIG_DIR=<S>/vc-profile -a /Applications/VectorCraft.app
$ ork apps always-on vectorcraft --off
VectorCraft: kanal se više ne uključuje pri otvaranju iz Dock-a ili Finder-a.
$ launchctl getenv VECTORCRAFT_CONTROL_PORT
(prazno)
$ ork apps status vectorcraft
VectorCraft: radi sa kanalom
  …
  pid:      27808
  kanal:    7979 (odgovara)
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
```

Na kraju: VectorCraft ne radi, nema `launchctl` promenljivih, daemon je zaustavljen, privremeni
folderi su obrisani.

### Šta nije provereno

- PhotoCraft nije pokretan; njegov token i zatvaranje preko macOS-a pokrivaju testovi sa
  lažnim paketom.
- Pitanje za čuvanje izmena pri zatvaranju nije pokrenuto, jer nije bilo otvorenih dokumenata.
  Ponašanje sa izmenjenim dokumentom (aplikacija pita i čeka, `ork` posle 30 s javlja da čeka
  korisnika) pokrivaju testovi.
- Otvaranje bez `VECTORCRAFT_CONFIG_DIR` (sa pravim profilom korisnika) nije rađeno, da bi
  korisnikovi podaci ostali netaknuti.

## 2026-10-12 — VectorCraft 0.9.0: `ork app` (`call`, `inspect`, `screenshot`)

Okruženje je isto kao gore: privremeni `ORKESTAR_HOME`/`ORKESTAR_WORKSPACE` i
`VECTORCRAFT_CONFIG_DIR`. Pre provere VectorCraft nije radio, a port 7979 je bio slobodan.

### 1. Zahtevi preko daemon-a

```
$ ork apps start vectorcraft
VectorCraft pokrenut sa kanalom na portu 7979 (pid 61935)
$ ork app vectorcraft inspect
{ "activeDocument": null, "documents": [], "perf": {"fps": 194.5, …}, "window": [1440.0, 900.0], … }
$ ork app vectorcraft call engine.commands '{"filter":"file.new"}' --read
[ { "enabled": true, "id": "file.new", "label": "New…", "menu": ["File"], "params": "{preset?: …}", … }, … ]
$ ork app vectorcraft call engine.execute '{"command":"file.new","params":{"name":"Orkestar provera","width":320,"height":200}}'
{ "index": 0, "previewMode": "default" }
$ ork app vectorcraft call ui.render '{"path":"<S>/w/snimci/render.png"}'
{ "height": 200, "path": "<S>/w/snimci/render.png", "width": 320 }
$ file <S>/w/snimci/render.png
PNG image data, 320 x 200, 8-bit/color RGBA, non-interlaced
```

- `ui.render` je dao prazan beo artboard novog dokumenta.
- Svaki poziv je zapisan kao zadatak `app_command`: 10 zadataka, 6 završenih i 4 neuspela
  snimka. Uz njih je zapisano 10 događaja `tool_call` i 10 događaja `tool_result`.
- `ork app … | head -3` je prvo pao sa `failed printing to stdout: Broken pipe` (panic u
  `println!`). Ispravljeno je, a test `a_closed_stdout_is_not_a_panic` čuva ispravku. Ponovljeno
  sa pravim VectorCraft-om: tri reda i izlazni kod 0.

### 2. Snimak prozora: nije uspeo, prozor nije bio vidljiv

```
$ ork app vectorcraft screenshot
greška: VectorCraft: ui.screenshot: no frame was presented (screen locked, window minimized or fully covered); ui.render still renders the artboard
ako je prozor pokriven ili minimizovan: `ork app vectorcraft screenshot --focus` ga podiže ispred ostalih (uzima fokus)
$ ork app vectorcraft screenshot --focus
greška: VectorCraft: ui.screenshot: no frame was presented (…)
$ osascript -e 'tell application "/Applications/VectorCraft.app" to activate'
$ ork app vectorcraft screenshot
greška: VectorCraft: ui.screenshot: no frame was presented (…)
```

- Ekran nije bio zaključan (`IOConsoleLocked = No`), a korisnik je bio aktivan.
- Ispred je bila igra preko celog ekrana; prema System Events, prednji proces je bio
  `LeagueofLegends`. VectorCraft je crtao (`perf.fps` ≈ 194), ali nijedan frejm nije stigao na
  ekran.
- Ni `focus: true` ni `activate` nisu doveli prozor ispred igre.
- Dalji pokušaji su prekinuti da se korisnik ne ometa.
- **Snimak prozora pravog VectorCraft-a ostaje neproveren.** Ponoviti kad je prozor vidljiv:

  ```sh
  ork apps start vectorcraft && ork app vectorcraft screenshot && ork apps stop vectorcraft
  ```

Na kraju:
- `ork apps stop vectorcraft` → `VectorCraft zatvoren (preko kontrolnog kanala)`; novi
  dokument nije bio označen kao izmenjen, pa VectorCraft nije pitao za čuvanje;
- daemon je zaustavljen, port 7979 je slobodan i nema `launchctl` promenljivih;
- privremeni folder je obrisan.

## 2026-10-12 — VectorCraft 0.9.0: komande instalirane verzije (`ork app vectorcraft commands`)

Okruženje je isto kao gore. Pre provere VectorCraft nije radio, a port 7979 je bio slobodan.

```
$ ork apps start vectorcraft
VectorCraft pokrenut sa kanalom na portu 7979 (pid 220)
$ ork app vectorcraft commands > komande.txt
$ ork apps stop vectorcraft
VectorCraft zatvoren (preko kontrolnog kanala)
```

U `~/.orkestar/logs/daemon.log` daemon je zabeležio
`VectorCraft 0.9.0: pročitano 1007 komandi`: spisak je pročitan pri pokretanju i sačuvan.
Sve ispod je urađeno dok VectorCraft **nije radio**, iz sačuvanog spiska:

```
$ ork app vectorcraft commands
VectorCraft 0.9.0: 1007 komandi (čitanje 54, izmena 877, rizično 76); pročitano 2026-10-12 13:02 UTC

izmena   app.home                                 Home
…
rizično  document.save                            Save Document — piše preko postojećeg fajla: piše fajl i bez pitanja zamenjuje postojeći
čitanje  file.list                                List Folder
rizično  file.print                               Print — izlazi van aplikacije: štampa na pravi štampač bez dijaloga
rizično  library.delete                           Delete Library — briše ili premešta fajlove: briše fajl biblioteke, bez undo-a
rizično  plugin.install                           Install Plug-in — instalira ili pokreće kod: instalira plug-in za ovu sesiju
čitanje  prefs.get                                Get Preferences
rizično  prefs.set                                Set Preference — trajno menja podešavanja
…
$ ork app vectorcraft commands --filter quit
VectorCraft 0.9.0: 1 od 1007 komandi (filter „quit“; čitanje 0, izmena 0, rizično 1); pročitano 2026-10-12 13:02 UTC

rizično  app.quit  Quit VectorCraft — gasi aplikaciju: pita za izmenjene dokumente (saveChanges)
$ ork app vectorcraft commands --filter file.close
VectorCraft 0.9.0: 2 od 1007 komandi (filter „file.close“; čitanje 0, izmena 0, rizično 2); pročitano 2026-10-12 13:02 UTC

rizično  file.close     Close — odbacuje nesačuvane izmene: u aplikaciji pita; u headless režimu i u command.batch zatvara bez pitanja
rizično  file.closeAll  Close All — odbacuje nesačuvane izmene: u aplikaciji pita; u headless režimu i u command.batch zatvara bez pitanja
```

**Rizične komande po razlogu** (ukupno 76):

| razlog | broj |
|---|---|
| pisanje preko fajla | 38 |
| brisanje ili premeštanje fajlova | 12 |
| trajna podešavanja | 10 |
| izlazak van aplikacije | 7 |
| kod | 5 |
| odbacivanje izmena | 3 |
| gašenje | 1 |

- **Iz dokumenta:** 25 rizičnih je razvrstano prema `docs/APLIKACIJE.md`; to je svih 25 komandi koje dokument navodi za VectorCraft, pa sve postoje u 0.9.0.
- **Ispravke pravila po imenu**, posle pregleda celog spiska:
  - više nisu rizične: `text.discardEmpty`, `object.path.cleanUp`, `select.save`, `clipboard.export*`, `ui.save*`/`*Dialog`, `plugin.dialog`, `object.pattern.saveCopy` i `document.exportSettings`. To su izmene dokumenta, rad sa clipboard-om ili otvaranje dijaloga; `document.exportSettings` samo vraća podešavanja;
  - postale su rizične: `file.newPresets.delete`, `stroke.widthProfile.delete`, `shortcuts.set|reset|import` i `*.presets.import`;
  - prvi ispis, dok je VectorCraft još radio i sa prvom verzijom pravila, imao je čitanje 52, izmena 874 i rizično 81;
  - posle ispravki spisak je ponovo razvrstan iz baze, bez ponovnog pokretanja aplikacije.

Na kraju: VectorCraft ne radi, daemon je zaustavljen, port 7979 je slobodan, a privremeni
folder je obrisan.

## 2026-10-12 — `ork updates` sa pravim GitHub izdanjima

Okruženje:
- pravi `HOME`, pa se aplikacije traže u `/Applications`, gde su VectorCraft 0.9.0 i PhotoCraft 0.7.0;
- `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE` u privremenom folderu, pa je keš prazan;
- podrazumevani `updates.release_url` (`api.github.com`).

```
$ ork updates
aplikacija   instalirano  najnovija  izdata      DMG  CLI zip  SHA256SUMS  stanje
VectorCraft  0.9.0        0.9.0      2026-10-11  da   da       da          najnovija
PhotoCraft   0.7.0        0.7.0      2026-10-11  da   da       da          najnovija
LightCraft   —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana
DesignCraft  —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana
EffectCraft  —            0.8.0      2026-10-11  da   da       da          dostupna, nije instalirana
FilmCraft    —            0.6.0      2026-10-11  da   da       da          dostupna, nije instalirana

Upravo provereno.
$ ork updates | tail -1
Iz keša, provereno 2026-10-12 13:14 UTC; `ork updates --refresh` proverava odmah.
```

- **Prvi poziv:** šest upita istovremeno. Daemon je zabeležio `VectorCraft: najnovije zvanično izdanje 0.9.0` i isto za ostalih pet.
- **Drugi poziv:** odgovor je iz keša, bez upita.
- **Ukupno upita prema GitHub-u ove sesije:** 12 od 60 dozvoljenih na sat (6 pri pregledu odgovora pre izrade i 6 ovde). Zaglavlje `x-ratelimit-remaining` je posle prvog upita pokazalo 59.
- **Na kraju:** daemon je zaustavljen, a privremeni folder obrisan.
