---
schema_version: 1
id: 8a9bf222-29f7-40e0-b3bf-f2a1e1faac0d
slug: ork-serve-http-api-i-websocket
title: 'ork serve: HTTP API i WebSocket'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    API testovi (`fastify.inject` + lažni binari) pokrivaju projekte, zadatke,
    run, merge/discard/continue/cancel, config, doctor, audit
  - WebSocket klijent prima događaje zadatka i promene stanja tokom pokretanja
  - Zahtev bez tokena → 401; Host zaglavlje koje nije localhost/127.0.0.1 → 403
  - Server sluša samo na 127.0.0.1
priority: normal
tags:
  - faza-2
  - server
estimate: null
depends_on: []
checks: []
---

## Context
UI i CLI treba da dele jedan red zadataka i istu istoriju.

## What to do
1. Zavisnosti: `fastify`, `@fastify/websocket`, `@fastify/static`.
2. `ork serve [--port] [--open] [--stop]`: port iz config-a (4317); `~/.orkestar/server.json` = `{ port, token, pid }` (token nasumičan, 32 bajta).
3. Bezbednost: zaglavlje `x-orkestar-token` (ili `?token=` samo za WS), provera Host/Origin (zaštita od DNS rebinding-a).
4. REST: `GET /api/health`, `GET /api/projects`, `POST /api/projects/scan`, `PATCH /api/projects/:name`, `GET /api/tasks`, `GET /api/tasks/:id` (+ događaji sa straničenjem), `GET /api/tasks/:id/diff`, `POST /api/run`, `POST /api/tasks/:id/{merge,discard,continue,cancel,review}`, `POST /api/cancel-all`, `GET/PATCH /api/config`, `GET /api/doctor`, `GET /api/audit`.
5. `WS /ws`: `{ kind: "event" | "task" | "queue", … }`.
6. Statički serviraj `web/dist` ako postoji.

## Details
Tela zahteva validiraj zod-om; greške `{ error: "<poruka na srpskom>" }`. `POST /api/run` prihvata `permission` uključujući `"dangerous"`.

## Out of scope
Web UI.
