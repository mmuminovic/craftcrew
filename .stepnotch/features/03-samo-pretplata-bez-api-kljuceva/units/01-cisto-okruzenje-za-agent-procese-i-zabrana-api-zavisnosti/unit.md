---
schema_version: 1
id: 6283bf6f-97b7-49da-a684-f48554422cd0
slug: cisto-okruzenje-za-agent-procese-i-zabrana-api-zavisnosti
title: Čisto okruženje za agent procese i zabrana API zavisnosti
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `build_agent_env` uklanja ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN,
    ANTHROPIC_BASE_URL, CLAUDE_CODE_USE_BEDROCK, CLAUDE_CODE_USE_VERTEX,
    OPENAI_API_KEY, OPENAI_BASE_URL, CODEX_API_KEY, a čuva PATH i HOME
  - >-
    Svi agent procesi se pokreću isključivo kroz `spawn_agent_process` (bez
    shell-a, u sopstvenoj grupi procesa)
  - >-
    `cargo xtask no-api` (deo `cargo xtask ci`) pada ako graf zavisnosti sadrži
    paket čije ime sadrži `anthropic` ili `openai`, ili ako kod sadrži
    `api.anthropic.com` / `api.openai.com`
  - >-
    Utvrđeno je da li instalirani Codex podržava `forced_login_method`; ako da,
    Codex se uvek poziva sa `-c forced_login_method="chatgpt"`
priority: high
tags:
  - faza-1
  - pretplata
estimate: null
depends_on: []
checks: []
---

## Context
Claude Code u `-p` režimu koristi `ANTHROPIC_API_KEY` ako postoji u okruženju — tada bi se naplaćivao API umesto pretplate. Isto važi za Codex i `OPENAI_API_KEY`/`CODEX_API_KEY`. Zato svaki agent proces mora dobiti očišćeno okruženje.

## What to do
1. `orkestar-agents::env::build_agent_env(base, extra) -> (Vec<(String, String)>, Vec<String> /* uklonjeno */)`: bez eksplicitne liste iz kriterijuma + bez svih promenljivih koje odgovaraju `^(ANTHROPIC|OPENAI|CODEX)_.*(KEY|TOKEN|BASE_URL)$` i `^CLAUDE_CODE_USE_`.
2. `orkestar-agents::spawn::spawn_agent_process(bin, args, SpawnOptions { cwd, stdin, extra_env })`: `Command::env_clear()` + očišćeno okruženje, `process_group(0)` (`std::os::unix::process::CommandExt`), cevi za stdin/stdout/stderr.
3. Proveri `forced_login_method`: `codex --strict-config -c forced_login_method="chatgpt" login status` (ne troši pretplatu); rezultat i način provere zapiši u komentar; izvezi `CODEX_FORCE_CHATGPT_ARGS`.
4. `cargo xtask no-api` preko `cargo metadata` + pretraga izvornog koda; dodaj ga u `cargo xtask ci`.

## Details
Ne briši `ANTHROPIC_MODEL` i slične promenljive koje ne menjaju način naplate.

## Out of scope
Provera prijave (sledeći task), adapteri.
