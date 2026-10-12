---
schema_version: 1
iteration: 1
intent: initial
summary: Novi crate orkestar-agents (build_agent_env + spawn_agent_process sa forsiranim ChatGPT login-om za Codex) i cargo xtask no-api u ci
created_at: 2026-10-12T13:56:55Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Kriterijum 2 je trenutno ispunjen strukturno: u repou još nema nijednog agent procesa, a jedini put za pokretanje je spawn_agent_process. Pravilo se čuva heuristikom u cargo xtask no-api (Command::new u crates/agents/src samo u spawn.rs; Command::new(\"claude\"/\"codex\") nigde drugde). Pokretanje preko promenljive van crates/agents ta provera ne hvata; adapteri (sledeći unit) moraju ići kroz spawn_agent_process."
  - "Codex se prepoznaje po imenu fajla (codex). fake-agent u testovima treba da bude pod imenom codex (symlink/kopija) da bi dobio CODEX_FORCE_CHATGPT_ARGS, kao i pravi binarni fajl."
  - "--strict-config nije deo CODEX_FORCE_CHATGPT_ARGS: codex login ga ne prihvata, a codex exec bi pao na korisnikovom config.toml sa nepoznatim poljima. Adapter može da ga doda za exec ako se to želi."
---

## Šta je urađeno

### `crates/agents` (`orkestar-agents`, novi crate, L1)
- `env::build_agent_env(base, extra) -> (Vec<(String, String)>, Vec<String>)`: `extra` se preklapa preko `base`; uklanjaju se imena iz `REMOVED_VARS` (tačna lista iz kriterijuma), svako ime koje odgovara `^(ANTHROPIC|OPENAI|CODEX)_.*(KEY|TOKEN|BASE_URL)$` i svako sa prefiksom `CLAUDE_CODE_USE_`. `extra` ne može da vrati uklonjenu promenljivu. Rezultat je sortiran; uklonjena imena su sortirana i bez ponavljanja. `ANTHROPIC_MODEL`, `ANTHROPIC_DEFAULT_*_MODEL`, `OPENAI_ORG_ID`, `CODEX_HOME`, PATH i HOME ostaju (testirano).
- `env::process_env()` čita okruženje preko `vars_os` (`std::env::vars` bi pao na ne-UTF-8 vrednosti) i takve promenljive preskače uz upozorenje u logu.
- `spawn::spawn_agent_process(bin, args, SpawnOptions { cwd, stdin, extra_env })`: bez shell-a, `env_clear()` pa tačno očišćeno okruženje, `process_group(0)`, stdout i stderr idu kroz cevi, stdin je `AgentStdin::{Null, Piped, Bytes}` (`Bytes` upisuje pozadinska nit). U log ide samo spisak imena uklonjenih promenljivih, nikad vrednosti. `AgentProcess { child, args, removed_env }` + `signal_group(sig)` (killpg preko rustix-a).
- `CODEX_FORCE_CHATGPT_ARGS = ["-c", "forced_login_method=\"chatgpt\""]`. `agent_args` ga stavlja na početak za svaki binarni fajl po imenu `codex` i izbacuje svaki drugi `forced_login_method` (`-c`, `--config`, `--config=`), pa Codex uvek dobija samo ChatGPT.

### Provera Codex-a (codex-cli 0.162.1), bez trošenja pretplate; rezultat je u komentaru u `spawn.rs`
- `codex --strict-config -c forced_login_method="chatgpt" login status` → `--strict-config is not supported for codex login` (`--strict-config` postoji samo za `codex exec`)
- `codex -c forced_login_method='"chatgpt"' login status` → „Logged in using ChatGPT“, exit 0
- `... forced_login_method='"api"' ...` → „Not logged in“, exit 1 (opcija se zaista primenjuje)
- `... forced_login_method='"bogus"' ...` → „unknown variant `bogus`, expected `chatgpt` or `api`“ (ova verzija zna ključ)

Zaključak: opcija je podržana, pa je Codex uvek pokrenut sa njom.

### `cargo xtask no-api` (`xtask/src/no_api.rs`), uključen u `cargo xtask ci` posle `layers`
- Kroz `cargo metadata` proverava sve pakete: ime koje sadrži `anthropic` ili `openai` (velika i mala slova svejedno) je greška.
- Pretražuje fajlove koda (`rs toml sh json yml yaml py js ts`, bez `target`, `.git`, `.stepnotch`, `.claude`): pominjanje `api.anthropic.com` / `api.openai.com` je greška. Imena hostova se u xtask-u sklapaju iz delova, da provera ne bi uhvatila samu sebe.
- Pravilo pokretanja: `Command::new` u `crates/agents/src` sme da postoji samo u `spawn.rs`; `Command::new("claude"|"codex")` je zabranjen svuda drugde, i u testovima.
- Ručno provereno da pada: privremeni fajl sa `api.openai.com` i `Command::new("claude")` daje 2 prekršaja; privremeni član workspace-a `zz-openai-probe` daje 1 prekršaj. Oba su posle toga obrisana, a Cargo.lock je vraćen.

## Testovi
- `orkestar-agents`: 13 testova pokriva tačnu listu i šablone, prednost `extra`, to da agent preko `/usr/bin/env` vidi samo očišćeno okruženje (ništa ne curi iz procesa testa), sopstvenu grupu procesa (`getpgid == pid`, različito od grupe testa, killpg), argumente bez tumačenja shell-a, stdin bajtove, cwd, binarni fajl koji ne postoji i Codex argumente (uključujući symlink `codex` → `/bin/echo`).
- `xtask`: testovi za pakete iz metadata, hostove, pravilo pokretanja i obilazak fajlova.
- `cargo xtask ci` prolazi ceo (fmt, clippy -D warnings, svi testovi, layers, no-api).
