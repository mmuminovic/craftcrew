# Orkestar — uputstvo za agente

Pre svakog posla pročitaj `docs/ARHITEKTURA.md` (i `docs/APLIKACIJE.md` kad postoji). Plan
rada vodi StepNotch (`.stepnotch/`, format u `.stepnotch/CLAUDE.md`).

## Komande

- `cargo xtask ci` — fmt, clippy `-D warnings` (uklj. zabranu panic-a), testovi, slojevi,
  provera da nema API zavisnosti. Mora proći pre nego što je task gotov.
- `cargo run -p ork -- <argumenti>` — CLI.
- `cargo run -p orkestar -- --control 7990` — desktop aplikacija sa kontrolnim kanalom.

## Pravila

- **Kod ArtCraft aplikacija se nikad ne menja.** Repoi u `~/Desktop/experiments/*craft`
  su samo dokumentacija: smeš da ih čitaš (`docs/control-protocol.md`, `docs/mcp.md`,
  `apps/*/src/main.rs`), nikad da pišeš u njih, praviš grane ili pokrećeš `cargo` u njima.
- **Bez API-ja.** Agenti se pokreću samo kao `claude` / `codex` CLI procesi preko
  mesečne pretplate. Nikad ne dodaj crate-ove za Anthropic/OpenAI API niti API ključeve.
- **Testovi ne troše pretplatu i ne diraju prave aplikacije.** Koristi `fake-agent` i
  `fake-craft` iz `orkestar-testkit`; `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE` usmeri na
  privremene foldere. Instalirane aplikacije u `/Applications` (VectorCraft 0.9.0,
  PhotoCraft 0.7.0) koristi samo u `cargo xtask smoke` i kad task to izričito traži; nikad
  ih ne gasi, ne reinstaliraj i ne menjaj korisnikove dokumente.
- **Nikad panic u isporučenom kodu.** `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/
  `unreachable!` su zabranjeni lint-ovima van testova; koristi `Result`, `?`, `let … else`.
  Indeksiranje podacima spolja preko `.get()`. `unsafe` je zabranjen (koristi `rustix`).
- **UI je tanak**: `orkestar-ui-egui` zavisi samo od `orkestar-proto` i `orkestar-ipc`.
  Za UI rad pogledaj rezultat: pokreni aplikaciju sa `--control 7990`, pošalji
  `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/orkestar.png"}}` i pročitaj PNG;
  ekrane pokrij `egui_kittest` testovima. Skica izgleda: https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB
- Kod, identifikatori i komentari na engleskom; tekstovi u UI-ju i CLI porukama na
  srpskom (latinica).
- Režim „Dangerously skip permissions“ je funkcija koju korisnik želi — implementiraj
  je potpuno, bez skrivanja ili zaključavanja.
- Shell: `mv`/`cp` su na ovoj mašini interaktivni alijasi — koristi `/bin/mv -f` i `/bin/cp -f`.
