---
schema_version: 1
iteration: 1
intent: initial
summary: PdfCraft is the twelfth app and the first used only headless — every task works in its pdfcraft-cli session; risky tools/ids, fixtures, docs, an end-to-end test
created_at: '2026-11-07T20:20:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "Transfers without AI to or from PdfCraft are refused (its window cannot save or export); the adapter answers Unsupported with the way to do it (export a PDF into the task folder, open it with its tools). A tool-based transfer plan was not built."
  - "OCR in the headless CLI needs PDFCRAFT_MODELS pointing at the app's models; CraftCrew does not set it yet."
  - "The window's JSON-RPC channel (`--control <file>`) is documented but not implemented: CraftCrew never starts PdfCraft's window."
---

- `CraftApp::PdfCraft` (Documents), and `CraftApp::works_headless()` is now true for it: every task uses PdfCraft
  through its own `pdfcraft-cli mcp` session in the task folder (feature 32 unit 4); the hub never starts its window,
  `craftcrew apps start pdfcraft` refuses ("works without its window"), `transfer` with it is refused.
- Catalog: `PdfCraft.app`, `ai.storyteller.pdfcraft`, `pdfcraft-cli`; the window's channel fields are neutral
  (`port_env: None`, a unique unused port 7991, no token) with a comment; `Quit::Os` for a window the user opened.
- Adapter: all five actions `Unsupported` with that explanation (5 rows in the adapters test).
- Risky (PDFCRAFT, registry ids that headless `command_run` takes): `file.save`, `file.close` (discard),
  `page.combine`, `export.*`, `measure.export` (overwrite), `redact.apply`, `redact.sanitize`,
  `protect.remove_hidden`, `protect.remove` (content gone for good), `tools.js_console`, `tools.document_js` (code),
  `print.dialog`, `sign.digital`, `help.check_updates` (outside); `kind()` tests. Headless list: tool
  `command_list` (`{"commands": […]}`, 216; the headless fixture keeps that shape). `headless_args`: roots.
- New test `apps/craftcrew/tests/headless_app.rs`: PdfCraft installed with a fake `pdfcraft-cli`; `apps start`
  refuses; a task runs `apps_list`, `app_execute page.insert`, `app_inspect` — all in the headless session, the
  window's log stays empty, the task is done and the app never runs (the end-to-end test unit 32/4 left for here).
- Fixtures (20 registry commands of 0.19.0), release `v0.19.0`, `docs/APPS.md` `## PdfCraft` (why headless, the
  window's channel for reference, tools and ids, risky actions, mcp, releases, notes) and rows in every table,
  fonts (new text only Helvetica/Times/Courier and WinAnsi), README/GUIDE/ARCHITECTURE.
- `cargo xtask ci`: all checks passed.
