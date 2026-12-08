---
schema_version: 1
iteration: 1
intent: initial
summary: "The hub tool render_html {path, width, height, name?} is in: an HTML or SVG file inside the task's folders becomes a PNG of the size asked for in the assets folder, rendered by the Chromium browser found on the computer with the network closed, a 45 s limit and a plain error when there is no browser. Commit ba6727f on crew/ai-generation."
created_at: 2026-12-08T00:53:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "A task without apps (the session's coordinator) still gets only apps_list and workspace_info, so render_html is offered only to tasks that have an app. If a lane without an app is added, add render_html to the list in tool_definitions."
  - "Local files the page links to are not checked against the task's folders: a page inside the session may show a picture from elsewhere on the disk (the agent can read those files anyway). Only the page itself is held to the session."
  - "Not tried on Windows or Linux: the browser paths and the file:// address for those are written from each browser's documented install places, and only the macOS path was run."
  - "docs/GUIDE.md does not mention render_html yet (the guide is a shared file; one paragraph under references would do)."
---

## What was done

- `craftcrew_core::render` (new): the rules. `page_path` (an existing .html, .htm, .xhtml or .svg file inside the task's folders, checked after symlinks are followed), `size` (16–8192 px a side, at most 40 million pixels), `picture_name`, `network_address` (a small scanner of the page: a network address in a tag's attribute, a `<style>`, a `<script>` or an `<?xml-stylesheet?>` is found; text between tags, comments, the doctype, `xmlns…` / `rdf:…` attributes, `<a href>` and names under http://www.w3.org/ pass), `png_size`.
- `crates/core/src/hub.rs`: the definition right after `workspace_info`, `HubCall::RenderHtml`, the parse arm (all checks happen here, before the backend is asked), the call arm (refused in Read only; `FileWritten`; the answer carries path, real size, bytes and the picture itself as image content up to 3 MB), and `HubBackend::render_html` with a default that refuses.
- `crates/daemon/src/render.rs`: `for_task` (finds the browser, renders, writes the audit entry `render_html`) and `render`: one headless process (`--headless=new --screenshot`), a profile of its own under `cache/render/<id>/` that is removed afterwards, `--window-size` at device scale 1, 3 s of virtual time, the network closed (`--host-resolver-rules="MAP * ~NOTFOUND"`, a proxy on the discard port, `--proxy-bypass-list=<-loopback>`), the time limit (45 s, `CRAFTCREW_RENDER_TIMEOUT_MS`), then the picture is checked to be a PNG and only then named in the assets folder with `create_new`, never over a file.
- Testkit: `fake-browser` (a third binary; `fake_browser_bin()`), which writes a PNG of the asked size and can hang, fail, write nothing, write garbage or another size (`FAKE_BROWSER`), and logs its arguments (`FAKE_BROWSER_LOG`).
- Skills: a section "A picture from code (`render_html`)" in `skills/graphic-design/SKILL.md`, one sentence in `skills/data-report/SKILL.md` (GridCraft cannot export a chart as a picture), the tool named in `skills/README.md`.
- docs/ARCHITECTURE.md › AI generation: "Pictures from code".

Where the brief and the code differ: the brief says "session file"; a plain task has no session, so the rule is "inside the task's folders" (task or session folder, results, assets, exchange). I also added `.svg` as a page type, since the unit's context names SVG.

## Files

- crates/core/src/render.rs (new), crates/core/src/lib.rs, crates/core/src/hub.rs, crates/core/tests/render_html.rs (new)
- crates/daemon/src/render.rs, crates/daemon/src/hub.rs
- crates/testkit/src/fake_browser.rs (new), crates/testkit/src/bin/fake-browser.rs (new), crates/testkit/src/lib.rs, crates/testkit/src/spawn.rs, crates/testkit/Cargo.toml
- apps/craftcrew/tests/render_html.rs (new), apps/craftcrew/tests/hub.rs (the tool list)
- skills/graphic-design/SKILL.md, skills/data-report/SKILL.md, skills/README.md
- docs/ARCHITECTURE.md

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p <crate> --all-targets -- -D warnings` for craftcrew-core, craftcrew-testkit, craftcrew-daemon, craftcrew: no warnings.
- `cargo test -p craftcrew-core` (149 unit tests, among them 6 in `render::tests` and the built-in skills check; `--test render_html` 3 passed), `-p craftcrew-testkit` (37 + the rest), `-p craftcrew-daemon` (35 passed, 1 ignored; 8), `-p craftcrew` (all test files, exit 0, among them the new `render_html` with 4 tests and `hub`): all passed.
- `cargo xtask layers`: "OK: 14 crates, no layer violations." `cargo xtask no-api`: "OK: 513 packages and 369 code files, no API dependencies."
- Criterion 1 (fake browser): success, no browser, a path outside the task and a time-out are in `apps/craftcrew/tests/render_html.rs` (through `craftcrew mcp` and the daemon) and in `crates/daemon/src/render.rs` tests (also: a failing browser, no picture, a file that is no PNG, another size, never over a file).
- Criterion 2: `refused_before_any_browser_starts` (core) and `a_path_outside_the_task_and_a_network_address_are_refused` (end to end; the fake browser's log stays empty).
- Criterion 3: `render_html` is in `tools/list` in `a_page_of_the_task_becomes_a_png_in_its_folder` and in the list of `hub.rs`.
- With the real browser, by hand, once: the ignored test `render::tests::the_installed_browser_renders_a_page_at_the_size_asked_for` (`cargo test -p craftcrew-daemon --lib render::tests::the_installed_browser -- --ignored`) rendered a page with Google Chrome into a 1080 × 1350 PNG, which I looked at: full-size layout, and a 1.5 s timer had run. Before writing the code I tried the same command line in the scratchpad against a page that calls a listener on 127.0.0.1: with the flags the listener got no connection, without them it did. Chrome ran headless with a temporary profile; the user's Chrome and its profile were not touched.

## Not done

- No lane without an app gets the tool (see follow-ups).
- Windows and Linux were not run.
- A known quirk, written into the tool's description and the skill instead of fixed: a script that reads `window.innerHeight` at load sees a smaller value than the final viewport in Chrome's headless mode (1207 for a 1350 window in my try); CSS layout is at the full size.
