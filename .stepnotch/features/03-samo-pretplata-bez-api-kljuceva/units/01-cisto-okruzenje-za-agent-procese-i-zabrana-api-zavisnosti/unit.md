---
schema_version: 1
id: 7a22bc07-9f91-4df2-91e5-1a7588384f3b
slug: cisto-okruzenje-za-agent-procese-i-zabrana-api-zavisnosti
title: Čisto okruženje za agent procese i zabrana API zavisnosti
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `buildAgentEnv` uklanja ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN,
    ANTHROPIC_BASE_URL, CLAUDE_CODE_USE_BEDROCK, CLAUDE_CODE_USE_VERTEX,
    OPENAI_API_KEY, OPENAI_BASE_URL, CODEX_API_KEY, a čuva PATH i HOME
  - >-
    Svi agent procesi se pokreću isključivo kroz `spawnAgentProcess` (bez
    `shell: true`)
  - >-
    Test pada ako bilo koji package.json u repou sadrži zabranjeni SDK paket ili
    ako `src/` sadrži `api.anthropic.com` / `api.openai.com`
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
1. `src/agents/env.ts` → `buildAgentEnv(base = process.env, extra = {})`: kopija bez eksplicitne liste iz kriterijuma + bez svih promenljivih koje odgovaraju `/^(ANTHROPIC|OPENAI|CODEX)_.*(KEY|TOKEN|BASE_URL)$/` i `/^CLAUDE_CODE_USE_/`. Vrati i listu uklonjenih imena (za `ork doctor`).
2. `src/agents/spawn.ts` → `spawnAgentProcess(bin, args, { cwd, stdin?, env? })`: `child_process.spawn` sa `buildAgentEnv`, `detached: true` (da bi se mogla ubiti cela grupa procesa), bez shell-a.
3. Utvrdi podršku za `forced_login_method`: pokreni `codex --strict-config -c forced_login_method="chatgpt" login status` (ne troši pretplatu); ako prolazi bez greške o nepoznatom ključu, izvezi konstantu `CODEX_FORCE_CHATGPT_ARGS`. Rezultat i način provere zapiši u komentar.
4. `test/no-api.test.ts`: proverava sve `package.json` fajlove (koren i `web/` ako postoji) — zabranjeni: `@anthropic-ai/sdk`, `@anthropic-ai/claude-agent-sdk`, `@anthropic-ai/claude-code`, `openai`, `@openai/codex-sdk`, `@openai/agents`; i da `src/` ne sadrži API hostove.

## Details
Ne briši `ANTHROPIC_MODEL` i slične promenljive koje ne menjaju način naplate.

## Out of scope
Provera prijave (sledeći task), adapteri.
