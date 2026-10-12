# Orkestar — uputstvo za agente

Pre svakog posla pročitaj `docs/ARHITEKTURA.md`. Plan rada vodi StepNotch (`.stepnotch/`,
format u `.stepnotch/CLAUDE.md`).

## Komande

- `npm run check` — tsc + biome + vitest; mora proći pre nego što je task gotov.
- `npm test` — samo vitest.

## Pravila

- **Bez API-ja.** Agenti se pokreću samo kao `claude` / `codex` CLI procesi preko
  mesečne pretplate. Nikad ne dodaj Anthropic/OpenAI SDK pakete niti API ključeve.
- **Testovi ne troše pretplatu.** Koristi lažne binare iz `test/fake-bin/` i fixture-e
  iz `test/fixtures/`; pravi `claude`/`codex` pozivi samo u ručnim smoke testovima.
- **Ne diraj ciljne projekte** u `~/Desktop/experiments/*craft` tokom razvoja; testovi
  prave privremene git repoe. `ORKESTAR_HOME` usmeri na temp folder u testovima.
- Kod, identifikatori i komentari na engleskom; tekstovi u UI-ju i CLI porukama na
  srpskom (latinica).
- Režim „Dangerously skip permissions“ je funkcija koju korisnik želi — implementiraj
  je potpuno, bez skrivanja ili zaključavanja.
