---
schema_version: 1
iteration: 1
intent: initial
summary: "UI audit: polished shell and chat, but results (images, video, audio) are not visible in the app, previews are PNG-only and never refresh, and three screens break at the minimum window size; 29 findings, 13 proposed tasks"
created_at: 2026-12-07T23:58:00Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "Live (non-demo) window against a real daemon was not run: loading, reconnect and streaming behaviour is judged from code"
  - "Frame times with long sessions (100+ messages) were not measured"
  - "The redesign source files named in the code (craftcrew-ui.figcraft, craftcrew-redesign.fig) are not in the repo, so screens were compared with the kit and with each other, not with the design"
---

# Audit: desktop app (UI/UX, egui)

Scope: `crates/ui-egui/src/*.rs` (22 k lines), `crates/ui-egui/tests/`, `apps/craftcrew-app/src/`, at `b565207`.
Method: read the code; ran `target/debug/craftcrew-app --demo --control 7991` with `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`
in the scratchpad and captured every screen at 1440×900, plus 1280×800 and the minimum 1024×640. Nothing in the repo was
changed except this report; the only process started was the demo app, and it was stopped.

Screenshots, all in `/private/tmp/claude-501/s/181451958278/scratchpad/ui/shots/` (labels are used below):
`[sessions]` sessions.png · `[session-poster]` session-poster.png · `[phase-card]` phase-card.png · `[new-session]` new-session.png ·
`[options]` templates.png · `[templates]` t3.png · `[files-menu]` files-menu.png · `[folded]` folded.png · `[tasks]` tasks.png ·
`[task-detail]` task-detail.png · `[task-running]` task-running.png · `[zoom]` zoom.png · `[recipes]` recipes.png ·
`[recipe-run]` recipe-run.png · `[transfer]` transfer.png · `[apps]` apps-top.png · `[updates]` updates.png · `[settings]` settings.png ·
`[audit]` audit.png · `[stop-all]` stop-all.png · `[w1280-sessions]` w1280-sessions.png · `[w1280-tasks]` w1280-tasks.png ·
`[small-sessions]` small-sessions.png · `[small-tasks]` small-tasks.png · `[small-transfer]` small-transfer.png ·
`[small-apps]` small-apps.png · `[small-recipes]` small-recipes.png · `[small-settings]` small-settings.png

## Summary

The window is in good shape as a control panel for agents: one consistent dark kit, a clear shell, a chat with phases,
approvals, quiz and proposal cards, and every daemon call made off the UI thread. It is not yet an image and video studio.
The main gap is that the user cannot see what was made: a finished message shows file names that open Finder, not the picture
(`[session-poster]`), there is no video or audio preview anywhere, and the only image viewer shows one PNG with no controls.
Previews decode PNG only and are cached by path forever, so a JPG or a clip never shows and a file the agent rewrites keeps
showing its old picture. Three layouts break at supported window sizes: the composer's mode switch covers Send at 1024 px,
the top bar's update button covers the search field, and the Tasks history is clipped already at 1280 px. Around that are
medium UX gaps: a failed list request leaves "Loading…" forever, notices are one sticky slot, the keyboard covers three
shortcuts, the start screen is five lines of text with templates two clicks deep, and nothing shows ffmpeg or other
dependencies. Test coverage of behaviour is good (53 `egui_kittest` tests), with no picture tests and none for small windows.

## What works well

- **Thin UI, kept.** `craftcrew-ui-egui` depends only on proto + ipc; every request runs on its own thread
  (`link.rs:106-123`) and comes back as a `LinkEvent`; only `UiState::apply` changes state, so tests build any state.
- **One kit.** `kit.rs` + `theme.rs` tokens are used on every screen but one (UI-18); the shell, cards, badges and
  popovers read as one system (`[sessions]`, `[apps]`, `[audit]`, `[task-detail]`).
- **Empty, loading and offline states exist** on every screen (`kit::empty_state`, the offline card `shell.rs:659-683`).
- **The chat's work cards**: phase strip and phase cards with Done / Not done / Files / Previews and Approve / Improve /
  Decline (`[phase-card]`), plan steps (`[session-poster]`), approvals pinned at the bottom, quiz and "Start working".
- **Safety is in sight**: the permission pill, the dangerous-mode question, "Stop all" with the list of what stops
  (`[stop-all]`), the Audit screen.
- **Material**: files dropped on the window or picked become the next prompt's material (`lib.rs:236-240`), with an overlay.
- **Drafts per session** (`state.rs:637-661`) and session settings that stay until changed.
- **The control channel** (`ui.state`, `ui.set`, `ui.click`, `ui.screenshot`) made this audit possible.

## Screens

Rating 1–5 (5 = ready). "Long" = what happens with a long list.

| Screen | Rating | Data | Empty / loading | Long | Notes |
|---|---|---|---|---|---|
| Sessions (chat, composer) | 3.5 | `sessions.list` once per connect, `sessions.get` on open and after each message, pushes | "No sessions yet", "Loading session…" | list and chat drawn in full every frame, no virtualization | best screen; results not visible (UI-01); composer breaks at 1024 (UI-05) |
| New session | 2.5 | defaults, `skills.list`, `templates.list` | — | — | text only, no starting points (UI-13) `[new-session]` |
| Tasks: history | 3 | `tasks.history` paged 25 + `tasks.stats`, re-asked ≤ 1/s on pushes | empty state, "Loading tasks…" | paged, good | clipped at 1280 and 1024 (UI-07) |
| Tasks: detail | 4 | `tasks.get` + `tasks.events` (all) + `approvals.list` | per section | first 8 files, then "+ N more" | clear timeline; files without previews `[task-detail]` |
| Recipes (list, editor, run graph) | 3.5 | `recipes.list`, `recipes.runs {limit: 10}`, pushes | empty state | runs capped at 10, no "more" | run view not on the kit (UI-18); path variables typed by hand (UI-27) |
| Transfer | 3.5 | `transfer.options {app}` once per app | "No app is installed", "No transfers yet" | — | clipped at 1024 (UI-08) |
| Apps | 4 | `apps.list` at connect, every 10 s when quiet, pushes; `doctor` | per filter | 16 cards in a scroll area | solid `[apps]` |
| Updates | 4 | `updates.list` on open and every 30 min | banner per state | 16 rows | menu badge counts installs (UI-15) |
| Settings | 3.5 | `config.all`, `agents.limits`, `skills.list`, `tts.*` | "Loading settings…" | long single page, two columns | no dependencies/health (UI-23) |
| Audit | 4 | `audit.list {limit: 500}` when opened | empty state | grouped by day, days shown in steps | UTC times (UI-17) |

Daemon not answering: every screen is replaced by one card ("CraftCrew does not work without the daemon" / "Connecting to
the daemon", `shell.rs:659-683`), the link retries every 3 s, and the sidebar's line turns red; what was typed stays in
state. A single failed request becomes a toast `method: error` (`state.rs:1069`).

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| UI-01 | high | gap | `sessions_screen.rs:1311-1347`, `:1448-1459`; `[session-poster]` | A message's result is shown as file chips (name tile only, at most 6: `.take(6)` at `:1328`, the rest silently dropped) that open Finder. Only agent screenshots and a phase's `previews` are pictures. "The poster is ready: poster.png" has no poster. | Show result images as thumbnails in the answer card, "+N" for the rest, click opens the viewer | M |
| UI-02 | high | gap | `thumbs.rs:96-124`, `task_detail.rs:161`, `Cargo.toml:65,73`; `sessions_screen.rs:2017-2019` | Thumbnails decode PNG only (`png` crate; `egui_extras` without features). JPG, WebP, TIFF, GIF never preview. `PhaseReport.previews` may hold clips (`proto/src/phases.rs:109`), which fail and show "…" forever, the same mark as loading. | Decode common image formats; a distinct "cannot preview" tile | M |
| UI-03 | high | gap | whole crate (no player; a grep for video, audio, mp4, wav finds only `kit.rs:880-881` tile colours); `[phase-card]` | No video or audio preview or playback. `assets/vo_01.wav` offers only Reveal and Transfer. | Poster frame + duration + play for video; play/stop for audio | L |
| UI-04 | high | bug | `thumbs.rs:39-71` | The cache is keyed by path and filled once (`contains_key` guard): a file rewritten by an Improve run keeps its old picture; a file read while still being written is `Failed` until the app restarts. No eviction (textures up to 1800 px wide stay), one thread per image (`:60`). | Key by path + mtime + size, retry failed, LRU cap, small worker pool | M |
| UI-05 | high | bug | `prompt_bar.rs:134-149`; `[small-sessions]` | At the minimum window size (1024×640, `apps/craftcrew-app/src/main.rs:143`) the mode switch wraps onto the Send button and covers its label. | Lay the controls out in a row that wraps below Send, never under it | S |
| UI-06 | medium | bug | `shell.rs:326-347`, `:353`; `[small-sessions]` | At 1024 px with a newer release, "Update to 0.2.0" covers the search field's right part and its ⌘K. | Shrink the search first; fold the update button to an icon | S |
| UI-07 | medium | bug | `history_view.rs:58-72`, `:174-186`; `[w1280-tasks]`, `[small-tasks]` | The history does not fit below about 1400 px: at 1280 the Tokens column, the "Plan limit" card and the footnote are cut; at 1024 Duration, Turns and Tokens are off screen. No horizontal scroll. | Wrap the cards, drop or merge columns by width | S |
| UI-08 | medium | bug | `transfer_screen.rs:253-259`; `[small-transfer]` | At 1024 px the "To" card runs out of the window (cards have a 260 px floor, the pipe a fixed width). | Stack the cards below a width | S |
| UI-09 | medium | ux | `tasks_screen.rs:993-1025`; `[zoom]` | The viewer is one picture: no name, close button, previous/next, zoom or pan, compare, or actions; a click anywhere closes it; capped at 1800 px wide. | A real viewer (see T3) | M |
| UI-10 | medium | gap | `task_detail.rs:140-155`; `sessions_screen.rs:1315-1316`, `:1534-1539`, `:2066-2099`; `[files-menu]` | Session files: listed one level deep, hidden under More › "Show files", rows without thumbnails, no sort or filter, no versions. Result chips match by file name among top-level files, so a file written into a subfolder never shows. | Recursive (bounded) listing off the UI thread, thumbnails, a visible Files button | M |
| UI-11 | medium | ux | `lib.rs:355-360`, `:377-382`, `:835-840` → `state.rs:1069`; `sessions_screen.rs:687-690`, `recipes_screen.rs:219`, `history_view.rs:158-161` | When `sessions.list`, `recipes.list` or `tasks.history` fails, the screen stays on "Loading…" for good: `dirty` was already cleared and the only sign is a toast. | Keep the error in the screen's state; show it with Retry | S |
| UI-12 | medium | ux | `shell.rs:687-709`; `state.rs:871`, `:1069`, `:1111` | Notices are one slot: a second replaces the first, all are sticky until dismissed, errors and successes share one icon, and errors read as `sessions.list: …`. | A queue with a tone, auto-dismiss for non-errors, plain wording | M |
| UI-13 | medium | ux | `sessions_screen.rs:789-850`; `prompt_bar.rs:385-401`; `[new-session]`, `[options]`, `[templates]` | The start of a session is five lines of explanation. Templates sit under Options › Template; nothing offers "edit a photo", "edit a video", "generate an image/video". | Intent cards and a Template button in the composer row | M |
| UI-14 | medium | ux | `shell.rs:175-185`, `:433`; `state.rs:1585-1603`; grep `consume_shortcut` | Three shortcuts only (⌘N, ⌘K, ⌘Enter). No screen switching; search results are mouse-only; ⌘N and opening a session do not focus the composer (the crate's only `request_focus` is the search, `shell.rs:373`). | Shortcuts, arrow/Enter in results, focus the composer | S |
| UI-15 | medium | bug | `updates_screen.rs:22-24`; `[updates]` | The sidebar shows "Updates 13" while the screen says "All 3 apps are up to date": the count includes apps that are simply not installed. | Count `UpdateAvailable` only | S |
| UI-16 | low | ux | `shell.rs:367`; `state.rs:1626-1646` | The search says "sessions, tasks and files" but matches session titles and the titles/ids of the ≤ 200 loaded tasks. No message text, no files. | Search what it says, or say what it searches | S–M |
| UI-17 | low | ux | `audit_screen.rs:76-96`, `:326`; `sessions_screen.rs:532-540`; `[audit]` | Three time styles: Audit in UTC grouped by UTC day ("Today · 7 Dec" at 00:44 local on 8 Dec), history `DD.MM. HH:MM`, sessions relative; session groups are 24 h windows, not calendar days. | Local time everywhere, UTC on hover | S |
| UI-18 | low | debt | `recipe_run.rs:254`, `:486`, `:547` (6 raw buttons, 21 `RichText::new`); `kit.rs:876-883`; `[recipe-run]` | The recipe run view was not moved to the kit; the file tile hard-codes colours against `theme.rs:13`. | Move to `kit::Button`, `kit::text`, tokens | S |
| UI-19 | low | ux | `shell.rs:559-560`, `prompt_bar.rs:471` vs `prompt_bar.rs:524,546`, `audit_screen.rs:153`; `[tasks]`, `[audit]` | Skip-permissions is amber in the top bar's pill and the Options row, red on Send and in the Audit and task badges. `theme.rs:3-4` keeps red for "what destroys" and amber for warnings. | Pick one and apply it | S |
| UI-20 | low | ux | `shell.rs:217`, `:384`; 26 strings with "Finder" | "⌘N"/"⌘K" and "Finder" are fixed text on Windows and Linux too; Send adapts (`prompt_bar.rs:46`). | One helper for shortcut and file-manager names | S |
| UI-21 | low | perf | `task_detail.rs:57-73`, `sessions_screen.rs:120-125`, `state.rs:980-983`; `prompt_bar.rs:840`; `sessions_screen.rs:561,642,864,924,925`; `history_view.rs:158` | Folder reads on the UI thread at every Screenshot / FileWritten / Done push and task state change; `is_file()` per material chip per frame; per frame the session list, the session's files and summary and the history page are cloned and `items(messages)` is rebuilt, and every message is laid out (no virtualization). Not measured. | Scan on a thread; cache per message | M |
| UI-22 | low | perf | `state.rs:869`, `:875`, `:1012-1016` | `streams` (per task id) and `tasks` grow for the life of the window. | Drop streams of finished tasks; cap `tasks` | S |
| UI-23 | medium | gap | `state.rs:958-969`; no `ffmpeg` in `crates/ apps/ xtask/ docs/` | The window drops `DoctorReport.narration` (afconvert, afplay), `shell_api_vars`, `daemon_api_vars` and `gemini_user_mcp_servers`; nothing shows whether ffmpeg or another tool is there. | A health section in Settings | S–M |
| UI-24 | low | gap | `tests/*.rs` (53 tests, 0 with "snapshot"); grep for search, fold, drop, 1024 | No picture tests; nothing covers the top-bar search, the folded sidebar, the drop overlay, small windows, result chips or the viewer beyond open/close. | Snapshot tests of the demo; layout tests at 1024 and 1280 | M |
| UI-25 | low | docs | `AGENTS.md` (sketch link); `theme.rs:1-2`, `shell.rs:1`; `state.rs:85,101`; `shell.rs:662` | `AGENTS.md` points to the first sketch (accent `#5d9df0`, apps first); the code follows a redesign from `craftcrew-ui.figcraft` / `craftcrew-redesign.fig`, which are not in the repo. Stale "in Serbian" comments; an unreachable "comes in later steps" fallback (every screen returns above it). | Commit or link the design; fix the comments | S |
| UI-26 | low | bug | `control.rs:8-16`; `lib.rs:66`, `:192-194`, `:897` | The control channel has no key or text input (the search and typing cannot be driven). During this audit requests repeatedly got no reply within the client's 15 s, or `{"error":"timeout"}` after 60 s, while the window was not in front, although `lib.rs:192` says requests are served while hidden and a screenshot should fail after 8 s. | `ui.key` / `ui.text`; expire from the server thread | S |
| UI-27 | low | ux | `recipes_screen.rs:491`; `lib.rs:236-240`; `[recipes]` | Recipe variables that are paths ("RAW photo (absolute path)") are typed by hand; a file dropped there becomes prompt material instead. | A Browse button and drop on the field | S |
| UI-28 | low | ux | `state.rs:935-941`, `shell.rs:515`; `[settings]` | The third agent is "Gemini" everywhere; the CLI and the plan call it Antigravity (`agy`). | One name, with the other in the hint | S |
| UI-29 | medium | gap | `sessions_screen.rs:1253-1265`; `state.rs:1308`; `[session-poster]` | Long work shows a spinner and elapsed time only. `Push::Progress` exists for installs alone; a render has no percent or step count, and nothing global says what runs. | A progress line per message; a running-work popover | M |

## Gaps toward the goal

What the window lacks for complete image editing, video editing and AI creation with Claude, Codex and Antigravity:

1. **Seeing results.** Inline result pictures in the chat (UI-01), a gallery of the session's outputs, thumbnails in the
   Files panel and the task's Files list (UI-10).
2. **A real viewer.** Large view with fit / 100 % / zoom / pan, previous and next, file name, size and dimensions, and
   actions: reveal, open in an app, use as material for the next message (UI-09).
3. **Before / after and versions.** Phase runs carry `(v1)`, `(v2)` in their titles (`phases_view.rs:747`) but there is no
   side-by-side or slider compare, and files have no version stacks.
4. **Formats.** JPG, WebP, TIFF, GIF, SVG and app documents have no preview (UI-02).
5. **Video.** No poster frame, duration, scrubbing or playback; no timeline or storyboard view of clips (UI-03).
6. **Audio.** No play button or waveform for narration, music or effects; only Settings can play a voice sample.
7. **Progress of long renders.** No percent, step or ETA, no queue view of renders (UI-29).
8. **Material.** Dropped files become name chips without a thumbnail (`prompt_bar.rs:825-861`); no paste of an image from
   the clipboard; no drop onto a session's files or a recipe variable (UI-27).
9. **Dependencies.** No state of ffmpeg / ffprobe, afconvert / afplay, or of the apps a template needs (UI-23).
10. **A place for AI generation.** No "Generate image" / "Generate video" entry, no controls a generation needs (aspect
    ratio, size, count, duration, reference images), no grid of variants to pick from; the templates offered are ad briefs
    (`[templates]`). Recipes' "Better of two" is the only pick-one flow.
11. **Fit to the window.** The layouts must hold at 1024–1280 px, the sizes a laptop gives (UI-05…08).

## Proposed tasks

Ordered by value. "Parallel" names what a task can run beside.

**T1. Thumbnails for every image format, and always the current file** (M)
- Why: UI-02, UI-04. Everything visual below depends on it.
- What: decode PNG, JPEG, WebP, GIF (first frame), TIFF and BMP (the `image` crate with only those features); key the cache
  by path + mtime + size; retry a failed read when the file changes; LRU cap (e.g. 256 MB of textures); a pool of 2–4
  decoding threads; a "cannot preview" tile distinct from loading. `list_shots` takes every image extension.
- Files: `Cargo.toml`, `crates/ui-egui/Cargo.toml`, `crates/ui-egui/src/thumbs.rs`, `task_detail.rs`, `sessions_screen.rs` (`shot`).
- Acceptance: unit tests decode each format; a test rewrites a file and gets the new picture; a failed read recovers; the
  cache stays under its cap; `cargo xtask ci` passes (layers: still only proto + ipc from the workspace).
- Depends on: nothing. Parallel: T4, T7, T8, T10, T13.

**T2. Result pictures in the chat and thumbnails in the file lists** (M)
- Why: UI-01, UI-10. The user must see what was made without leaving the app.
- What: in an answer card show the images the message wrote (from `FileWritten` and names in the final text) as thumbnails,
  "+N more" opening the Files panel; other files stay chips. List the session folder two levels deep on a thread; give
  the Files panel and the task's Files list thumbnails; a visible "Files · N" button in the session header.
- Files: `sessions_screen.rs`, `task_detail.rs`, `tasks_screen.rs`, `kit.rs`, `demo.rs`, `tests/sessions_screen.rs`.
- Acceptance: kittest: a message with `FileWritten poster.png` shows an image widget named `poster.png`; a file in a
  subfolder shows; ten results show six and "+4 more"; no `read_dir` on the UI thread.
- Depends on: T1. Parallel: T4, T7, T8.

**T3. Media viewer: navigate, zoom, compare, act** (L)
- Why: UI-09 and gaps 2–3.
- What: a `viewer.rs` module replacing `tasks_screen::zoom`: file name, dimensions and size, a close button, ←/→ through the
  pictures of the message or folder, fit / 100 % / wheel zoom / drag pan, Esc closes; "Compare" with a second picture
  side by side or under a slider (an earlier run of the same phase, or one picked); actions Reveal, Transfer to an app,
  "Use as material".
- Files: new `viewer.rs`, `tasks_screen.rs`, `sessions_screen.rs`, `phases_view.rs`, `state.rs` (`zoom` → viewer state), tests.
- Acceptance: kittest: arrow keys move, Esc closes, compare shows both names, "Use as material" adds the path to the prompt.
- Depends on: T1. Parallel: T2 once the viewer's state type is agreed.

**T4. Fit at 1024–1280 px** (M)
- Why: UI-05, UI-06, UI-07, UI-08: supported sizes are broken today.
- What: composer row that wraps under itself and never under Send; the top bar shrinks the search and folds the update
  button; the history's cards wrap and its table hides Turns / Tokens below a width (shown on hover); Transfer stacks its
  cards below about 1100 px.
- Files: `prompt_bar.rs`, `shell.rs`, `history_view.rs`, `transfer_screen.rs`, new `tests/layout.rs`.
- Acceptance: kittest at 1024×640 and 1280×800 for each screen: no two named controls' rects intersect, and every
  control's rect lies inside the window.
- Depends on: nothing. Parallel: all but T6 (same composer file).

**T5. Video and audio previews** (M in the window, plus daemon work)
- Why: UI-03, gaps 5–6.
- What: a video tile with poster frame, duration and a play mark; "Play" opens the system player; an audio row with play /
  stop and duration. Poster frames and durations come from the daemon (`media.info`, `media.poster`, made with ffprobe /
  ffmpeg), audio through the daemon as `tts.preview` does today.
- Files: `sessions_screen.rs`, `phases_view.rs`, `tasks_screen.rs`, `kit.rs`, `lib.rs` (actions), `shell.rs` (`Action`).
- Acceptance: with a fake daemon answering `media.info`, an `.mp4` shows its duration and poster; Play sends the path to
  the opener; a `.wav` row plays and stops.
- Depends on: T1; a daemon task for `media.*` and ffmpeg detection (media / daemon area). Parallel: T3.

**T6. A start screen with intents, and templates one click away** (M)
- Why: UI-13, gap 10.
- What: on "New session" replace the text card with intent cards (Edit a photo, Edit a video, Generate an image, Generate
  a video, Make an ad, Just talk): each sets apps, mode and template and focuses the composer; a "Template" chip in the
  composer row; a drop zone; the explanation moves to a "How sessions work" fold.
- Files: `sessions_screen.rs` (`new_session`), `prompt_bar.rs`, `template_picker.rs`, `demo.rs`, tests.
- Acceptance: kittest: a click on an intent sets the expected apps and template and the composer has focus; the template
  list opens with one click.
- Depends on: templates for those intents (templates area); starts with today's categories. Parallel: T1–T3.

**T7. Notices and errors that are not lost** (M)
- Why: UI-11, UI-12.
- What: `notice: Option<String>` becomes a queue of `{tone, text, at}`; ok and info leave after 5 s, errors stay with
  "Details"; plain wording per method; lists keep `Err` in their state and draw it with "Retry" instead of "Loading…".
- Files: `state.rs`, `shell.rs`, `lib.rs`, `sessions_screen.rs`, `recipes_screen.rs`, `history_view.rs`, `tests/link.rs`.
- Acceptance: two failures show two notices; a failed `sessions.list` shows the error and Retry asks again; tests that
  read `state.notice` are updated.
- Depends on: nothing. Parallel: T1–T6 (touches `state.rs` broadly: land early).

**T8. Keyboard and focus** (S)
- Why: UI-14, UI-20.
- What: ⌘1–8 for the screens, ⌘, for Settings, ↑/↓/Enter in the search results, ⌘N and opening a session focus the composer,
  ⌘. cancels the open session's running message (asks first); one helper prints shortcuts and the file manager's name per
  platform.
- Files: `shell.rs`, `state.rs`, `prompt_bar.rs`, `kit.rs`, tests.
- Acceptance: kittest sends each key and sees the screen, the focus and the chosen result; no "⌘" or "Finder" literal is
  left outside the helper.
- Depends on: nothing. Parallel: all.

**T9. Progress of long work** (M)
- Why: UI-29, gap 7.
- What: a progress line in a working message (current step, steps done, elapsed, percent when reported); the sidebar's
  Tasks count opens a popover of what runs, with a jump to its session. A percent needs an event from the daemon
  (`AgentEvent::Progress` or a field of `Push`).
- Files: `sessions_screen.rs`, `shell.rs`, `state.rs`; proto and daemon for the event.
- Acceptance: a pushed progress event moves the bar; without one the line shows steps and elapsed time.
- Depends on: a proto change (daemon area) for the percent. Parallel: T1–T8.

**T10. Health and dependencies in Settings** (S, plus daemon detection of ffmpeg)
- Why: UI-23, gap 9.
- What: a "Health" card: afconvert / afplay and Edge TTS (already in `doctor`), API variables found in the environment
  (names), Antigravity's own MCP servers, and ffmpeg / ffprobe once `doctor` reports them; each with what it is for and
  how to fix it.
- Files: `state.rs` (keep the doctor fields), `settings_screen.rs`, `demo.rs`, `tests/settings_screen.rs`.
- Acceptance: kittest: a doctor report with `afplay: false` shows a warning row; API variable names are listed.
- Depends on: nothing for today's fields. Parallel: all.

**T11. Versions and before / after in the file list** (M)
- Why: gap 3.
- What: group `name-v1.png`, `name-v2.png` (and `v1/`, `v2/` folders) into one row with a version count; open the viewer's
  compare on the last two; mark the newest.
- Files: `task_detail.rs`, `sessions_screen.rs`, `viewer.rs`.
- Acceptance: unit test of the grouping; kittest opens compare from a stack.
- Depends on: T2, T3, and the naming of versions (sessions area).

**T12. Consistency pass and picture tests** (M)
- Why: UI-15, UI-16, UI-17, UI-18, UI-19, UI-22, UI-24, UI-25, UI-27, UI-28.
- What: Updates badge counts updates only; local time in Audit; calendar-day groups; `recipe_run.rs` on the kit; one
  colour for skip-permissions; the search's hint says what it searches; Browse on path variables; "Antigravity" naming;
  prune `streams`; snapshot tests of each demo screen.
- Files: `updates_screen.rs`, `audit_screen.rs`, `sessions_screen.rs`, `recipe_run.rs`, `recipes_screen.rs`, `shell.rs`, `state.rs`, tests.
- Acceptance: each item has a test; snapshots exist for the eight screens and are checked in `cargo xtask ci`.
- Depends on: nothing; best after T4. Parallel: T1–T3.

**T13. Control channel: keys, text, and answers while hidden** (S)
- Why: UI-26: agents and tests cannot type or rely on screenshots.
- What: `ui.key {key, modifiers}`, `ui.text {text}`; expire pending screenshots from the server thread so a hidden window
  answers in 8 s.
- Files: `control.rs`, `lib.rs`, `apps/craftcrew-app/src/control_server.rs`, `AGENTS.md` (the methods).
- Acceptance: unit tests: text reaches a focused field; a screenshot of a window that draws no frame fails in 8 s.
- Depends on: nothing. Parallel: all.

## Not verified

- **The live window with a real daemon.** Only `--demo` was run. Reconnect, first load, streaming and the endless
  "Loading…" (UI-11) are read from the code, not seen.
- **UI-04 at run time.** The stale and never-retried thumbnail follows from `thumbs.rs:39-71`; the demo's pictures are in
  memory, so it was not reproduced on screen.
- **Frame times.** UI-21 lists per-frame work found in the code; no frame time was measured, and no session of 100+
  messages was built.
- **Windows and Linux.** Wording and layout were judged on macOS only (UI-20 from the strings).
- **Popovers not captured**: the model and effort picker, the app picker, the agents and permission pills' menus, the
  session settings popover, the skills and narrator panels, the quiz and proposal cards, the install and self-update
  dialogs, the recipe editor. They are covered by kittest behaviour tests (`tests/prompt_bar.rs`, `sessions_screen.rs`,
  `narrator_*.rs`, `updates_screen.rs`, `self_update.rs`, `recipes_screen.rs`), which were read, not run.
- **The tests themselves** were not run (a baseline `cargo xtask ci` was running in the same checkout); the counts are from
  the sources.
- **The design.** The sketch in `AGENTS.md` was opened only far enough to compare its palette; the redesign files the code
  names are not in the repo (UI-25).
- **Why some control requests stalled** (UI-26): seen repeatedly, cause assumed (no frames while the window is covered), not
  traced and not counted exactly. The pointer of the person at the machine may also have moved over the window during two captures.
