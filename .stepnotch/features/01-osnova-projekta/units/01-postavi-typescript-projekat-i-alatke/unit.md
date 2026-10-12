---
schema_version: 1
id: 1f3ca493-f036-4fc5-8114-f85b5537be71
slug: postavi-typescript-projekat-i-alatke
title: Postavi TypeScript projekat i alatke
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`npm install && npm run check` prolazi bez grešaka (tsc + biome + vitest)'
  - >-
    `npm run build && node dist/cli/index.js --help` prikazuje pomoć za `ork` sa
    opisom na srpskom
  - >-
    Struktura foldera odgovara `docs/ARHITEKTURA.md` (src/core, src/agents,
    src/cli, src/server, src/mcp, test/fixtures, test/fake-bin)
  - '`package.json` ne sadrži nijedan Anthropic/OpenAI SDK paket'
priority: high
tags:
  - faza-1
  - osnova
estimate: null
depends_on: []
checks: []
---

## Context
Orkestar je lokalni orkestrator koji pokreće `claude` i `codex` CLI agente nad više projekata (vidi `docs/ARHITEKTURA.md`). Ovo je prvi task: prazan repo postaje ispravan TypeScript projekat na kome rade svi sledeći taskovi.

## What to do
1. `package.json`: `name: "orkestar"`, `private: true`, `type: "module"`, `engines.node: ">=24"`, `bin: { "ork": "dist/cli/index.js" }`.
2. Zavisnosti: `commander`, `zod`; dev: `typescript`, `tsx`, `vitest`, `@biomejs/biome`, `@types/node`.
3. `tsconfig.json` (strict, `module`/`moduleResolution: NodeNext`, `target: ES2023`) i `tsconfig.build.json` koji izbacuje testove i piše u `dist/`.
4. `biome.json` (format + lint), `vitest.config.ts`.
5. Skripte: `build`, `dev` (`tsx src/cli/index.ts`), `test`, `lint`, `typecheck`, `check` (= typecheck && lint && test).
6. `src/cli/index.ts`: commander program `ork` sa `--version` (iz package.json) i opisom na srpskom. Shebang `#!/usr/bin/env node`.
7. Folderi: `src/{core,agents,cli,server,mcp}`, `test/{fixtures,fake-bin}`, `recipes/` — prazni sa `.gitkeep`.
8. `.gitignore`: node_modules, dist, coverage, *.db, .DS_Store.
9. Test `test/cli.test.ts` koji pokreće CLI sa `--version` i proverava izlaz.

## Details
- Bez nativnih zavisnosti (SQLite dolazi iz `node:sqlite` u kasnijem tasku).
- `npm link` treba da učini `ork` globalno dostupnim. Pomeni to u README.md u sekciji „Razvoj“ (kratak README sa jednim pasusom o projektu).
- Ne dodaji `@anthropic-ai/*`, `openai` niti `@openai/*` pakete — to je tvrdo pravilo projekta.

## Out of scope
Konfiguracija, baza, bilo kakva logika agenata, web (`web/` se pravi u Fazi 2).
