---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-agents::auth (provera prijave + assert_subscription sa kešom), fake-agent u testkit-u, ork doctor [--json] kroz daemon metodu doctor
created_at: 2026-10-12T14:08:23Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "assert_subscription još nigde ne poziva runner (adapteri i ork run su sledeći unit-i). Treba da ga pozovu pre svakog pokretanja agenta."
  - "Codex uvek dobija forced_login_method=\"chatgpt\", pa prijavu API ključem prijavljuje kao „Not logged in“. Zato se za Codex u praksi prikazuje poruka CODEX_NOT_LOGGED_IN, koja takođe kaže „codex logout pa codex login“. Poruka CODEX_API_KEY iz brief-a se prikazuje samo kad Codex sam napiše „Logged in using an API key“ (pokriveno unit testom parsera)."
  - "Keš ažuriranja na ovoj mašini je bio prazan, pa sam jednom pokrenuo ork updates (6 čitanja GitHub izdanja), da bi doctor imao šta da prikaže. Daemon koji sam pokrenuo tokom provere je posle toga zaustavljen."
  - "Agent CLI se traži na PATH-u, pa u ~/.local/bin, ~/.claude/local, ~/.npm-global/bin, ~/.bun/bin, /opt/homebrew/bin i /usr/local/bin. Codex instaliran preko nvm-a daemon ne nalazi ako je pokrenut bez korisnikovog PATH-a (npr. iz desktop aplikacije preko launchd-a). Kasnije možda treba podešavanje agents.<agent>.path."
---

## Šta je urađeno

### `orkestar-agents::auth`
- `check_claude_auth()` i `check_codex_auth()` (plus `check(agent)` i `check_at(agent, bin, extra_env)`) vraćaju `AgentStatus`: putanju, verziju, `login` (subscription | api_key | not_logged_in | unknown), `auth_method`, `subscription_type` i `problem` sa porukom na srpskom.
- Claude: ok **samo** kad je `loggedIn: true` i `authMethod: "claude.ai"`. Kad je `api_key` ili postoji `apiKeySource`, to je ApiKey; `loggedIn: false` je NotLoggedIn; sve ostalo (npr. bedrock) je Unknown, i svi ti slučajevi nisu ok. Poruka je tačno ona iz brief-a.
- Codex: ok **samo** kad stoji red „Logged in using ChatGPT“ (Codex ga piše na **stderr**, pa se čitaju oba izlaza). Za API ključ ide poruka iz brief-a; za neprijavljen `CODEX_NOT_LOGGED_IN`.
- Oba pitanja idu kroz `spawn_agent_process` (očišćeno okruženje, Codex sa forced ChatGPT), uz timeout od 20 s i dodavanje foldera binarnog fajla na PATH (zbog `#!/usr/bin/env node`).
- `assert_subscription(agent)` pamti uspešnu proveru 5 minuta (`ASSERT_TTL`). Neuspeh se ne pamti, pa prijava važi odmah. Logika keša (`AuthCache::assert_with`) je testirana sa lažnim satom.
- Stanja proverena na pravim CLI-jevima (bez trošenja pretplate, sa privremenim CLAUDE_CONFIG_DIR/CODEX_HOME i lažnim ključem): Claude sa ANTHROPIC_API_KEY daje `authMethod: "api_key"`, a neprijavljen daje `loggedIn: false` i exit 1. Codex sa API ključem daje „Logged in using an API key - sk-…“, a uz forced chatgpt „Not logged in“; neprijavljen daje „Not logged in“ i exit 1.

### `orkestar-testkit`: `fake-agent`
- Ponaša se kao `claude` ili `codex` po imenu poziva (ili po `FAKE_AGENT_AS`) i podržava `--version`, `claude auth status [--json]` i `codex [-c k=v]… login status`, sa izlazom kao pravi CLI-jevi (uključujući `api_key` kad vidi ANTHROPIC_API_KEY i „Not logged in“ za API ključ uz forced chatgpt).
- Stanje se bira preko `FAKE_AUTH=subscription|api|none`, `FAKE_AUTH_CLAUDE`/`FAKE_AUTH_CODEX` ili `FAKE_AUTH_FILE` (fajl postoji za daemon koji već radi). `FAKE_AGENT_LOG` beleži argumente i imena API promenljivih koje je fake video.
- `fake_bin_dir()` pravi privremeni folder sa symlink-ovima `claude` i `codex`; `link_fake_agents(dir)` je isto, ali u zadatom folderu. `fake_agent_bin()` pravi binar preko escargot-a.
- `ork` testni Sandbox sada **uvek** stavlja fake agente prve na PATH (`/usr/bin:/bin:/usr/sbin:/sbin` iza njih), pa nijedan test ne dolazi do pravog `claude`/`codex`.

### `ork doctor [--json]` i daemon metoda `doctor`
- Daemon pita oba agenta u paralelnim nitima dok skenira aplikacije (`scan_apps`, isto kao `apps.list`). Ažuriranja čita samo iz keša (`updates::cached`, novi režim `Ask::Never`), bez upita ka GitHub-u.
- Klijent šalje samo **imena** svojih promenljivih okruženja, nikad vrednosti. U odgovoru stoje `shell_api_vars` i `daemon_api_vars` (one koje bi `build_agent_env` uklonio).
- Novi tipovi u `orkestar-proto::ipc`: `AgentLogin`, `AgentStatus` i `DoctorReport`. `--json` ispisuje `DoctorReport` za desktop aplikaciju.
- Tekst redom prikazuje: agente (verzija, ✓/✗ način prijave, putanja, ⚠ šta uraditi), svih 6 aplikacija (instalirana, verzija, radi, kanal, CLI), dostupna ažuriranja ili napomenu da izdanja još nisu proverena, i na kraju upozorenje o API promenljivama. Izlazni kod je 1 ako neki agent ne može da radi preko pretplate; `--json` uvek vraća 0.

### Na ovoj mašini (kriterijum 4)
```
Agenti (samo pretplata, bez API ključeva)
  Claude Code: 2.1.296    ✓ claude.ai (max)  /Users/muhamedmuminovic/.local/bin/claude
  Codex:       0.162.1    ✓ ChatGPT          /Users/muhamedmuminovic/.nvm/versions/node/v24.21.0/bin/codex
Aplikacije
  VectorCraft  0.9.0  … radi: ne · kanal 7979: ne odgovara · vectorcraft-cli: nije instaliran
  PhotoCraft   0.7.0  … radi: ne · kanal 7878: ne odgovara · photocraft-cli: nije instaliran
  LightCraft / DesignCraft / EffectCraft / FilmCraft  nije instalirano
Ažuriranja
  LightCraft 0.6.0, DesignCraft 0.6.0, EffectCraft 0.8.0, FilmCraft 0.6.0 dostupne, nisu instalirane
  Instalirane aplikacije su na najnovijoj verziji.
```

## Testovi
- `crates/agents/tests/auth.rs`: fake-agent za oba agenta u stanjima pretplata, API ključ i neprijavljen. Testovi takođe proveravaju da ANTHROPIC_API_KEY ne stiže do provere, da Codex dobija forced chatgpt i da svaki agent može imati svoje stanje. Uz to idu unit testovi parsera, verzija i keša.
- `apps/ork/tests/doctor.rs`: tekst i JSON izlaz, keš ažuriranja (doctor ne poziva curl), promena stanja dok daemon radi (exit 1 i poruke), API promenljive u shell-u i u daemon-u (imena da, vrednosti nikad, agenti ih ne vide).
- `cargo xtask ci` prolazi ceo.
