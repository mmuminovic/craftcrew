---
schema_version: 1
id: 6b4b4bb0-359a-48bf-a1f1-358de5c226ef
slug: konfiguracija-i-orkestar-folder
title: Konfiguracija i ~/.orkestar folder
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Bez postojećeg `config.json` prvi poziv pravi fajl sa podrazumevanim
    vrednostima u `ORKESTAR_HOME` (ili `~/.orkestar`)
  - >-
    `ork config set defaultPermission dangerous` pa `ork config get
    defaultPermission` vraća `dangerous`
  - >-
    Neispravna vrednost (npr. `defaultPermission foo`) se odbija uz poruku na
    srpskom koja navodi polje
  - Testovi koriste privremeni `ORKESTAR_HOME` i ne diraju pravi `~/.orkestar`
priority: normal
tags:
  - faza-1
  - osnova
estimate: null
depends_on: []
checks: []
---

## Context
Svi delovi Orkestra (registar, runner, server, MCP) čitaju istu konfiguraciju i čuvaju podatke u `~/.orkestar/`. Režim dozvola (uključujući „Dangerously skip permissions“) mora moći da bude i globalni podrazumevani izbor korisnika.

## What to do
1. `src/core/paths.ts`: `orkestarHome()` = `process.env.ORKESTAR_HOME` ili `~/.orkestar`; putanje `configPath`, `dbPath` (`orkestar.db`), `worktreesDir`, `snapshotsDir`, `recipesDir`, `logsDir`, `reportsDir`. Folderi se prave po potrebi.
2. `src/core/config.ts`: zod šema + podrazumevane vrednosti:
   - `projectRoots: ["~/Desktop/experiments"]` (tilda se proširuje)
   - `concurrency: { global: 3, perProject: 2, perAgent: { claude: 2, codex: 2 }, checks: 2 }`
   - `defaultAgent: "claude"`, `defaultPermission: "standard"` (enum `read | standard | auto | dangerous`)
   - `confirmDangerous: true` (koristi ga samo UI), `maxTurns: 40`, `minFreeDiskGb: 30`, `gcAfterDays: 3`, `checkTimeoutMin: 20`, `useSccache: true`, `mergeStrategy: "squash"`
   - `standardAllowedTools`: lista iz `docs/ARHITEKTURA.md`
   - `projects: Record<string, { tags?: string[]; defaultAgent?; defaultPermission?; checkCommand?; extraAllowedTools?: string[] }>`
   - `mcp: { allowDangerous: false, allowMerge: false, defaultPermission: "standard", maxDepth: 2 }`
   - `server: { port: 4317 }`
3. `loadConfig()` (pravi fajl ako ne postoji, spaja sa podrazumevanim), `saveConfig()`, `getByPath/setByPath` (tačkasta putanja).
4. CLI: `ork config get <key>`, `ork config set <key> <value>` (vrednost se parsira kao JSON, inače string), `ork config path`.

## Details
- Greške validacije prevedi u čitljivu poruku: „Neispravna vrednost za `defaultPermission`: dozvoljeno read | standard | auto | dangerous“.
- `PermissionMode` i `AgentKind` tipove definiši u `src/agents/permissions.ts` (samo tipovi + zod enum za sada) i uvezi ih ovde — kasniji task proširuje taj fajl.

## Out of scope
Komande za podešavanja po projektu (`ork projects set`) — poseban task.
