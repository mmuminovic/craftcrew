---
schema_version: 1
iteration: 1
intent: initial
summary: cargo xtask smoke vodi ceo lanac sa pravim VectorCraft/PhotoCraft i obe pretplate u izolovanom domu i profilima; prva dva prolaza su otkrila tri prave greške (Codex bez Orkestrovog MCP-a, Bash u standardnom režimu, dangerous_run bez audit zapisa), sve su ispravljene sa testovima, a treći prolaz je čist
created_at: 2026-10-12T17:19:50Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Ispravljene su tri greške van ovog unit-a, jer bez njih smoke ne prolazi: (1) Codex adapter dodaje -c mcp_servers.orkestar.env_vars=[\"ORKESTAR_HOME\",\"ORKESTAR_WORKSPACE\"], jer Codex MCP serveru prosleđuje samo HOME/PATH/LANG/…; (2) standardni Claude režim dodaje --disallowedTools Bash, jer Claude Code bez pitanja pušta komande koje samo čitaju; (3) runner upisuje dangerous_run u audit pre pokretanja agenta (record_dangerous_run iz 07/03 niko nije pozivao). Svaka ispravka ima test."
  - "fake-agent sada za Codex pokreće MCP server sa istim filtriranim okruženjem kao pravi codex-cli 0.162.1 (CODEX_MCP_ENV + env_vars), pa testovi hvataju grešku iz tačke 1."
  - "app_commands bez filtera vraća ~350 000 znakova (VectorCraft 0.9.0); Claude ga odbija kao prevelik i ponovi poziv sa filterom. Vredi skratiti podrazumevani odgovor ili ga podeliti na strane."
  - "Grana „aplikacija otvorena bez kanala“ u smoke-u nije izvedena sa korisnikovom otvorenom aplikacijom, jer se korisnikove aplikacije ne diraju. Smoke staje već kad VectorCraft ili PhotoCraft radi (pre doctor-a), a apps status running_without_channel daje drugu, istu takvu poruku."
  - "Smoke svaki put dodaje odeljak u docs/SMOKE.md. Tri prolaza iz ovog unit-a su tamo (dva neuspešna i čist), sa objašnjenjem grešaka."
---

## Šta je urađeno

### `cargo xtask smoke` (`xtask/src/smoke.rs`)
Pokreće se samo ručno, nikad iz `cargo xtask ci`. Troši malo obe pretplate.

1. **Pre svega:** ako VectorCraft ili PhotoCraft radi, smoke staje sa porukom i ne dira aplikaciju (ne restartuje je, ne zatvara je).
2. `cargo build -p ork`, pa privremeni folder `ork-smoke-<pid>` sa `ORKESTAR_HOME`, `ORKESTAR_WORKSPACE` i izolovanim profilima aplikacija (`VECTORCRAFT_CONFIG_DIR`, `PHOTOCRAFT_CONFIG_DIR`).
3. Snimak stanja korisnikovih profila (`~/Library/Application Support/{VectorCraft,PhotoCraft}`, plist-ovi) pre i posle.
4. Koraci:
   - `ork doctor`: obe pretplate i obe aplikacije;
   - `apps status`: `running_without_channel` zaustavlja smoke; `apps start` za obe aplikacije;
   - read-only u obe aplikacije sa Claude-om, pa sa Codex-om (`per_app`);
   - standard (Claude): NOV dokument, pravougaonik, PNG u folder zadatka, snimak; Bash ne sme da se pojavi;
   - isto sa Codex-om i `--dangerously-skip-permissions`, i `dangerous_run` u `ork audit --dangerous`.
   Svaki zadatak mora biti `done` i mora stvarno stići do svoje aplikacije preko Orkestra.
5. Na kraju zatvara samo aplikacije koje je sam pokrenuo i zaustavlja svoj daemon. Proverava da korisnikovi profili nisu menjani i dodaje tabelu rezultata u `docs/SMOKE.md`.

### Prolazi (`docs/SMOKE.md`)
- **17:07** — NE: Codex nije imao Orkestrove alate (read-only je lažno „uspeo“), a Claude je u standardnom režimu pokrenuo `Bash`.
- **17:14** — NE: posle prve dve ispravke Codex je nacrtao i izvezao pravougaonik, ali je `ork audit --dangerous` bio prazan.
- **17:19** — sve OK:
  - read-only Claude i Codex u obe aplikacije;
  - Claude standard: `80dmgh/pravougaonik.png` i snimak;
  - Codex dangerous: `xrfwr7/pravougaonik.png`, dva snimka, `dangerous_run` za `xrfwr7`;
  - 13 fajlova u korisnikovim profilima, nijedan promenjen.
  Izvezeni PNG je pregledan: jedan pravougaonik na praznoj strani.

### Ispravke koje je smoke otkrio
- `crates/agents/src/codex.rs`: `env_vars` za `orkestar` MCP server (`HUB_ENV_VARS`). Uzrok je provereno pokretanje `codex exec` sa MCP serverom koji ispisuje `env`.
- `crates/agents/src/permissions.rs`: standardni Claude režim dobija `--disallowedTools Bash`. Ručno je provereno da Bash više nije u alatima sesije. Ažurirani su `docs/ARHITEKTURA.md` i tabela u modulu.
- `crates/daemon/src/runner.rs`: `record_dangerous_run` pre `run_adapter`; ako upis ne uspe, zadatak ne počinje.
- `crates/testkit/src/fake_agent_run.rs`: `McpServer::inherit`; Codex MCP server dobija samo `CODEX_MCP_ENV` + `env_vars`.
- Testovi:
  - `codex_reaches_the_hub_of_this_orkestar_home` je pao pre ispravke i prolazi posle nje;
  - audit se proverava u `dangerously_skip_permissions`;
  - tabela argumenata u `permissions.rs` i `claude.rs` je ažurirana.

## Provera
- `cargo xtask ci`: sve provere su prošle.
- `cargo xtask smoke`: treći prolaz `exit 0`.
