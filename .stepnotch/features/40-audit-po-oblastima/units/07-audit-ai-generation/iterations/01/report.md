---
schema_version: 1
iteration: 1
intent: initial
summary: Codex and Antigravity can make still images under the subscription and CraftCrew forbids it in every prompt; no CLI makes video; a hub tool plus a capability probe closes the gap without any API
created_at: 2026-12-07T23:55:00Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - No generation was run (it spends the subscription), so whether `codex exec` offers `image_gen`, the event it emits and the saved path are unconfirmed until the opt-in smoke of task 1
  - agy has never run a CraftCrew task; its `generate_image` in headless mode, its artifact folder and its permission rule are assumptions
  - The app was not launched; the UI proposals are from reading `crates/ui-egui`, not from a screenshot
---

# Audit: creating images and video with AI (Claude, Codex, Antigravity)

Evidence labels used below: **[local]** seen on this machine (command output or file, quoted),
**[docs]** read in vendor documentation (URL given), **[assumed]** not confirmed. Captured outputs
are in `/private/tmp/claude-501/s/181451958278/scratchpad/ai-generation/`.

## Summary

CraftCrew today makes no picture or video from a prompt and says so in three places an agent
reads: the template note, the agent instructions and four skills; 84 of the 218 built-in templates
(`generator: true`) therefore end with prompts handed to the user. That statement is no longer
true for still images. Codex CLI 0.171.0 on this machine has a built-in `image_gen` tool, on by
default (`codex features list`: `image_generation  stable  true`), that needs no API key and bills
the ChatGPT plan; Antigravity's `agy` 1.4.4 has a `generate_image` tool with up to three reference
images. Claude Code has neither. No CLI of the three generates video under a subscription: Codex's
documentation covers still images only, `agy` has no video tool, and every Veo or Sora route found
needs an API key or another paid account. ArtCraft.app (what the user generates with today) is a
GUI with its own account, credits and optional API keys, and has no CLI, MCP or control channel;
AniCraft is an official headless animation engine (CLI and MCP), not an AI generator; Craft
Anything is an investigation tool, not a media tool. The proposed architecture is one hub tool,
`generate_image`, that the daemon serves by running the generator CLI that is installed and signed
in, with files in `assets/generated/`, a capability probe behind Settings and `doctor`, a plain
refusal when nothing can generate, and the existing prompt hand-off kept as the only route for
video clips. One risk exists already: a Codex agent can generate today with no trace in CraftCrew.

## What works well

- **The key cannot leak into a run.** `crates/agents/src/env.rs:19-34` removes `OPENAI_API_KEY`,
  `CODEX_API_KEY`, `GEMINI_API_KEY` and the Google Cloud variables, and Codex is started with
  `forced_login_method="chatgpt"` (`crates/agents/src/codex.rs:4`). Codex's own skill names an
  API fallback that "Requires `OPENAI_API_KEY`" **[local]**; with this cleaning it cannot work.
- **The hand-off is honest and tested.** `crates/core/src/templates.rs:428-446` fails the build
  when a brief hands prompts over without `generator: true`, and `:561` when it has no `handoff.md`.
- **The craft is already written.** `skills/video-prompts` (per-model prompt shapes, takes judged
  frame by frame), `ai-commercial`, `product-scenes` (real packshot composited, label never
  generated) and `storyboard` hold the rules a generating agent needs; only who presses the button
  changes.
- **A daemon-side tool pattern exists.** `narrate` and `fetch_file` (`crates/core/src/hub.rs:238-259`,
  `HubBackend::narrate` / `fetch_file`) already do long work in the daemon, write into `assets/`,
  log a source file (`SOURCES.md`) and an audit row, and are refused in `read` mode.
- **Recipes can name an agent per step** (`crates/recipes/src/model.rs:148-151`), so "generate
  with Codex, finish with Claude" needs no new step kind.

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| GEN-01 | high | gap | `crates/core/src/templates.rs:341-346`; `crates/core/src/prompts/agent.md:3-5`; `skills/video-prompts/SKILL.md:8`, `skills/ai-commercial/SKILL.md:9-11`, `skills/product-scenes/SKILL.md:8-9` | Every agent is told "CraftCrew makes no picture or video from a prompt", while `codex features list` prints `image_generation  stable  true` and `~/.codex/skills/.system/imagegen/SKILL.md` says "built-in `image_gen` tool … Does not require `OPENAI_API_KEY`". 84 of 218 templates stop at a hand-off that Codex or agy could finish for stills | Make the note depend on what can generate here; route stills to `generate_image` (tasks 3, 5) | M |
| GEN-02 | high | gap | `crates/core/src/hub.rs:211-262` (tool list); `crates/daemon/src/crew.rs:364`, `:450`, `:482` | No tool or step asks for a generated picture. A crew's steps all run on the message's agent (`agent: plan_task.agent…`), so a Claude session cannot hand a picture to Codex | Hub tool `generate_image`, served by the daemon with the generator CLI (task 3) | L |
| GEN-03 | medium | bug | `crates/agents/src/codex.rs:160-183`; `:20-27` | Codex's image tool is on by default and CraftCrew neither enables nor disables it. A Codex agent that uses it leaves the file in `$CODEX_HOME/generated_images` (per Codex's skill), outside the session; the parser drops every item that is not `agent_message` or `mcp_tool_call` (`_ => Vec::new()`, `:182`), so there is no event, journal line or audit row, while the turn uses limits "3–5x faster" **[docs]** | Pass `--disable image_generation` on every agent run, and enable it only in the generator sub-run the daemon controls (task 3) | S |
| GEN-04 | medium | gap | `crates/agents/src/models.rs:53`; `crates/daemon/src/doctor.rs:12` | Nothing knows which agent can make a picture: `agents.models` reads models and efforts only, `doctor` reports sign-in only | `agents.capabilities` from `codex features list` and the presence and sign-in of `agy` (task 2) | M |
| GEN-05 | medium | gap | `crates/agents/src/gemini.rs:10-12`, `:141`; `crates/agents/src/permissions.rs:11-12` | "No task has run through the real CLI yet". The only allow rule is `mcp(craftcrew/*)`; a headless `agy` "denies a tool that would ask", so `generate_image` may be soft-denied **[assumed]** | Verify in the smoke (task 1), then add the rule the CLI needs (task 7) | M |
| GEN-06 | medium | gap | `skills/video-prompts/SKILL.md:8-12`; `crates/core/src/templates.rs:561` (`handoff.md`) | Video clips have no subscription route in any CLI, and the hand-off is only text in the answer: no state "waiting for N takes", no folder the UI watches, no way to resume when the takes arrive | A takes inbox and a waiting state (task 8) | M |
| GEN-07 | medium | gap | `crates/agents/src/permissions.rs:111` (`--disallowedTools Bash`); `skills/README.md:15` ("No scripts and no other programs") | Visuals from code (HTML/CSS to PNG, frame sequences) cannot be rendered: Claude has no shell in the standard mode and skills may name no program. Only SVG works today (written to the session folder, opened and exported by VectorCraft) | Hub tool `render_html` run by the daemon with the installed Chromium browser (task 6) | M |
| GEN-08 | medium | ux | `crates/core/src/hub.rs:211-262`: no tool, so no limit exists | One image turn costs 3–5 normal turns **[docs]**; agy image quota is reported tight in forum threads **[search result titles, threads not opened]**. A template of 18 scenes × 3 takes can end the user's week | Per-message cap with a confirmation above it; limit errors passed on in plain words (tasks 3, 4) | S |
| GEN-09 | low | security | `~/.codex/skills/.system/imagegen/SKILL.md` ("Fallback CLI mode … Requires `OPENAI_API_KEY`"); `crates/core/src/prompts/agent.md` has no line on keys | The env is clean, but nothing tells the agent never to ask the user for a key or to use the API fallback; in the dangerous mode it could read one from a file | One instruction line and a test (task 5) | S |
| GEN-10 | low | gap | `crates/agents/src/codex.rs:24-27` ("neither is done here") | Codex runs load the user's `~/.codex/config.toml`: on this machine 12 plugins and 2 MCP servers. A user plugin that generates through a paid service would be available to a CraftCrew task | Start the generator sub-run with `--ignore-user-config` ("auth still uses `CODEX_HOME`", `codex exec --help`) | S |
| GEN-11 | low | ux | `crates/ui-egui/src/template_picker.rs:321-322`; `apps/craftcrew/src/session_cmd.rs:184`, `:215` | The picker and the CLI always say "Needs your AI image or video tool", whatever is installed | Text from the capability probe: stills here, clips in your tool (task 5) | S |
| GEN-12 | low | gap | `grep -ri anicraft crates apps docs skills templates xtask`: no match | AniCraft 0.2.1 is installed with `anicraft-cli` (`render`, `render-seq`, `gif`, `serve`, `mcp`) and is unknown to CraftCrew; it is the official way to an animation without a shell | Add it as a headless app (task 9; belongs with the apps area) | M |
| GEN-13 | low | docs | `docs/ARCHITECTURE.md:682-685`; `docs/GUIDE.md:544`, `:683`; `templates/README.md` | "an AI image, video or music tool, which CraftCrew is not" becomes false for images | Update with task 5 | S |
| GEN-14 | low | gap | `crates/agents/src/permissions.rs:86-91` | In `read` mode Codex's sandbox is read-only: a generated file could not reach the session. Not handled because generation does not exist | `generate_image` refused in `read`, as `fetch_file` is | S |

## Capability matrix

| Agent or app | Image | Video | How | Status |
|---|---|---|---|---|
| **Codex CLI** 0.171.0 (ChatGPT login) | **Yes**: new image, edit, several references, transparent background | **No**. A looping GIF of 2–16 frames exists behind `image_generation_animation` (`under development  false`) | Built-in tool `image_gen` (model `gpt-image-2`), invoked by describing the image or with `$imagegen`; references with `-i`; file saved under `$CODEX_HOME/generated_images/…`, then copied by the agent | Tool, default-on flag, no-key and save path: **[local]** (`codex features list`; bundled skill; binary strings `ImageGenerationItem … saved_path`, `referenced_image_paths`). Model and limits: **[docs]** <https://learn.chatgpt.com/docs/image-generation.md> ("uses `gpt-image-2` and counts toward your general Codex usage limits"; "3–5x faster"). That it works in `codex exec`: **[assumed]** (the page names "an interactive session") |
| **agy** 1.4.4 (Google AI Pro/Ultra) | **Yes**: generate or edit, at most 3 input images | **No** generation tool. Only MP4 recordings of browser sessions | Tool `generate_image` (`ImageName`, `ImagePaths` "maxItems=3 … Images to edit, combine, or use as references"); model string `gemini-3.1-flash-image`; saved "as an artifact" in the agent's artifact directory | Tool, arguments, quota errors ("Your image generation quota has been exceeded"): **[local]** (strings of `~/.local/bin/agy`; `~/.gemini/antigravity-cli/builtin/skills/plugin/SKILL.md:262` "generate a logo with the `generate_image` tool"). Not in the public docs (<https://antigravity.google/docs/features/?tab=cli> does not mention it). Headless use, artifact path, quota size: **[assumed]** |
| **Claude Code** 2.1.339 | **No** generation. Visuals from code only | **No** generation. Motion from code only | SVG written to a file (works today through VectorCraft); HTML/CSS, canvas, three.js, Lottie, Remotion, HyperFrames, manim need a renderer and, in CraftCrew's standard mode, a shell Claude does not have | No generating tool in the tools reference: **[docs]** <https://code.claude.com/docs/en/tools-reference>. Renderers on this machine **[local]**: node 24.21.0, Google Chrome, Brave, ffmpeg 9.1, ImageMagick, deno present; manim, Pillow, Playwright, `uv` absent; the user's Remotion project (`~/Desktop/mms/ai-creative-studio`, remotion 4.0.484) has no `node_modules` |
| **ArtCraft.app** 0.41.1 (`ai.artcraft.app`) | Yes, in its window | Yes, in its window | One Tauri binary; `generate_image_command`, `generate_video_command`, `generate_audio_command`, `generate_mesh_command` are webview commands. Account: Storyteller (`artcraft_basic`, `artcraft_pro`, `artcraft_max`, `credits_pack`), plus sign-ins for Sora, Midjourney, Grok, World Labs and `provider_set_api_key_command` | **[local]** strings of the binary; no CLI flags, MCP or control channel found. Not run. Cannot be driven by CraftCrew; it stays the user's own tool |
| **AniCraft.app** 0.2.1 | No AI. Renders frames it is told to draw | No AI. PNG sequences and GIF from an `.anicraft` document | `anicraft-cli render`, `render-seq`, `gif`, `run <script.json>`, `serve`, `mcp` | **[local]** `anicraft-cli --help` |
| **Craft Anything.app** 0.6.1 | No | No | "Study a website, app or game and have a coding agent rebuild it"; tools for investigation reports | **[local]** `craft-anything-cli --help`. Not a media tool |
| **CraftCrew apps** (VectorCraft, EffectCraft, FilmCraft…) | Drawn by commands, not generated | Composed by commands, not generated | Existing hub tools | Covered by the editing audits |

How the user generates today (their skills `artcraft-slika-reklama` and `artcraft-video-reklama`
in `~/.claude/skills/synced/…`): Claude writes the concept and the prompts, the user generates in
ArtCraft by hand and exports into a folder, Claude makes a contact sheet, picks and finishes with
ImageMagick, Pillow and ffmpeg. CraftCrew's four skills mirror that flow with the apps in place of
the shell.

## Proposed architecture

One rule: **pixels are generated only by an agent CLI's own built-in tool under its subscription
login, in a run CraftCrew starts and records.** CraftCrew calls no image or video service itself.

1. **Asking.** Any agent of a session (Claude included) calls the hub tool
   `generate_image {prompt, name?, references?: [path] (≤3), aspect?, transparent?, count? (1–4),
   generator?: "auto"|"codex"|"gemini"}`. `auto` takes the first generator that is installed, signed
   in and not at its limit, in the order of `[generation] prefer` in `config.toml` (default
   `codex, gemini`). **[assumed until task 1]**
2. **Doing.** The daemon runs a short generator sub-run, the way `narrate` runs the narrator:
   - Codex: `codex -c forced_login_method="chatgpt" exec --json --skip-git-repo-check --ephemeral
     --ignore-user-config --enable image_generation --sandbox workspace-write -C
     <session>/work/generate/<id> [-i <reference>…] --output-schema <schema> -`, with a fixed prompt
     ("Use $imagegen … copy each result into this folder as `<name>-<n>.png` … answer with the
     file names; never the CLI or API fallback"). Every flag is in `codex exec --help` **[local]**;
     that the tool is offered there is **[assumed]**.
   - Gemini: `agy --input-format stream-json --output-format stream-json --add-dir <folder>` with
     the same contract and the allow rule its `generate_image` needs. **[assumed]**
   - The sub-run has the cleaned environment, no CraftCrew hub and no app; it can only make files
     in its own folder.
3. **Files.** The daemon checks each file's first bytes (PNG, JPEG, WebP, GIF), moves it to
   `<session>/assets/generated/<name>.png` (never over a file: `-2`, …) and appends to
   `assets/generated/GENERATED.md`: time, generator, model as reported, the prompt, the
   references. An audit row `generate_image`. The tool returns the paths; the calling agent opens
   them in PhotoCraft and composites the real packshot as `product-scenes` already asks.
4. **Seen in the UI.** A `Generated` event (path, generator, prompt) becomes a card in the chat with
   the thumbnail, a "Codex" or "Gemini" badge and "Show prompt"; the files are in the session's
   file list under `assets/generated/`. Settings › Subscriptions shows per agent "Images: yes /
   no / unknown" with the reason. The composer's Options get **Images**: Auto, Codex, Antigravity,
   Hand over prompts.
5. **When it is not possible here.** The tool answers with an error that names the reason and the
   way out, never a silent fallback: "No image generator on this computer: Codex is not signed in
   (Settings › Subscriptions) and Antigravity is not installed. Write the prompts to prompts.md
   for the user instead."; "Codex's usage limit is reached, it resets at 14:00"; "Not in read
   mode". The template note then keeps today's hand-off text.
6. **Budget.** `[generation] max_per_message` (default 8). Above it the hub asks for an approval
   ("12 more images with Codex; each uses the plan's limits about 3–5 times faster than a normal
   turn"), which is hard rule 4.
7. **Everywhere else** `image_generation` is off: every ordinary Codex run gets
   `--disable image_generation`, so generation happens only where it is recorded (GEN-03).
8. **Video.** No tool. `generate_video` is not offered; the skills keep `prompts.md` and
   `handoff.md`, and task 8 gives the hand-off a visible waiting state. Motion that needs no
   generated pixels (type, shapes, product stills with camera moves) stays in EffectCraft and
   FilmCraft, and in AniCraft once it is an app.
9. **Visuals from code.** `render_html {path, width, height, scale?, out}` in the hub: the daemon
   runs the Chromium browser it finds (`--headless --screenshot --window-size`) on an HTML file in
   the session folder. Works for all three agents with no shell and nothing to install where a
   Chromium browser exists **[local: Chrome and Brave are installed; the flags are assumed]**.

## What breaks "subscriptions only" and is ruled out

- **Codex's API fallback**: `scripts/image_gen.py` of its imagegen skill "Requires
  `OPENAI_API_KEY`" **[local]**; OpenAI's page: "For larger batches, set `OPENAI_API_KEY` … so API
  pricing applies" **[docs]**. Never; the generator prompt forbids it and the env has no key.
- **Gemini API, Vertex AI, Veo, Imagen, Lyria** by key or Cloud project, including the retired
  `gemini` CLI and community MCP servers that wrap them. This is the only way to Veo found, so
  Antigravity video is out.
- **Antigravity AI credits**: with "AI Credit Overages: Always", usage beyond the plan is billed
  "at standard Gemini Enterprise consumption pricing" (<https://antigravity.google/docs/plans>).
  CraftCrew cannot read that setting; the Gemini generator's first use should say so once.
- **ArtCraft.app driven by CraftCrew**: its Storyteller credits, credit packs and provider API
  keys are a separate paid account. The user may keep using it by hand; CraftCrew does not log in
  to it, click in it or store its key.
- **Hosted generation connectors** (fal, Replicate, Higgsfield, Runway, Sora or Midjourney web
  sessions) as MCP servers or plugins: each is another account with credits.
- **A crate or `curl` call to any image or video API** from the daemon, as `craftcrew-tts` does for
  ElevenLabs. The narration exception must not be copied for generation.

## Gaps toward the goal

- **AI images through Codex and Antigravity**: possible, not built. Missing: the tool, the
  probe, the files' home, the UI card, the budget, and a first real run of each CLI.
- **AI images through Claude**: only by delegation to one of the other two, or from code. A user
  with Claude alone gets vector and HTML visuals and the hand-off, and must be told so plainly.
- **AI video**: not possible under the three subscriptions today. The honest product is the best
  hand-off: prompts per model, a takes inbox, judging and the edit in FilmCraft.
- **Editing with AI** (remove an object, extend a background, relight): both image tools edit a
  given image, so `generate_image` with `references` covers it; masks do not exist in either
  built-in tool **[local: Codex's skill lists masks as fallback-only]**.
- **Consistency across a set** (same person, same product): three references at most in agy, a
  handful in Codex; the real-packshot compositing of `product-scenes` stays necessary.

## Proposed tasks

1. **Smoke: one real image per generator (S).** *Why:* four facts the design rests on are
   unconfirmed. *What:* `cargo xtask smoke --generate codex|gemini`, opt-in and never in `ci`: one
   prompt, one image; record the exact command, the `--json` events, where the file landed,
   whether a permission was asked, the time taken. *Files:* `xtask/src/`, `docs/SMOKE.md`.
   *Accepted when:* `docs/SMOKE.md` has the transcript for each installed generator and states
   yes or no for: tool offered in headless mode, event type, saved path, rule needed.
   *Depends on:* nothing. *Parallel with:* 2, 6, 8.
2. **Capability probe (M).** *Why:* GEN-04; everything else asks it. *What:*
   `craftcrew_agents::capabilities`: Codex from `codex features list` (the line
   `image_generation <stage> <true|false>`), Gemini from installed and signed in, Claude none;
   render tools found (Chromium browser, node, ffmpeg). Proto `AgentCapabilities {agent, image:
   yes|no|unknown, video: no, how, reason, checked}`; IPC `agents.capabilities`; cached like
   `agents.models`; `craftcrew agents capabilities [--json]`; a line per agent in `doctor` and in
   Settings › Subscriptions. *Files:* `crates/agents/src/` (new `capabilities.rs`, `lib.rs`),
   `crates/proto/src/ipc.rs`, `crates/daemon/src/agent_models.rs`, `methods.rs`, `doctor.rs`,
   `apps/craftcrew/src/`, `crates/ui-egui/src/` (settings), `crates/testkit` (fake `codex features
   list`). *Accepted when:* fake-agent tests cover on, off, missing CLI and unparsable output;
   nothing is spent; the UI test shows the three rows. *Depends on:* nothing. *Parallel with:* 1, 6, 8.
3. **Hub tool `generate_image` with the Codex generator (L).** *Why:* GEN-01, GEN-02, GEN-03,
   GEN-08, GEN-10, GEN-14. *What:* the tool, the sub-run, the checks, `assets/generated/`,
   `GENERATED.md`, the audit row, the `Generated` event, the cap with its approval, refusal in
   `read`, limit errors through `detect_limit`; `--disable image_generation` on ordinary Codex
   runs. *Files:* `crates/core/src/hub.rs`, `layout.rs`, `config.rs`; new
   `crates/daemon/src/generate.rs`, `crates/daemon/src/hub.rs`; `crates/agents/src/codex.rs`,
   `spawn.rs`; `crates/proto/src/lib.rs`; `crates/testkit` (fake codex that writes a PNG into a
   temporary `CODEX_HOME` or the run folder); `docs/ARCHITECTURE.md`. *Accepted when:* with
   fake-agent a Claude task's `generate_image` yields a PNG in `assets/generated/`, a log entry, an
   audit row and an event; no generator, limit reached, `read` mode and a non-image file each give
   their own error; the ninth image of a message asks for approval; `cargo xtask ci` passes.
   *Depends on:* 1 (facts), 2 (who can). *Parallel with:* 6, 8.
4. **UI: generated cards, the Images option, capability rows (M).** *Why:* the user must see what
   was generated, by whom and at what cost. *What:* chat card with thumbnail, badge and prompt;
   Options › Images; the approval text; `egui_kittest` tests and a `ui.screenshot` check.
   *Files:* `crates/ui-egui/src/` (chat, composer options, `demo.rs`), `crates/proto`.
   *Accepted when:* tests cover the card, the option and the "no generator" state.
   *Depends on:* 2, 3. *Parallel with:* 5, 7.
5. **Skills, templates and instructions say what is true here (M).** *Why:* GEN-01, GEN-09,
   GEN-11, GEN-13. *What:* `templates::note` takes the capability: stills with `generate_image`,
   clips handed over; a new built-in skill `image-generation` (when to generate, references, takes,
   never text or a logo in the picture, never a key); `video-prompts`, `ai-commercial`,
   `product-scenes`, `storyboard`, `graphic-design`, `ad-creative`, `ugc-video` point to it; the
   picker's note and `templates list` follow the probe; `agent.md` gets the no-key line;
   `skills.rs` knows the tool name. *Files:* `crates/core/src/templates.rs`, `skills.rs`,
   `prompts/agent.md`, `skills/*`, `templates/README.md`, `crates/ui-egui/src/template_picker.rs`,
   `apps/craftcrew/src/session_cmd.rs`, `docs/GUIDE.md`. *Accepted when:* the skill test passes
   with the new tool; the note test covers both states; no skill says CraftCrew cannot make a
   still where it can. *Depends on:* 3. *Parallel with:* 4, 7.
6. **Hub tool `render_html` for visuals from code (M).** *Why:* GEN-07; it is all a Claude-only
   user gets. *What:* find a Chromium browser, render a session file to PNG at a given size,
   refuse paths outside the session and any network address, time limit, plain error when no
   browser is found. *Files:* `crates/core/src/hub.rs`, new `crates/daemon/src/render.rs`,
   `crates/testkit` (fake browser), a skill section. *Accepted when:* tests with the fake browser
   cover success, no browser, a path outside and a timeout. *Depends on:* nothing. *Parallel
   with:* 1, 2, 3, 8.
7. **Gemini generator (M).** *Why:* the second subscription that can make stills. *What:* the
   `agy` sub-run, its permission rule, its artifact folder, its quota error, a one-time note on AI
   credit overages. *Files:* `crates/agents/src/gemini.rs`, `crates/daemon/src/generate.rs`,
   `crates/testkit`. *Accepted when:* fake-agent tests as in 3; the smoke of 1 passes on the real
   CLI. *Depends on:* 1, 3. *Parallel with:* 4, 5.
8. **Video hand-off with a waiting state (M).** *Why:* GEN-06; video stays outside, so the
   outside part must be easy. *What:* `assets/takes/` as the inbox named in every `handoff.md`; a
   session state "waiting for your clips (0 of 6)" with Copy prompt and Reveal folder; a new file
   there offers "Continue with these takes". *Files:* `crates/core/src/layout.rs`, `templates.rs`,
   `crates/daemon/src/sessions.rs`, `crates/ui-egui/src/`, `skills/video-prompts`,
   `skills/ai-commercial`. *Accepted when:* tests cover the count, the continue action and a
   session without a hand-off. *Depends on:* nothing. *Parallel with:* 1, 2, 3, 6.
9. **AniCraft as a headless app (M).** *Why:* GEN-12: animation from commands with no shell, by
   the official tool. *What:* add it to `CraftApp` as headless-only, like PdfCraft. *Files:*
   `crates/proto`, `crates/craft`, `docs/APPS.md`. *Accepted when:* `craftcrew app anicraft
   commands` lists them and a fake-craft test renders a sequence. *Depends on:* the apps area's
   decision. *Parallel with:* all.

## Not verified

- **Whether `codex exec` offers `image_gen`** with the ChatGPT login. OpenAI's page names "an
  interactive session"; no page for non-interactive mode was found (the URL tried returned 404).
- **The event `codex exec --json` emits for a generation.** The binary has `ImageGenerationItem`
  with `saved_path`, but the exec item names found together are `reasoning`, `command_execution`,
  `file_change`, `mcp_tool_call`, `todo_list`.
- **The folder layout under `$CODEX_HOME/generated_images`**: it does not exist on this machine
  (nothing was ever generated), and the path comes from Codex's own skill text.
- **Per-plan image allowances for Codex** (Plus, Pro): only a third-party table was found.
- **agy in headless mode**: whether `generate_image` runs without a permission rule, where its
  artifact directory is, the size of the image quota. The forum thread saying a third-party tool
  may run `agy` headless has one reply and no visible staff badge
  (<https://discuss.ai.google.dev/t/is-it-allowed-for-an-open-source-tool-to-call-the-official-agy-cli-in-headless-mode/183429>).
  The forum reports of image-quota 429s are search-result titles only; the threads were not opened.
- **Provenance of the OpenAI page**: `developers.openai.com/codex/cli/features` answered with a
  308 redirect to `learn.chatgpt.com`; the quotes are from that host.
- **ArtCraft.app has no CLI or control channel**: concluded from the bundle (one executable, no
  resources) and its strings; the app was not started.
- **The headless Chrome flags** for `render_html`, and the Remotion and HyperFrames requirements
  and licences: not checked.
- **Side effect to know about**: `~/.local/bin/agy` and `~/.gemini/antigravity-cli/builtin` carry
  today's 00:42 timestamp, the minute `agy --version`, `--help` and `models` were run for this
  audit. `agy` seems to update itself when started; `docs/ARCHITECTURE.md` still names 1.4.3 and
  the CLI now reports 1.4.4. Nothing was installed on purpose.
- **Quality, speed and refusals of either generator**: nothing was generated.
