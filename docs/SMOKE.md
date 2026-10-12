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
