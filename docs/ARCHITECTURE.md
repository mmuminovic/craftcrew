# CraftCrew — architecture

CraftCrew is a local program, written in **Rust**, from which the user drives the **official
ArtCraft apps** (VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft, FigCraft,
SoundCraft, DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft, MaterialCraft, AniCraft)
installed from DMGs. The user writes a prompt, and **Claude Code** and **Codex**, through the
user's monthly subscription, work directly in the apps: they run commands, click, take
screenshots, transfer files from one app to another and run recipes (combinations across
several apps). CraftCrew watches for new official releases and installs them.

Interfaces: the native egui app `craftcrew-app`, the CLI `craftcrew` and the background process `craftcrew daemon`.
CraftCrew is "the seventh Craft app": the same stack and conventions as the ArtCraft repos
(edition 2024, egui/eframe 0.36, `craft-ui`, `cargo xtask ci`).

## Hard rules (never broken in any task)

1. **The ArtCraft apps' code is never changed.** CraftCrew works only with the official releases
   (`github.com/<owner>/<app>`: `storytold` for the official apps, the community app's own account —
   `tangency-labs` for SolidCraft — otherwise) and through the doors they already have: the control channel
   and MCP (`<app>-cli mcp`). The repos in `~/Desktop/experiments/*craft` serve **only as
   documentation** while CraftCrew is being built (they are read, never changed); the finished
   CraftCrew does not use them.
2. **Only monthly subscriptions, never the API.** Agents run only as local CLI processes
   `claude` (`claude.ai` login — Pro/Max), `codex` ("ChatGPT" login — Plus/Pro) and `agy`
   (Google's Antigravity CLI, signed in with a Google account on Google AI Pro/Ultra; the
   older `gemini` CLI works only with an API key since 18 June 2026 and is not used). Crates
   for the Anthropic/OpenAI/Gemini APIs and any HTTP call to their APIs are forbidden. The same
   holds for services that make pictures, video or speech: generating goes through the apps and
   the agents' own subscriptions, never a service's API (the narrator's ElevenLabs, with the
   user's own key, and Edge TTS are the one exception). `cargo xtask no-api` checks it: no API
   client and no HTTP client crate in the dependency graph, and none of the hosts in
   `xtask/src/no_api.rs` in any code file, tests included. Every agent
   process gets an environment **without** `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`,
   `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`,
   `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `CODEX_API_KEY`, `GEMINI_API_KEY`, `GOOGLE_API_KEY`,
   `GOOGLE_APPLICATION_CREDENTIALS`, `GOOGLE_GENAI_USE_VERTEXAI`, `GOOGLE_CLOUD_PROJECT`,
   `GOOGLE_CLOUD_LOCATION` (and every `GEMINI_*KEY|TOKEN|BASE_URL`, `GOOGLE_GEMINI_BASE_URL`,
   `AGY_ADC_AUTH`, `GOOGLE_CLOUD_QUOTA_PROJECT`, and the other ways to another endpoint or
   credential: `CLAUDE_CODE_API_BASE_URL`, `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`,
   `ANTHROPIC_UNIX_SOCKET`, `ANTHROPIC_CUSTOM_HEADERS`, `ANTHROPIC_IDENTITY_TOKEN_FILE`,
   `OPENAI_IDENTITY_TOKEN_FILE`, `CODEX_REFRESH_TOKEN_URL_OVERRIDE`, `ANTIGRAVITY_PROJECT_ID`; names
   are compared without regard to case; `craftcrew_agents::env`). Before a run it checks:
   `claude auth status --json` → `loggedIn: true` and `authMethod: "claude.ai"`;
   `codex login status` → "Logged in using ChatGPT"; `agy usage --json` → exit 0 and
   `status: "SUCCESS"` (signed out it says "Please sign in to view account usage" and exits with
   1; it sends no prompt and opens no sign-in). `agy` keeps its tokens in the system keyring,
   which CraftCrew never reads, and its folder `~/.gemini/antigravity-cli/` proves nothing (a
   signed-out `agy` makes it too): the folder must exist for `agy` to be asked at all, its
   `settings.json` must not choose a Gemini API key (`modelProvider: "gemini"`, `auth.type`
   `gemini-api-key` / `agent-platform`), and an `agy` whose `--help` names no `usage` (before
   1.5) is not asked and does not run. A run that starts signed out all the same waits a minute
   for a sign-in and ends with "authentication failed or timed out" on stdout and
   "Authentication required" on stderr: both become "Gemini … is not signed in", and the passed
   check is forgotten so the next task is checked, not started (`craftcrew_agents::auth`).
3. **The user chooses permissions, including "Dangerously skip permissions".** The mode is
   chosen per task, per app and globally. Dangerous mode is fully supported and not locked —
   it is only clearly marked (red badge) and written to the audit log.
4. **Nothing happens behind the user's back.** Installing/updating an app, restarting an app
   that is already open (possible unsaved changes) and deleting files ask for confirmation.
   The one exception is the mode in which the user chose to be asked nothing (rule 3): a task
   in Dangerous mode restarts an app that is open without the control channel itself, and
   says so in the audit (`app_restart`) and in the task's events. The app is quit the regular
   way, never by force, so it still asks the user about unsaved changes;
   `ask_before_restart_in_dangerous = true` brings the question back (§ Permission modes).
5. **Tests don't use the subscription and don't touch the real apps.** They use `fake-agent`
   (fake `claude`/`codex`/`agy`) and `fake-craft` (a fake ArtCraft app with a control channel) from
   `craftcrew-testkit`. Real calls only in the manual `cargo xtask smoke`. A test's `craftcrew`
   gets a closed environment (the sandbox passes on only listed variables, with its own home,
   workspace and `PATH`), the stand-in `curl` reaches only this machine and `file://` URLs, and
   the checks that start an installed `claude`, `codex` or `agy` (its help, its option parsers,
   a start with an empty prompt; none sends a prompt) run only with `CRAFTCREW_TEST_REAL_CLI=1`.
6. **Never panic in shipped code** (as in the ArtCraft repos): workspace lints forbid
   `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` outside tests;
   `unsafe_code = "deny"`.

## How CraftCrew talks to the ArtCraft apps

```
You → craftcrew (window) / craftcrew (terminal)
       │ socket file ~/.craftcrew/craftcrew.sock (Unix socket, 0600; AF_UNIX on Windows too)
       ▼
   craftcrew daemon ── GitHub <owner>/<app>/releases (DMG + <app>-cli zip + SHA256SUMS.txt)
       │ runs: claude -p / codex exec / agy (stream-json) (subscription), cwd = ~/CraftCrew/tasks/<id>/
       ▼
   agent ── MCP (stdio) ──► craftcrew mcp --task <id>  (thin bridge to the daemon)
                               │
                  CraftCrew MCP hub in the daemon: permissions, approvals, audit
                     │                                  │
     control channel (JSON lines, 127.0.0.1)   official <app>-cli mcp --connect (if installed)
                     ▼                                  ▼
          /Applications/<App>.app started with --control <port>
```

- **The control channel** exists in all 6 official apps: `<App>.app/Contents/MacOS/<exe>
  --control <port>` (or `<APP>_CONTROL_PORT`), JSON lines on `127.0.0.1`:
  `{"id","method","params"}` → `{"id","ok","result"|"error"}`. Key methods:
  `engine.commands` (all commands of that version with parameters), `engine.execute`
  (run a command), `ui.inspect`, `ui.screenshot`, `ui.click`, `ui.key`, `ui.menu.invoke`.
  PhotoCraft requires a token (`--control-token-file`, first request `auth`); FilmCraft 0.13+ one
  in the env `FILMCRAFT_CONTROL_TOKEN` and as `token` in every request. Some close an
  idle connection after 30 s. Per-app details: `docs/APPS.md`.
- **Transport errors:** a change is never resent on its own after an error ("the operation
  may have been done — check the document"). A read may retry once automatically. A request
  that did not reach the app is reported as "request not sent". The rules are in
  `docs/APPS.md` § How CraftCrew sends requests.
- **Default ports:** vectorcraft 7979, designcraft 7979 (collision — CraftCrew assigns
  another), lightcraft 7980, photocraft 7878, filmcraft 9876, effectcraft 9877.
- **The official MCP** (`<app>-cli mcp --connect <port>` / `--bridge`) is not part of the
  macOS `.app`; it comes as a separate `<app>-cli-<ver>-macos-universal.zip` in the same
  release. CraftCrew installs it into `~/.craftcrew/bin/<app>/<ver>/` and forwards its richer
  tools.
- **Every MCP server CraftCrew starts** (`craftcrew-mcp`'s `McpProcess`: the official servers,
  the media engine) runs in a process group of its own and is stopped with its group (Windows:
  `taskkill /T`), so nothing it started goes on working after it. A call has the server's usual
  timeout (10 minutes for the official servers) or its own (`CallOptions::timeout`), and is
  given up when its task is cancelled. Giving a call up tells the server
  (`notifications/cancelled`); a server that still answers a `ping` within 3 s is kept, one that
  does not is stopped with its group and started again on the next call. A call that carries a
  listener gets a `progressToken`, and the server's `notifications/progress` reach it; for a
  task's call (an official tool, a media tool) they become the task's `AgentEvent::Progress`, at
  most one every 2 s (`official::report_progress`), and a media tool that writes says so before
  it starts.
- **Agents only see the CraftCrew MCP hub** (one MCP server `craftcrew`, limited to the task's
  apps). The hub enforces the permission mode, asks for approvals and logs every call. Claude gets
  it in `~/.craftcrew/prompts/<id>.mcp.json` (`--strict-mcp-config`), Codex with `-c
  mcp_servers.craftcrew…`, Gemini in the working folder's `.agents/mcp_config.json` (`agy` has no
  flag for it; its own guide: workspace customizations are read from `.agents/` at the project
  root, walking up from the working folder) — with `.agents/settings.json` (permission rules) and
  `.agents/.craftcrew-managed` naming the files CraftCrew wrote, 0600; a file of that name it did
  not write fails the task rather than being written over
  (`craftcrew_agents::gemini::write_workspace_files`). **`isolate_mcp` does not hold for Gemini:**
  `agy` always loads the user's own servers from `~/.gemini/config/mcp_config.json` (where `agy mcp
  add` writes; agy 1.4.3) and has nothing like `--strict-mcp-config`; CraftCrew never changes that
  file, and `craftcrew doctor` names its servers (`DoctorReport.gemini_user_mcp_servers`).
  **Codex** has no "only these servers" either, but a server can be turned off by name: with
  `isolate_mcp` the runner reads the names in the user's `~/.codex/config.toml` (`$CODEX_HOME`)
  and sends `-c mcp_servers.<name>.enabled=false` for each but `craftcrew`, on a new and on a
  resumed run (only names that are in the file: Codex refuses to start for any other).
  **Skills** are kept the same way for Claude (`isolate_skills`, default on): `--setting-sources
  project,local` leaves out the user's `~/.claude` (their skills, settings, `CLAUDE.md`, plugins),
  so the agent sees only the skills CraftCrew copied into its working folder and Claude Code's
  built-in ones (Claude Code 2.1.325: 231 skills in `system/init` without it, 20 with it). For
  Codex see § Skills › What else an agent would load.
- **Apps start when they are first used.** A task starts no app before its agent runs: the hub
  starts an app with its channel (or asks to restart one opened without it; in Dangerous mode it
  restarts it without asking) the first time a tool names it, so the task's apps are the ones
  the agent *may* use and only the ones it needs open.
  `tools/list` and `apps_list` start nothing: an app's official tools are offered from the list
  stored for its version, or asked of it when it already runs; when the hub starts an app it reads
  and stores them, so later tasks get them from the start.
- **New versions:** CraftCrew does not remember what each version can do — on connect it reads
  `engine.commands` and `tools/list`, so new features are available to agents right away. The
  list is stored per (app, version) and classified as read / edit / risky
  (`craftcrew app <app> commands`, `craftcrew app <app> diff <old> <new>`; `docs/APPS.md`
  § How CraftCrew knows what each version can do). Right after an install or update the list is
  read headless from `<app>-cli` (`source = cli`), which has no window commands (`"ui": true`:
  menus, dialogs); the app's own list replaces it at the first connection. Two lists read in
  different ways are compared without the window commands (`capabilities::without_ui`), so those
  never look removed (with a "documented risky command … no longer exists" warning) or new.
  `app.read_commands {app}` starts the app with its channel if it does not run (one open without
  it: an error saying to restart it), reads its whole list, stores it and compares again, and
  answers `app.whats_new`; `WhatsNew.headless` says the installed version's list is the CLI's.
  The Updates screen offers it as **Read the full list from <app>** under a headless list or a
  warning; each warning's tooltip says what it means.
  Without a filter the hub (`app_commands`) gives the agent only ids by kind, and descriptions
  and parameters with `filter` (one or more words, at most 60 commands): the full list with
  parameters is hundreds of thousands of characters. The agent instructions also have per-app
  notes (`runner::APP_NOTES`: how PhotoCraft saves files under automation; how FilmCraft's, EffectCraft's and SoundCraft's exports, renders and bounces are followed without `wait: true`) and the turn
  limit (`max_turns`). When the agent uses up its turns, the message says how to continue.
- **The tool list has a size.** An app's official MCP server may offer hundreds of tools; the hub
  lists a ranked few per app (`[hub]` `official_tools` = 12, `official_tools_kb` = 16) and reaches
  the others through its tools `app_tools {app, filter?}` (names by kind; with a filter,
  descriptions and arguments) and `app_tool {app, tool, arguments}`, which goes through the same
  permission check (`docs/APPS.md` › `<app>-cli mcp`).
- **An app's status is read once per call.** Reading it costs a process list, the app's
  `Info.plist`, a connection with `ui.inspect` and a look at who listens on its port, and one hub
  call used to ask up to four times. The daemon keeps each app's status for 1.5 s
  (`app_calls::status`) and drops it when CraftCrew starts, stops, restarts or installs the app,
  when a setting changes and when a request does not reach the app.
- **Long work is followed.** An export, a render or a bounce takes longer than any channel waits
  for one reply. The control client starts it without waiting and follows it by asking
  (`craftcrew_craft::catalog::Follow`: FilmCraft's jobs, EffectCraft's render queue, the file of a
  SoundCraft bounce, PhotoCraft's jobs), so `app_execute` and a transfer answer with the finished
  file and no request is sent twice; a failed or cancelled job is an error. The task gets
  `AgentEvent::Progress {text, done?, total?}` at each look. A job is followed for `[hub]`
  `job_minutes` = 60; past that the answer says how to go on, and `app_wait {app, job?, path?,
  timeout_s?}` follows work that already runs (`docs/APPS.md` › Long jobs).
- **The agent's CLI waits that long too.** Each CLI gives up on an MCP tool call on its own, far
  sooner than an export takes: Codex after 60 s, `agy` after 3 minutes, Claude Code when a stdio
  server has said nothing for 30 minutes. A task therefore gets a deadline for the hub's answers
  a little over the longest the hub takes over one (`craftcrew_agents::adapter::tool_deadline`
  of the daemon's `longest_hub_answer`): the wait for the user's approval (`approval_timeout_s`,
  300 s), then the longest work one call waits for — `[hub] job_minutes` for a followed export,
  an `app_wait` or a `transcribe`, never less than the 10 minutes one `media_run` or one wait of
  `media_job` may take (a background media job may run for `[media] job_minutes`, but no single
  call waits for it longer) — plus 5 minutes: 70 minutes as installed. So the hub's own "still
  running" answer arrives before the CLI's timeout does:

  | CLI | Where the deadline goes |
  |---|---|
  | Codex | `-c mcp_servers.craftcrew.tool_timeout_sec=4200`, on `exec` and `exec resume` |
  | Claude Code | `"timeout": 4200000` in the hub's entry of `--mcp-config`, and `MCP_TOOL_TIMEOUT` and `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` (milliseconds) in its environment, over a value of the user's own |
  | Gemini (`agy`) | `"timeoutSeconds": 4200` in the hub's entry of the task's `.agents/mcp_config.json` (the same value is its limit for connecting to the server) |

  `generate_image` makes one picture at a time (5 minutes at most each), so a call behind
  several others waits for them too; that stays under the deadline for up to a dozen.
- **An answer has a size.** What a hub tool gives back never costs more than the hub's limits
  (`craftcrew_core::hub::HubLimits`, from `[hub]` in `config.toml`: `reply_chars` = 30 000
  characters of text, a picture of at most `screenshot_px` = 1568 px on its long edge and
  `screenshot_kb` = 400 kilobytes). A longer reply of an app (or of an official tool) is cut: the answer
  says so, what the reply holds and where all of it is, `<task>/replies/NN-<app>-<command>.json`.
  Data an app sends as base64 (`ui.screenshot` or `ui.render` without a path, FigCraft's exports) is
  written to a file there instead, and a PNG among it is shown. `app_screenshot` saves the whole
  window in `<task>/screenshots/` and carries a copy scaled to fit (`craftcrew_daemon::shrink`);
  `region` and `scale` show a part in more detail, and the answer's `shown` says how the copy maps
  to the saved picture.
- **An app opened from the Dock** has no control channel; CraftCrew restarts it with the
  channel only after confirmation (the approval `apps.restart`), except for a task in Dangerous
  mode, which is asked nothing (§ Permission modes › An app open without the control channel).

## CraftCrew's own update

`craftcrew_daemon::self_update`. `updates.self {refresh?}` → `SelfUpdate`: the running version
(`craftcrew_daemon::VERSION`) against the newest release at `updates.self_release_url` (GitHub
`mmuminovic/craftcrew` `releases/latest`), asked at most every `updates.check_every_hours` (15 min
after an error), kept in the daemon's memory. Nothing is updated by itself: the window shows
**Update to <version>** in the top bar only when a newer one is out, and its dialog asks.
`updates.self_apply` then takes the release's built app for this Mac (`CraftCrew-macos-universal.zip`,
else `CraftCrew-macos-<arm64|x86_64>.zip`, as `cargo xtask bundle --dist` names them): the
release's `SHA256SUMS.txt` first (a release without it, or whose list does not name the package, is
refused and nothing is downloaded), download, SHA256 against it, `ditto -x -k` next to the installed
app, its `CFBundleShortVersionString` must be the release's, and when the installed app is signed
with a Developer ID the new one must pass `codesign --verify --deep --strict` with the same Team ID
(an unsigned build of one's own has no team to compare with: the log says the signer was not
checked). Then the installed CraftCrew.app (the bundle the
daemon runs from; `CRAFTCREW_APP` in tests) is moved aside, the new one moved in, the old one
removed — and put back if the move fails. `updates.self` reports how far it is meanwhile
(`progress`). When it is `ready`, the window opens the new app two seconds later (`open -n`, so the
daemon this window stops on closing is not the new one's) and closes. A release without a built app
gets `command`: `install.sh --ref <tag>` from that tag, which builds from source (macOS only: that
script builds the Mac app). Linux is updated by hand: no command, and `updates.self_apply` answers
with what to do (`CraftCrew-linux-x64.tar.gz` from the release page, then its own `install.sh`).

On Windows it takes `CraftCrew-windows-x64.zip`: download and SHA256 the same, `tar.exe -x` into
`.CraftCrew-update\` next to the running program, `craftcrew.exe --version` must say the release's
version, then `craftcrew-app.exe`, `craftcrew.exe` and `README.txt` are swapped in. A running program
can't be overwritten there but can be renamed, so each old one becomes `<name>.old` (all put back if
one fails), and the next `craftcrew-app.exe` removes them once the old window and daemon are gone.
The installer's `DisplayVersion` in Settings › Apps is updated when its `InstallLocation` is this
folder. The window opens the new app two seconds later through PowerShell (`Start-Process`). A
release without the zip names no command: the release page has the installer.

## Permission modes

| Mode | Agent (Claude / Codex) | Gemini (`agy`) | Apps (CraftCrew MCP hub) |
|---|---|---|---|
| `read` — Read only | `--permission-mode plan [--disallowedTools <deny>] --allowedTools Skill WebSearch WebFetch` / `-c sandbox_mode="read-only"` with the profile that keeps CraftCrew's secrets out (below; `--sandbox read-only` when there are none to name) | `--mode plan --sandbox` | read only: `ui.inspect`, screenshots, command list, document overview |
| `standard` (default) | `--permission-mode acceptEdits --permission-prompts none --disallowedTools Bash [<deny>] --allowedTools <list>` / `-c sandbox_mode="workspace-write"` with the same profile (`--sandbox workspace-write` when there are none to name) | `--mode accept-edits --sandbox` | all commands; risky ones ask for the user's approval |
| `auto` — Auto | `--permission-mode auto [--disallowedTools <deny>] --allowedTools Skill WebSearch WebFetch` / `--approve-for-me` (turns on the workspace-write sandbox by itself; Codex rejects it together with `--sandbox`) | `--mode auto` (no sandbox) | all commands; risky ones are denied without asking |
| `dangerous` — **Dangerously skip permissions** | `--dangerously-skip-permissions` / `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-skip-permissions` | everything allowed, nothing is asked: not before the restart of an app open without the control channel either (below) |

- `<list>` for Claude in standard mode: `Read Glob Grep Skill WebSearch WebFetch Edit(//<home>/CraftCrew/**)
  Write(//<home>/CraftCrew/**) mcp__craftcrew` (no Bash). `Skill` (in every mode) lets Claude use
  the skills in the task's folder (§ Skills).
- **What every agent is kept away from, in every mode but dangerous** (`<deny>` in the table; `craftcrew_agents::permissions`,
  `Protected`): the task's material may be read and never written (§ Material folders), and
  CraftCrew's secrets are neither read nor written: `~/.craftcrew/tokens/` (the narrator's key, the
  control tokens) and `~/.craftcrew/config.toml` (where the default permission mode is). Each
  path gets a rule as the daemon has it and as it really is when a link leads to it. What each
  agent gets:

  | | Material (`--folder`) | `~/.craftcrew/tokens/**`, `config.toml` |
  |---|---|---|
  | Claude (`read`, `standard`, `auto`) | `--add-dir <folder>` and, in `--disallowedTools`, `Edit(//<folder>/**) Write(//<folder>/**)` | in `--disallowedTools`: `Read(…) Edit(…) Write(…)` for `//<home>/.craftcrew/tokens/**` and for `//<home>/.craftcrew/config.toml` (Claude applies `Read` rules to `Grep` and `Glob` too) |
  | Codex (`read`, `standard`, `auto`) | nothing: its sandbox reads everywhere and writes only in its working folder and `--add-dir`s, and the material is never one | a permission profile of its own, for a new and a resumed run and for the run that makes a picture (`generate_image`): `-c permissions.craftcrew={extends=":workspace",filesystem={"<tokens>"="deny","<config.toml>"="deny","<exchange>"="write"}} -c default_permissions="craftcrew"` (`:read-only` and no folder to write in for `read`), and `-c sandbox_mode="…"` in place of `--sandbox …` (below) |
  | Gemini (`read`, `standard`, `auto`) | `--add-dir <folder>` and `write_file(<folder>)` under `deny` in the task's `.agents/settings.json` | `read_file(<path>)` and `write_file(<path>)` under `deny` there |
  | any agent, `dangerous` | Claude and Gemini: `--add-dir <folder>`; **no rule** | **no rule** |

  A deny rule wins over every allow and over the mode. A material folder the agent's own folder
  (or the exchange folder) is in gets no rule, for the rule would refuse the task's own files; the
  daemon log says so. In `auto` Claude may still run a shell command its classifier lets through;
  path rules do not reach into a shell.

  Codex's profile (`craftcrew_agents::permissions::codex_profile_args`) is its sandbox itself, so
  it does reach into the shell, which is how Codex reads a file at all: `"deny"` is "neither read
  nor written, with everything under it", and the model is told the entry cannot be asked away
  (`escalatable="false"`), so the Auto mode's automatic review does not lift it. A profile does
  not go with `--sandbox` (with the flag Codex takes its older sandbox settings and drops the
  profile without a word), so a run with secrets to keep gets `-c sandbox_mode="…"` instead:
  `default_permissions` among the `-c` settings wins over every `sandbox_mode` that is not the
  flag, the user's own in `~/.codex/config.toml` included, and a Codex from before profiles
  ignores the keys it does not know and keeps its sandbox. `--approve-for-me` stays (it is three
  `-c` settings of Codex's own). Read in Codex's source for 0.162.1 and 0.171.0 and seen on the
  installed 0.171.0 without a prompt: `codex <the settings> debug prompt-input` lists both paths
  as `deny`, and under `codex <the settings> sandbox -- cat <token>` the read fails with
  "Operation not permitted" while the task's folder and the exchange folder are still written
  (`crates/agents/tests/codex.rs`). Not yet seen in a real task (`cargo xtask smoke`).
- **The web, in every mode:** Claude has `WebSearch` and `WebFetch` (read only), Codex gets `-c
  web_search="live"` (on `exec` and `exec resume`; `--search` is not taken by `resume`), `agy` its own
  search. An agent finds a reference, a template, a mock-up, stock, a sound or a font there; files are
  saved only through the hub's `fetch_file` (§ References from the web).
- **Risky actions in apps:** quitting the app, closing a document without saving, saving over
  an existing file outside `~/CraftCrew`, deleting files, installing plug-ins. The exact
  per-app command list is in `docs/APPS.md`.
- **Hub tools without an app** (`narrate`, `fetch_file`, `media_run`, `transcribe`,
  `images_batch`, `generate_image`, `render_html`, `captions_merge`; the tool subject,
  `craftcrew_proto::subject::Subject`): a permission decision and an approval are about an app
  or about such a tool. `Policy::tool(mode, what, effect)` decides by what the call would do
  (`ToolEffect`: `Read`, `Look`, `Write` a new file in the task's folders, `Risky {why, risk}`,
  `Fenced {why}`), in the strictest mode of the task's apps (a task without apps: its own):
  reading always; a new file everywhere but `read`; risky asked in `standard`, refused in `read`
  and `auto`; `dangerous` allows everything. In the hub one function decides for every one of them,
  `Hub::tool_allowed(backend, tool, &effect, &params) -> Result<PermissionMode, Refused>` (or
  `tool_allowed_as`, with the words for people and the action's name; `tool_decided(&ToolAsk)`
  when the tool asks its question in its own words, as `images_batch` and `generate_image` do):
  `Ok` when the call may go on (allowed, or approved by the user after waiting), `Err(Refused)`
  with why not: `Mode` (the task's mode does not allow it), `Denied` and `TimedOut` (the user's
  answer, with the approval's id) or `NotAsked`. `?` makes of it what the agent is told
  (`Refused::told`; `told_with("Nothing was done.")` adds a tool's own ending to a refusal by
  the mode), and a tool with sentences of its own matches on it (`generate_image`, `render_html`).
  The subject of the approval is always the tool, also in a task that has apps, so a task
  without an app is asked like any other. A caller that is not the task's agent says who it is
  (`Hub::asking_for("recipe \"Cut all\", step `cut`, run <id>")`, a recipe's tool step): its
  calls are decided and asked about in the same way, the question names it after the reason, and
  a refusal is worded for a person ("Not allowed by the user (…; request #7). It was NOT done.")
  instead of advice for an agent. An
  approval of a tool has `"tool": "<name>"` where an app's has `"app": "<app>"`, in
  `ApprovalRequest`, `ApprovalInfo`, the `ApprovalNeeded` event and the audit (`#[serde(flatten)]`;
  what was written before reads as it did), and `approvals.tool` where `approvals.app` is NULL
  (migration 22; exactly one of the two is set). "Always for this task" covers the same action
  of the same subject. "Allow always for this command" (`always_command`) is for an app's
  command and is refused for a tool.
- **Where a new file goes:** a new file inside `~/CraftCrew` or anywhere a person keeps files
  (`~/Pictures`, the folder with the user's material) is a plain change. A new file where it
  changes how the computer or its programs behave is risky like an overwrite: among the home
  folder's dot-files (`~/.zshrc`, `~/.ssh`, `~/.claude`, `~/.codex`, `~/.config`, `~/.craftcrew`),
  in `~/Library/LaunchAgents`, in CraftCrew's own folder wherever `CRAFTCREW_HOME` puts it, in
  `/Applications` and in the system's folders (`/System`, `/Library`, `/usr`, `/etc`, `/opt`, …;
  on Windows the Windows, Program Files and ProgramData folders). Standard asks ("… is among the
  home folder's dot-files"), Auto refuses, Dangerously skip permissions is unchanged
  (`craftcrew_core::policy::Policy::sensitive`). A link that leads into such a place counts as
  the place.
- **Real input:** `ui.key` and `ui.click` (and the official servers' `key`, `press_key`,
  `click` tools) do whatever is on the screen, so they are decided by what they stand for. A
  quit or close shortcut (Cmd+Q, Ctrl+Q, Alt+F4; Cmd+W, Ctrl+W, Ctrl+F4, with Shift or Alt too)
  is risky as quitting or closing is, and so is a click that names the button that drops unsaved
  work. Before any other key press or click by coordinates the hub reads `ui.inspect` (Standard
  and Auto only): while the app's prompt about unsaved changes is open, the input may be its
  answer, so it is asked about or refused; Escape goes through.
- **Folders that are not there yet:** before an allowed call is sent, the hub makes the folder
  of each file it writes inside `~/CraftCrew` (and each folder it writes into). An app does not
  make folders, and a missing one was the most common failed call. Outside `~/CraftCrew` nothing
  is made.
- **New commands not reviewed yet:** a command new in an installed version that the rules take
  for an edit only by default, with a suspicious word in its id or parameters (`delete`,
  `replace`, `load`, `publish`, …; `docs/APPS.md` § How CraftCrew knows what each version can do),
  is risky until the user reviews it (`Risk::Unreviewed`). Read only: refused, as every
  non-read command. Standard: the user is asked ("PhotoCraft wants to use `x`, new in 0.15.1 and
  not reviewed yet"); the approval can also "Allow always for this command", which reviews it as
  an edit. Auto: refused without asking. Dangerously skip permissions: allowed, nothing is asked.
  The same holds for a `command.batch` step and an official tool that runs a command by id. The
  review (`craftcrew app <app> review <id> --as edit|risky`, or the Updates screen's **Allow** =
  edit and **Ask me first** = risky, with a line above them saying what each does) holds for every
  version of the app from then on.
- **An app open without the control channel** (the user opened it from the Dock) must be
  restarted with the channel before a tool can use it (`Hub::ready`, the first time a tool names
  the app). Read only, Standard and Auto ask the user (the approval `apps.restart`; no answer
  within `approval_timeout_s`: the tool fails and the app stays as it is). **Dangerous** restarts
  it without asking, since the table says nothing is asked and an unattended task would
  otherwise wait for an answer nobody gives: the hub calls `HubBackend::restart_app` at once,
  writes the audit row `app_restart {app, mode, asked: false, why, result, error}` with the
  task's id (`hub::APP_RESTART`) and a `Progress` event that says the app was open without the
  channel and was restarted without asking. In every mode the quit is the regular one
  (`manage::restart` without `force`): an app with unsaved changes asks the user and stays
  open, and then the tool fails with that as its error (the audit row has `result: "failed"`);
  nothing is ever quit by force. The setting `ask_before_restart_in_dangerous` (default
  `false`, at the top of `config.toml` beside `confirm_dangerous`, since `[apps]` holds one
  table per app; `HubBackend::ask_before_restart_in_dangerous`) makes Dangerous ask like the
  others; changing it is a `permission_setting` audit row.
- **Mode choice:** chosen for the task (`--permissions`, `--read-only`, `--dangerously-skip-permissions`
  / `--yolo`) > recipe step > `[apps.<app>].default_permission` > `default_permission`. An agent
  working in several apps without a choice for the task gets the strictest of their modes, and
  the hub applies each app's own mode in that app. The CLI does not ask for confirmation for
  dangerous (`confirm_dangerous` applies to the desktop app); every run in that mode is written
  to the audit (`craftcrew audit --dangerous`).
- `codex exec resume` has neither `--sandbox` nor `--approve-for-me`; then `-c sandbox_mode="…"` is
  sent, and in auto mode also `-c approvals_reviewer="auto_review"` (the same thing `--approve-for-me` sets).
- `agy` (flags checked with `agy --help` of agy 1.4.3: `--mode accept-edits|auto|plan`; no task has
  run on the real CLI yet) uses the same flags for a continued conversation (`--conversation
  <id>`). A headless `agy` silently denies a tool that would ask ("soft-denied", exit 0), so the
  task's `.agents/settings.json` allows the `craftcrew` MCP server in every mode
  (`craftcrew_agents::gemini::workspace_settings`: `{"permissions": {"allow": ["mcp(craftcrew/*)"]}}`,
  plus `deny` rules for the material folders and CraftCrew's secrets, none of them in dangerous
  mode) — the hub enforces the apps' permissions itself.
  That `agy` reads permission rules from a workspace's `.agents/settings.json` is not confirmed
  (its docs show them only in `~/.gemini/antigravity-cli/settings.json`).

## CLI versions

The three CLIs update themselves, and an adapter is only as right as the version it was checked
against. `craftcrew_agents::drift::tested` holds the oldest and the newest version each adapter's
arguments, fixtures and real-CLI tests were checked with (a test keeps this table equal to it):

| CLI | Oldest tested | Newest tested |
|---|---|---|
| `claude` | 2.1.296 | 2.1.339 |
| `codex` | 0.162.1 | 0.171.0 |
| `agy` | 1.4.3 | 1.5.25 |

`doctor` (`DoctorReport::cli_checks`, `craftcrew_proto::drift::CliCheck`) holds each installed CLI
against it:

- **The version** against the range: `tested`, `older`, `newer`. Outside the range is a warning
  with what the second check found.
- **The arguments**, with an empty prompt (`drift::probe`): the CLI is started with exactly what
  `build_command` gives a task (the hub, the instructions, a turn limit, material, the secrets'
  deny rules), once per permission mode, with nothing on stdin. Nothing is sent to a model, and a
  tested version answers in a known way: `claude -p` "Input must be provided…" (exit 1), `codex
  exec` "No prompt provided via stdin." (exit 1), `agy --input-format stream-json` its `init` event
  (exit 0). A CLI that dropped or renamed a flag names it instead ("unknown option",
  "unexpected argument", "flags provided but not defined"), and `doctor` passes that on: "Codex
  0.180.0 does not answer CraftCrew's arguments as the tested versions do: …". What a CLI warns
  about on the way is shown too (`agy`: "--mode auto is not available for this account;
  continuing in the default mode").
- `agy` is asked only when it is signed in (without a sign-in it would open its OAuth flow). It
  opens an empty conversation for each start; the check deletes exactly those again (`agy
  conversations clean --yes <id>…`).
- The result is kept per CLI, version and sign-in in `~/.craftcrew/cache/agents/<agent>-cli-check.json`
  (a week; a failed one an hour; a skipped one not at all), so `doctor` starts the CLIs once per
  version, not each time.

The check tells whether the arguments are taken, not whether the CLI's output still has the shape
the parsers read; a version newer than the range stays a warning for that reason. `cargo xtask
cli-versions [--probe]` shows the same for the CLIs of this machine and fails outside the range;
`CRAFTCREW_TEST_REAL_CLI=1 cargo test -p craftcrew-agents the_installed` runs every real-CLI check
(none sends a prompt; without the variable no test starts an installed CLI).

## Models and effort

Which models and efforts each agent offers is read from its CLI, never kept by hand
(`craftcrew_agents::models`; `AgentModels {agent, models: [AgentModel {id, name, efforts,
default_effort}], efforts, default_effort, source: cli | builtin, cli_version, error}` in
`craftcrew-proto`). Efforts are listed lowest first (`none < minimal < low < medium < high < xhigh
< max < ultra`, unknown ones after).

| Agent | Models | Efforts |
|---|---|---|
| Codex | `codex debug models` (JSON): the models with `visibility: "list"`, by `priority`; `id` = `slug`, `name` = `display_name` | each model's `supported_reasoning_levels`, its default `default_reasoning_level`; the agent's: their union, the first model's default |
| Claude Code | no list: the aliases quoted in `claude --help`'s `--model` description (`'fable', 'opus', 'sonnet'`), plus `haiku`; a full model name is taken too | `--effort`'s description, `(low, medium, high, xhigh, max)`; every alias gets them all |
| Gemini | `agy models`: one `<slug>\t<name>` per line (a JSON list is read too); a slug ending in `-low`/`-medium`/`-high` has its effort in its name and gets none | `agy --help`'s `--effort` (on stderr), `(low\|medium\|high\|xhigh\|max)` in agy 1.4.3; otherwise `low, medium, high` |

- The questions run like the sign-in check (`auth::ask`): the agent's cleaned environment, 20 s at
  most, nothing spent. Help text is read with its wrapped lines joined.
- `source: builtin` when the CLI said nothing CraftCrew recognizes (Claude: `fable, opus, sonnet,
  haiku` with `low … max`); a CLI not found or failing gives `error` ("agy is not installed",
  "`codex debug models` failed: …"), no models (Claude: its built-in aliases) and the built-in
  efforts (`codex`: `low … xhigh`; `agy`: `low, medium, high`), never a panic.
- **Kept** by the daemon (`craftcrew_daemon::agent_models`, IPC `agents.models {agent?, refresh?}`
  → `[AgentModels]`, all three in `AgentKind::ALL`'s order) in
  `~/.craftcrew/cache/agents/<agent>-models.json` (`{fetched_at, catalog}`) for a day and only while
  `<cli> --version` gives the same version; `refresh` reads the CLI again. A catalog with an `error`
  is answered but not kept. The agents are read at the same time, on the asking connection's
  thread, with no lock held.
- **Installing a CLI** (`craftcrew_agents::install`, daemon `agent_install`, IPC `agents.install
  {agent}` → `AgentInstall`, `agents.sign_in {agent}` → `AgentSignIn`; Settings › Subscriptions,
  `craftcrew agents install|sign-in`): a CLI `auth::locate` finds is not installed again. Else the
  maker's installer runs (`curl -fsSL <url> | bash|sh`; Windows `powershell -ExecutionPolicy Bypass
  -Command "irm <url> | iex"`; claude.ai/install, chatgpt.com/codex/install,
  antigravity.google/cli/install), with `SHELL` and `HOME` set, its output in
  `~/.craftcrew/logs/agents/<cli>-install.log`, 15 min at most, an `agent_install` audit row. Then
  the CLI's folder (of the link, `~/.local/bin`) is checked against the `PATH` of a new terminal
  (`$SHELL -ilc`, between markers) and, only when missing, added in CraftCrew's marked block of the
  shell's profile (`# >>> CraftCrew: agent CLIs on PATH >>>`; zsh `~/.zshrc`, bash `~/.bash_profile`
  on macOS / `~/.bashrc`, fish `fish_add_path`, else `~/.profile`); on Windows to the user's `Path`
  (`[Environment]::SetEnvironmentVariable(…, 'User')`). The answer carries `auth::check`. Signing in
  stays the user's: `agents.sign_in` opens Terminal.app (`osascript … do script`), a `cmd /k`
  window on Windows, or a Linux terminal, with `claude auth login`, `codex login` or `agy`; the
  command comes back for when none opens.
- `craftcrew agents models [claude|codex|gemini] [--refresh] [--json]`: a header per agent (version
  and source, or the error) and a line per model with its efforts, the default marked `*` (Claude's
  aliases on one line, "or a full model name").
- **Choosing** (`craftcrew_core::runner::agent_choice`, when the task starts): the task's own
  model / effort (`tasks.model`, `tasks.effort` — migration 14; `TaskInfo.effort`) > `[agents.<agent>]
  model` / `effort` in `config.toml` (empty: none) > nothing, and then no flag goes to the CLI, which
  uses its own default. A task keeps only what was chosen for it, so a change of the config holds
  for queued tasks too. The config is not checked when read.
- **Flags:** Claude `--model <m> --effort <e>`; Codex `-m <m> -c model_reasoning_effort="<e>"` (the
  config key of codex-cli 0.163.0, the same for `exec` and `exec resume`); Gemini `--model <m>
  --effort <e>`, but no `--effort` for a slug that names its effort (`gemini-3.8-flash-high`).
- **Checked before queueing** (`tasks.enqueue`, `sessions.send`, `tasks.continue`;
  `craftcrew_agents::models::check` with the kept catalog — none kept: not checked, logged): an
  effort the model does not take is refused, "gpt-6-luna does not support effort ultra; choose one
  of: low, medium, high, xhigh, max" (no model: against the agent's efforts); a Codex or Gemini
  model the list does not name is a warning (`Enqueued.warnings`, `SessionSent.warnings`; the CLI
  knows hidden models too); any full Claude model name is fine.
- `--model` / `--effort` on `craftcrew run` (repeatable as `<agent>=<value>`), `craftcrew session
  send` and `craftcrew continue` (another from here on; default: the task's); IPC `model` / `effort`
  in `tasks.enqueue` (a string, or `{"claude": …, "codex": …}`), `sessions.send`, `tasks.continue`;
  MCP `run_task` (`model`, `effort`, `models`, `efforts`) and `continue_task`. The pickers in the app
  come with unit 05.

## Working modes

- **Agent per app:** the same prompt goes to each chosen app; each gets its own agent, and
  they work at the same time.
- **One agent for all:** one agent gets the tools of all chosen apps and combines them
  itself.
- **Recipe:** a saved sequence of steps (agent, app command, transfer) across several apps.
- In one app with a window, one task runs at a time (`concurrency.per_app = 1`), because they
  share the same window and document.
- **"Both"** (`craftcrew run --agent both [--input <file>]`, the `better-of-two` recipe): each agent
  gets its own model and effort — `--model claude=opus --model codex=gpt-6-sol`, `--effort
  codex=high` (`TaskSpec.model` / `effort`: an `AgentValue`, one value or one per agent), else its
  `[agents.<agent>]`; one bare `--model` / `--effort` for both is refused ("with --agent both, give
  each agent its own: …"), since no model is both Claude's and Codex's. Outside "Both" the
  `<agent>=` form must name the task's agent. Claude and Codex work on the same task at the same time, each in its
  own **headless session** of the official `<app>-cli mcp` (VectorCraft `--headless`;
  VectorCraft, PhotoCraft and EffectCraft with automation roots on the task folder), without a
  window and separate from the user's open documents, on its own copy of the input file in the
  task folder. For such a task the hub sends `app_execute`, `app_inspect`, `app_screenshot` and
  the official tools to the session; window actions (`ui.*`, transfer) don't exist. Headless
  tasks don't occupy the app in `concurrency.per_app`. It needs `<app>-cli` installed from the
  app's release; without it "Both" is disabled with an explanation. `craftcrew recipe pick <id> <step>`
  opens the chosen step's result (`result.*` from its folder) as a new document in the app with
  a window.
- **Apps used only headless** (`CraftApp::works_headless()` in `craftcrew-proto`: PdfCraft, and
  AniCraft, whose CLI is in the app's bundle and whose tools are `anicraft_run`,
  `anicraft_commands`, `anicraft_document` and `anicraft_render`): an app whose window's channel has nothing an agent can use is always used through its
  task's headless session, in every task, as "Both" uses the others: the hub never starts or
  restarts its window (`HubBackend::headless_app`), `apps_list` shows it as `"headless": true`,
  `transfer` to or from it is refused with "export into the task folder and open it with its
  tools", `craftcrew apps start` refuses it (`ManageError::Headless`), its command list comes from
  its CLI (`craftcrew app <app> commands`), and the Apps screen shows "Ready (headless)" or "CLI
  missing" and no Start button. The session ends with the task.

## Transfer between apps

- `craftcrew transfer <from> <to> --format <f> --as place|open` (IPC `transfer`, hub tool `transfer`)
  exports the source app's active document to `~/CraftCrew/exchange/<document>-<time>.<format>`
  and places it into the target's active document (`place`) or opens it as a new one (`open`),
  through the app adapters (`craftcrew_craft::adapters`, without AI). The name comes from the
  document in `ui.inspect`, the time is UTC, and a taken name gets `-2`, `-3`…, so a transfer
  never writes over another file.
- It is a task with `kind = transfer`: every request goes through the task's permission policy
  and is logged as an event, and at the end a screenshot of the target is taken into
  `tasks/<id>/screenshots/`. A given name (`--name`) that already exists is risky (saving over an
  existing file, also inside `~/CraftCrew`).
- **From a file:** the IPC `transfer {file, to, as}` and the hub tool's `from_file` start from a
  file instead of an app's document: it is copied into `exchange/` as `<name>-<time>.<ext>` and
  placed or opened. The hub takes only a file inside the workspace or the task's material folders
  (links resolved; a path relative to the task folder is allowed), and refuses in a read-only task
  before anything is copied.
- **Placing into PhotoCraft**, whose automation refuses the Place commands, is a plan of six
  requests (`craftcrew_craft::adapters`): `ui.inspect` (the active document is the target),
  `app.open {path}`, `ui.inspect` again (the active one must now be that file: its index is the
  source, and the target's moves up if the new tab landed before it), `layer.copyToDocument
  {document, source, center: true}`, `document.activate {document}` where the version has it, and
  `file.close {document: <source>, save: "discard"}`. The close is of the plan's own, unchanged
  document, so it is decided as a change and nobody is asked. When the file did not open as a
  document of its own, or another document is active than the one just opened, nothing is copied
  and nothing closed. A PhotoCraft without `layer.copyToDocument` cannot place: an agent does it.
- `--with-agent`, or a step the app can't do without AI (a format
  it doesn't export, a command that version doesn't have), gives a "one agent for all" agent
  task for both apps, with transfer instructions and checking with screenshots. When this only
  becomes known during the work, the transfer ends as failed and the agent continues it
  (`parent`).
- CraftCrew never deletes files from `exchange/` on its own; `craftcrew exchange clean --older-than <days>`
  deletes them after confirmation (`--yes` in scripts) and writes it to the audit (`exchange_clean`).

## Recipes (format)

- TOML (`craftcrew-recipes`): `name`, `description`, `permission`, `[vars.<name>]` (`description`,
  `default`) and `[[steps]]` with `id`, `kind = "agent" | "app" | "transfer"`, `needs`, `permission`
  (and `dangerous`), `on_fail = "stop" | "continue"`, `fail_message` (told to the user when the
  step fails, before the reason), `foreach` (a list of apps or `"installed"`: one instance per
  app, `{{app}}`; or a text of values separated by commas, usually a variable such as
  `"{{vars.sizes}}"`: one instance per value, `{{item}}`) and the fields of its kind: agent
  `apps`, `mode`, `agent` (`claude`, `codex` or `gemini`; default `default_agent`), `prompt`,
  `headless` (in headless sessions of the official `<app>-cli`, on copies in the task folder) and
  `input` (a file copied into the task folder, so the agent works on the copy); app `app`,
  `command`, `params`; transfer `from`, `to`, `format`, `as`. A field of another kind is an error.
- `kind = "images"` (no AI) is a batch on image files (§ Batch work on image files): `command` is the
  operation (`convert`, `resize`, `develop`, `actions`) and `params` the batch's other fields
  (`inputs` and the operation's own; a key that is none of them is an error when the recipe is
  read). The step is one task (`kind = app_command`, the app whose program does it, no agent) with
  the step's permission mode; its files are `{{steps.<id>.files}}` and its table
  `{{steps.<id>.output}}`. A variable left empty is a parameter not given, a number or `true` written
  as text is taken as what it says, and `inputs` may be the files of an earlier step
  (`"{{steps.<id>.files}}"`, a file per line). Built in: `convert-folder`, `resize-folder`.
- `kind = "summary"` (no AI, no apps) writes `summary.md` into the folder of the run's first
  task: a table of all tasks of the steps in `needs` (app, state, number of screenshots, last
  screenshot, final text). Instances of one `foreach` step run at the same time, and one that
  fails doesn't stop the others.
- `kind = "tool"` (no AI, no app) calls one of the hub's tools for files, `STEP_TOOLS`: `tool = "media_run"` with
  `run` (the media tool: `caption`, `cut`, `export`, `look`…) and `arguments` (that tool's own, as its reference
  names them), or `tool = "image_info"` with `arguments = { paths = [...] }`. A step is one task (`AppCommand`, no
  apps, no agent) in the run's mode; the instances of its `foreach` are called one after another through that
  task's hub (`hub::for_task`), so the mode, the folders and the audit are the ones an agent's call would get, and
  one media server serves them all. The task reads its own folder, the workspace, the run's `file` and `folder`
  variables and the step's `folders`; it writes only in its own folder, so an `output` that is a bare name lands
  there and the user's files are never changed. An argument that is one template and fills to nothing is left
  out (`language = "{{vars.language}}"` with an empty variable), and one that fills to a number is sent as a
  number. A call that fails does not stop the others: the step fails with `<file>: <reason>` for each, and its
  folder and files are still passed on (`on_fail = "continue"`). A call that needs the user's approval
  (in `standard`: writing over a file that is there) asks like any task's call and waits for the answer
  (`approval_timeout_s`): the approval is about the tool (`"tool": "media_run"`, action `cut.overwrite`), its
  question ends with the run ("… (recipe "Cut all", step `cut`, run <id>)"), the step and the run show
  `waiting_approval` meanwhile, and it is answered where every approval is (the task of the step in the window,
  `craftcrew approve <id>`). Approved, the call goes on and the step with it; refused or not answered in time,
  that call fails with what was asked ("<file>: Not allowed by the user (media tool `cut`: it would write over
  the existing file …; request #7). It was NOT done.") and the other calls of the step still run.
- `when = "{{…}} == 'text'"` (or `!=`) on any step: two texts compared after the templates are filled, quotes
  optional. When it does not hold the step ends as skipped ("`when` does not hold (…)"), and the steps that need
  it are skipped with it, as after any skipped step. It may read `vars` and the steps in `needs`; not `{{item}}`.
- `foreach = { files = "<folder>/<pattern>" }`: one instance for each file, `{{item}}` its whole path,
  `{{item.name}}` and `{{item.stem}}` its name with and without the extension, `{{index}}` its number from 1
  (`craftcrew_recipes::files`: `*`, `?` and `{a,b}` in the file's name only, letter case ignored, hidden files
  left out, not into subfolders, in the order a person counts: `clip 2` before `clip 10`). A folder alone is all
  its files. No file: the step is skipped. A `foreach` text that reads what a step passed on
  (`{{steps.<id>.files}}`, `{{steps.<id>.output}}`) is cut into lines only, so `My clip 1.mp4` stays one value; a
  list the recipe or a variable writes is cut at commas and spaces as before.
- Variables have a `type`: `text` (the default), `file`, `folder` (a whole path that must be there, checked
  before the run starts and in the dry run: `resolve::path_vars`; the CLI makes a relative one whole) or `choice`
  with `choices` (the value must be one of them). `recipes.list` gives `kind` and `choices` with each variable
  (`RecipeVarInfo`), and the window offers "Browse…" or the choices by them.
- An agent step may also name `skills` (given as a session's choice is: `recipes::step_skills`, read by the
  runner's `selected_skills` through the run), `template` (stored as the task's template, so its note and skills
  come with it), `model`, `effort` and `folders` (material it may read). A skill or template that does not exist
  is said before the run starts. These go to the queue through `runner::submit_for` and
  `core::runner::enqueue_for_step`, which ties the new tasks to their step in the same transaction.
- Built-in recipes are in `recipes/` (in the binary, `catalog::BUILTIN`): `same-prompt-everywhere`, `raw-to-pdf`,
  `logo-everywhere`, `better-of-two`, `resize-for-platforms`, `creative-audit`, and for delivery `pitch-deck`
  (DeckCraft → PdfCraft), `report-pack` (GridCraft → DeckCraft → PdfCraft), `proposal-pdf` (WordCraft → PdfCraft) and
  `product-render` (SolidCraft + MaterialCraft → TextureCraft → PhotoCraft) (the marketing and delivery ones tell the
  agent which skill to follow, but say enough to work without it; their steps are agents, one app each, and pass files
  through `{{steps.<id>.files}}`). A step is skipped when one of its apps is not installed, so these use one app per step
  (`creative-audit`: `{{vars.app}}`). A headless-only app (PdfCraft) reads the whole workspace, so it reaches the
  earlier steps' files, and writes only in its task folder. For media flows: `captions-and-loudness` and
  `folder-to-contact-sheet` (tool steps only) and `video-to-shorts` (tool steps around one agent step in FilmCraft,
  read-only, which answers with the ranges to cut).
- Templates in all texts: `{{vars.<name>}}`, `{{steps.<id>.output}}`, `{{steps.<id>.files}}`,
  `{{steps.<id>.folder}}` (the folder of the step's first task, where a tool step's results are)
  (the step must be in `needs`, directly or through another step), `{{app}}` (only with a
  `foreach` over apps), `{{item}}` (the value of a `foreach`; over apps it is the app) and
  `{{workspace}}` (the workspace folder as an absolute path: apps need whole paths). `{{app}}`
  and `{{item}}` cannot be used in `foreach` itself.
- Checking (`craftcrew_recipes::check`) gives errors and warnings with line and column. Errors
  are an unknown field or value, a cycle in `needs`, a missing step, an unknown template or
  variable. Warnings: an app that isn't installed (the step is skipped), an empty `foreach`, a
  variable that isn't used.
- The daemon runs them (`recipes.run|get|runs|resume|cancel`, tables `recipe_runs` and
  `recipe_steps`):
  - a step starts as soon as its `needs` are done, unless one of its apps already has
    `concurrency.per_app` steps of this run;
  - an agent step goes into the task queue, an app step is the hub's `app_execute` (policy and
    approvals), a transfer step is a transfer, and a tool step is the hub's `media_run` or
    `image_info` for a task of its own;
  - a mode chosen for the run replaces all steps, otherwise the step's or recipe's mode applies
    (the "recipe step" level), then the default;
  - a task waiting for approval holds the whole recipe in `waiting_approval`;
  - steps depending on a failed (`on_fail = "stop"`) or skipped step are skipped;
  - `resume` reruns only the steps that did not finish as done.
- `craftcrew recipe list | show | run [--var k=v] [--dry-run] | runs | resume`. Built-in recipes are in
  the binary (`craftcrew_recipes::catalog::BUILTIN`); user recipes in `~/.craftcrew/recipes/` with
  the same name replace them.
- `recipes/schema.json` (JSON Schema, `cargo xtask recipe-schema`) is for completion in the
  editor: `#:schema ./schema.json` at the top of a recipe in `recipes/`.
- The "Recipes" screen in the app works only through the daemon:
  - `recipes.list`: built-in and user recipes with description, apps (including those that
    aren't installed), variables, steps, modes and errors;
  - `recipes.preview`: the same as `--dry-run`, as data;
  - `recipes.run` also accepts `step_permissions` ({step: mode}), which are written into the
    run's copy of the source as the step's `permission`, so they count as "recipe step";
  - `recipes.validate {source}` and `recipes.save {key, source}`: checking with line and column;
    it is saved to `~/.craftcrew/recipes/<key>.toml` only without errors.
  - a run is followed live: `recipes.get` also gives the `plan` (the steps as the recipe writes
    them: `needs`, apps, what they do, mode and its source, agent), and the `RecipeStep` push
    changes the states. The graph is drawn by hand (`egui::Painter`), in layers by `needs` (a
    step without `needs` stands right before the first one waiting for it); dangerous mode has
    a red border. Clicking a step shows its details and its tasks. When a step returns a judge's
    decision (`RecipeVerdict`, `{winner, reasons}`), "Pick A" / "Pick B" are below the graph
    (`recipes.pick`).

## CraftCrew as an MCP server

`craftcrew mcp` (without `--task`) serves CraftCrew to the user's own MCP client (Claude Code,
Claude Desktop): it hands work over and follows it, and CraftCrew's agents do it, so the client's
conversation stays small. Everything goes through the daemon's IPC (queue, permissions, approvals,
audit) — `apps/craftcrew/src/mcp_control.rs`. With `--task <id>` it is the hub of that task's
agent instead (`mcp_bridge.rs`).

Every tool (`mcp_control::definitions`; `apps/craftcrew/tests/mcp_files.rs` fails when one is
missing here or in the guide):

| Tool | What it does | Daemon method |
|---|---|---|
| `apps_status` | the apps: installed version, running, control channel | `apps.list` |
| `run_task` | starts a task: `prompt`, `apps` or `all_apps`, `folders`, `input` (one file copied into the task folder), `mode`, `agent` incl. `both`, `permission`, `max_turns`, `model`/`effort` (`models`/`efforts` per agent), `wait_seconds` | `tasks.enqueue` |
| `task_status` | state, final text or error, the task's files as full paths with subfolders (at most 300; a session's task: what its message made), screenshots, waiting approvals; for a part of a session's message that still works, `progress` (below); waits until it ends or needs an approval, at most 600 s | `tasks.get`, `sessions.results`, `sessions.answer`, `approvals.list` |
| `task_result` | the same plus images: the newest four result pictures and the last screenshot, each made small (`max_px`) | as `task_status` |
| `continue_task` | goes on with an ended task in its agent session | `tasks.continue` |
| `cancel_task` | cancels a queued or running task | `tasks.cancel` |
| `list_tasks` | the latest tasks | `tasks.list` |
| `list_recipes`, `run_recipe`, `recipe_status` | recipes, their runs and a judge's decision | `recipes.list`, `recipes.run`, `recipes.get` |
| `transfer` | a document from one app into another: `from`, `to`, `format`, `as`, `name`, `with_agent`, `agent`, `permission` | `transfer` |
| `session_send` | a message to a session (none: a new one), answered as one thing | `sessions.send`, `sessions.answer` |
| `session_message` | a session's message again, waiting for its answer; `progress` is `MessageProgress` (`done`, `total`, the `parts` that have not ended) with `lines`, the words `craftcrew session list` prints (`MessageProgress::lines`), and the last line is what a progress notification says | `sessions.answer` |
| `session_phases` | a session's work in phases: plan, reports, what is to be decided | `phases.get` |
| `decide_phase` | approve, improve or decline the plan or a phase; `next` | `phases.decide`, `phases.start_next` |
| `list_approvals` | risky actions waiting for the user | `approvals.list` |
| `decide_approval` | `approve`, `deny`, `always` (the rest of that task) or `always_command` (that command from now on); the audit says the answer came through `craftcrew-mcp` | `approvals.decide` |
| `list_sessions` | the sessions, the latest first: id, title, folder, messages, state, where its phases stand, and for one that works `progress {done, total, lines}` | `sessions.list` |
| `session_files` | what a session's messages made, from the results manifests: per message, grouped by app and version (then by folder), each file with full path, kind, bytes and role | `sessions.results` |
| `get_file` | one file of the workspace in a form the client's model can look at (below) | `media.info`, `media.poster` |
| `list_templates` | the prompt templates (`search` narrows) | `templates.list` |
| `list_skills` | the skills: name, description, built-in, enabled | `skills.list` |
| `narrate` | speaks a text with the narrator: the sound, subtitles, length | `tts.say` |
| `app_screenshot` | a running app's window, made small | `app.screenshot` |
| `health` | `doctor` for a model: `ok`, `problems` (the settings, an agent that cannot run, a required media tool that cannot be used, with how to get it), agents, installed apps, `deps` (the media tools' rows: id, title, state, optional, version, path, how to install), and every other part of the report as it is (narration, …) | `doctor` |

Batch work on image files (`images.batch`, `craftcrew images …`) has no tool of its own: the
method answers only when the whole batch has ended, which can be hours, and a tool would need
a way to start it and follow it. A client's model reaches it through `run_recipe`
(`convert-folder`, `resize-folder`), which is followed like any recipe.

**Files and pictures** (`apps/craftcrew/src/mcp_files.rs`). A client's model takes only so much
in one tool result, and a 4K PNG is far over it, so no file is handed over as it is. `get_file`
reads only inside the workspace (`~/CraftCrew`; the path is made real first, so a link that
points out is refused) and answers by what the file is: an **image** as an image block, its
longer side at most `max_px` (64–2048, default 1024), a JPEG (quality 85) or a PNG when it has
transparency, and made smaller again by a quarter until it is at most 600 KiB (800 KiB as base64);
a **video** as `media.info` (size, length, frame rate, codecs) and its poster frame
(`media.poster`) as such a picture — without FFmpeg the answer says so (`media_error`,
`poster_error`) and still has the path and size; a **sound** as `media.info`; a text file of at
most 48 KiB (`.md`, `.json`, `.srt`, `.svg`, …) with its text; anything else with path, kind and
bytes. `task_result` and `app_screenshot` make their pictures small the same way. A picture is
decoded with the `image` crate in the CLI's process (the daemon and the hub never decode one).

The server (`craftcrew_mcp::Server`, both forms) reads on one thread and runs every `tools/call`
on its own, so a tool that waits does not hold it: `ping` and other tools are answered meanwhile;
`notifications/cancelled` ends the wait at once and that request gets no response (the task or
recipe itself goes on: only `cancel_task` stops work); a request that carries
`_meta.progressToken` gets `notifications/progress` every 5 s with a growing number and what the
work is doing ("task ab12cd: running, 40 s"). A tool waits with `Call::sleep` and says what it
does with `Call::progress`. When the client closes the input, the calls that wait end and the
process exits. A tool that does not exist is error `-32602`; the revisions answered with
themselves are `2024-11-05`, `2025-03-26`, `2025-06-18`, `2025-11-25` and `2026-07-28` (any other:
`2025-06-18`); a line over 32 MiB is skipped and answered with an error. The bridge of a task
still sends its calls to the daemon one at a time: the daemon does the waiting there (for the app,
for an approval), so a cancelled call ends when the daemon answers.

## Sessions

A session (`sessions` table, `tasks.crew_session_id`; `craftcrew_daemon::sessions`) is a
conversation whose messages are agent tasks in one folder, `~/CraftCrew/sessions/<id>/`.

- **Talk or work.** A message is talk (a question, an idea to think through) or an order to work,
  and the agent tells them apart first (`runner::TALK_OR_WORK`, a coordinator's
  `COORDINATOR_TALK_OR_WORK`): talk is answered in words, in the user's language, and nothing is
  made; work is done; **not sure**, it answers, says what it would make and ends with one
  ```craftcrew-proposal block (`{"work": …}`; `craftcrew_proto::proposal`). The window shows that
  as a card with **Start working** (`ui-egui::proposal_card`): the next message is then
  `proposal::go_prompt` (the yes, what was proposed, what the user typed), sent with `reply_to`.
  The CLI prints it with `proposal::plain_text`. A crew's coordinator that answers in words (no
  ```json block; `proposal::is_talk`) ends its message there, as one that asks a quiz does
  (`crew::asks`): no step, no retry, no failure. `sessions.send {talk: true}` (the composer's "Talk" mode,
  `--talk`; `tasks.intent = talk`) takes the decision from the agent: the task is `read`, has no
  app (the hub gives it no app's tools) and is told so; a coordinator marked so never gets steps.
- **Instructions and the note on each message.** The agent CLIs record a conversation's
  instructions when it starts and take no new ones when it is resumed (Claude Code's system
  prompt snapshot; Codex and Gemini get them at the start of the first prompt). So the
  instructions of a session's conversation hold only what is true for all its messages: the
  rules (`prompts/agent.md`; its `## Long work` says how minutes of export fit in `max_turns`
  turns: the hub waits for exports and renders — never `wait: true`, `app_wait` instead —, the
  file is checked when the job has ended, many files are made in few calls, and the work is saved
  before the turns run out), how the folder is sorted (`layout::instructions`), the lane's role,
  the journal from before it, how talk is told from work and how a quiz is asked — for every kind
  of message the conversation may get (the user's own words today, a step of a crew's plan or a
  phase tomorrow). What holds for one message goes under its prompt, for a new conversation and a
  resumed one alike (`runner::session_note`, `sessions::note`; it starts "CraftCrew's note on this
  message (not the user's words):"): the message's number, the apps and the permission mode for
  it, its version folders (`<app>/v<K>/`), whether it is the user's own words (talk or work), talk
  only, or work nobody waits on (a step, a phase: "do not ask"), what the user attached, the
  template it was sent with, and the journal's entries written since the conversation's last
  message. The stored prompt (`tasks.prompt`) stays the user's own words. Three more facts are
  one message's and come in its note, not in the instructions: (1) what to know about an app
  (`runner::APP_NOTES`) the conversation has not had before — the instructions carry the notes
  of the apps of the message the conversation started with, and `sessions::note` adds, once,
  those of an app no earlier message of that conversation had ("PhotoCraft is new to this
  conversation. What to know about it: …"); (2) a coordinator's apps, each with the id a step's
  `app` takes, and their version folders — its instructions (`prompts/coordinator.md`) name only
  the first message's and say that the note on each message names that message's; (3) who speaks
  the message's voice-overs (`runner::narrator_note`, `narration::note_line`), as the session's
  narrator is when the message runs, so one changed between two messages is in the next note.
- **Session settings** (`sessions.settings_json`, migration 20; `SessionSummary.settings`,
  `SessionSettings`): what the session's messages are sent with — agent, model, effort,
  permission, apps, template, talk, plan_first, auto_accept, auto_next. `sessions.send` takes what
  the request names and keeps the rest from the session (`sessions::settings_of`), stores the result
  (not for a `retry_of`), and the window's composer takes it when the session is opened
  (`PromptState::take_settings`). Left out or `null` keeps; `""` takes a template, model or effort
  off, `"default"` the permission; another agent starts from its Default model and effort. One
  mode at a time: `talk`, `plan_first` or work; a new template is work (and plans first when made
  for phases). A talk message goes without the template and keeps it for the next work message.
  `fresh`, `folders`, `reply_to` and `retry_of` are the message's own. The window always sends
  every choice as shown; the CLI and MCP send only what is given.
- **Lanes** (`tasks.lane`, migration 19): `single` (the one agent for every app), `app:<id>` (an
  app's agent), `coordinator` (a crew's plans and answers), `plan` (the plan of work in phases),
  `media` (a crew's media steps, in no app). A
  message goes on only with a conversation of its own lane (`sessions::to_resume`): the one agent
  never resumes an app's agent (told "work only in PhotoCraft" for good), a coordinator or a
  planner. `sessions.send {reply_to: <task>}` (the quiz's **Send answers**, **Start working**,
  `--reply-to`) goes on in exactly the conversation of the task that asked, with its agent and
  apps; and a reply to a conversation whose last answer asked something (a quiz, a proposal) never
  starts afresh, however big its context. `sessions.send {retry_of: <task>}` ("Retry") sends a
  message again with what it was sent with: a crew's with its message's apps and permission (not
  its coordinator's own: no app, `read`), any with its template.
- **A message as one thing:** `sessions.answer {id, task?}` → `MessageAnswer {open, state, task,
  text, error, tasks, progress}`: whether the message has answered and its answer, whoever did it (one
  agent, or a crew: its answer, or its coordinator's words). `craftcrew session send` follows a
  message to it (every task the daemon adds to the message), and MCP's `session_send` /
  `session_message` return it with what to do next (`questions`, `proposed`).

- `sessions.send {id?, prompt, apps, agent, permission, folders}`: without `id` a new session is
  made, named after the prompt's first line. Every message is "one agent for all" (no per-app, no
  "Both"); `apps` empty means every installed app (they start only when used, above). While the
  last message is not finished (or is `Limited`), the next is refused.
- **One sender per session, and a task's end written once.** The server answers each connection
  on a thread of its own, so whatever adds a task to a session holds the session's lock
  (`Daemon::session_lock`) from the check that it is free to the new task: `sessions.send` (with
  the start of work in phases and a message about it), `phases.decide`, `phases.start_next` and
  `tasks.resume` (refused while another message of the session works). Task states change through
  guarded statements (`repo::tasks`): the scheduler starts only a task it took with `claim_task`
  (`queued` | `limited` → `running`), `finish_task` writes how a task ended only while it has not
  ended (a cancelled task is not done afterwards; `finish_task_from` names the state for the one
  exception, a crew's finished plan cancelled with its message), an approval moves the task to
  `waiting_approval` only from `running` and back only from `waiting_approval`, and `requeue_task`
  takes only a failed, cancelled or limited task. `runner::cancel_one` and the scheduler's claim
  share one lock, so a task cancelled in the queue never starts. `tasks.cancel_all` cancels a
  crew's message through its coordinator (`crew::cancel_message`, which marks the message
  cancelled first so nothing of it starts afterwards) and goes on past a task it cannot cancel.
  No approval waits for a task that ended: an ended task asks nobody, a task that ends has its
  waiting requests refused (`approvals::deny_for_ended`), and so have, at the daemon's start,
  those of the tasks it stopped under (`approvals::deny_unowned`).
- **Out of turns is not a failure yet.** A task says why its last run ended without finishing:
  `tasks.end_reason` (migration 21; `craftcrew_proto::ending::EndReason`, `TaskSummary.end_reason`)
  = `out_of_turns` | `limit` | `interrupted` | `cancelled` | `error` | `timed_out`; none on a task
  that is done. The runner sets it from how the run ended (`AgentResult.out_of_turns`: Claude's
  `error_max_turns` result, or the Codex / Gemini parser stopping the run at its turns); whoever
  ends a task without saying gets the state's own (`EndReason::of_state`). A part of a session
  (a message, a step of a crew, a phase) runs with `sessions.max_turns` (80; the message's own
  `max_turns` first), and one that runs out goes back in the queue instead of failing
  (`runner::go_on`, `repo::continue_task_later`: `queued`, the reason on it, `auto_continued` + 1,
  under the scheduler's claim lock so a cancel in that moment wins): its next run resumes the same
  conversation with `RESUME_PROMPT` and no note. Nothing is journalled and neither its crew nor
  its phase moves, because the part has not ended: the steps that need it wait, and the journal
  gets one entry when it does end. After `sessions.auto_continue` (2; `0`: never) runs of its own
  it fails as before, with `end_reason = out_of_turns` and an error that says how often it went
  on and what to raise. `tasks.resume` starts the count again. What a task used
  (`usage_json`) is the sum over its runs; `context_tokens` is the last request's. A task outside
  a session fails the first time, with `max_turns` (40). A part that goes on by itself says so in
  its own events (an `AgentEvent::Progress`: "Out of turns: it goes on by itself … (1 of 2)"; after
  a restart: "CraftCrew stopped while this was working: it goes on from where it was").
- **Progress, a stalled part, a run that takes too long** (`craftcrew_proto::progress`,
  `daemon::watch`). `MessageProgress {done, total, parts}` says how far a message is: the parts
  done of those it has (a crew's steps — "2 of 3"; a message one agent does: 1; a crew whose plan
  is not made yet: 0) and a `PartProgress` for every part that has not ended — its `task` (none: a
  step of the plan that is not made yet), `name` ("message", "plan", "step logo", "answer", "phase
  2"), `app`, `agent`, `state`, the `tool` call its agent is in or made last (`in_call`), `idle_s`
  (seconds since its last sign of life), `stalled`, and `waits`: why it has not started — `app`
  (busy, and `by` which task: `concurrency.per_app`, or another step of the crew in that app),
  `limit` (the agent's usage limit, `until`), `agent` (`concurrency.<agent>`), `queue`
  (`concurrency.global`), `steps` (the ones it needs). `sessions::progress` builds it —
  `crew::progress` from the plan and the message's tasks, `runner::why_waits` /
  `core::runner::held_by` by the scheduler's own rules — for `MessageAnswer.progress` (always) and
  `SessionSummary.progress` (while the last message is open; so `Push::Session`, sent whenever a
  task of the session changes state, carries the count: 1/3, 2/3, 3/3). The seconds are as of
  when it was built: `sessions.answer` gives them now, and tool calls come live as the task's
  events. It is true at every moment between two moves, which a reader may hit: a step that has
  ended and whose successor is not made yet leaves that one a part with no task and nothing it
  waits for ("about to start"), and of two such steps of one app only the first is (the second
  waits for the app, `by` nobody yet); a task is in the runner's list from the moment it is
  `running` (the scheduler holds the list over the claim), so a running part always has its
  `idle_s`. `MessageProgress::lines` words it for the window and the terminal (`craftcrew session
  list` prints the lines under a session that works).
  A sign of life is any event of the task (`app_calls::record_event` → `Runner::sign` →
  `watch::Watch`): the agent's own and the hub's for it, so a job the hub follows, which reports
  as `AgentEvent::Progress`, is not silence. On every round the scheduler looks at the running
  parts of sessions (`runner::watch`): one silent for `sessions.stall_minutes` (20; `0`: never) is
  marked `stalled` — the log, one `Progress` event of the task ("Stalled: no sign of life from the
  agent for 21 min. Its last tool call: …", stored with `store_event` so that it is no sign
  itself), a push of the task and the session — and is **not** stopped; its next event takes the
  mark off. While its last sign is a progress report, or it is in a call that only waits
  (`app_wait`, `media_job`), the limit is `hub.job_minutes` when that is more. The mark lives in
  the runner, not in the database: a daemon that restarts runs the part anew. With
  `sessions.max_minutes` (`0`: no limit) a run that takes longer is stopped the way a cancel
  stops it and ends `failed` with `end_reason = timed_out` and how to go on (`tasks.resume` goes
  on in its conversation). Waiting for the user's approval is counted in neither limit. Tests
  shorten the two with `CRAFTCREW_STALL_MS` and `CRAFTCREW_MAX_RUN_MS`; `fake-agent`'s
  `FAKE_IDLE_MS` is an agent that goes silent in the middle of its work.
- **A restart keeps the message.** A daemon that stops takes its agents with it and writes no end
  for their tasks (`runner::run_task`: the task's thread saves what it used and returns), so a
  stop cancels nothing and moves no crew and no phase: the tasks stay `running`. The next start
  (`runner::recover`) decides. A task the user had asked to stop (`cancel_one` writes
  `end_reason = cancelled` on a running task at once, `repo::mark_cancelling`, before its agent
  has stopped) ends as cancelled, so a cancel is not forgotten with the daemon. A part of a
  session whose agent has a conversation, or had not started at all, goes back in the queue
  (`repo::requeue_interrupted`: `queued`, `end_reason = interrupted`) with no journal entry and no
  move of its crew or its work in phases, and goes on in its conversation: step 1 of 2 goes on,
  step 2 runs, the message has one answer; a plan being written leaves its project `planning`.
  Once: a part found working with `end_reason` still `interrupted` fails as interrupted, as does
  every task outside a session and a part whose agent worked without a conversation, with
  `craftcrew resume <id>` in the error. A run that goes on is told to
  (`runner::resume_prompt`): `RESUME_PROMPT`, and for a part whose answer CraftCrew reads how that
  answer ends: the plan in its ```` ```craftcrew-plan ```` block for the planner, a plan in a
  ```` ```json ```` block or an answer for a coordinator, the report in its ```` ```craftcrew-phase ````
  block for a phase's agent or a crew's answer that closes one.
- **A task resumed takes its message with it.** `tasks.resume` (`requeue_task`: the count of its
  own runs and `end_reason` start anew) puts back what the task's end had moved on, under the
  session's lock, or is refused with an error that names what does it instead. A crew's step
  (`crew::can_reopen`, `crew::reopen`): only of the session's latest message (an earlier one was
  answered and built on: "send a new message"); a plan that was made and then cancelled or failed
  with its message is a plan again, and when the step ends the message goes on. Nothing of it is
  deleted: a step that was skipped counts as not made once the step it was skipped for works again
  or is done (`crew::step_task`), and an answer written before a step ended or was made is not the
  answer any more (`crew::answer_of`), so the skipped steps run and a new answer is written, the
  latest one being what `sessions.answer` and a phase read. Work in phases (`phases::resumed`): the
  plan's task takes a failed or cancelled project back to `planning`; a task of a phase's latest
  run takes the phase and the project back to `running`, and its new end writes the report again.
  A task of an earlier plan, of a run the phase has left behind or of a phase decided since is
  refused (`craftcrew session decide <session> <n> improve`).
- The message resumes the agent session of the last message sent to the same agent (its
  `session_id`; the folder is the same, which is what Claude Code needs to find it) and is a
  continuation of the message before (`parent`). A message to the other agent (or after one that
  never got a session) starts a new agent session, and its instructions get `## Session` with the
  earlier messages (prompt and answer, the last `SESSION_RECALLED`) —
  `craftcrew_core::runner::session_context`. Every message's instructions say where each file goes
  in the session folder (below).
- A message without its own model or effort keeps those of the conversation it goes on with — the
  last message to the **same agent** (and lane) — else `[agents.<agent>]`; a message to another
  agent takes nothing from the one before (`sessions::insert_message`).
- **An agent per app** (`sessions.mode`, migration 10: `single` | `per_app`; `SessionMode`). A new
  session starts in `sessions.default_mode` (`per_app` by default) unless its first message says
  otherwise; sessions made before keep their own mode.
  `sessions.set_mode {id, mode}` or `sessions.send {mode}` (a new session's, or a change) set it
  from the next message on. In a `per_app` session a message for one app gets a task with
  `apps = [app]`, so the hub offers only that app's tools (a message for several apps, or none
  named, goes to the crew below). Each app has its own lane: the message resumes the last message to the same agent
  with `apps == [app]` (`to_resume`), and the fresh-start rule below holds per lane. Its
  instructions say "You are the <App> agent of this session …" (`runner::lane_role`) and carry the
  journal entries its lane does not remember (the other lanes', fresh starts). Back to `single`, a
  message resumes the last one to the same agent, as before. `SessionSummary.mode` and `.agents`
  (`SessionAgent`: app, agent, messages, last task, `context_tokens`, state of the last message of
  each lane); `craftcrew session send --per-app --app <app>`, `craftcrew session mode <id>
  single|per-app`, `craftcrew session agents <id> [--json]`. Not the same as `craftcrew run --mode
  per_app` (independent agents working at once).
- **A crew** (`craftcrew_daemon::crew`, migration 11: `tasks.crew_role` = `coordinator` | `step` |
  `merge`, `tasks.crew_step`, `tasks.crew_json`): a message for several apps (or none named: every
  installed one) in a `per_app` session. Its tasks share `batch_id` = the coordinator's task id
  (`TaskSummary.crew_role` / `.crew_step`).
  1. **The coordinator**: the message's agent (model `sessions.coordinator_model`, effort
     `sessions.coordinator_effort`, each empty: the message's), permission `read`, `apps = []` — the hub then offers only
     the tools that need no app: `apps_list`, `workspace_info`, `transcribe`, `image_info`, `images_batch`,
     `media_tools`, `media_run` and `media_job` (`hub::tool_definitions(&[])`; no `narrate` either; in `read` a
     call that would write a file is refused), and the scheduler counts no app window for
     it. Its instructions are `core/src/prompts/coordinator.md` (role, the apps, rules, a step's
     budget — the turns each step gets, the message's `max_turns` —, the exact
     answer: one ```json block `{"steps": [{"id", "app", "prompt", "needs"}], "note"}`), the
     journal entries its conversation does not remember and the files of the session folder; no
     skills. Its conversation goes on from message to message (the last coordinator or answer of
     the same agent), under the same fresh-start rule. `crew_json` keeps what the steps need: the
     apps, the message's permission mode and model.
  2. **The plan** (`crew::parse_plan`): the last ```json block (or the whole answer), 1–8 steps,
     unique ids, apps of the message, a prompt each, `needs` naming other steps, no cycle. One that
     is not valid is sent back once in the coordinator's conversation ("The plan was not valid: …
     Answer with the corrected JSON only."); a second one fails the message (`crew::check_plan`,
     before the end is stored, with why in `error`).
  3. **The steps**: a step's `app` is one of the message's apps or `media` (`crew::MEDIA_STEP`): a
     step in no app, in the `media` lane, one at a time, with FFmpeg (the full build), the image tool,
     narration and files (§ Which tool for what). Each a task of its app's lane (`crew_role = step`, `apps = [app]`, the lane's
     conversation and fresh-start rule, the message's permission resolved for that app), started
     when the steps it needs are done. Its prompt: the plan's, "This is step `<id>` of message N",
     the whole plan, and the result (≤ 1500 characters) and files of each step it needs. Steps that
     do not need each other are queued at once (the scheduler's `concurrency.*` and one task per
     app window apply); two of one app one after the other, so each goes on with the lane's latest
     conversation. A step whose needed step did not finish is added `cancelled`, "skipped: step
     <id> failed".
  4. **The answer** (`crew_role = merge`): when every step has ended, it goes on with the
     coordinator's conversation with every step's result; its final text is the message's answer.
  `crew::advance` takes the message one move further whenever one of its tasks ends (`finish`,
  a cancel of a waiting task, `recover`), one at a time (`Daemon::crew_lock`). The session is busy
  until the answer has ended or the plan failed (`crew::open_message`); `tasks.cancel` of the
  coordinator cancels the message (`crew::cancel_message`: a finished plan is marked cancelled so
  nothing more starts, then every open task is cancelled). Every part writes its journal entry
  (`## Step <id> of message N`, `… · the plan`, `… · the answer`). Tests answer each run with the
  next fixture of `fake-agent`'s `FAKE_FIXTURE_DIR`.
- **A fresh start.** The conversation that would be resumed is not when its last request read
  more than `sessions.fresh_after_tokens` (150000; `0`: never) — the previous message's
  `usage.context_tokens` — or when `sessions.send` has `fresh: true` (`craftcrew session send
  --fresh`, "Fresh start" in the prompt bar). The task then gets no `session_id` and
  `tasks.fresh_reason` (migration 9) = `context` | `user` (`TaskSummary.fresh_reason`); its
  instructions say it starts afresh to keep the context small (`runner::FRESH_START`) and, as for
  any message that does not resume, carry the journal. Codex reports no `context_tokens`, so only
  `fresh` starts it afresh; Gemini's is the `input_tokens` of its last agent-response step, when
  `agy` reports usage there (otherwise `None`, and only `fresh` starts it afresh, as for Codex). A
  Gemini message resumes with `--conversation <conversation_id>` (`init`'s), in the same session
  folder. Model and `max_turns` still come from the message before. The Sessions
  screen shows the reason above such a message and, from the open session's last
  `context_tokens` and the limit (`Defaults.fresh_after_tokens`, read with the prompt bar's other
  defaults), says above the bar when the next message will start afresh.
- **The journal, `crew.md`** in the session folder (`craftcrew_core::journal`). After every message,
  whatever way it ended (`done`, `failed`, `cancelled`, `limited`, also a task cancelled while
  waiting and one interrupted when the daemon stopped), the daemon appends one entry
  (`sessions::journal`, called before the end is stored, so the next message finds it): a marker
  `<!-- craftcrew task <id> -->`, then `## Message <n> · <local time> · <agent> · <apps> · <state>`,
  `**Asked:**` (≤ 600 characters), `**Result:**` (the final text, its beginning and its end,
  ≤ 1600, or "did not finish: <error>") and `**Files:**` — the task's own files in its message's
  results manifest (below; `results::files_line`): the results by name first (at most 30), then
  the rest by folder, named where a folder has up to four and counted otherwise ("300 files in
  `assets/`"), so no result is lost behind a long list. A new journal starts with a
  `# Session journal` header. The daemon is its only writer and
  only appends: a note the user writes between entries stays (an entry ends with its `**Files:**`
  line; what follows up to the next marker belongs to no entry). A journal that cannot be written
  is logged; the task does not fail for it.
- What an agent is told of the journal: `session_context` gets its text and the tasks the agent
  remembers (this one, and the earlier messages with the same agent `session_id`), and adds
  `## Session journal` with the newest entries of the others (`journal::tail`, at most
  `TAIL_MAX` = 6000 characters, "(N older entries left out)"). A task that ended more than once
  (stopped by a limit and gone on, resumed) is told once, as it ended last; the decisions on it
  (work in phases) all stay. The question/answer recap above is
  kept only for earlier messages the journal has no entry for, so a session from before the
  journal works as it did.
- **What a message made, as data** (`craftcrew_core::results`, types in
  `craftcrew_proto::results`). When a task of a session ends, `sessions::journal` writes its files
  into the manifest of its message, `.craftcrew/results/<n>.json` in the session folder (`n`: the
  message's number; a crew's plan, steps and answer share one; written whole and renamed, one
  writer at a time, `Daemon::results_lock`): `ResultsManifest {schema, session, message, tasks,
  updated_at, files}`, each file a `ResultFile {path, kind, bytes, mtime, app, version, role,
  named, task, phase, run}`. `kind` is the extension's (`image` | `video` | `audio` | `document` |
  `project` | `other`; `FileKind::of`); `app`, `version` and `role` come from the place
  (`layout::place`: `result` in `<app>/v<K>/`, `asset` in `assets/`, `work` in `work/`, else
  `other`), and a phase report's `files` and `previews` make what they name a `result` or a
  `preview` (`named: true`), wherever it is and whenever it was made. A task's files are the ones
  changed since it started (`results::scan`: no dot folders, no `screenshots/`, not `crew.md`) —
  but in an app's folder only when the task works in that app, so two steps of a crew working at
  once never list each other's version folders, and a file another task of the message recorded
  and nobody changed since stays that task's. Files gone since (an empty version removed, a
  declined one moved) leave the manifest at the next write. What is in a file (dimensions,
  duration) is not read here: `image_info` and `media.info` do that.
  `sessions.results {id, message?}` → `SessionResults {session, manifests}`: the manifest of the
  message named (its number, or the id of one of its tasks), or of every message that has one,
  oldest first, each with only the files that are still there, as they are on disk now. Messages
  from before the manifests have none. A crew's step is shown the files of the steps it needs
  from the manifest (each step's own), and the coordinator's `## Files in the session folder` is
  `results::overview`: the newest results by name (at most 60), everything else by folder.
- **The session folder is sorted** (`craftcrew_core::layout`), so the user finds every app's
  files: `<app>/v<K>/` the results made in that app, one version per message that made something
  in it (`photocraft/v1/`, `photocraft/v2/`, `filmcraft/v1/`; the highest `v` is the app's latest
  work, with the app's documents the results are made from; a new version of an earlier result goes
  here, the old one stays), `assets/` the pieces made in the apps
  to build results from (elements, icons, cut-outs, voice-overs; shared by every message),
  `exchange/` files moved between apps, `work/` everything else (scripts, drafts, tests),
  `screenshots/`; only `crew.md` is at the top. Before an agent starts, `sessions::context` makes
  the message's folders, choosing each app of the task its next version (`layout::prepare`: after
  the highest in the app's folder; an app may refuse to save into a folder that does not exist);
  which message has which version is kept in `.craftcrew/versions/<app>.json` (one file per app),
  so every part of a message finds the same folder, and the instructions name them
  (`layout::instructions`). When a task of the message ends, `sessions::journal` removes the
  versions it left empty with their entries (`layout::tidy`; an app folder with no version left
  goes too), unless another part of the message still works in that app, so the next message in
  that app takes the number and the versions have no gaps. A crew's steps of one app share the
  message's version, and the coordinator is told each app's (`{results}`: `photocraft/v3`, …) to
  name each file's folder. The hub gets them as
  `HubTask.results` (the version folder of a one-app message, the session folder with several) /
  `.results_by_app` / `.assets` (a task outside a session: its folder), which `workspace_info`
  reports; `narrate` writes into `assets/`, and `transfer` uses the session's
  `exchange/` instead of `~/CraftCrew/exchange` (`runner::exchange_dir`), so every file of the
  session is in one place. A session from before keeps its files where they are (at the top, or in
  `v<N>/<app>/` by message, the layout before).
- `sessions.list | get | rename | delete`; `Push::Session` when a session or one of its messages
  changes, `Push::SessionDeleted`. Deleting keeps the tasks (without a session) and the folder.
- **The start of a session** (`crates/ui-egui/src/intents.rs`, `sessions_screen::new_session`): six
  cards (`Intent`: edit a photo, edit a video, generate an image, generate a video, make an ad,
  just talk). `intents::choose` sets the composer's apps (the installed ones of the intent's),
  its mode and a template where one fits the whole intent; for a picture it chooses no app (so
  "One agent" for the new session, since a message with no app is refused with an agent per app)
  and turns on `PromptState.generate_images` when there is a generator and the switch is off; the
  composer's agent is never changed. The keyboard goes to the composer. The two generating cards
  word themselves from `UiState.capabilities` (one field for the whole window: `Option<Capabilities>`
  from `DoctorReport.capabilities`) by `generation_view::maker`, the same rule as Options › Images
  and the rows of Settings › Subscriptions, and the card's hover is `capability_text` per agent.
  Under the cards the intent's template categories (`Intent::categories`), three rows and "All
  templates"; a drop zone; "How sessions work", folded.
- The desktop app's **Sessions** screen (the one it opens on) and `craftcrew session list | send`.
  The window's only prompt bar is there, across the bottom of the window: it sends
  `sessions.send` (agent, apps, permission, folders — no way of working, no "Both"). "Agent per app"
  and "Both" are for `craftcrew run` and recipes. Its one row (`prompt_bar::composer`): **+**
  material, the Apps popover, the mode switch **Talk | Plan first | Work** (`prompt_bar::Mode`,
  `talk`/`plan_first`; hidden while work in phases is open), the model chip (agent, model, effort
  in one popover), **Template** (`template_picker::button`, one click to the list; not while work
  in phases is open), **Options** (`OPTIONS_POPUP`: Fresh start, Auto-accept/Auto-next —
  of the next plan or, via `phases.set_auto`, of the open project — and the message's permission
  mode), Send. Quiet `kit::hint_line`s above it: a fresh start, why an automatic run stopped,
  skipped permissions (its "Change" opens Options). The session's header has its settings
  popover (folder, agent mode, skills, narrator, the lanes) and More (Rename, Show/Hide files —
  `SessionsState.files_open`, hidden by default — Cancel project…, Delete).
- **Questions before starting** (`[sessions] ask_first`, default `true`; Settings › Questions before
  starting): a session's own message — a lane's or one-agent message, or a crew's coordinator — may
  answer with a quick quiz instead of working, when the request can go clearly different ways or the
  user's own material (a product photo, the logo, footage, a voice) would make the result far better.
  The answer then ends with one ```craftcrew-questions block (JSON `{intro?, questions: [{id, question,
  kind: choice|files|text, options, multiple?, why?}]}`, 1–5 questions, 2–6 options;
  `craftcrew_proto::questions`). The instructions say when it may (`runner::ASK_FIRST`,
  `COORDINATOR_ASK_FIRST`); a plain task gets `## No questions` (decide, and name in the summary
  what material would help), and a crew's step or a phase is told with its message that nobody
  answers (its lane's conversation keeps its instructions for the user's own messages too). A coordinator that asked ends the
  message with no step and no answer (`crew::asks`; not open, not an invalid plan). The window shows
  the quiz under the session's last message (`ui-egui::quiz`): each choice question with "Not sure: do
  what you think is best", each files question with "Add files…" (into the composer's material) and
  "I don't have it", each text question as a field; **Send answers** (or **Decide for me**: all "not
  sure") puts `questions::answers_prompt` into the composer and sends it as the next message, with the
  composer's apps, agent, permission and files, so it resumes the same conversation. The CLI prints
  it with `questions::plain_text`; answering there is a plain next message.
- **Narrator per session:** `sessions.narrator_json` (migration 12) holds the session's
  `Narrator {provider, voice?, language?}` (`sessions.set_narrator {id, narrator}`, or `narrator`
  with `sessions.send`; null: the settings'). ElevenLabs without its key is refused ("ElevenLabs has
  no key: add it in Settings › Narrator"); a voice is not looked up (CraftCrew may be offline), only
  not empty. A change sends `Push::Session` (`SessionSummary.narrator`). The hub of every message (a
  crew's steps too) gets it as `HubTask.narrator` (read when the hub is made), so `narrate` speaks
  with it; the message's note says who speaks ("The narrator of this message is …",
  `runner::narrator_note`; in the note and not in the conversation's instructions, since the
  user may change it between two messages): the session's
  narrator, or — when the message has the `voice-over`, `promo-video`, `spec-ad`, `ai-commercial` or `ugc-video` skill — the settings' one;
  otherwise none. It says to narrate only when the user asks for it; the language and voice the
  user chose for the session are kept, the others the agent picks (the language the voice-over is
  in, the voice that fits the video from `narration_voices`), the settings' voice only a fallback.
  `narration_voices` for ElevenLabs lists every voice, those that list the language first; a
  language the settings' ElevenLabs model does not speak is spoken by the first model that does
  (`narrate`'s `note` says so). A coordinator gets neither. `craftcrew session narrator <SESSION>
  edge|elevenlabs|default [--voice] [--language]`, `craftcrew session send --narrator … [--voice]
  [--language]`. `craftcrew run` and recipes use the settings' narrator. In the window, "Narrator · …"
  beside the Skills chip opens a panel (`sessions_screen::narrator_panel`, lists from
  `voice_picker.rs`, shared with Settings › Narrator): the default, or a provider (ElevenLabs only
  with a key), language and voice, Preview. An open session's change goes to
  `sessions.set_narrator` at once; a new session's goes with its first message. The open session's
  header says "Narrator: Edge · Vesna". The voices are loaded when the panel first opens.

## Skills

How-tos for common jobs, as Claude Code skills (`skills/README.md`; `craftcrew_core::skills`).

- **Where they come from:** the built-in ones are in the binary (`skills/<name>/` in the repo,
  `skills::BUILTIN`); the user's own are in `~/.craftcrew/skills/<name>/SKILL.md`, and one named like
  a built-in replaces it. `SKILL.md` starts with frontmatter `name` (the folder's name, lowercase
  letters, digits and hyphens, ≤ 64) and `description` (≤ 1024; a folded or block scalar and a
  value going on over indented lines are read as one line; only keys at the left edge count). A
  link inside a user's skill is followed once when it stays in the skill's folder (the folder
  itself may be a link); one that leaves it or leads nowhere, like a skill that does not parse,
  leaves the skill out, named with why by `skills.problems` and `craftcrew skills list`.
- **Which ones a task gets** (`skills::choose`; the runner logs the list): not all of them, since
  an agent reads the description of every skill it is given before it opens one, and Claude Code
  shows about 8,000 characters of descriptions and drops the rest.
  - *Named:* the session's choice and the skills of the message's template, whole, also ones
    `[skills] disabled` names.
  - *By default* (the session chose none): `skills::CORE` (`craftcrew-basics`); `voice-over` in a
    session with a narrator; the user's own skills; and, when no template names what is needed,
    up to 7 built-in ones for the task: those that share an app with it (`skills::APPS`, the apps
    each skill's work is done in) and those for any app that two or more of the prompt's words
    fit (words of its name and description), the closest fit first — words, then the everyday
    skills of the apps (`skills::STAPLES`: `promo-video` and `spec-ad` before `logo-sting` when
    the words decide nothing, as with a message that is not in English), then the task's apps
    it is for, then how few apps it is for.
  - *Companions:* the skills those name (`skills::companions`: every other skill whose name
    stands in backticks in one of its files, by how often, and the ones `skills::COMPANIONS`
    lists, first), the most named first, leaving out one for apps the task may not use: up to 11
    built-in skills in all for a default choice, 5 more beside a session's or a template's. A
    test fails when a skill names another that is not its companion, or calls something a skill
    that is none.
  - Nothing `[skills] disabled` names is added on CraftCrew's own account, and everything but
    the named ones and the core stops when the descriptions reach 6,000 characters
    (`skills::LISTING_BUDGET`). Built-in descriptions are at most 300 characters, say first
    what the skill is for (`skills::MAX_BUILTIN_DESCRIPTION`) and stand on one line as plain YAML
    (no `: ` and no ` #` in them: Codex and Claude Code read the frontmatter with a YAML parser);
    tests keep both. Claude's environment gets `SLASH_COMMAND_TOOL_CHAR_BUDGET=16000` unless the
    user set their own (`craftcrew_agents::env::skill_listing_budget`), so Claude Code lists every
    skill it was given.
  - Every built-in skill has its line in `skills::APPS` (a test); one with no apps there is for
    any app.
- **How agents get them:** before an agent starts, the runner copies the chosen skills into the
  working folder — the task's, or the session's for a session
  message — where that agent finds a folder's skills by itself (`skills::install_held`):
  `.claude/skills/<name>/` for Claude Code (`Skill` is among its allowed tools in every mode),
  `.agents/skills/<name>/` for Codex and for Gemini (`agy`). Claude and Codex list them
  themselves, so their instructions carry no list: Codex gets one line under `## Skills` saying
  where they are (`skills::pointer_text_in`); Gemini's `## Skills` names each with its
  description and the path of its `SKILL.md` (`skills::index_text_in`). A task works without
  them: a copy that fails is logged.
- **Copies in a shared folder:** every copy carries the marker `.craftcrew-managed`, written
  first, with a hash of the skill's files in its last line once the copy is whole. Only
  CraftCrew's own copies are refreshed or removed (a skill no longer chosen); a folder without the
  marker, or a link, is the user's and stays, also under the name of a chosen skill. The tasks of
  one session share the folder, so a copy is never taken away to be put back: a new one is put
  together in `.craftcrew-skills-staging` beside the skills folder and moved in with one rename,
  one whose hash and files are as they should be is not touched (its files keep their time), and
  one that changed gets only the files that differ, each by a rename. Installs of one daemon go
  one after another. The tasks of a session are given different skills (each for its apps): a
  copy a running task was given is not removed by another (`skills::Held`, kept by the runner
  until the task ends), so the folder holds both sets while two run and the last one's when it
  runs alone. A crew's answer keeps the template skills its coordinator planned with. The
  licences (`NOTICE.md`) are in a skills folder once: the `NOTICE.md` of each skill that carries
  them is a hard link to `<skills folder>/NOTICE.md` (a file of that name with another text is
  left alone, and the skills then have their own copies).
- **What else an agent would load, and what `isolate_skills` / `isolate_mcp` (both on by default)
  leave out:**

  | | The user's own skills | The user's plugins | The user's MCP servers | Stays in every task |
  |---|---|---|---|---|
  | Claude Code | `~/.claude/skills`, with the settings and `CLAUDE.md` there: out (`--setting-sources project,local`) | out (the same flag) | out (`--strict-mcp-config`) | the folder's `.claude/skills`, the CLI's built-in skills |
  | Codex | `~/.agents/skills` (however deep, through links) and `~/.codex/skills`: out, one `-c skills.config=[{path="…/SKILL.md",enabled=false},…]` naming every file the runner found | out with `isolate_skills`: `-c features.plugins=false` (what `--disable plugins` sets), with their skills, their hooks (`SessionStart`, …) and their MCP servers | each server in `~/.codex/config.toml` out with `isolate_mcp`: `-c mcp_servers.<name>.enabled=false` | the folder's skills, the CLI's own in `~/.codex/skills/.system` (`imagegen`: pictures through the subscription), the hub |
  | Gemini (`agy`) | no switch; `agy` reads a workspace's `.agents/skills` (and, not verified, the user's) | no switch | no switch: always loaded, `doctor` names them | the folder's `.agents/skills`, its built-in skills |

  Codex's settings go with a new and with a resumed run (`craftcrew_agents::codex`,
  `codex::user_extras` reads the user's folders, nothing there is changed). With a switch off,
  nothing of it is sent and Codex loads everything it finds. `craftcrew doctor` says how many
  skills, which plugins and which servers of the user's a Codex task leaves out, or loads when a
  switch is off (`DoctorReport.codex_user`, `craftcrew_proto::isolation`). Checked on codex-cli
  0.171.0 with `codex debug prompt-input` (the prompt as it would be sent, without sending it):
  395 skills without the settings (19 of the user's, 372 of plugins), the 4 system ones with them.
- **What they hold:** knowledge and steps (specs, checklists, which commands of which app), no
  scripts: agents still work only through the CraftCrew tools, and never run a program
  themselves. Media programs (FFmpeg) run only through the hub's media tools (`media_tools`,
  `media_run`; § Media tools: the media engine): a skill names those tools and their arguments,
  never a command line. A test checks every built-in skill
  (frontmatter, files it points to, only CraftCrew tools that exist).
- **A measured value has a step that measures it.** No app reads the loudness, the codec or the
  black frames of a finished file, so a checklist that asks for them names the media tools: one
  `media_run` with `probe` (size, frame rate, length, codecs) and one with `check` (`platform`,
  or `custom` with the job's own `lufs`, `tp`, `aspect`; `content: true` for black, frozen and
  silent stretches), whose rows are PASS, WARN or FAIL. Tests hold the built-ins to it: a skill
  that gives a loudness target names the three in its checklist, and so does the **Checks**
  section of a template that exports a video or a sound file and speaks of loudness
  (`skills::tests::a_skill_with_a_loudness_target_names_the_media_check`,
  `templates::tests::a_builtin_that_asks_for_measured_sound_names_the_check`).
- **Per session:** `sessions.skills_json` (migration 8) holds the skills a session chose
  (`sessions.set_skills {id, skills}`, or `skills` with `sessions.send`; null: the default ones). A
  choice counts from the session's next message and may include a skill `skills.disabled` names;
  an unknown name is refused with the list of known ones. `SessionSummary.skills`.
- **Companions** (`skills::companions`): a skill that points to another brings it along, so a
  session that chose only `promo-video` still gets the font rules (`typography`), how things move
  (`motion-direction`), how its lines are written (`copywriting`) and the two others it names most. `skills::COMPANIONS` lists the ones a
  skill needs whether its text names them or not, and they come before any that is only named:
  `typography` with every skill that puts text on a piece, `copywriting` with the ones that write
  the words of theirs (`ad-creative`, `ad-variants`, `app-store-assets`, `business-documents`,
  `carousel`, `creative-review`, `delivery-handoff`, `graphic-design`, `pitch-deck`,
  `ui-screens`, and for the script and the text on screen `promo-video`, `spec-ad`, `storyboard`,
  `ugc-video` and `ai-commercial`),
  `motion-direction` with the video skills (`promo-video`, `spec-ad`,
  `ai-commercial`, `ugc-video`, `broll-cutaways`, `talking-head-edit`, `shorts-cutdowns`,
  `video-editing`; it is for EffectCraft and FilmCraft, so it comes only in a task that may use
  one of them), `captions` with the editing skills. A line there holds at most five, as many as
  come with a session's choice (`NAMED_COMPANIONS`; the fullest line is `ai-commercial`'s), so
  every one of a line does come (a test). The companion is
  added to what the agent gets (its folder, Gemini's `## Skills`), not to the session's choice;
  it is the user's skill of that name when there is one, nothing when there is none, and never
  one `[skills] disabled` names (the user turned it off). The runner logs "skill typography
  added for promo-video". A skill that only came along does not make a message one with a
  voice-over (› Narration).
- **The user's skill libraries** (`craftcrew_core::skill_sources`, `craftcrew_daemon::skills`):
  `[skills] sources` (empty by default; Settings offers `~/.claude/skills` and
  `~/.agents/skills`) names folders of skills the user keeps for other agents. They are only
  read. `skills.discover` lists each skill once as `<source>:<name>` (`claude:…`, `agents:…`,
  another folder by its name; a pair that is one folder through a link is one entry with the
  other id in `also`) with its description, licence, number of files, kind and flags:
  - kind `text` when every file is `.md`, `.json`, `.csv` or `.txt` (or `LICENSE`, `NOTICE`,
    `COPYING`), no `allowed-tools` asks for `Bash`, no link leaves the folder and it is within
    64 files of 1 MiB; anything else is `needs programs` with the reason (the first files that
    are not text). Only a text skill may be chosen or imported: a skill is something the agent
    reads, and nothing here runs a skill's scripts.
  - flags from the text: names an API key (the variable names are listed; CraftCrew gives
    agents no keys), asks to sign in, sends usage data. A flag is a warning, not a refusal.
  - A scan is kept per folder until its files change (count, size, newest change).

  A session chooses one by its id (`sessions.set_skills`, `--skills claude:x`; `builtin:<name>`
  is the built-in of that name even when the user has their own); none is ever given without
  that choice, by default or as a companion. The agent's copy is written into the working
  folder like any skill, with CraftCrew's own frontmatter (`name` and `description` only:
  `allowed-tools`, `hooks` and the rest are left out, and `left_out` says so), under its own
  name, or `<source>-<name>` when a built-in or own skill has that name, so both stay. Removing
  the choice removes the copy with the next message; the source is never written. A chosen
  skill that is gone or no longer text is left out with a line in the task's log, and
  `sessions.set_skills` refuses one that cannot be given, with why. `skills.import {id, name?}`
  copies a text skill into `~/.craftcrew/skills` (then it is the user's own and given like one);
  a name that is taken is refused unless another is given.
- `skills.list` (name, description, built-in, enabled: not turned off, which is not yet "this
  task gets it") and `skills.preview {apps, prompt, template, session?, skills?, default?}`
  (`craftcrew_proto::skills::SkillsPreview`: the skills a message with those apps, words and
  template would be given, each with why — chosen, the template's, always, for the narrator,
  yours, fits the message, with another — the characters of their descriptions against the
  budget, how many there were to choose from; the same `daemon::skills::pick` the runner calls,
  so the window cannot say something else than the agent gets). The window (`skills_view` in
  the UI crate, the screens only call it): Settings › Skills turns each skill on or off and
  says what on means (may be given for a message it fits, not "every task gets it"), and lists
  "Your Claude skills" with a search and a mark for the kind and each flag; the Sessions screen
  chooses per session: "Skills · auto" with no choice (open, it shows what the message being
  written would get and why), "Skills · N" with one; "Show all N" lists every skill and the
  text skills of the libraries with a search, at most 200 pt tall with the rest scrolled,
  "Auto" goes back, "Hide" folds it. CLI: `craftcrew skills list [--all] [--search <text>]`,
  `skills import <id>… [--as <name>]`, `skills preview [--prompt …] [--apps …] [--template …]`,
  `craftcrew session send --skills a,claude:b` (`none`: no skills).
- **The check of command names** (`craftcrew_core::skill_check`, `skills.check {only?}`,
  `craftcrew skills check [<NAME>…] [--notes] [--json]`): every app command a skill, a template
  or a recipe names, built-in and the user's, against the stored command lists of the installed
  versions (`capabilities`; no app is asked or started, and an installed version without a list
  is named with how to read one). A command name is the id a code span starts with
  (`` `file.export {path}` ``: lowercase first, with a dot, not a file name, not a `ui.…` or
  `engine.…` method of the channel, not a field of `brand.json`), and the `command` of a
  recipe's app step. Findings, each with its file and line and the nearest commands there are:
  a name no installed app has (while some have commands that start the same); a recipe step's
  command its app lacks; a command of other apps than every app the skill names (the apps its
  files name and its `skills::APPS` row); a command named right beside an app that lacks it
  ("VectorCraft with `file.import`", "`x` in EffectCraft"). A text cannot be tied to one app
  for certain, so where an app the skill names has no list, or only one read without its
  window's commands (`source = "cli"` for an app agents use in its window), the finding is a
  note (`certain: false`, shown with `--notes`) and does not fail the command; a name whose
  first part no list has is only counted. The command ends with 1 when a finding is certain.
  The check needs the user's installed apps, so it is run by hand (after a batch of new skills,
  after app updates), not by `cargo xtask ci`.
- Folders whose name starts with a dot (`.claude`) are left out of the files a task or session shows.
- **Prompt templates** (`craftcrew_core::templates`): a ready brief a message is shaped into.
  Built-in ones are `templates/<NN-category>/<NN>-<id>.md` in the repo, compiled in by
  `crates/core/build.rs` (`include_str!` of every file, so a new one needs no code); the user's are
  `~/.craftcrew/templates/**/<id>.md`, one with a built-in's id replacing it. Frontmatter: `name`,
  `category`, `description`, `skills` (comma-separated), `plan_first`. `templates.list` (no
  bodies), `templates.get {id}` (with the body); `sessions.send {template}` copies the brief to
  `<session>/work/templates/<id>.md` and keeps its id with the message's tasks and the session's
  settings (below) (`tasks.template`,
  `TaskSummary.template`): the prompt stays the user's words, and every agent that works on the
  message is told of the brief in its note (`templates::note`; a later message of the session with
  the same template is told it goes on with that work, `daemon::templates::note_of`; for an agent, a crew's coordinator
  or the planner: fill the `{{FIELDS}}` from the request, the material and `brand.json`; the
  brief's product, names and sample copy are examples to replace; choices listed as ASSUMPTION;
  nothing invented that can be checked in the real world; where the brief says to wait for the
  user, ask only if the message may ask; copy in the request's language). A crew's steps and the
  phases of work in phases carry it too. The template's skills go with those tasks
  (`daemon::templates::skills_of`, which `skills::choose` takes whole), not into the session's choice; an unknown skill is a warning
  (`SessionSent.warnings`, shown above the chat). `plan_first`: `sessions.send` plans first with
  such a template unless the request says `plan_first: false`. `generator` (the frontmatter's, else
  a `### AI generator prompt` section in the brief): the brief has prompts for an AI image, video
  or music tool. The picker and `templates list` mark it with `TemplateInfo.generator_note`, and
  the agent's note says what is made here (`templates::note` with `Making`): with a picture
  generator the stills go through `generate_image` and only clips and music are handed over;
  without one all of it is (AI generation › The texts follow the probe). Such a message also
  gets the skill `image-generation` (`runner::selected_skills`), unless the user turned it off. `templates.problems`: the
  user's files left out, with why. The composer's **Template** button (`template_picker::button`; `template_picker::open`
  opens it from elsewhere on a category; the list gets the height the window leaves): search,
  category chips, rows with name and description, details on hover; the chosen one is a chip,
  cleared after sending; one made for phases turns Plan first on, and off again with it. CLI:
  `craftcrew templates list [SEARCH]`, `templates show <id>`, `session send --template <id>
  [--no-plan]`.

## Work in phases (Plan first)

`craftcrew_daemon::phases`, `craftcrew_proto::phases`; tables `projects` and `phases` (migrations
17 and 18); the user's guide is `docs/GUIDE.md` › 6.7 › Working in phases.

- **A project** is made by `sessions.send {plan_first}` (or a template made for phases). Its
  states: `planning` → `plan_review` → `running` ⇄ `phase_review` → `done` (or `declined`,
  `cancelled`, `failed`). A phase: `pending`, `running`, `review`, `approved`, `declined`,
  `failed`, `stale`.
- **Every task says what it is** (`tasks.phase`, `TaskSummary.phase`: `PhasePart {project, kind:
  plan | phase | talk, n, run}`), so the daemon (`phases::role`, the journal's heading, `advance`)
  and the window (`phases_view::part`) never read it off a prompt or guess it from where the
  project is; a second project in one session keeps its own cards.
- **The plan** is written by the planner (`prompts/planner.md`; no app, `read`, lane `plan`): its
  answer ends with a ```craftcrew-plan block, 1 to 12 phases; `apps: []` means no app (a phase
  that only writes). The planner is told a phase's budget (the turns each phase gets, the
  message's `max_turns`) and what a preview is, as a phase is (`prompts/phase.md`): a picture, a
  clip with its poster frame (a PNG beside it, `preview.mp4` and `preview-poster.png`), a sound or
  a document; results go in the app's version folder, text in `work/`, and `plan.md` and
  `phases/` are CraftCrew's. The last block that parses is the plan. A block that is not valid is sent
  back once, a second fails the project. An answer with no block is the planner talking (a quiz,
  or words): `ProjectInfo.asking`, and the session's next message goes on with it.
- **A phase's run** (`phases::run_phase`) is a message of the session: in no app or with one
  agent, that agent; with an agent per app, the app's lane, or a crew for several apps. Its prompt
  (`prompts/phase.md`) has the user's request in their own words (`Brief.request`, with their
  answers to the planner), the plan, the reports of the approved phases it builds on and the
  locked files. A fresh conversation (`sessions.phase_fresh`), except that a run that improves or
  repeats the run before goes on with that run's own conversation. A run that cannot be started
  leaves the phase and the project as they were.
- **How a phase ended** (`phases::phase_ended`): one agent's task, or a crew's answer judged by
  what its steps did (`phases::outcome`: a step that did not finish is `not_done`; no answer, or
  no step finished, is `failed`). The report's paths are made relative to the session's folder;
  one outside it is left out with a note. The state is stored before `report-v<K>.md` is written.
- **Decisions** (`phases.decide`): Approve (locks the run's files by hash, and accepts the locked
  files that changed meanwhile), Improve (a comment; none for a phase that did not finish: "Run
  again"), Decline. A stale phase is kept (Approve) or rebuilt (Improve). Not while the session
  works on a message (`phases::still_working`).
- **Talk while a decision waits** (`phases::message`, `phases::talk`): a plain message is answered
  in the conversation of what waits (`tasks.intent = review`, `read`, no app; `phases::talk_note`
  says what waits and that nothing is to be changed). A change the user asks for is offered back
  as a proposal; its yes (`proposal::from_go`) is Improve with that as the comment. While the plan
  is written or a phase works, a message is refused with what to wait for.
- **Auto-accept** approves a plan and every phase that ended well: a report with nothing in
  `not_done`, whose files are there, no question, no locked file changed, no step of a crew that
  did not finish. Anything else stops the run with `stopped_reason`. **Auto-next** starts the
  next phase after an approval.
- **After a restart** (`phases::reconcile`, `crew::reconcile`, from `runner::recover`): a plan
  whose task ended is checked, a phase whose message ended gets its report, a project with
  nothing running waits for the user, and a crew's message between two moves takes the next one.
  A phase marked as working whose run has no task (the phase is marked before its task is made;
  the task it names is missing or is the run before's, `phases::has_its_task`) is marked as not
  finished with a report that says it never started, and waits for the user: Improve with no
  comment runs it again.
- The automatic moves (`phases::advance`: the plan sent back, the next phase with Auto-accept)
  and `phases.cancel` take the session's lock like a decision does, so none of them runs between
  another sender's check and its new task; `phases::advance_in_session` is for a caller that holds
  it.
- `phases.cancel` cancels a crew's message through its coordinator and marks a phase that was
  working as not finished.

## Which tool for what

What CraftCrew tells every agent, the coordinator and the planner (`prompts/agent.md`,
`coordinator.md`, `planner.md`, `phase.md`), since 2026-12-09:

- **Video is made with FFmpeg**, never as a slideshow of stills in FilmCraft: cutting, motion
  (pushes, pans, scrolls, parallax), animated text and captions, transitions, voice-over and music,
  the export. FilmCraft or EffectCraft only when the user names it or asks for its project; a
  template or a skill that names them for a video is read as FFmpeg. A crew plans it as a `media`
  step, a plan in phases as a phase with `apps: []`; its results go in `media/`.
- **Pictures from a description: `generate_image`** (Codex's image tool).
- **The apps for what they do best**: VectorCraft for a logo and vector art, PhotoCraft for
  retouching and compositing, SoundCraft for music and the mix, the layout apps for documents.
- **A task in no app that makes material** (`HubTask::media`: no apps, not a coordinator, its
  answer, a planner, a talk or a review) gets `hub::MEDIA_TASK_TOOLS` (`render_html`,
  `generate_image`, `narrate`, `narration_voices`, `captions_merge`, `fetch_file`) besides the
  tools that need no app.
- **Every agent's `PATH` starts with the registry's media folders** (`deps::media_path`, the full
  FFmpeg first; the CLI's own folder before them): an agent that runs `ffmpeg` gets the full build.
- **A job that ended is not followed on**: a job of `jobs.list` with `finished: true`, or with a
  result at full progress, is done whatever its `state` word says, and one at 100% whose file has
  not grown for 20 s counts as done (`craft::control`). FilmCraft's export finished in 16 s on
  2026-12-08 and was followed at "100%" for the whole hour before.

## Material folders

A task can be given folders and files with the material to work from (`craftcrew run --folder PATH`,
repeatable; "+" › "Add files…" / "Add folders…" or dropping them on the window in the desktop app:
Finder's chooser through `osascript` on macOS, Explorer's dialogs through `rfd` on Windows, `zenity` /
`kdialog` on Linux). The daemon checks each one (an existing file or
folder; for VectorCraft and PhotoCraft inside their `automation_read_roots`, by default the
home folder) and stores them with the task (`tasks.folders_json`); a continuation keeps them. The
agent gets them read-only (for a file, its folder: Claude `--add-dir` and the deny rules
`Edit(//<folder>/**) Write(//<folder>/**)` in `--disallowedTools`, since Claude auto-approves edits
"inside your working directory or `additionalDirectories`" and `acceptEdits` would change the
originals without a question; Codex's sandbox reads everywhere and gets no
`--add-dir`, which would make them writable; Gemini `--add-dir`, because `agy` reads nothing outside
its workspace otherwise, and a deny rule `write_file(<folder>)` for each in `.agents/settings.json`,
since `--add-dir` adds the folder to its workspace, where `accept-edits` writes without asking; in
dangerous mode no agent gets a deny rule, § Permission modes) and a listing of their files in its instructions
(`## Material`, at most 80 files per folder; a file with its size), with the rule to save results in the task folder. The
apps open files from them in place; overwriting an existing file outside `~/CraftCrew` still needs an
approval. A headless task gets copies in `<task folder>/material/`.

**Pictures with the prompt** (`craftcrew_daemon::attachments`, `AgentRunOptions::images`). The
picture files among a message's material (a file the user attached, not what is inside a folder)
are shown to the agent with the prompt, so "edit this photo" needs no tool call to see it: PNG,
JPEG and WebP, the first 4, each at most 1568 px on the longer side and 3.5 MB — a larger one goes
as a smaller copy in `<working folder>/.craftcrew/attachments/` (turned as its EXIF orientation
says; JPEG, or PNG when it has transparency), and the agent is told the user's file, never the
copy. `tasks.enqueue` and `sessions.send` take `images: [path]` (`craftcrew run --image FILE`,
`craftcrew session send --image FILE`): each must be such a picture, or the request is refused with
the reason; then it is material like any attached file, first in the list.

| Agent | How it gets them |
|---|---|
| Codex | `--image <file>` for each, on `exec` and `exec resume`; the prompt ends with which file each is |
| Claude Code | the prompt becomes one message of `--input-format stream-json` on stdin: `Picture 1: <file>`, the image as base64, …, then the prompt |
| Gemini (`agy`) | not at all: its stream-json input takes text only and it has no flag for a file, so the prompt names the files and asks it to open each itself |

What is not sent is said in the task's stream in one line (`AgentEvent::Error`: "Not shown to the
agent with this message …: scan.tiff (is not a PNG, JPEG or WebP picture)"): a picture of another
kind, one over 40 MB or 100 megapixels, one that cannot be read, every picture after the fourth.
Pictures go with the message's own prompt only: not again when a task goes on after a limit or a
restart, nor with `craftcrew continue`, whose conversation has them.

## Narration

CraftCrew can speak a text an agent wrote: the narrator (`craftcrew-tts`) turns it into a WAV with
SRT subtitles and the words' timings in the task's or session's folder, and the agent puts that file on an audio track
(FilmCraft `file.import` + `timeline.place` with `audioTrack`, or an EffectCraft composition) and
turns the music down under the voice.

- **Providers** (`TtsProvider`): `edge` — Microsoft Edge TTS, the free "Read aloud" endpoint of the
  Edge browser (unofficial, no key; synthesis over `wss`, the voice list over `https`; it returns
  MP3) — and `elevenlabs` — ElevenLabs, paid, with the user's API key (REST through `curl`; CraftCrew
  asks for `pcm_24000`, raw 16-bit mono samples). The hard rule against APIs (rule 2) is about
  Anthropic and OpenAI only; ElevenLabs is a service the user chose to pay for.
  `craftcrew_tts::elevenlabs`: voices (`/v2/voices`, every page), TTS models with their languages,
  the month's characters (`/v1/user/subscription`) and `with-timestamps` synthesis, whose
  per-character alignment becomes word timings. The key reaches `curl` only on stdin (`-K -` with
  `header = "xi-api-key: …"`), never in its arguments; a POST body goes through a 0600 file in
  `cache/tts/`, removed after the call. `language_code` is sent only when the model lists the
  language. Error answers: 401 the key, 402 or `quota_exceeded` the quota, 429 busy, 400/404/422
  refused (with ElevenLabs' message, the key replaced should it appear).
  `craftcrew_tts::edge` speaks the protocol of the Python package `edge-tts`: the voice list
  through `curl` (`trustedclienttoken`, `Sec-MS-GEC`, `Sec-MS-GEC-Version=2-<client_version>`, a
  random `muid` cookie on every request),
  synthesis over the WebSocket (blocking `tungstenite` + `native-tls`, 60 s a turn): `speech.config`,
  then `ssml` (the voice's long name, `prosody` rate/pitch, text XML-escaped without control
  characters); `audio.metadata` word boundaries (100 ns units) and binary `Path:audio` MP3 until
  `turn.end`. `Sec-MS-GEC` (version 2, `craftcrew_tts::gec`) is `<CS64>-<SHA-256>` of the Windows
  file time rounded down to 5 minutes and the public client token, the SHA-256 behind a secret
  57-byte prefix (its state after 14 rounds is all that is known); a 403 at the handshake is tried once more with the clock of the refusal's
  `Date` (kept for later calls), a second 403 points to `narration.edge.client_version`. Text over
  4000 escaped bytes goes in several turns, cut after a sentence or a word, and the later words
  are moved by the earlier parts (their last word's end, or the MP3's length at 48 kbit/s when
  longer; `audio::MP3_BYTES_PER_MS` is the one place that knows that rate). A turn that fails with
  a network error within 20 s (no connection, a socket dropped without a close frame) is spoken
  once more from its start after 0.4 s (`craftcrew_tts::retry_network`); a timeout, a refusal and
  every ElevenLabs call (paid) are not tried again.
- **Settings:** `[narration]` in `config.toml` — `provider`, `max_chars` (most characters in one
  call), `[narration.edge]` (`language` locale, `voice` ShortName, `rate`, `pitch`, the endpoints,
  `client_version`) and `[narration.elevenlabs]` (`model`, `voice` voice_id and `voice_name`,
  `language` ISO 639-1 or empty, `speed`, `stability`, `similarity`, `url`). A session can choose its
  own narrator (`Narrator {provider, voice, language}`, `None`: the settings'), and the agent another
  voice for one clip.
- **The key** is in `~/.craftcrew/tokens/elevenlabs` (0600, in the 0700 `tokens/` folder;
  `craftcrew_tts::key`), written from Settings › Narrator and shown only masked (`sk_…a1b2`). Only
  the daemon reads it, to call ElevenLabs itself. **An agent never sees the key**: it is not in the
  agent's environment (`ELEVENLABS_API_KEY` and `XI_API_KEY` are removed like the API variables,
  `craftcrew_agents::env::NARRATION_VARS`), its instructions or any tool result, and it is never
  logged.
- **Daemon** (`craftcrew_daemon::narration`): `tts.status {refresh?}` (both providers' settings,
  the key only as `key_masked`, ElevenLabs' characters asked at most every 10 minutes unless
  `refresh`), `tts.voices {provider?, language?, refresh?}` (kept a day in
  `~/.craftcrew/cache/tts/<provider>-voices.json`; Edge: the locale starts with the language,
  ElevenLabs: the voice lists it or lists none), `tts.languages {provider?}` (Edge's from its voice
  list, ElevenLabs' from the model in `narration.elevenlabs.model`), `tts.models`, `tts.set_key {key}`
  (tried with `/v1/user/subscription` first: a refused key is not saved; the ElevenLabs lists are
  dropped; audit `tts_key` `{"action": "set", "masked"}`), `tts.clear_key` (audit `{"action": "clear"}`),
  `tts.say {text, provider?, voice?, language?, out?, name?}` → `Said` (audit `narrate`
  `{provider, voice, chars, file}`; default folder `~/CraftCrew/narration/`), `tts.preview
  {provider?, voice?, language?, text?}` (an ElevenLabs voice without text plays its `preview_url`,
  no credits; otherwise a short sentence, English or Bosnian for bs/sr/hr, at most 300 characters,
  into `cache/tts/preview/`) and `tts.preview_stop`. A preview plays with `afplay` in its own
  process group; a new one, `tts.preview_stop` and the daemon stopping kill it. The daemon keeps
  the player's process itself (`PreviewSlot`, not its id) and reaps it only under that lock: a
  player that ended is forgotten within 200 ms and never signalled afterwards, so a process id the
  system gave to something else is never hit (`tts.preview_stop` then answers `stopped: false`).
  Clients are made
  from `[narration]` at every call; `curl`, `afconvert` and `afplay` can be replaced with
  `CRAFTCREW_CURL`, `CRAFTCREW_AFCONVERT` and `CRAFTCREW_AFPLAY` (tests). `synthesize_to` (shared
  with the hub) picks the provider, voice and language (the request, then the settings; an Edge
  language without a voice takes the first voice of it) and never writes over a file (`-2`, `-3`, …).
- **Settings › Narrator** (desktop app, `settings_screen.rs`, `NarratorState`): the default provider;
  Edge TTS (language, then a voice of it, rate and pitch sliders, sample text, Preview) and
  ElevenLabs (a password field for the key — sent with `tts.set_key` and emptied at once, shown
  afterwards only as `key_masked`, removed after a confirmation —, the characters left, model,
  language or "Detect automatically", a voice of that language — its id and name both saved —,
  speed/stability/similarity, Preview: without a sample text the voice's own sample, no characters).
  Lists open with a filter at the top and draw at most 200 entries. Everything goes through the daemon
  (`tts.*`, `config.set narration.*`); ElevenLabs' lists are asked only when a key is set.
- **CLI:** `craftcrew tts status | voices | languages | models | key set | key clear | say`; `key
  set` reads the key from stdin or typed without echo, never as an argument. `craftcrew doctor`
  has a Narrator section: how the last Edge call went, whether the key is set, `afconvert` and
  `afplay` found (`DoctorReport.narration`, from what the daemon knows, nothing is asked).
- **Hub tools** (every task with apps, headless ones too; not a session's coordinator):
  `narrate {text, name?, voice?, language?, provider?, rate?, speed?}` speaks into
  `<task folder>/<name>.wav` (and `.srt`, `.words.json`) through `HubBackend::narrate` →
  `narration::synthesize_to`, never over a file, and answers `{audio, srt, words, duration_s,
  provider, voice, language, chars, note?}`;
  `narration_voices {language?, provider?}` lists at most 60 voices (id, name, language, gender,
  description); `captions_merge {clips: [{srt, at_s}], name?}` (`craftcrew_core::captions`) reads
  the clips' `.srt` files (absolute or relative to the assets folder, only inside the task's own
  folders, at most 200 files of 2 MiB), moves each by its clip's start in the cut, sorts them,
  ends a subtitle where the next one starts, numbers them from 1 and writes a new
  `<assets>/<name>.srt` (default `captions`, never over a file): `{srt, subtitles, clips, end_s,
  shortened?, note?}`; refused in `read` mode like `narrate`. Choices: the call's, then the task's narrator (`HubTask.narrator`, a session's choice;
  its voice and language only for its own provider), then `[narration]`; a voice may also be named by
  its exact name. `parse` refuses an empty or too long text, a `name` that is not letters, digits,
  `-`, `_`, an unknown provider, a bad `rate` or a `speed` outside 0.7–1.2 before anything is spoken.
  In `read` mode (the strictest of the task's apps) `narrate` is refused, `narration_voices` allowed.
  Each `narrate` gives `FileWritten` events for its files and the audit `narrate {task, provider,
  voice, chars, file}`; a provider's error reaches the agent as what to tell the user ("ElevenLabs
  has no key: ask the user to add it in Settings › Narrator, or use provider edge"). The agent gets
  back file paths and the duration, never anything about the key.
- **Files:** `<name>.wav` (16-bit PCM: ElevenLabs samples wrapped in a RIFF header by CraftCrew,
  Edge MP3 converted by the FFmpeg the dependency registry found, `ffmpeg -n -i <mp3> -vn -c:a
  pcm_s16le -f wav <wav>`, on every system; without an FFmpeg, or when it fails, by the system
  `afconvert -f WAVE -d LEI16` (macOS); when neither makes it, the `.mp3` stays and the answer
  says so, with "with FFmpeg installed … it becomes a WAV" when there was none), `<name>.srt` (subtitles from the word timings,
  at most 42 characters and 3.5 s each, broken at sentence ends; each stays 0.2 s after its last
  word and at least 1 s in all, but never past the start of the next one — `srt::hold`) and
  `<name>.words.json` (`craftcrew_proto::captions::Words`: `{language?, duration_ms?, words:
  [{text, start_ms, end_ms}]}`, the provider's own timings, for word-by-word captions and cuts on
  words). The last two exist only when the provider told when the words are heard. SRT reading,
  writing and merging is in `craftcrew_proto::captions` (plain text, no I/O).

## Media info and posters

A finished video or sound file is more than a tile with its extension: the daemon reads what it
holds and makes a picture of it, for the window (`craftcrew_daemon::media_info`, types in
`craftcrew_proto::media`).

- **`media.info {path}`** → `MediaInfo {kind, width?, height?, duration_s?, fps?, video_codec?,
  audio_codec?, channels?, bytes}` through `ffprobe -print_format json -show_format -show_streams`
  (20 s at most). `kind` is `video`, `audio` (a cover picture inside a sound file does not make it
  a video) or `image` (one still picture: no length, no frame rate). Width and height are as shown:
  a video stored on its side (a phone held upright, `rotation` ±90) has them swapped. What the
  file does not have is left out of the answer.
- **`media.poster {path, max_px?}`** → `MediaPoster {png_path}`: one frame from a tenth into the
  video (the first frame when the file cannot be sought), its longer side at most `max_px`
  (default 640, kept within 64–2048, never enlarged), through `ffmpeg` (60 s at most). A sound
  file answers the error "no picture: … is a sound file". Posters are kept in
  `~/.craftcrew/cache/posters/<key>.png`, the key 128 bits of FNV-1a over the file's real path, its
  time of change, its size and `max_px`: asked again, neither program runs; a changed file gets a
  new picture. A picture is written beside its place and renamed; at most 500 are kept (the oldest
  go).
- **Which files:** only inside the workspace or what any task was given as material
  (`tasks.folders_json`: a folder, or that one file; `repo::material_paths`), after following
  links, so a link in the workspace to a file outside it is refused ("… is outside the workspace
  and the folders given as material").
- **The programs** come from the dependency registry (§ Media tools: the dependency registry):
  `deps::find(d, DepId::Ffmpeg)` and the `ffprobe` that goes with it (`deps::ffprobe`). This
  module looks nowhere itself, so what `craftcrew deps` shows is what it runs, and `ffprobe` is
  found only beside an FFmpeg that can be used. Without one the answer is the registry's own
  sentence and the way to install: "FFmpeg is not ready: <no ffmpeg was found in …>. Install it
  in Settings › Media tools, or with `craftcrew deps install ffmpeg`, so CraftCrew can read videos
  and sound"; an FFmpeg without its `ffprobe` gives "ffprobe was not found beside FFmpeg. …".
  Tests give the testkit's stand-ins through `CRAFTCREW_FFMPEG` / `CRAFTCREW_FFPROBE`
  (`fake_media::fake_ffmpeg` / `fake_ffprobe`, which answer the registry's `-version`, `-filters`
  and `-encoders`), or a path that does not exist for "not installed".
- **Hearing a sound: `media.play {path}`** → `MediaPlaying {playing, path}`, **`media.playing`** →
  `MediaPlaying {playing}` and **`media.stop`** → `MediaStopped {stopped}`
  (`craftcrew_daemon::media_play`, types in `craftcrew_proto::playback`): the window's play and
  stop beside a narration or a track. The file is played as a voice preview is (`afplay` in the
  narrator's one player slot, `CRAFTCREW_AFPLAY` in tests), so one sound is heard at a time: a new
  one stops the one before, a preview included, and `tts.preview_stop` stops it too. The same
  files as `media.info` and no others. macOS only for now; elsewhere the answer is an error and the
  window opens the system's player instead.
- **In the window** (`craftcrew-ui-egui`, `media.rs`): a video a message made is a card with its
  poster, its length and a play mark (a click hands the file to the system's player), a sound a
  row with play, stop and its length; the files panel, a task's files and a phase's report show
  the same in small. What a file holds is asked for when it is first drawn, four calls at a time,
  and kept by path and size. An error that says FFmpeg is not ready stops the asking for 20 s and
  turns the card into a plain tile with "Install media tools" (the Settings).

## Speech to text

What is said in a recording, with when each word is heard: the hub tool `transcribe {path,
language?, name?}` (rules in `craftcrew_core::transcript`, the work in
`craftcrew_daemon::transcribe`, types in `craftcrew_proto::transcript`). Nothing leaves the
computer: the speech model is whisper.cpp's, run by `whisper-cli`.

- **Who has it:** every task, also one without apps (a session's coordinator, a talk-only
  message), like the media tools, and it is decided as they are (`Hub::tool_allowed_as`, the strictest
  mode of the task's apps; without apps the task's own): it is a media tool that writes new files
  into the task's own folders (`ToolEffect::Write`), so it is refused in `read` and runs without
  asking in `standard` and `auto`; a recording outside what the media tools may read (the task's
  folders, its material, the workspace) is `ToolEffect::Fenced`, refused in every mode but
  Dangerous ("Not allowed in mode … media tool `transcribe`: … is outside this task's folders
  and its material").
- **Which file:** `path` is absolute or relative to the task folder, then the assets folder; links
  are followed before the fence is asked. `language` is two or three
  letters (`en-US` → `en`; left out or `auto`: the model finds out); `name` is letters, digits,
  `-`, `_` (default: the recording's own name).
- **The work** (`transcribe::transcribe`): `ffmpeg -map 0:a:0 -vn -ac 1 -ar 16000 -c:a pcm_s16le`
  makes the first sound track a WAV in `~/.craftcrew/cache/transcribe/<run>/` (removed afterwards;
  one left by a daemon that died goes after an hour), then `whisper-cli -m <model> -f <wav> -l
  <language|auto> -ml 1 -sow -oj -pp` writes one JSON entry a word. Notes of what is no speech
  (`[BLANK_AUDIO]`, `(music)`, `*laughs*`, `♪`) are left out and a mark standing alone joins the
  word before it. Both programs together get as long as the hub follows a long job of an app
  (`[hub] job_minutes`, an hour; `CRAFTCREW_TRANSCRIBE_TIMEOUT_MS` for tests), which the task's
  bridge outwaits; they are stopped when the task is cancelled. `whisper-cli`'s percent becomes
  `AgentEvent::Progress` of the task through `official::report_progress`, at most every 3 s
  ("transcribe: 40% (talk.mp4)").
- **The files**, beside each other in the assets folder under the first name none of the three
  has (`talk`, `talk-2`, …), never over a file: `<name>.srt` (`craftcrew_tts::srt`, as the
  narrator's), `<name>.words.json` (`craftcrew_proto::captions::Words`, the form the narrator
  writes) and `<name>.txt` (a new paragraph after each pause of 2 s). The answer is `{srt, words,
  text, language, word_count, duration_s, model, source, note}` (and `filmcraft`: how to hand the
  words to FilmCraft, in a task that has it); each file is a `FileWritten` event; the audit record
  is `transcribe {task, source, srt, words, text, language, duration_ms, word_count, model,
  seconds}`. A recording without a sound track, or one in which nothing was heard, is an error
  and writes nothing.
- **What is missing:** the programs and the model come only from the dependency registry
  (`deps::find` of `ffmpeg`, `whisper`, `whisper-model`). Without one of them the agent gets
  "Speech to text is not ready on this computer: … Tell the user: Settings › Media tools (or
  `craftcrew deps install whisper whisper-model`) installs it …" and the user, once per task, an
  `Error` event of the task with the same command. `transcribe` installs nothing.
- **Into FilmCraft:** `transcript.set {item, transcript}` whose `transcript` is a string is taken
  as the path of a `.words.json` of the task (what `transcribe` or `narrate` wrote; relative to
  the assets folder, then the task folder; at most 16 MiB): the hub decides the call as the agent
  wrote it and then sends the words in its place, as FilmCraft takes them
  (`craftcrew_proto::transcript::film_transcript`: `{language?, speakers: [{name: "Speaker 1"}],
  words: [{text, start, end, speaker: 0}]}`, times in ticks, 254 016 000 per millisecond). An
  agent could not write them out itself: an hour of speech is some nine thousand words. After it
  `transcript.inspect`, `transcript.removePauses`, `transcript.removeFillers` and
  `transcript.createCaptions` work on CraftCrew's transcript, so FilmCraft's own speech model is
  not needed (tried with `filmcraft-cli` 0.20.1 on a headless project).
- **Tests** need no model: `craftcrew_testkit::fake_media::fake_whisper` writes what
  `set_fake_transcript` says (`whisper_transcript` builds it); the registry's variables
  `CRAFTCREW_WHISPER` and `CRAFTCREW_WHISPER_MODEL` point the daemon at it.

## References from the web

The hub's `fetch_file {url, name?, source?, license?}` (`craftcrew_core::fetch`, the download in
`craftcrew_daemon::fetch`): an agent that found a reference, template, mock-up, stock photo or video,
texture, sound or font saves it into `references/` of the assets folder (a session's
`assets/references/`), to open and edit in the apps. Only `http(s)`, never `localhost`, `*.local` or
an IP of this computer or a private network (the apps' channels listen there). The host must be a
plain name or an address written the usual way: `2130706433`, `127.1`, `0x7f.0.0.1` and hosts with
`{…}` or `[…]` are refused. The daemon resolves the name itself, refuses it unless every address is
public, and runs the system `curl` pinned to those addresses (`--resolve`, `-g`, `--proto
=http,https`, 180 s, 200 MB, no `-L`): a redirect comes back to the daemon and passes the same check,
at most 5 times. curl writes a hidden `.part`; its first bytes
(the `Content-Type` only for SVG) must be an image, audio, video, font or PDF, or it is removed ("the
address is a web page…"); then it gets `<name>.<ext>` (never over a file: `-2`, …), a line in
`SOURCES.md` there (address, page, license; always one line, `source` and `license` without control
characters) and an audit entry (`fetch_file`). `references/` and `SOURCES.md` are never written
through a symbolic link: a linked folder or list is refused before the download. Refused in `read` mode.
The agent's instructions (`## Material that makes it better`) and the skill `craftcrew-basics` say
when: the user's material first, the quiz for what only the user has, free-to-use sources otherwise,
never watermarked files, other brands' assets or stock passed off as the user's product.

## AI generation

Pictures and video are only ever made by an agent CLI's own built-in tool, on its subscription
(hard rule 2): CraftCrew calls no image or video service and holds no key for one.

- **What each agent can make** (`craftcrew_agents::capabilities`, `craftcrew_proto::capabilities`):
  - Codex has a built-in image tool (`image_gen`, on the ChatGPT plan's limits) behind the feature
    `image_generation`. `codex features list` prints `<name> <stage> <true|false>` per line (a stage
    may be several words); that line is the check, asked with the cleaned environment and
    `forced_login_method="chatgpt"`. Listed (on, or off in the user's settings: the run that makes
    a picture turns the feature on itself, and `how` says so) → `image: yes`; not listed → `no`
    with what to do (`codex update`); the command fails or prints nothing recognizable →
    `unknown`.
  - `agy` has a `generate_image` tool and no command that says so: installed and signed in with a
    Google account → `image: yes`, `checked: assumed`.
  - Claude Code has no image tool: `no`, `checked: known`. It writes SVG and HTML.
  - `video` is `no` for all three: no agent CLI makes a clip on a subscription. Video stays a
    hand-off (the prompts are written for the user's own tool).
- **`agents.capabilities {agent?, refresh?}`** → `Capabilities {agents: [AgentCapabilities {agent,
  image, video, how, reason, checked: cli|assumed|known, cli_version}], render: [RenderTool {name,
  path, note}]}`. The sign-in is asked each time; Codex's feature list is kept in
  `cache/agents/codex-features.json` for a day and for the same CLI version (`refresh` asks again),
  and only an answer that could be read is kept. `render` lists the programs that turn code into a
  picture: `chromium` (Chrome, Chromium, Edge or Brave; `CRAFTCREW_BROWSER`, when set, is the only
  one considered) and `node`.
- `craftcrew agents capabilities [claude|codex|gemini] [--refresh] [--json]`; `doctor` carries the
  same list (`DoctorReport.capabilities`) and prints a line per agent. Nothing is spent: no prompt
  is sent, only `--version`, the sign-in and `features list` are asked.
- **Pictures from code** (hub tool `render_html {path, width, height, name?}`;
  `craftcrew_core::render` has the rules, `craftcrew-daemon`'s `render` runs the browser). What an
  agent without an image tool can still deliver: it writes an HTML or SVG file and gets a PNG.
  - The page is a `.html`, `.htm`, `.xhtml` or `.svg` file inside the task's folders (the task or
    session folder, its results, assets and exchange), checked after symlinks are followed; at
    most 20 MB. The size is 16–8192 px a side and at most 40 million pixels.
  - A page that names a network address where a browser would load it (a tag's attribute, a
    `<style>`, a `<script>`, an `<?xml-stylesheet?>`; `http`, `https`, `ws`, `wss`, `ftp` and
    `//host`) is refused before a browser starts. Text between tags, comments, the doctype,
    `xmlns…` and `rdf:…` attributes, `<a href>` and names under `http://www.w3.org/` load nothing
    and pass.
  - One render is one headless process of the browser found (`--headless=new --screenshot`), with
    a profile of its own under `cache/render/<id>/` (removed afterwards; the user's profile is
    never used), `--window-size=<w>,<h>` at device scale 1, 3 s of virtual time for the page's
    timers, and the network closed for what the scan cannot see: `--host-resolver-rules="MAP *
    ~NOTFOUND"`, `--proxy-server=http://127.0.0.1:9` and `--proxy-bypass-list=<-loopback>` (this
    computer's own ports too, so a page cannot reach an app's control channel).
  - 45 s at most (`CRAFTCREW_RENDER_TIMEOUT_MS`), then the process is stopped. The picture is
    written to the scratch folder first and gets its name in the assets folder only when it is a
    PNG: `<name>.png`, `-2`, … when taken, never over a file. `FileWritten`, an audit entry
    (`render_html`), and the answer carries the path, the real size and the picture itself (up to
    3 MB). Refused in the Read only mode. No browser: "No Chromium browser was found on this
    computer…", and nothing else is tried.
- **The video hand-off** (`craftcrew_core::handoff`, `craftcrew_proto::handoff`). No CLI makes a
  video on a subscription, so the agent writes the prompts and the user brings the clips:
  - `handoff.md`, written by the agent anywhere in the session's folder (the one changed last
    counts; `_declined/`, `exchange/`, `screenshots/` and hidden folders are not looked in). Each
    clip or still to bring is a section: a heading whose first word is the name its file gets
    (`## clip01 — the pour`), and the prompt in a fenced block marked `prompt`. The section's
    other lines are its notes (tool, settings, start frame). Sections without such a block are
    for people only, and a hand-off with none of them is not a video hand-off.
  - `assets/takes/` is the inbox the hand-off names (`layout::takes_dir`; the note with every
    `generator` template, the session's folder instructions and the skills `video-prompts` and
    `ai-commercial` say so). A file there is a clip's take when its name starts with the clip's
    name and ends there (`clip01.mp4`, `clip01_takeB.mov`; with two clips that fit, the longer
    name wins). Pictures, video and sound count; hidden files, empty files and unfinished
    downloads (`.part`, `.crdownload`, …) do not.
  - `sessions.handoff {id}` and `SessionInfo.handoff` → `SessionHandoff {file?, inbox, clips:
    [{id, title, prompt, notes?, takes}], other_takes, expected, received, new_takes, state:
    waiting|new_takes|complete, status, continue_message?}`; `null` when the session asks for no
    clip and its inbox is empty. `status` is the line for people ("Waiting for your clips (0 of
    6)"), `prompt` is what "Copy prompt" copies, `inbox` what "Reveal folder" shows (made when
    clips are asked for).
  - A take is **new** when it came into the inbox after the session's last message started (the
    later of the file's last change and of when it was put there: the inode's change time on
    Unix, the creation time on Windows). New takes give `state: new_takes` and, once that message
    is over, `continue_message`: the text "Continue with these takes" sends with `sessions.send`
    (the files that came in, and the clips still to come). The message it sends has then seen
    them. Nothing is watched: the state is read from the folder when asked.
- **A picture from a prompt** (hub tool `generate_image {prompt, references?, size?, name?}`;
  `craftcrew_core::generate`, `craftcrew_daemon::generate`). Every agent asks the hub, Claude and
  Codex alike; the hub has the picture made by the one CLI that can, on that CLI's subscription.
  - **The generator is Codex**: installed, signed in with a ChatGPT account, and of a version that
    lists the `image_generation` feature. Each of the three missing is its own error ("No picture
    generator is available on this computer: …"), which names what to do instead (`render_html`,
    `fetch_file`, the prompt in `handoff.md`). `agy` is not used yet.
  - **A task's own Codex run never has the image tool**: `CodexAdapter::build_command` adds `-c
    features.image_generation=false` (what `--disable image_generation` sets; the key, because
    Codex refuses to start for a feature flag it does not know and ignores an unknown key) to
    every run, new and resumed. A picture made behind the hub's back would land in
    `$CODEX_HOME/generated_images`, outside the task, with no log and no count.
  - **One run per picture** (`craftcrew_agents::codex::image_command`): `codex -c
    forced_login_method="chatgpt" exec [-i <reference>]… --json --skip-git-repo-check -C <scratch>
    -c sandbox_mode="workspace-write" <the profile that keeps CraftCrew's secrets out, as for a
    task> [-c mcp_servers.<name>.enabled=false]… -c features.plugins=false
    [-c skills.config=[…]] -c features.image_generation=true -`, the prompt on stdin
    (`generate::generator_prompt`: make exactly one picture with your own image tool, no other
    work, answer with the file's path or `CANNOT: <why>`). It is a task's own command without the
    hub, the exchange folder and the web search, with the image tool on: the command a real run
    made a picture with. The user's own skills, plugins and MCP servers are off as in a task;
    **Codex's own skills (`~/.codex/skills/.system`) stay on**, since its `imagegen` skill is how
    it reaches `image_gen` (the real run read it first; a test holds that nothing under `.system`
    is ever turned off). The cleaned environment of every agent (no API key reaches it), an empty
    folder under `cache/generate/<id>/` as the working root (removed afterwards). One run at a
    time in the whole daemon. 300 s at most (`CRAFTCREW_GENERATE_TIMEOUT_MS`), and it is stopped
    at once when the task that asked ends.
  - **What is checked first** (`Hub::generate`, before anything starts): the mode, decided as a
    media tool that writes a new file in the task's own folders (`Hub::tool_decided` with
    `ToolEffect::Write`: refused in Read only, allowed otherwise), the switch (`images.generate`, or the session's `generate_images`), the prompt
    (1–4000 characters), `size` (`auto`, `square`, `landscape`, `portrait`, a ratio like `16:9` or
    pixels like `1536x1024`: only the shape goes on, as words in the prompt), `name` (a file name
    without extension; `image`), and up to 4 `references`: PNG, JPEG or WebP files of at most
    20 MB inside the task's folders or its material, resolved through links.
  - **The limit per message**: `images.max_per_message` (8), or the session's
    `images_per_message`. The pictures of a message are the `generate_image` audit rows of its
    tasks (the task and those with its `batch_id`). Past the limit each further picture asks the
    user: it is a risky call of a hub tool (`Hub::tool_decided` with `ToolEffect::Risky`), so
    Standard asks (`ApprovalAsk` about the tool, `Subject::tool("generate_image")`, with action
    `generate_image`; "always for this task" lifts the limit for the task; a task without an app
    is asked the same way), Auto refuses without asking, and "Dangerously skip permissions" never
    asks. A limit of 0 asks for every
    picture.
  - **The result**: the file the run made must be a PNG, JPEG or WebP by its own bytes
    (`image_info`) and at most 50 MB; it is **copied** (the CLI's own copy stays) to
    `<assets>/generated/<name>.<ext>` (`layout::generated_dir`; `-2`, … when taken, never over a
    file). `GENERATED.md` beside it gets an entry (file, size, generator and its version, time,
    seconds, the references, the prompt), the audit a row (`generate_image`: task, generator,
    file, prompt, references, size, seconds), and the task the events `Progress` (before the
    generator starts: "generate_image <name>: picture n of this message is being made"),
    `Generated {path, prompt, generator, width, height, n, max, seconds}` and `FileWritten`. The
    answer carries the path, the count and the picture itself (up to 3 MB).
  - **The size is the generator's.** Only the shape is asked for, in words; the pixels are what
    Codex chose (1254 × 1254 for a square in the real run). The answer has the real `width` and
    `height`, `size_asked`, and a note that says so, loudly when the picture did not come in the
    shape asked for (`Shape::fits`). CraftCrew does not crop or scale it: fitting it to an exact
    size is the agent's work in the app (or with `media_run`), where it sees what it cuts.
  - **Errors, each its own**: no generator; turned off; read only; the limit (asked, refused,
    not answered); the plan's limit (`detect_limit` on the run's output, with when it resets; it
    is not recorded as the agent's limit, since the allowance for pictures is not the one for
    tasks); the run said `CANNOT:`; it failed; it ran out of time; it left no file; the file is
    not a picture. None of them leaves a file, a log entry, an audit row or an event.
  - **What a real run showed** (codex-cli 0.171.0 on a ChatGPT plan, docs/SMOKE.md, 2026-12-08:
    one picture in 23 s, exit 0, nothing asked), all of it in one function,
    `craftcrew_agents::codex::image_output`:
    - *No event carries the picture.* The stream had `thread.started`, `turn.started`, two
      `agent_message` items, one `command_execution` (the `cat` of the `imagegen` skill) and
      `turn.completed`: no item for the tool's call, no image data, no rewritten prompt.
    - *The file* was `$CODEX_HOME/generated_images/<thread_id>/exec-<id>.png`, `thread_id` being
      the one of `thread.started`: outside the run's folder.
    - So the picture is the file that **appeared during the run in that conversation's folder**
      (`generate::find_picture`: not there in the snapshot taken before the run, written since it
      started; of several, the one the agent's last message names, else the newest). A copy the
      agent left in the run's own scratch folder counts as well. A path the answer names anywhere
      else is never taken: the answer chooses among the run's files, it does not point to one.
      The file is copied; nothing in the user's `~/.codex` is moved or deleted.
    - Still not seen in a run: a reference (`-i`; Codex's skill says its tool takes pictures
      visible in the conversation), a user who has turned the feature off in their own settings
      (then `-c features.image_generation=true` must turn it on), and a stream without
      `thread.started` (then all of `generated_images` is looked in, where a picture another
      Codex conversation saved in the same minute could be taken).
  - `cargo xtask smoke --generate codex` (`xtask/src/generate.rs`) starts exactly this command
    once against the real CLI and records the command, the events, what `image_output` read from
    them, the pictures that appeared, the lines about a permission and the time in
    `docs/SMOKE.md`. It spends a little of the plan's image allowance: the user runs it, never
    `ci` or an agent. `--generate gemini` records the same for `agy`, with the adapter's ordinary
    command, for the generator that is still to come: `agy` needs the user's sign-in in a
    browser, no run of it has been made, and the capabilities say "not confirmed by a run".
  - Tests use the stand-in `codex` (`craftcrew_testkit::fake_image`, `FAKE_IMAGE`): it writes a
    fixture where the real CLI is said to save and prints the events as they are expected.
- **In the window** (`crates/ui-egui/src/generation_view.rs`; the screens only call it):
  `pictures` draws a card per `AgentEvent::Generated` of a message (and of a crew's steps), with
  "Use as material" (`viewer::use_as_material`) and the viewer on a click; `options` is "Images"
  in the composer's Options (`PromptState.generate_images` / `images_per_message`, sent as the
  `sessions.send` params of the same names only once chosen, taken back from
  `SessionSettings`; the defaults are `images.generate` and `images.max_per_message`);
  `approval_title` words the approval of action `generate_image`; `capability` is the row of an
  agent in Settings › Subscriptions; `handoff` is the card of `SessionInfo.handoff`, whose
  "Continue with these takes" sends `continue_message` as `{id, prompt}` (the daemon keeps the
  session's agent, apps and mode). `generation_view::maker` says who makes the pictures: the
  daemon runs Codex unless Codex's row says no (`UiState.capabilities`, from
  `DoctorReport.capabilities`); another agent's "yes" is shown in its row and never used.
- **The texts follow the probe.** Nothing an agent or the user reads says that CraftCrew cannot
  make a picture where it can, or that it can where it cannot:
  - `daemon::generate::maker` is who makes pictures now (`None` with `images.generate = false`);
    the CLI is asked at most every 30 s for this, since every list of templates and every message
    sent with one needs it. `generate_image` itself asks anew each time.
  - `templates::note(t, who, first, making)`: for a `generator` brief, `Making {pictures:
    Some(Pictures {by, per_message})}` tells the agent that stills are made here (by whom, how
    many a message, to read the skill first, to hand a still over when the tool cannot) and that
    clips, music and voices never are; `Making::default()` (no generator, turned off for the
    session, a read-only message, a task without an app) tells it to hand everything over. The
    hand-off lines (`handoff.md`, `assets/takes/`) are in both.
  - `TemplateInfo.generator_note` (`templates::generator_note`) is the same for people: the
    picker shows it under a generator template, `craftcrew templates list` as its footnote and
    `templates show` in its head.
  - The skill `image-generation` (any app): when to generate and when to build, the call,
    the limit, no text, logo or real product in a picture, never a key, and the order of things
    to do without a generator (`render_html` or the apps, stock through `fetch_file`, the prompt
    in `handoff.md`). `video-prompts`, `ai-commercial`, `product-scenes`, `storyboard`,
    `graphic-design`, `ad-creative` and `ugc-video` name it; `product-scenes` and `storyboard`
    bring it (`COMPANIONS`). A test in `skills.rs` forbids the sentences that said CraftCrew
    makes no picture.
  - `prompts/agent.md` names `generate_image` under "Material that makes it better" and has
    the rule "Never a key": no key or token of an AI service is asked for, read or used, and no
    such service is called by hand.
## Reading image files

The hub's `image_info {paths: [..]}` (`craftcrew_core::image_info`): what image files are, so an agent
checks its exports and the user's material ("exact pixel size, sRGB, 300 ppi, under 500 KB") without a
shell tool, which `standard` mode does not give it. Per file `{path, width, height, format, mode, bits,
ppi, icc, alpha, bytes}`, a JPEG also `subsampling`, and `orientation` (the EXIF number) when a viewer
turns the picture; `width` and `height` are the pixels as stored. Read from the header in Rust, with a
few small reads however large the file is and no other program: PNG (`IHDR`, `pHYs`, `iCCP`, `sRGB`,
`tRNS`), JPEG (the frame header, JFIF, EXIF, the ICC segments), WebP (`VP8 `, `VP8L`, `VP8X`), TIFF (the
first directory; BigTIFF is refused), GIF, PSD/PSB (the header and the resolution and profile
resources), AVIF and HEIC (the primary item's `ispe`, `clap`, `irot`, `pixi`, `colr`). `icc` is the
embedded profile's own description, or what the file says without one, marked so (`sRGB (tagged, no
profile)`), or `null`; nothing is assumed for an untagged file. A camera RAW file is refused by its
extension (its header holds a preview). `paths` are files or folders (a folder: its images in name
order, subfolders included, hidden names and links left out), at most 500 files in one answer; each
must be, after links and `..` are resolved, inside the workspace or one of the task's material folders
(`HubBackend::material_folders`), otherwise the call is refused and nothing is read. A file that is not
an image is an entry with `error`. It changes nothing, so it is allowed in every permission mode,
`read` too, starts no app and asks no approval; it needs no app, so a task without apps (a session's
coordinator) has it too.

## Batch work on image files

One operation on many image files without an agent per file (`craftcrew_proto::images`,
`craftcrew_daemon::images`): the daemon runs the installed official command line program of an app
over a list of files and writes new files into the task's folder. It has three doors, all with the
same parameters (`ImagesBatch`): the hub tool **`images_batch`** (offered to a task without apps
too, like `image_info`), the IPC method **`images.batch {batch, permission?}`** → `ImagesBatchDone`
behind `craftcrew images convert|resize|develop|actions <INPUT…>`, and the recipe step
**`kind = "images"`** (recipes `convert-folder`, `resize-folder`). `magick`, `sips` and other
programs are not used.

| `op` | program, once per input | its parameters |
|---|---|---|
| `convert` | `photocraft-cli convert [--format EXT] [--quality N] <IN> <OUT>` | `format` (needed), `quality` |
| `resize` | `photocraft-cli run <IN> --cmd <ID> --params <JSON> --out <OUT>` | `long_edge`, or `width` and/or `height` with `fit` (`fit` \| `fill`); `enlarge`; `format`, `quality` |
| `develop` | `lightcraft-cli render <IN> -o <OUT> [--preset ID] [--settings FILE] [--size N] [--quality N]` | `preset` or `settings`; `long_edge`; `format` (default `jpg`), `quality` |
| `actions` | once for all: `photocraft-cli batch --actions <FILE> --in <DIR> --out <DIR> --error-log <FILE>` | `actions` (needed), `action`; `format`, `quality` |

Every batch also has `inputs` (files, or folders: the images of a folder itself, hidden names and
links left out; at most 2000 files) and `out`, a plain folder name. A parameter of another
operation, an unknown one, or two ways to say one thing are errors (`ImagesBatch::check`), so a
mistaken call does nothing instead of something else.

- **Resize** is PhotoCraft's Fit Image (`file.automate.fitImage {width, height, dontEnlarge}`): a
  longer side is a square frame, one side given is a frame whose other side is 30 000 px. `fill` is
  `image.crop {x, y, width, height, targetWidth, targetHeight}`: the largest area of the frame's
  proportions, from the middle, worked out from the picture's own size (`image_info`), resampled to
  the frame. Without `enlarge` nothing is enlarged: a picture smaller than a `fill` frame keeps the
  frame's proportions at the size it has.
- **Nothing starts before everything is known** (`images::plan`): the parameters, every input (it
  exists and, after links and `..` are resolved, is inside the workspace or the task's material
  folders), the settings or actions file, and the program. The program is the one of the app's
  installed version (`official::cli`, as for the official MCP servers); without it the error names
  `craftcrew install-cli <app>` and nothing runs. The user's own batch and a recipe step make no task
  either while the parameters are wrong or the program is missing.
- **Where it writes.** Only `<results>/<out>/` of the task (`HubTask::results`: the task folder, in a
  session the message's results folder). The program writes into a working folder there
  (`.work-…`, removed afterwards); a finished file is then given its name, `<stem>_<w>x<h>.<ext>` with
  the size read from the written file (`<stem>.<ext>` when its header does not say it). The name is
  taken with a new empty file first (`create_new`) and then filled by a rename, so two results never
  share a name and nothing is replaced: a taken name gets `-2`, `-3`, …
- **Failures.** An input that fails is a row of the result with the program's last words and a line
  of `errors.txt` in the results' folder; the others go on. A batch that wrote nothing is an error
  for the agent and a failed task for the user's own. For `actions` the inputs are linked (or
  copied) under numbered names into a folder of their own, since the program works on a folder and
  two inputs may share a name; each result goes back under its input's name, and the program's own
  error log gives the reasons.
- **Permissions** (`Hub::images_batch`, decided as every hub tool without an app is, `Hub::tool_decided`):
  refused in `read`; `convert`, `resize` and `develop` write new files in the task's own folder and
  pass in `standard` and `auto`; `actions` can run any command of the app, so it asks in `standard`
  (an approval about the tool, `Subject::tool("images_batch")`, action `images_batch.actions`, with
  the batch's own summary as the question), is refused in `auto` and passes in
  `dangerous`, which also reads outside the task's folders (the results stay in the task's folder in
  every mode). The user's own batch and a recipe step are tasks with a mode of their own and go
  the same way.
- **While it runs.** A few inputs at a time (half the processors, four at most). Each written file
  is a `FileWritten` event; `AgentEvent::Progress {text: "images resize: 12 of 40 files", done,
  total}` at most once a second; cancelling the task stops the programs that run and keeps what was
  written. One audit record per batch (`images_batch`: the operation, the counts, the folder, the
  program, the time). No app window is started.
- **The user's own batch** is a task (`kind = app_command`, the app whose program does it, no
  agent) that ends `done` when a file was written (its text is the table), `failed` otherwise.
  `craftcrew images` waits for it, prints a row per file, and ends with exit code 5 when a file
  failed or the batch was cancelled.
- The argument forms come from the programs' own `--help` and command lists (PhotoCraft 0.23.1,
  LightCraft 0.21.1). In the tests `fake-craft` stands in for both programs
  (`craftcrew_testkit::fake_craft::images`).

## Media tools: the dependency registry

The media tools (cutting, captions, audio, exports) are FFmpeg driven by a Python tool pack. What they
need is one table, the dependency registry: rules in `craftcrew_core::deps` (no I/O), detection in
`craftcrew_daemon::deps`, types in `craftcrew_proto::deps`. **Media programs are found only through
the registry**: no other code looks for `ffmpeg`, `ffprobe`, `python` or `whisper` (`media.info` and
`media.poster`, the narrator's MP3 → WAV and `transcribe` all ask it). The daemon gives
`deps::find(d, id) -> Option<Found {path, version}>`, `deps::ffprobe(d)`, `deps::status(d, id)` and
`deps::media_path(d)`, the `PATH` every media process is started with.

| id | Needed for | Counts as there when |
|---|---|---|
| `ffmpeg` (with `ffprobe`), required | every media tool | version 6.1 or newer and every filter and encoder in `REQUIRED_FILTERS` / `REQUIRED_ENCODERS` is in its own `-filters` and `-encoders` listings, with `ffprobe` beside it |
| `python`, required | running the tool pack | `--version` says 3.10 or newer |
| `ffmpeg-skill` 4.40.11, required | the tools themselves | `mcp/server.py` in `~/.craftcrew/tools/ffmpeg-skill/<version>/`, or in the folder `CRAFTCREW_FFMPEG_SKILL` names |
| `whisper`, optional | captions from speech | `whisper-cli` (or `whisper-cpp`) is a program |
| `whisper-model`, optional | the same | a `ggml-*.bin` in `~/.craftcrew/tools/whisper/` or `~/.cache/whisper.cpp/` |
| `caption-font`, optional (macOS, Linux) | the default face of captions and titles | `DejaVuSans.ttf` in a fonts folder |
| `homebrew`, macOS only | installing the rows above | `brew` in a Homebrew prefix |

- **A capability check, not a file check.** Homebrew's plain `ffmpeg` has no `drawtext`, `subtitles`
  or `vidstab*`, so it reads `incomplete` and the row names what is not in it; only a build with
  everything (Homebrew's `ffmpeg-full`) reads `ok`. States: `ok`, `missing`, `too_old`, `incomplete`,
  `unknown` (found, but its answer could not be read: never reported as missing).
- **Where programs are looked for**, the first usable one winning: the exact program a variable names
  (`CRAFTCREW_FFMPEG`, `CRAFTCREW_FFPROBE`, `CRAFTCREW_PYTHON`, `CRAFTCREW_WHISPER`,
  `CRAFTCREW_WHISPER_MODEL`, `CRAFTCREW_CAPTION_FONT`, `CRAFTCREW_FFMPEG_SKILL`, `CRAFTCREW_BREW`);
  `~/.craftcrew/tools/<tool>/`; `<Homebrew prefix>/opt/ffmpeg-full/bin` (keg-only, never on `PATH`);
  the daemon's `PATH`; the Homebrew prefixes' `bin`; the usual install folders. A daemon started from
  the Dock has only `/usr/bin:/bin:/usr/sbin:/sbin`, which is why `PATH` alone is not enough. The login
  shell is asked for its `PATH` only when a program is not found without it (a slow profile makes that
  question take seconds), once per daemon. Apple's `/usr/bin/python3` stub is not run unless the
  command line tools are installed (it would open their install prompt).
  `CRAFTCREW_DEPS_SEARCH=<folders>` replaces `PATH`, the shell's `PATH` and the usual folders (empty:
  none); the tests set it so they never find what is really installed.
- **Kept and refreshed.** What was found is kept for the daemon's life. `deps.check` looks again; a
  row that was not usable is looked for again when it is asked for 30 s later, and one whose file is
  gone at once.
- **IPC and CLI.** `deps.list` (from what is kept), `deps.check {ids?, deep?}` (`deep` also runs the
  tool pack's own `_contract.py doctor --json`, asks Homebrew its version and whether whisper starts);
  both give `[DepStatus {id, title, purpose, optional, state, path, version, lacking, problem, recipe,
  checked_at, deep}]`, where `recipe` is how the row would be installed on this system (a package
  manager command, a command for a terminal, a checked download, or advice). `craftcrew deps`,
  `craftcrew deps check [ID…] [--deep] [--json]` (exit code 1 when a required row cannot be used);
  `craftcrew doctor` has a "Media tools" part (`DoctorReport.deps`).
- **Installing what is missing** (`craftcrew_daemon::deps::install`; hard rule 4: first the plan,
  then the user's yes, then the work, with its steps shown). `deps.prepare {ids}` gives `DepPlan
  {ids, steps, commands, size, needs_admin, opens_terminal, warnings}` and runs nothing but detection;
  `deps.install {ids}` plans again and runs the steps in order (`homebrew`, `ffmpeg`, `python`,
  `ffmpeg-skill`, `whisper`, `whisper-model`, `caption-font`), one install at a time, and gives one
  `DepInstalled {id, ran, opened_terminal, log, error, status}` per step. A recipe is one of four kinds:
  - a package manager command CraftCrew runs itself (`brew install ffmpeg-full`, `winget install …`,
    `scoop install …`): none asks for a password;
  - a command opened in a terminal window the user sees (anything with `sudo`, Homebrew's own
    installer): CraftCrew never types a password and does not wait for the window; the row is checked
    again by the user. `CRAFTCREW_TERMINAL=<program>` is started with the command instead;
  - a download with `curl` (https only, never more than a little over the pinned size) whose SHA-256
    is checked before anything is unpacked: `ffmpeg-skill` 4.40.11 from the npm registry into
    `~/.craftcrew/tools/ffmpeg-skill/4.40.11/` (unpacked beside it and swapped in whole), whisper.cpp's
    `ggml-base.bin` (148 MB, pinned to a commit of its repository) into `~/.craftcrew/tools/whisper/`.
    A download that differs is thrown away;
  - advice only, which is never a step (the plan says what the user can do).
  A row that needs Homebrew is not a step while Homebrew is missing: the plan says so and never adds
  Homebrew's installer by itself; `homebrew` is asked for by name. Each step pushes `Push::Dep(DepProgress
  {id, step, done, total})` (the installer's current line, the bytes downloaded), writes
  `~/.craftcrew/logs/deps/<id>-install.log` and one audit row `dep_install {id, kind, command, success,
  opened_terminal, log}`, may take 60 minutes (`craftcrew_proto::deps::STEP_MINUTES`: the daemon
  stops a step by it, and the terminal and the window wait for `deps.install` by the same number,
  `install_wait(steps)`, a minute more for each step, so the daemon's own answer about a slow step
  is what they show; both say the limit before the user agrees), and ends with the row detected again: a step that
  "worked" while the row is still not `ok` is an error. A failed step changes nothing and gives the
  installer's last lines. `craftcrew deps install <ID…|--missing> [--yes] [--json]` shows the plan, asks
  once and prints the steps as they happen.
- **Settings › Media tools** (desktop app, `crates/ui-egui/src/media_tools_view.rs`,
  `MediaToolsState`; the Settings screen only calls `media_tools_view::show`, above Health). A row per registry
  row: what it is for, its state (Installed, Missing, Too old, Incomplete, Could not be checked;
  an optional one that is missing reads "Not installed"), the version and path found, what an
  incomplete one lacks, and **Install**, whose hover says the exact command, its size and that
  nothing runs before the user confirms. **Install all missing (N)** takes every row that is not
  `ok` and has something to run. Both first ask `deps.prepare` and show the answer in the group:
  the steps, "CraftCrew will run exactly this:" with each command as text that can be selected, the
  size, whether a terminal window or the administrator password comes into it, and the plan's
  warnings; only **Install now** sends `deps.install` (on a connection of its own that waits as
  long as the daemon lets the plan's steps take, `DaemonLink::call_patiently`; the steps arrive as `Push::Dep` over the link's
  connection and are shown beside a spinner: "Installing FFmpeg (full build): … (step 2 of 3)").
  Each row then says how it went: "Installed.", that a terminal window is open, or the
  installer's error as text that can be selected with the log's path. **Check tools again** is
  `deps.check` (its own name: "Check again" on the same screen, in Subscriptions and Health, asks
  the agents' CLIs and the apps). A row's button is "Install" to the eye and "Install <row's
  title>" to a screen reader, so no two controls of the screen share a name and do different things. The requests are `Action::Deps(DepsCall)` and the answers `LinkEvent::Deps(DepsEvent)`.
  Under the rows is the group's one setting, **Stop a background media job after** (`[media]
  job_minutes`, 1 to 1440 minutes, saved through `config.set` when the field is left).
  The sample state (`--demo`) shows its own rows and their plan and installs nothing.
- **A message that needs what is missing.** `skills::REQUIRES` (beside `COMPANIONS`) says which
  built-in skills need which registry rows. The media tools (`skills::MEDIA_TOOLS`: `ffmpeg`,
  `python`, `ffmpeg-skill`) are needed by a skill whose `SKILL.md` sends the agent to
  `media_tools` (`video-editing`); a skill that works in an app and only measures its export
  with `probe` is not in it, and the hub says what is missing when that call comes. Speech to
  text (`skills::SPEECH`: `ffmpeg`, `whisper`, `whisper-model`, what the hub's `transcribe` runs
  with) is needed by a skill one of whose steps is `transcribe`: `video-editing`,
  `talking-head-edit`, `captions`, `shorts-cutdowns`, `youtube-package`, `broll-cutaways`. A test
  holds the table to the `SKILL.md` files; `voice-over` and `ugc-video` name `transcribe` for a
  case only and are listed in that test as such.
  `sessions.send` looks at the message's skills (or the session's) and its template's: when a row
  they need is `missing` or `too_old` (`deps::lacking_for`), the answer says so in `warnings`
  ("the skill captions needs speech to text, and on this computer … is missing: the agent cannot
  get the words of a recording with `transcribe` until that is installed. Install it in Settings ›
  Media tools, or with `craftcrew deps install …`"; "the media tools", or both, when those rows
  are the ones lacking) and lists the rows in
  `SessionSent.missing_deps`, before the task's agent starts. The message is still sent (the user
  may want the plan, and the agent is told the same by the hub); a `talk` message is not warned
  about. The CLI prints the warning on stderr; the desktop app shows it above the chat with an
  **Install** action (`media_tools_view::session_note`) that opens the confirmation in Settings ›
  Media tools.
- **The user's own copy of the tool pack.** `[media] skill_dir` in `config.toml` (or
  `CRAFTCREW_FFMPEG_SKILL`) names a folder used instead of the pinned copy, e.g.
  `~/.claude/skills/ffmpeg-skill`; CraftCrew only reads it. A folder without `mcp/server.py` reads
  `missing` (it is not replaced by the pinned copy behind the user's back).

## Media tools: the media engine

No agent can run a media program itself (Claude has no Bash, `agy` refuses a shell, skills carry no
scripts). The hub does it for them, for every agent, in every mode, with or without an app:

- **Three hub tools** (`craftcrew_core::media`), also for a task without apps:
  `media_tools {tool?}` lists every tool of the tool pack in one line with its role (`reads`,
  `looks`, `writes`), or gives one tool's arguments (its input schema) and examples;
  `media_run {tool, arguments, background?}` runs one; `media_job {id, wait_seconds?}` reads one
  that was started in the background. The pack is `ffmpeg-skill` (probe, check, look, cut, fit,
  caption, audio, loudness, graphics, export, render and about thirty more).
- **The engine** (`craftcrew_daemon::media`) is the pack's own MCP server, one per task, started on
  first use as `<python> -B <tool pack>/mcp/server.py` in the task's folder (in a session: the
  session's) and stopped with the task (`McpProcess`: its own process group, § How CraftCrew talks
  to the ArtCraft apps); none is started for a task that has ended. Its environment is the agents' (no API keys), with `PATH` from the
  dependency registry (`deps::media_path`), `FFMPEG_SKILL_ROOTS` (the task's folders, the material
  and the workspace), `FFMPEG_SKILL_TIMEOUT` (9 minutes per FFmpeg run), `FFMPEG_SKILL_MCP_FULL=1`
  and `PYTHONDONTWRITEBYTECODE=1`. A call may take 10 minutes and is given up when the task is
  cancelled. `CRAFTCREW_MEDIA_SERVER` names a program started instead (the tests'
  `fake-ffmpeg-skill`).
- **Paths are the hub's to check**, before the server hears of the call: the pack's schemas do not
  say which argument is a path, so an argument in `media::OUTPUT_KEYS` (or `write_…`, `…_out`) is
  written, one in `media::INPUT_KEYS` is read, and any other absolute path is read. A relative path
  of a listed argument is taken from the task's folder and sent absolute. A raw `argv` is refused
  (it cannot be checked). A tool that writes and is given no `output` would write next to its
  input: when that input is not in the task's folders, the call is refused and asks for `output`.
  A `look` without `output` goes to `<task>/screenshots/NN-look.png` and comes back as images.
- **The policy** (`Policy::tool` through the hub's one gate, `Hub::tool_asked`; a tool without an
  app; the strictest mode of the task's apps, a task without apps: its own):

  | Mode | Reads (`probe`, `check`) | `look` into `screenshots/` | A new file in the task's folders | Over a file, or outside the task's folders | Reading outside the task's folders, the material and the workspace |
  |---|---|---|---|---|---|
  | `read` | allowed | allowed | refused | refused | refused |
  | `standard` | allowed | allowed | allowed | risky: the user is asked, and the call waits | refused |
  | `auto` | allowed | allowed | allowed | refused | refused |
  | `dangerous` | allowed | allowed | allowed | allowed | allowed |

  In `dangerous` nothing is fenced (no `FFMPEG_SKILL_ROOTS`, a raw `argv` is taken), and every call
  is in the audit. A risky call in `standard` is an approval with the media tools as its subject
  (§ Permission modes › Hub tools without an app): the question names the file ("media tool `cut`:
  it would write over the existing file …"), the action is `<tool>.<risk>` (`cut.overwrite`,
  `cut.files`), so "always for this task" covers the same tool and the same kind of risk. What the
  user allowed is what is done: a tool of the pack replaces a file only when told to, so a call the
  user allowed to write over a file that is there is sent with `overwrite: true` (`media::Checked::
  approved`, where the tool takes that argument) and the user is not asked again for the agent's
  second try. In `dangerous` nobody was asked and nothing is added: the tool's own "exists; pass
  --overwrite" stays the caller's to answer. An
  output the user allowed outside everything the server may touch has its folder added to that
  task's `FFMPEG_SKILL_ROOTS` (the server is started again with it); the hub still checks every
  later call.
- **What a call leaves:** `ToolCall` and `ToolResult` events as for every hub tool; a `FileWritten`
  event per file the call wrote (the outputs its arguments named and the files its answer names,
  when they are new); one audit record `media_run {tool, mode, fenced, role, ok, files}` per call
  that is not a plain reading.
- **A missing dependency** (FFmpeg, Python or the tool pack, by the registry) is a sentence for the
  agent (what is missing, that the user installs it in Settings › Media tools or with `craftcrew
  deps install --missing`, and not to try another way) and, once per task, an `Error` event of the
  task for the user.
- **Background jobs.** One call ends after 10 minutes (the answer then says to use the
  background). `media_run {…, background: true}` on a tool that writes is checked and decided as
  any call (a risky one waits for the user first), then started on **a server of its own**
  (`craftcrew_daemon::media::start`) and answered at once with `{job: "m1", state: "running",
  outputs, next}`; a tool that only reads or looks answers at once either way. The job may take
  `[media] job_minutes` (120; its server's `FFMPEG_SKILL_TIMEOUT` is a minute less), and a task
  has at most two running at once. `media_job {id, wait_seconds?}` waits for its end (30 s
  unless said, at most 600) and answers `running` with the last progress line, or a line about
  the job (`state` `done` or `failed`, `elapsed_s`, `files`) followed by what the tool said; a
  job that got to no answer (out of time, its server lost) is an error with the reason. It only
  reads, so it works in every mode.
  - What the server says about how far it is becomes the task's `AgentEvent::Progress`
    ("media export (job m1): 42% (encoding)", at most one in two seconds), between "started in
    the background" and "finished" / "failed: …". When the job ends, the daemon itself records
    the `FileWritten` events and the audit record (`media_run {…, job}`), whether or not the
    agent asks again.
  - **Jobs end with their task.** When the task ends or is cancelled (`media::end`), and when
    the daemon stops (`media::stop_all`), each running job's server is stopped at once with its
    process group. A task that was cancelled says so itself; one that ended while its job still
    ran gets an `Error` event saying the file was not made. The tool's description and the hub's
    instructions tell the agent to wait for a job before it finishes.
- **Known limits:** a side file a tool names after one of its inputs (not after its output) may
  land next to that input, inside the folders the server may touch. A background job does not
  outlive its task, so in a session a render must be waited for in the message that started it.

## Folders

- `~/CraftCrew/` — the user's workspace: `tasks/<id>/` (the agent's working folder, results,
  screenshots), `sessions/<id>/` (one folder per session, sorted into `<app>/v<K>/`, `assets/`, `exchange/`, `work/`, `screenshots/`), `exchange/` (the
  exchange folder for files transferred between apps), `narration/` (`craftcrew tts say`).
- `~/.craftcrew/` — internal: `config.toml`, `craftcrew.db`, `craftcrew.sock`, `bin/` (official
  `<app>-cli` on macOS), `apps/` (Linux, Windows: portable installs `apps/<app>/<version>/` with
  `craftcrew-install.json`, and `apps/<app>/current` naming the version in use; `docs/APPS.md` ›
  Portable installs; builds from source as `apps/<app>/<version>-src/`), `src/` (the clones apps are
  built from, `craftcrew_craft::source`: `git clone`, the release's tag, `cargo build --release
  --locked`; `docs/APPS.md` › Building from source), `logs/build/` (`<app>-<version>.log` of each
  build), `tokens/` (0700: control channel tokens and the ElevenLabs key, files 0600), `old-versions/` (previous `.app`s for rollback), `cache/` (downloads, voice lists, and `posters/`: the pictures `media.poster` makes of videos), `logs/`,
  `prompts/`, `recipes/` and `skills/` (the user's own), `tools/` (what CraftCrew downloads for the media tools: `ffmpeg-skill/<version>/`, `whisper/`; § Media tools). For tests the root is changed by `CRAFTCREW_HOME` (and `CRAFTCREW_WORKSPACE` for `~/CraftCrew`). `CRAFTCREW_PLATFORM=<os>-<arch>` (`linux-x86_64`, …) makes releases be read for another platform (`craftcrew_craft::releases::host_platform`; the CLI tests set `macos-aarch64`, so they read the same on Linux).
- `config.toml` says when it is wrong (`craftcrew_proto::settings::SettingsHealth`, the daemon's
  `settings` module). A setting it does not know is accepted (a newer version may have written
  it) but named, with the nearest known one (`config::unknown_settings`, `config::nearest_key`):
  in `doctor` (`DoctorReport::settings`), in the daemon's log once per change, and in the answer
  of `config.set` (`unknown`). A file that cannot be used (it does not parse, or a known setting
  has an invalid value) starts no task: the scheduler says so once (log, `Push::Settings`),
  `doctor` carries the reason and the number of tasks that wait, and the tasks start when the
  file is fixed (the scheduler looks every 500 ms). A task's bridge (`craftcrew mcp --task`)
  waits for one tool call `approval_timeout_s` plus the 11 minutes an app call may take, read
  when the bridge starts.
- **What is kept, and for how long** (`craftcrew_core::retention`, the daemon's `history`
  module). By default everything is. `[history] keep_events_days` and `keep_days` (0: for good)
  make the daemon clean up once a day: the scheduler looks at the settings when it starts and
  every ten minutes, and `cache/history-pruned` holds when it last ran, across restarts.
  `history.prune {older_than_days, dry_run}` (`craftcrew history prune --older-than <DAYS>
  [--dry-run]`) does it once with one number for both and answers `PruneReport`
  (`craftcrew_proto::history`). What goes: events older than the first number, except those of
  a task that has not ended (`queued`, `running`, `waiting_approval`, `limited`) and of each
  session's last message (the session's newest task, or every task of the crew that did it:
  `repo::mark_kept_tasks`, the same rule as `sessions::message_key`); and, older than the second,
  `app_command` tasks (their events and approvals go with them), the files `prompts/<id>.*` of
  tasks that ended or are gone, and stored command lists beyond the newest five of an app
  (`KEEP_CAPABILITY_VERSIONS`; the installed version's always stays). What never goes: the audit
  (its triggers refuse a delete), a task's row (prompt, answer, error, usage), anything in the
  workspace. Rows go in steps of 20 000 so the one connection is free between them. The file
  shrinks: a database made by this version has `auto_vacuum = INCREMENTAL` (`Db::open` sets it
  before the first table) and gives pages back on `PRAGMA incremental_vacuum`; an older one is
  rebuilt once with `VACUUM`, the first time a cleanup removes something, which also turns that
  on. No migration: the schema is as it was (number 023 is not used).
- **The audit shows when it was tampered with** (migration 024, `repo::audit`). Its two triggers
  refuse an update and a delete ("the audit is append-only: a row cannot be changed" /
  "… deleted"), and every row written since carries `prev_hash`, the hash of the row before it,
  and `hash` = SHA-256 of `prev_hash`, `ts`, `action`, `task_id` and the stored text of the
  details (each with its length); the one row of `audit_head` holds the newest row's id and
  hash, and both are written in one transaction (`insert_audit`: the caller's, or its own
  `BEGIN IMMEDIATE`). `audit.verify` (`craftcrew audit --verify`, exit code 1 when it does not
  hold; `repo::verify_audit` → `craftcrew_proto::audit::AuditVerify {rows, chained, broken: {row,
  what}}`) follows the rows from the first to the last and names the first place that breaks: a
  row whose content does not match its hash, a row that does not follow the one before it (one
  between them was removed), a row without a hash after chained ones, an end that is not the
  one `audit_head` names (the newest rows removed, or all of them). Rows from before the
  migration have no hash: they are read as before, and the first row written after them carries
  the hash of all of them in order, so one of them changed or removed later shows at that row.
  It shows a change made around CraftCrew by someone who drops the triggers; it has no secret,
  so whoever rewrites every hash and `audit_head` afterwards is not caught.
- **Migration numbers** are given out to work merged one branch at a time (021 to 025 in this
  round, of which 021, 022 and 024 are used), so one can arrive after a later one: `Db::migrate`
  runs every migration the database has not run (by its row in `schema_migrations`), in order,
  not only those past its newest.
- `daemon.log` is put aside as `daemon.log.1` (over the one before) when it reaches 10 MB
  (`craftcrew_daemon::rotate_log`, `LOG_MAX_BYTES`): when the daemon or the CLI that starts it
  opens the log, and between two records while the daemon runs. What the daemon process prints
  to stderr itself (a panic) goes to the file it was started with.
- `tasks.list` is one query with its filters (`state`, `app`, `batch` as a prefix, `parent`) and
  its limit (default 100, at most 10 000) in it (`repo::list_tasks`), and `approvals.list {all}`
  one join of approvals and tasks (`repo::all_approvals`): neither reads the whole history.
- Before the rename the tool was Orkestar (`~/.orkestar`, `~/Orkestar`, Serbian folder names). The
  first time CraftCrew starts without overrides it moves that data once (`craftcrew_core::legacy`):
  folders renamed, paths in the database rewritten (the append-only audit keeps the old ones). It
  refuses while the old `ork daemon` still answers.

## Stack (Rust, edition 2024, rust-version 1.95, resolver 3)

- CLI: `clap` (derive). Errors: `thiserror`. Logging: `log` + `env_logger`.
- `serde`, `serde_json`; config and recipes in **TOML** (`toml`, `toml_edit`).
- Storage: `rusqlite` (feature `bundled`). Concurrency: `std::thread` + channels (no tokio).
- Time: unix ms without a date crate; only reading the subscription limit reset time
  ("resets 3pm (Europe/Belgrade)") uses `jiff`, for its time zone database.
- Processes: `std::process::Command` + `process_group(0)`; killing the group and `statvfs` via
  `rustix` (safe API). `Info.plist` via `plist`.
- Network: the control channel over `std::net::TcpStream` (loopback only); GitHub releases,
  downloads and ElevenLabs via the system `curl` (no TLS crates), except Edge TTS synthesis over
  `wss`: `tungstenite` + `native-tls` (macOS Security.framework); DMGs via `hdiutil`. Audio: MP3 → WAV by
  FFmpeg when the dependency registry has one, else the system `afconvert` (macOS).
- IPC: JSON lines over a local socket, the same protocol on every platform; the transport is behind a small interface (`craftcrew_ipc::transport`: `Stream` with `Read + Write`, clones, `shutdown`, a write timeout; `Listener` with a non-blocking `accept`). Unix: the socket file `~/.craftcrew/craftcrew.sock` (0600, at most 103 bytes). Windows: an AF_UNIX socket on the same file (Windows 10 1803 and newer) through the crate `uds_windows`, which has `std`'s API (timeouts, `shutdown`, clones; no `unsafe` of ours); the file sits under `%USERPROFILE%`, whose permissions keep other users out. Named pipes (`interprocess`) were used before and never worked: in non-blocking mode a read with no data waiting (`ERROR_NO_DATA`) came back as the end of the stream, so every connection closed at once. The daemon's lock (`craftcrew.lock`) uses `std`'s file locks (`flock` / `LockFileEx`). Checked for Windows only by building: `cargo xtask check-windows` (clippy for `x86_64-pc-windows-gnu`); nothing has run there. MCP: hand-written JSON-RPC 2.0 over stdio, modeled on
  `vectorcraft/crates/mcp`.
- UI: `eframe`/`egui` 0.36 + `craft-ui` (same git rev as in vectorcraft), `egui_extras`,
  `egui_kittest`; the CraftCrew app's own control channel `--control <port>` with
  `ui.screenshot`, modeled on the Craft apps.
- Quality check: `cargo xtask ci` = fmt + `layers` + `no-api` + clippy `-D warnings` + tests
  (`--no-fail-fast`); every step runs, and the end lists each step's time and the failed tests,
  each with the place of its panic, the first lines of what it said and how to run it again.
  `-p <crate>` narrows clippy and tests to that crate. Two whole runs on one machine wait for
  each other (`/tmp/craftcrew-ci.lock`).
- The window's control channel (`crates/ui-egui/src/control.rs`, served on 127.0.0.1 by
  `apps/craftcrew-app/src/control_server.rs`), one JSON object per line: `ui.state`,
  `ui.set {screen, task}`, `ui.prompt`, `ui.click`, `ui.move`, `ui.wheel`, `ui.resize`, `ui.focus`,
  `ui.screenshot {path?, data?}`; for the keyboard `ui.key {key, modifiers?}` (a key pressed and
  released, named as egui names it: `N`, `1`, `Enter`, `ArrowDown`, `Escape`, `Comma`, `Period`;
  modifiers `command` (⌘ on a Mac, Ctrl elsewhere), `ctrl`, `shift`, `alt`, as a list or joined
  with `+`) and `ui.text {text}` (typed into whatever has the keyboard; line breaks are dropped,
  Enter is a key); `ui.notify {tone?, text, details?}` shows a notice (`ok`, `info`, `error`).
  `ui.view {paths, index?, compare?}` opens the picture viewer on those files (`compare`: `side`
  or `slider`, with the version or picture before the shown one; an empty list closes it), and
  `ui.state` has `viewer` (`path`, `index`, `count`, `compare`) while it is open.
  `ui.screenshot` is answered once a frame is presented; a window that draws none (hidden,
  minimized, the screen locked) is answered by the server's own thread with an error after 8 s,
  every other request after 60 s.
- **How far long work is, in the window** (`crates/ui-egui/src/progress.rs`, `running.rs`,
  `health.rs`). A view keeps one `AgentEvent::Progress` per run of them (`progress::push` for an
  event that arrives, `progress::collapse` for a task or session as loaded): an hour-long export
  reports about 780 times and is one line of the activity. The line of a working message
  (`progress::Line`, drawn by `progress::show`) says what the agent does now (the followed job's
  text while its report is the task's last event, else its last step), the steps so far, the
  elapsed time, and a bar (an accessibility node with the role of a progress indicator and the
  fraction as its value) when the report has `done` and `total`; a crew's line is
  `sessions_screen::crew_line`. `Line::told` adds what the daemon tells of the message
  (`SessionSummary.progress`, the session's last message only): the open parts in
  `MessageProgress`'s own words, a stalled one marked. A crew whose step works again after its
  answer shows the line above the earlier answer. `UiState.jobs` keeps the job each working task
  is in for the sidebar's list (`running::rows`, the popover `running::POPUP`); a row leads to
  `open_session` or to the task. `health::Health` is `doctor`'s `settings`, `narration`, API
  variable names, the user's own MCP servers and `deps`, with `Push::Settings` applied since;
  `Health::findings` words them and `health::card` draws Settings › Health (the media tools get
  one line there: their rows and installs belong to Settings › Media tools). The Stop button of a
  message sets `Dialog::StopMessage` as the shortcut does.
- The window's shortcuts, with ⌘ on a Mac and Ctrl elsewhere (`crates/ui-egui/src/shell.rs`
  `shortcuts`; how they, the file manager's name and "this Mac" are written per platform is in
  `crates/ui-egui/src/platform.rs` only): N a new session, K the search (↑/↓ move through the
  results, Enter opens one), 1–8 the screens in the sidebar's order, `,` the settings, `.` stops
  the open session's running message after asking, Enter sends the message.

## The local protocol's version

`craftcrew_proto::ipc::PROTOCOL_VERSION` (1) is the version of the JSON-lines protocol between the
daemon and its clients; the build id (`craftcrew_daemon::build_id`, the version and a hash of the
source the daemon is built from, made by `crates/daemon/build.rs`) says which build of the daemon runs.

- **When the number goes up**: a client or daemon built before the change would misread one built
  after it: a method or field removed or renamed; a field with another type, unit or meaning; an
  optional param made required; a method that does something else under the same name; a new value
  of an enum that existing messages already carry and older code cannot parse.
- **When it stays**: a new method, a new optional param or result field (`#[serde(default)]`), a new
  kind of push (a client skips a line it does not understand).
- **`hello`** is never refused over the version. Its reply carries the daemon's `protocol`,
  `version`, `pid`, `build` and `methods` (sorted); the client compares
  (`craftcrew_ipc::Client::hello` → `IpcError::Protocol`). A daemon from before this (it refused in
  words) is recognised through `status`.
- **Nothing before `hello`.** A connection that has not said `hello {protocol, client, task?}` is
  answered an error to every other method, `status`, `shutdown` and `subscribe` included
  (`craftcrew_ipc::server::NO_HELLO`; the server refuses, whatever the handler is). `client` is
  the program's name, then anything (`craftcrew 0.9.0`); once the handler has accepted the
  `hello`, the server keeps the first word for the connection (`Ctx::client`; a `hello` without a
  name is refused by the daemon and counts for nothing): `craftcrew` (the command),
  `craftcrew-app` (the window),
  `craftcrew-mcp` (`craftcrew mcp`, the MCP server), `hub:<task>` (`craftcrew mcp --task`, a task's
  hub bridge). A program built on `craftcrew_ipc::Client` that sends a request without having
  introduced itself is introduced by the library with its file name, so none of them is
  anonymous. The name is what the program says of itself, to tell who did what; who may open
  the socket at all is decided by the socket file's mode (0600, the user's own processes).
- **Who decided.** An approval's audit row carries `by` (that name) instead of a fixed "user",
  and so does a command review (`app_review`). A change of `default_permission`,
  `apps.<app>.default_permission`, `confirm_dangerous` or `ask_before_restart_in_dangerous`
  through `config.set` / `config.unset` writes the audit row `permission_setting {key, from, to,
  by}` (`null`: not set; nothing when the value is the same) (`craftcrew_daemon::origin`).
- **An agent gives itself nothing.** Every agent process of a task is started with
  `CRAFTCREW_TASK=<task id>` (`craftcrew_proto::ipc::TASK_VAR`; one inherited from wherever
  CraftCrew was started is dropped, and `craftcrew` starts the daemon without it). Whatever the
  agent starts inherits it, and `craftcrew_ipc::Client` puts it in `hello` as `task`
  (`Ctx::task`). For such a connection, unless that task runs in Dangerous mode, the daemon
  refuses `approvals.decide`, `app.review`, `config.set`, `config.unset`, `permissions.resolve`
  and any method but `hub.*` whose params ask for Dangerous mode (`permission` or `explicit` is
  `dangerous`, in the params or in an object of them: `tasks.enqueue`, `sessions.send`,
  `recipes.run`, `transfer`, …), with a sentence that says who does it instead; so `craftcrew
  approve`, `craftcrew config set`, `craftcrew permissions` and `--dangerously-skip-permissions`
  run by the agent of a Standard, Auto or Read only task end with that error (exit code 1), and
  so do the tools of `craftcrew mcp` started by it. A task in Dangerous mode is not held back: it
  asks nothing anyway; what its agent decides or sets is in the audit with `by_task`. A task the
  daemon does not know counts as not Dangerous. This holds for an agent that uses `craftcrew` as
  it is given: one that removes the variable or writes to the socket by hand is not stopped by
  it (the agent's own sandbox and the hub's policy are what bound it).
- **A connection that said another number** is answered only `hello`, `status` and `shutdown`
  (`ANY_VERSION_METHODS`; their params and the fields `pid`, `version`, `protocol` never change), so
  `craftcrew daemon --status` and `craftcrew daemon --stop` of any version work on any daemon. Every
  other method is refused with the two numbers and what to do. `craftcrew` never starts a second
  daemon beside one of another version (`daemon_client::find`).
- **Pending for the release: 2.** The number stays 1 while this round of work is unreleased
  (every build of it is replaced together), and goes to 2 with the release, because a client of
  the last released version would misread this daemon: `AgentEvent::Progress` is a new kind of
  event in `tasks.events` and `Push::Event`, which that client cannot parse. Whoever adds another
  such change before the release names it here; the bump itself is one line
  (`PROTOCOL_VERSION`).
- **One line holds at most 32 MiB** (`craftcrew_ipc::frame::MAX_LINE`). The writer refuses a longer
  message before any of it is sent (`IpcError::TooLong`); the daemon answers a longer request with an
  error under the request's id (read from how the line starts), logs it, skips the line and keeps the
  connection; an answer that would be longer goes out as an error for that id; a push that would be
  longer is sent to nobody and logged.

## Platforms

CraftCrew is made and tested on macOS; Linux builds and runs its tests (`.stepnotch/ci-linux.sh`);
Windows only builds (`cargo xtask check-windows`, clippy for `x86_64-pc-windows-gnu`,
`craftcrew-app` included), nothing has run there yet. `scripts/build-windows-linux.sh` (`cargo
xtask bundle --windows --linux --dist`) links both programs for Windows with MinGW-w64 and for
Linux x86_64 with zig against glibc 2.31; on Linux, native-tls builds OpenSSL in (`vendored`) and
notifications use zbus, so the programs need only glibc. What differs:

| | macOS | Linux | Windows |
|---|---|---|---|
| Local socket (`craftcrew-ipc`) | Unix socket | Unix socket | AF_UNIX socket, the same file (`uds_windows`) |
| Daemon lock | `std` file lock (`flock`) | same | `std` file lock (`LockFileEx`) |
| Private files (tokens, keys, `mcp.json`) | 0600 in 0700 folders | same | plain files under `%USERPROFILE%`, which is the user's own (no ACL) |
| Home (`~`) | `$HOME` | `$HOME` | `%USERPROFILE%` (`std::env::home_dir`) |
| Apps | `.app` from the DMG | portable `tar.gz` in `~/.craftcrew/apps` | portable zip in `~/.craftcrew/apps` |
| Process group of apps and agents | `setpgid` | same | `CREATE_NEW_PROCESS_GROUP` |
| Stopping an agent | SIGINT → SIGTERM → SIGKILL to its group | same | `taskkill /T` for the process tree; when it cannot close it (a console program: "can only be terminated forcefully") `taskkill /F /T` at once, otherwise after the same waits while `tasklist` still shows the process (built and unit-tested, never run on Windows) |
| Is an app running, `--force` | `ps`, `kill` | same | PowerShell `Get-CimInstance Win32_Process` (kept 0.8 s), `tasklist`, `taskkill /F` |
| Clean quit without a channel | `osascript … quit` | `wmctrl -i -c` (X11/XWayland) | `taskkill /PID` without `/F` (WM_CLOSE) |
| Finding `claude` / `codex` / `agy` | the name on `PATH` and the usual folders (`agy`: `~/.local/bin`) | same | each `PATHEXT` extension (`claude.exe`, `codex.cmd`, `agy.exe`), then the name; `agy` also in `%LOCALAPPDATA%\agy\bin` |
| Control channel from the Dock (`always_on`) | `launchctl setenv` | "for macOS only" | "for macOS only" |
| Voice preview | `afplay` | not there | "not supported on Windows" |
| Narration as WAV (Edge sends MP3) | FFmpeg when installed, else `afconvert` | FFmpeg when installed, else it stays MP3 | FFmpeg when installed, else it stays MP3 |
| Updating CraftCrew itself | replaces CraftCrew.app | `install.sh` | "not supported on Windows" |
| The desktop app | `CraftCrew.app` (`cargo xtask bundle`) | `cargo run -p craftcrew-app` | `craftcrew-app.exe` without a console (`windows_subsystem`), icon from `assets/CraftCrew.ico`; it carries the CLI and starts its daemon itself. `craftcrew.exe` beside it is the CLI for a Command Prompt. `CraftCrew-windows-x64-setup.exe` (NSIS, `packaging/windows/installer.nsi`) installs both for the user only into `%LOCALAPPDATA%\Programs\CraftCrew`, puts that folder on the user's PATH, adds Start menu and desktop shortcuts and an uninstaller |
| The daemon's console | the terminal's, until it detaches | same | none when the app runs it (a window program); every program it starts gets a console that is never shown (`CREATE_NO_WINDOW`, `craftcrew_proto::process::command`) |
| Opening files, folders, links | `open` (`-R` to select) | `xdg-open` (the folder) | `explorer` (`/select,`) |

The platform code sits behind small helpers rather than `cfg` spread through the logic:
`craftcrew_craft::process` (`is_alive`, `terminate`, `own_process_group`, private files,
`random_bytes`), `craftcrew_agents::spawn` (`GroupSignal`, `signal_process_group`, `group_exists`),
`craftcrew_tts::private`, `craftcrew_ipc::transport`. `craftcrew-testkit` (fake apps and agents) is
for the Unix tests only. A token is 32 bytes from `/dev/urandom`; on Windows from the keys `std`
draws from the system's generator (`RandomState`).

## Repo structure and layers

```
crates/
  proto/     craftcrew-proto    L0  types: AgentKind, PermissionMode, TaskState, AgentEvent, IPC messages
  craft/     craftcrew-craft    L1  ArtCraft: .app discovery, launching, ControlClient, capabilities, releases and install
  agents/    craftcrew-agents   L1  claude/codex/agy (Gemini) adapters, env, auth, limits, permissions → flags
  ipc/       craftcrew-ipc      L1  local socket framing, client, server (Unix socket, AF_UNIX on Windows)
  mcp/       craftcrew-mcp      L1  MCP JSON-RPC: stdio server and client
  tts/       craftcrew-tts      L1  text to speech: ElevenLabs (curl) and Edge TTS (wss), WAV, SRT
  core/      craftcrew-core     L2  config, db, runner and queue, app permission policy, MCP hub, transfer, audit
  recipes/   craftcrew-recipes  L3  TOML recipes, DAG execution
  daemon/    craftcrew-daemon   L4  craftcrew daemon: holds all app connections and the runner
  ui-egui/   craftcrew-ui-egui  L5  screens and controls; depends ONLY on proto + ipc
  testkit/   craftcrew-testkit  test  fake-agent, fake-craft, fixtures; only ever a dev-dependency
apps/
  craftcrew/       craftcrew      L6  CLI `craftcrew` (incl. `craftcrew daemon`, `craftcrew mcp`); the commands are its library `craftcrew_cli`
  craftcrew-app/   craftcrew-app  L7  desktop app `craftcrew-app` (eframe); carries `craftcrew_cli`: `craftcrew-app <command>` is `craftcrew <command>`
xtask/       xtask  tool  ci, layers, no-api, record-fixtures, smoke, bundle; nothing depends on it
recipes/     built-in recipes (*.toml)
```

`cargo xtask layers`: nothing except `craftcrew-ui-egui` and `apps/craftcrew-app` depends on
egui/eframe; `craftcrew-ui-egui` does not depend on `craftcrew-core`, and of the workspace
crates it reaches only `craftcrew-proto` and `craftcrew-ipc`. Every workspace crate has a line in
the table `LAYERS` (`xtask/src/layers.rs`, the layers above): a crate that is not there fails the
check, so a new one gets its layer when it is added. A shipped crate depends (normal and build
dependencies) only on crates of a lower layer; `craftcrew-testkit` is only ever a dev-dependency;
nothing depends on `xtask`. Crates are added to the
workspace when some task first needs them. The CLI has been a daemon client from day one
(`craftcrew` starts it itself if it isn't running), because the daemon holds the app connections.
The daemon is shared by the window, `craftcrew` in a terminal and `craftcrew mcp`, so the desktop
app does not end other clients' work: when it opens it stops a running daemon only if that one is
another build (`craftcrew daemon --stop --other-build`, by the build id in `hello`; one left from an
older build would not know newer methods) and starts its own when none runs; when it quits it stops
the daemon only if nothing works (`craftcrew daemon --stop --if-idle` → `shutdown {if_idle: true}`,
which answers `{stopping: false, running: [tasks], recipes: [ids]}` and stays while a task is queued,
running or waiting for an approval or a recipe runs; `apps/craftcrew-app/src/daemon_start.rs`). A task
that was running when a daemon did stop is failed as "interrupted" at the next start and names
`craftcrew resume <id>` (`tasks.resume`), which puts it back into the queue with its agent session
(a part of a session goes on by itself instead, once: "A restart keeps the message" above).
It does that through its own program: `craftcrew-app` carries the whole CLI (`craftcrew_cli::main_from`), so
`craftcrew-app daemon` is `craftcrew daemon`, and the agents' MCP command is `craftcrew-app mcp
--task <id>` (the daemon names its own program). One program is enough, and the daemon is always of
the window's build. The window itself still reaches the daemon only through the socket.

**Which build this is.** `craftcrew --version` and `craftcrew-app --version` print the version with
the commit the program was built from: `craftcrew 0.9.0 (1a2b3c4)`, with `, dirty` when the
program's sources differed from that commit, and the version alone when it was not built in a git
checkout (`apps/craftcrew/build.rs` → `craftcrew_cli::VERSION_LONG`). "The program's sources" are
`src/`, `Cargo.toml` and `build.rs` of the two programs and of the crates under `crates/` but the
test kit, the built-in `skills/`, `templates/`, `recipes/`, `assets/`, and the workspace's
`Cargo.toml` and `Cargo.lock`; a change to the docs or to a test alone is not "dirty". The version
is still the second word, which CraftCrew's own update reads on Windows. (The daemon's build id in
`hello` is a hash of its sources, `crates/daemon/build.rs`: it tells two builds apart, this says
where a build comes from.)

**Apps CraftCrew started.** The daemon records in the table `started_apps` (`app`, `pid`, `port`,
`started_at`; migration 13) every app process it started itself (`apps.start` that did not just
attach), so `apps.stop_started {force?}` → `[StartedStopped]` quits only those, the regular way, and
writes `app_stop` to `audit`. A row holds while its pid still runs the app's executable, and is dropped
otherwise; `AppStatus.started_by_craftcrew` carries it to the CLI and the window
(`crates/daemon/src/started.rs`; `docs/APPS.md` › Apps CraftCrew started).
`[apps_lifecycle]` decides when the daemon does it by itself: `quit_on_daemon_stop` (default `true`)
when it stops, after the scheduler has stopped the tasks (so closing the desktop app with nothing
working, which runs `craftcrew daemon --stop --if-idle`, does it too; a daemon left running quits nothing); `idle_quit_minutes`
(default `0`, never) from the scheduler's tick, once no task is queued, running or waiting for an
approval, no job runs, and nothing started an app for that long; the next task starts them again
through the hub. They are asked at once and given `STOP_TIMEOUT` (30 s) together; one still asking
about unsaved work stays open and is logged and audited (`still_running`), never killed. `craftcrew
daemon --stop` waits for that. Tests shorten the times with `CRAFTCREW_IDLE_QUIT_MS` and
`CRAFTCREW_STOP_TIMEOUT_MS`.

## Key types (craftcrew-proto)

```rust
pub enum AgentKind { Claude, Codex, Gemini }   // "claude" | "codex" | "gemini" (CLI `agy`); is_extra(): Gemini
pub enum PermissionMode { Read, Standard, Auto, Dangerous }
pub enum TaskState { Queued, Running, WaitingApproval, Done, Failed, Limited, Cancelled }
pub enum CraftApp { VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft, FigCraft, SoundCraft, DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft, MaterialCraft, AniCraft }   // group(), works_headless()
pub enum TtsProvider { Edge, ElevenLabs }   // tts.rs, with TtsVoice, TtsLanguage, Narrator, WordTiming

// ipc.rs: where CraftCrew runs, which picks the package of an official release
pub enum Os { MacOs, Linux, Windows }                    // "macos" | "linux" | "windows"
pub enum Arch { X86_64, Aarch64, X86, Riscv64 }          // as std::env::consts::ARCH
pub struct Platform { pub os: Os, pub arch: Arch }       // Platform::current(): None elsewhere; Display "linux-x86_64"
// Release { …, dmg, cli_zip (macOS), portable (Linux tar.gz / Windows portable zip), platform }
// Release::package() and Release::missing_package(app): "no package for linux-riscv64 in VectorCraft v0.9.0"

// ipc.rs: tasks
// TaskSummary { id, kind, state, apps, agent, permission, title, …, end_reason }; TaskInfo { summary, …, model, effort, max_turns, … }
pub enum AgentValue { One(String), PerAgent(BTreeMap<AgentKind, String>) }   // a task's model / effort: "opus" or {"claude": "opus", "codex": "gpt-6-sol"}
// AgentModels { agent, models: [AgentModel { id, name, efforts, default_effort }], efforts, default_effort, source: Cli | Builtin, cli_version, error }

pub enum AgentEvent {
    SessionStarted { session_id: String },
    Text { text: String },
    ToolCall { name: String, input: serde_json::Value },
    ToolResult { name: Option<String>, ok: bool, summary: String },
    Screenshot { app: CraftApp, path: String },
    FileWritten { path: String },
    Usage {
        input_tokens: Option<u64>, output_tokens: Option<u64>, turns: Option<u32>,
        #[serde(default)] cache_read_tokens: Option<u64>,
        #[serde(default)] cache_write_tokens: Option<u64>,
        #[serde(default)] context_tokens: Option<u64>,
    },
    LimitReached { resets_at_ms: Option<i64>, raw: String },
    ApprovalNeeded { request_id: String, app: CraftApp, action: String },
    Error { message: String },
    Done { ok: bool, final_text: Option<String> },
}
```

Time is stored as unix milliseconds (`i64`).

**What an agent does outside the hub** is in the same stream (`craftcrew_agents`' parsers), so the
window and `craftcrew run` show it and the session knows its files:

| | Becomes |
|---|---|
| Claude Code's own tools (`Read`, `Write`, `Bash`, …) | `ToolCall` / `ToolResult`; a finished `Write`, `Edit`, `MultiEdit` or `NotebookEdit` also `FileWritten` |
| Codex `command_execution` | `ToolCall shell {command}` and `ToolResult` (`ok` for exit code 0, the summary is what it printed) |
| Codex `file_change` | `ToolCall apply_patch {path, changes}`, `ToolResult`, `FileWritten` for every file added or updated |
| Codex `web_search` | `ToolCall web_search {query}` and `ToolResult` |
| agy's tool steps | `ToolCall` / `ToolResult`; a finished `write_to_file`, `replace_file_content` or `multi_replace_file_content` also `FileWritten` |
| Refused tools: Claude's `result.permission_denials`, a Codex command with `status: "declined"`, agy's `result.denied_actions` | one `Error` before `Usage` and `Done`: "3 tool calls were refused by the permission mode: Bash (2), Write". `Done.ok` stays what the CLI said |

A file a shell command wrote gives no `FileWritten` (nothing names it); the session's results find
it by its time (`craftcrew_core::results::scan`). `craftcrew_proto::text::tool_line` writes each
call on one line of at most 120 characters.

**Usage.** What the agent CLI reported at the end of a run, never an amount of money (on a
subscription there is none). `input_tokens` is everything read, cached or not (for Claude
`input_tokens + cache_creation_input_tokens + cache_read_input_tokens` of `result`; Codex's
`input_tokens` already includes the cached ones). `cache_read_tokens` / `cache_write_tokens` are
the parts read from / written to the prompt cache (Claude: `cache_read_input_tokens` /
`cache_creation_input_tokens` of `result`; Codex: `cached_input_tokens` /
`cache_write_input_tokens` of `turn.completed`). `context_tokens` is the size of the last request:
for Claude the input of the last `assistant` line of the agent itself (not a subagent's; the lines
of one `message.id` repeat its usage, so the last is kept, never a sum); Codex does not report it,
so it stays `None`. The runner keeps the same fields in `tasks.usage_json`, the three newer ones
only when reported, and `TaskUsage` (`tasks.history`) reads them with `serde(default)`, so events
and tasks stored before them still read.

## Phases

1. **Foundation and apps (CLI)** — workspace, daemon, app documentation, discovery, launching
   and managing the official apps, updates.
2. **AI agents** — subscription only, permission modes, adapters, CraftCrew MCP hub, `craftcrew run`.
3. **Desktop app (egui)** — screens from the sketch: Apps, Tasks, Updates, Settings, Audit,
   prompt bar.
4. **Transfer and combinations** — transferring files between apps, TOML recipes, built-in
   recipes, "Both" via headless sessions, the "Recipes" screen (list, variables, mode per step,
   dry run, editor for user recipes, live run graph).
