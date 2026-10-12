---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-proto::ipc (zahtevi, odgovori, push, hello), orkestar-ipc (JSON linije, Client sa subscribe, Server sa Handler-om), orkestar-daemon (lock, registar metoda, log) i `ork daemon [--foreground|--stop|--status]`; `ork config` ide kroz daemon koji se sam pokreće
created_at: 2026-10-12T11:47:14Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Putanja do socket-a sme imati najviše 103 bajta (macOS `sun_path`). Duži `ORKESTAR_HOME` daje jasnu grešku, ali daemon tada ne može da radi; ako to bude problem, socket može ići u kraći folder (npr. `$TMPDIR`) uz putanju zapisanu u `~/.orkestar`."
  - "Socket se pravi `bind`-om, pa mu se prava menjaju na 0600. Kratko je otvoren po umask-u, ali unutar foldera `~/.orkestar` sa pravima 0700, pa mu niko drugi ne može prići."
  - "Daemon još ne šalje nijedan push; tipovi (`Event`, `Task`, `App`, `Approval`), `subscribe` i `ServerHandle::push` postoje i testirani su, a stvarne događaje šalju kasniji taskovi."
  - "`ork daemon --status` kad daemon ne radi ispisuje `greška: daemon ne radi` i vraća izlazni kod 1."
---

## Šta je urađeno

### `orkestar-proto`
- **`ipc` modul** (`crates/proto/src/ipc.rs`):
  - `Request { id, method, params }`, `Response { id, result | error { message } }` i `Push`:
    - `Event { task_id, event }`;
    - `Task(TaskSummary)`, `App(AppStatus)`, `Approval(ApprovalRequest)`;
  - `ServerMessage` (odgovor ili `{"push": …}`), `Hello`/`HelloReply` i `PROTOCOL_VERSION = 1`, kao i `DaemonStatus`.
  - Push je označen poljem `type`, jer `TaskSummary` već ima svoje polje `kind`.
- **`AgentEvent`** prema `docs/ARHITEKTURA.md` (serde `type`, snake_case), jer ga `Push::Event` nosi.
- `serde_json` je sada obična zavisnost proto-a.

### `orkestar-ipc` (novi crate, L1, od workspace crate-ova zavisi samo od proto-a)
- **`frame`**: JSON linije (`write_message`, `read_line`, `read_message`), najviše 32 MiB po liniji; prazne linije se preskaču.
- **`Client`**:
  - `connect`, `request` (sinhrono, može iz više niti istovremeno, sa rokom), `call` (tipizovano) i `hello` (proverava verziju protokola);
  - `subscribe() → Receiver<Push>`;
  - jedna nit čita i odgovore šalje zahtevu koji ih čeka po `id`-u, a push poruke na kanal; kad se veza zatvori, svi zahtevi na čekanju dobijaju `Closed`.
- **`Server`**:
  - `bind` postavlja prava socket-a na 0600 i proverava dužinu putanje;
  - `run(handler)` pokreće nit po konekciji; trait `Handler` ima `Ctx` sa `stop_after_reply()`;
  - `ServerHandle` nudi `push` (samo pretplaćenim vezama), `stop`, `connections` i `subscribers`;
  - `subscribe` je ugrađen.
- `accept` radi u neblokirajućoj petlji (20 ms), pa `stop` radi i kad je socket fajl obrisan.
- Greške (`IpcError`) su na srpskom; greška koju vrati daemon prolazi do klijenta nepromenjena.

### `orkestar-daemon` (novi crate, L4)
- **Jedan daemon po `~/.orkestar`**: ekskluzivni `flock` na `~/.orkestar/ork.lock` (0600, sadrži pid), koji se oslobađa i kad proces padne. Drugi daemon dobija `daemon već radi (pid N)`.
- **Zastareli socket**: pošto daemon drži lock, socket koji već postoji je sigurno zastareo i briše se. `lock_state()` služi za `--status` i `--stop`.
- **Registar metoda** (`Registry::add`, `builtin()`):
  - `hello` odbija drugu verziju protokola;
  - `status`, `config.path`, `config.get` i `config.set` (izmene config.toml idu jedna po jedna, pod mutex-om);
  - `shutdown` odgovara pa se gasi.
- Nepoznata metoda daje „nepoznata metoda „x““, a loši parametri „neispravni parametri za …“.
- **Log**: `~/.orkestar/logs/daemon.log` (`env_logger`, nivo iz `ORK_LOG`, podrazumevano `info`); ide i na stderr kad je to terminal.
- **Watchdog**: ako socket nestane ili bude zamenjen (npr. obrisan `~/.orkestar` ili privremeni folder testa), daemon se gasi. Tako ne ostaju „siročad“ procesi.

### `ork`
- `ork daemon`: pokreće daemon u pozadini, ili javi „daemon već radi (pid N)“.
- `--foreground` (daemon u ovom procesu), `--status` (pid, verzija, vreme rada, socket, podaci, broj veza) i `--stop` (čeka da daemon pusti lock). Opcije se međusobno isključuju.
- Svaka druga komanda (za sada `ork config path|get|set`) se povezuje na daemon ili ga pokreće:
  - pokreće se `ork daemon --foreground` u novoj grupi procesa (`process_group(0)`), sa stderr-om u `daemon.log`;
  - zatim se čeka `hello`, najviše 5 s.
- Izlaz i poruke `ork config` su isti kao pre; greške stižu iz daemon-a nepromenjene.

## Testovi
- **proto**: format na žici, razlikovanje odgovora i push poruka, kao i round-trip za svaki push i za `AgentEvent`.
- **ipc (9)**:
  - okvir poruka i prava socket-a 0600;
  - istovremeni zahtevi preko jednog i preko više klijenata;
  - push stiže samo pretplaćenima;
  - `stop_after_reply`, rok i zakasneli odgovor, neispravna linija, ograničenja putanje.
- **daemon (7, u procesu)**:
  - `hello`/`status`, prava 0600/0700 i greške;
  - config kroz daemon;
  - **tri klijenta istovremeno** menjaju različite ključeve i nijedna izmena se ne gubi;
  - drugi daemon odbija start, zastareli socket se uklanja, brisanje socket-a gasi daemon;
  - push kroz metodu dodatu u registar.
- **ork CLI (8, pravi procesi)**:
  - prvi poziv pokreće daemon, a sledeći koriste isti pid, socket je 0600, `~/.orkestar` 0700 i log ima „daemon pokrenut“;
  - `ork daemon` eksplicitno;
  - drugi `--foreground` odbija start;
  - zastareli socket se čisti;
  - `--foreground` + `--status` + `--stop`: proces izlazi sa 0 i socket nestaje;
  - **tri klijenta istovremeno**;
  - tri istovremena prva poziva dele jedan daemon (u logu je tačno jedno „daemon pokrenut“);
  - kontradiktorne opcije daju izlazni kod 2.
- Postojeći config testovi sada idu kroz daemon (zajednički `tests/common/mod.rs`, čiji `Drop` gasi daemon) i prolaze nepromenjeni.
- Testovi ipc, daemon i ork pokrenuti su 8 puta zaredom bez greške; posle njih ne ostaje nijedan `ork daemon` proces.
- `cargo xtask ci` prolazi (layers: 8 crate-ova, bez prekršaja).
