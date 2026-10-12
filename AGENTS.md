# Orkestar — uputstvo za agente

Pre svakog posla pročitaj `docs/ARHITEKTURA.md`. Plan rada vodi StepNotch (`.stepnotch/`,
format u `.stepnotch/CLAUDE.md`).

## Komande

- `cargo xtask ci` — fmt, clippy `-D warnings` (uklj. zabranu panic-a), testovi, slojevi,
  provera da nema API zavisnosti. Mora proći pre nego što je task gotov.
- `cargo run -p ork -- <argumenti>` — CLI.
- `cargo run -p orkestar -- --control 7990` — desktop aplikacija sa kontrolnim kanalom.

## Pravila

- **Bez API-ja.** Agenti se pokreću samo kao `claude` / `codex` CLI procesi preko
  mesečne pretplate. Nikad ne dodaj crate-ove za Anthropic/OpenAI API niti API ključeve.
- **Nikad panic u isporučenom kodu.** `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/
  `unreachable!` su zabranjeni lint-ovima van testova; koristi `Result`, `?`, `let … else`.
  Indeksiranje podacima spolja preko `.get()`. `unsafe` je zabranjen (koristi `rustix`).
- **Testovi ne troše pretplatu.** Koristi `fake-agent` iz `orkestar-testkit` i fixture-e;
  pravi `claude`/`codex` pozivi samo u `cargo xtask record-fixtures` i `cargo xtask smoke`.
- **Ne diraj ciljne projekte** u `~/Desktop/experiments/*craft` tokom razvoja; testovi
  prave privremene git repoe, a `ORKESTAR_HOME` pokazuje na privremeni folder. Ciljne
  repoe smeš samo da čitaš kada task to izričito traži.
- **UI je tanak**: `orkestar-ui-egui` zavisi samo od `orkestar-proto` i `orkestar-ipc`.
  Za UI rad pogledaj rezultat: pokreni aplikaciju sa `--control 7990`, pošalji
  `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/orkestar.png"}}` i pročitaj PNG;
  ekrane pokrij `egui_kittest` testovima.
- Kod, identifikatori i komentari na engleskom; tekstovi u UI-ju i CLI porukama na
  srpskom (latinica).
- Režim „Dangerously skip permissions“ je funkcija koju korisnik želi — implementiraj
  je potpuno, bez skrivanja ili zaključavanja.
- Shell: `mv`/`cp` su na ovoj mašini interaktivni alijasi — koristi `/bin/mv -f` i `/bin/cp -f`.
- Disk: svaki `target/` raste do više GB; ne pravi dodatne `CARGO_TARGET_DIR` foldere bez
  potrebe i obriši ih kad završiš.
