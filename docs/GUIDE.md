# CraftCrew — user guide

## 1. What CraftCrew is for

CraftCrew is one place from which you get work done in the official **ArtCraft apps** —
VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft, FigCraft, SoundCraft, DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft, MaterialCraft and AniCraft — by AI agents.

You describe what you want ("make a poster: a logo in VectorCraft, the photo in PhotoCraft, export a
PNG"), pick the apps, and CraftCrew starts **Claude Code**, **Codex** or **Gemini** for you. The agent works
*inside the real apps you have installed*: it runs their commands, looks at screenshots, moves
files from one app to another and saves the results. You watch it live, approve risky actions,
and get the files, screenshots and a short summary at the end.

What makes it different from just chatting with an AI:

- **It works in your apps, not around them.** Everything goes through the apps' own control
  channel and official MCP tools; the ArtCraft apps themselves are never modified.
- **It uses your monthly subscription.** Claude Code (claude.ai Pro/Max), Codex (ChatGPT
  Plus/Pro) and Gemini (Google's Antigravity CLI `agy`, Google AI Pro/Ultra) run as their normal
  command-line programs; CraftCrew never uses API keys and refuses
  to run agents that are signed in with one.
- **You stay in control.** Every task has a permission mode; risky actions (quitting an app,
  closing without saving, overwriting files, deleting) ask you first unless you chose otherwise,
  and everything done in "Dangerously skip permissions" mode is written to the audit log.
- **It combines apps.** Several agents can work at the same time, one task can use several apps,
  files are handed between apps, and saved **recipes** repeat multi-step workflows.

## 2. How the pieces fit

```
 You ──► CraftCrew desktop app (craftcrew-app) ─┐
 You ──► CLI (craftcrew …)                      ├─► craftcrew daemon ─► Claude Code / Codex / Gemini agents
 Your Claude Code ─► MCP (craftcrew mcp) ───────┘        │                    │
                                                         │      CraftCrew MCP hub (permissions,
                                                         │      approvals, screenshots, transfers)
                                                         ▼                    ▼
                                                 the ArtCraft apps (control channel, official MCP)
```

- **craftcrew daemon** runs in the background (it starts by itself). It keeps the connections to
  the apps, the task queue, the history and the settings. Opening the desktop app restarts it
  (so it is always the app's own version), and quitting the app stops it when nothing works. A
  stop ends no work for good: when the daemon starts again a message of a session goes on by
  itself, once, and a task outside a session is marked interrupted and can be resumed; to end
  work, cancel it. When it stops it also quits the apps it started itself
  (never the ones you opened), the regular way: an app with unsaved changes asks you and stays
  open. Settings › Per app › Apps CraftCrew started turns that off, and can also quit them after
  some minutes with no task running (`craftcrew apps stop --started` does it at once).
- **The desktop app** (`craftcrew-app`) and the **CLI** (`craftcrew`) are two ways to use the
  same daemon; what you start in one shows in the other.
- **Agents** only see one MCP server: the CraftCrew hub, limited to the apps of their task. The
  hub checks every call against the permission mode and asks you when needed.

## 3. Before you start

You need:

1. A Mac with at least one official ArtCraft app (from its DMG) in `/Applications` or
   `~/Applications`. CraftCrew can install and update them for you (Updates screen or
   `craftcrew install <app>`).
2. **Claude Code** (`claude`) and/or **Codex** (`codex`) installed and signed in with your
   subscription. CraftCrew installs them for you: **Settings › Subscriptions › Install Claude Code**
   (or **Install all missing**), or `craftcrew agents install claude|codex|gemini|all`. That runs the
   maker's own installer (claude.ai, chatgpt.com/codex, antigravity.google; `install.ps1` on
   Windows) and, when a new terminal would not find the CLI, adds its folder to PATH: a marked
   block in `~/.zshrc` (`~/.bash_profile`/`~/.bashrc` for bash, fish's `config.fish`), on Windows
   your user Path. Open a new terminal and `claude` runs. A CLI that is there already is only
   checked. Then sign in (**Sign in** opens a terminal with it, or `craftcrew agents sign-in <agent>`):
   - `claude auth login` → choose your Claude.ai account (Pro/Max);
   - `codex login` → choose ChatGPT.

   Gemini is optional: install Google's Antigravity CLI with
   `curl -fsSL https://antigravity.google/cli/install.sh | bash`, then run `agy` once in a
   terminal and sign in with your Google account (Google AI Pro/Ultra). The older `gemini` CLI is
   not used: it works only with an API key.
3. CraftCrew itself. The easiest way is the installer (it builds CraftCrew, puts CraftCrew.app in
   `/Applications` and `craftcrew` in `~/.local/bin`; run it again to update):

```sh
curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/main/install.sh | sh
```

   Or from a checkout of the repository:

```sh
./install.sh                               # the same, from this checkout
cargo install --path apps/craftcrew        # the CLI `craftcrew` (also needed for MCP)
cargo run -p craftcrew-app                 # the desktop app
cargo xtask bundle                         # or a real Mac app: target/release/CraftCrew.app
```

   **Windows and Linux** (not run there yet, see `docs/SMOKE.md` › Windows). Both packages are
   built on a Mac (or Linux) in one go: Windows with MinGW-w64 (`brew install mingw-w64`), Linux
   with zig (`brew install zig && cargo install cargo-zigbuild`; not needed on Linux x86_64):

```sh
scripts/build-windows-linux.sh             # dist/CraftCrew-windows-x64.zip and CraftCrew-linux-x64.tar.gz
scripts/build-windows-linux.sh --linux     # only one of them (--windows / --linux)
```

   **Linux:** unpack the tar.gz and run `./CraftCrew/install.sh` (both programs into
   `~/.local/bin`, CraftCrew in the app menu), or `./CraftCrew/craftcrew-app` from the folder.
   It needs glibc 2.31 or newer (Ubuntu 20.04+) and nothing else.

   **Windows:** run `CraftCrew-windows-x64-setup.exe` (SmartScreen: More info › Run anyway, it
   is not signed). It installs CraftCrew for you only, without administrator rights, into
   `%LOCALAPPDATA%\Programs\CraftCrew`, adds it to the Start menu and the desktop, and puts the
   folder on your PATH, so `craftcrew` works in a new Command Prompt. Settings › Apps uninstalls
   it (your data in `%USERPROFILE%\.craftcrew` stays). Or unzip `CraftCrew-windows-x64.zip` and
   open `craftcrew-app.exe`. Either way the window starts its daemon by itself and, unless tasks are still working, stops it when it
   closes. The installer is built with makensis (`brew install makensis`). With a code signing
   certificate (`CRAFTCREW_WINDOWS_CERT=<.pfx>`, `CRAFTCREW_WINDOWS_CERT_PASSWORD`, and
   `brew install osslsigncode`) the programs, the installer and its uninstaller are signed, so
   Windows names the publisher; unsigned, it says "Unknown publisher" and SmartScreen asks. On Windows itself, with
   Rust from https://rustup.rs: `cargo build --release -p craftcrew -p craftcrew-app` puts both in
   `target\release`.

   The ArtCraft apps CraftCrew installs on Windows come from their official installer (`.msi`), as
   from getartcraft.com: Windows asks for an administrator's permission, and the app goes to
   Program Files, the Start menu and Settings › Apps, so it opens without CraftCrew too. CraftCrew
   also finds an app you installed yourself that way (`docs/APPS.md` › Windows installs).

Check everything with:

```sh
craftcrew doctor
```

It lists the agents (signed in with a subscription or not), the apps (installed, version,
control channel) and available updates, and tells you what to fix.

> **Coming from Orkestar?** CraftCrew used to be called Orkestar. On its first start CraftCrew
> moves your data once: `~/.orkestar` → `~/.craftcrew` and `~/Orkestar` → `~/CraftCrew` (with
> English folder names), and fixes the paths in its database. Stop the old daemon first
> (`ork daemon --stop`); CraftCrew waits for that and tells you so.

## 4. The desktop app

Start it with `cargo run -p craftcrew-app` (or the built `craftcrew-app`). The window has a top
bar, a menu on the left and the current screen. It opens on the **Sessions** screen, the only
place you write to an agent: the **prompt bar** runs across the bottom of the window there.

### Top bar

- **Claude · claude.ai / Codex · ChatGPT / Gemini · Google account** — whether each agent is
  signed in through a subscription (green dot; Gemini only once `agy` is installed). Hover for
  details.
- **SKIP PERMISSIONS · N** (red) — how many tasks run in "Dangerously skip permissions" mode right
  now.
- **Stop all** — cancels every running and queued task.
- **Update to 0.2.0** (only when a newer CraftCrew is out) — what the new version brings, and
  **Update and restart**. CraftCrew looks for its newest release on GitHub every
  `updates.check_every_hours` hours, but never updates by itself: only when you click. The update
  downloads the release's built app (`CraftCrew-macos-universal.zip`, on Windows
  `CraftCrew-windows-x64.zip`), checks its SHA256, puts it in place of CraftCrew.app (on Windows
  the programs in CraftCrew's folder) and opens it; tasks still running stop when it opens again, your
  sessions, tasks and settings stay. A release it cannot verify is not installed: one without
  `SHA256SUMS.txt`, and on a Mac one whose app is not signed by the same developer as the CraftCrew
  you run. A release without a built app shows the command that updates from its source
  (`install.sh --ref <tag>`, on a Mac); on Linux you update by hand: download
  `CraftCrew-linux-x64.tar.gz` from the release page and run its `install.sh`.

### The start of a session

**New session** shows what a session can start as. A card sets up the composer in one click and
leaves the keyboard in it:

| Card | Apps | Mode | Template |
|---|---|---|---|
| **Edit a photo** | LightCraft, PhotoCraft | Work | "Fix one photo"; the other photo templates are listed under the cards |
| **Edit a video** | FilmCraft, SoundCraft | Work | none chosen; the video-editing templates are listed under the cards |
| **Generate an image** | none (one agent) | Work | none |
| **Generate a video** | FilmCraft, SoundCraft | Work | none chosen; the templates that write prompts are listed |
| **Make an ad** | every installed app | Plan first | none chosen; the ad templates are listed |
| **Just talk** | as they are | Talk | none |

Only installed apps are chosen; when none of a card's apps is installed the screen says which to
install (a video can still be worked on with the media tools alone, and it says that). Under the cards, **Start from a template** lists three templates of the card's kind (one
click chooses, a click on the chosen one takes it off) and **All templates** opens the whole list
on that kind. Everything a card set can still be changed in the composer.

The two cards that generate say what the agents on this computer can really do (`craftcrew
agents capabilities`). **Generate an image** says who makes the picture: Codex's image tool, on
your ChatGPT subscription, whichever agent you write to (the agent of the composer stays as it
is), and the card turns on **Options › Images › Generate images** for the session, so the card
and the Options always say the same. When Codex has no image tool the card says there is no
generator on this computer, and the agent builds the picture from code (SVG, HTML) or writes
prompts for your own tool; Antigravity's own image tool is shown in its row in the Settings and
never used. **Generate a video** is a hand-off, since no agent CLI makes video on a
subscription: the agent writes a prompt per clip, you make the clips in your own tool and put
them in the session's `assets/takes`, and the agent cuts the video from them.

Below: a place to drop the material (or click it to choose files), and **How sessions work**,
folded. The session's mode, skills and narrator are beside the title.

### Prompt bar (Sessions screen only)

The bar sends the next message of the session open on the left — or, after **New session**, the
first message of a new one. The other screens have no prompt.

1. **Text** — a question, an idea to think through, or what should be done, in plain words: the
   agent tells talk from work (section 6.7 › Talk or work). The field grows with the text up to
   about eight lines; a longer prompt scrolls inside it. What you were writing stays with its
   session when you open another one.
2. **+** — files and folders with the *material* to work from (photos, logos, texts): **Add
   files…** or **Add folders…**. You can pick several at once, or drop them from Finder onto the
   window. See section 6.4.
3. **Apps** — a popover with the installed apps the agent may use (check boxes, in groups); with
   none chosen it may use any installed app. Apps that are not installed show "· install". An app
   is started only when the agent first uses it, so an app the message does not need stays closed.
4. **Talk | Plan first | Work** — the mode of the next message (hover each for what it does).
   *Talk*: the agent only answers, read only and with no app's tools, so nothing is made or
   changed. *Plan first*: it plans the whole job, you approve it, then it works in phases
   (section 6.8). *Work* (the default): the agent decides itself whether you are talking or asking
   for work. While work in phases is open in the session the switch is hidden.
5. **Template** — one click opens the list of ready briefs to shape the message into (section
   6.9): pick one, then write what you want in your own words. The chosen one shows as a chip
   above the controls and stays for the session's next messages, × takes it off; one made for
   phases turns Plan first on, and off again when you take it off. Hidden while work in phases is
   open.
6. **Model chip** — "Claude · Default · Effort default": the agent of this message (Claude /
   Codex / Gemini), a model its CLI lists ("Default": the one in Settings, else the CLI's own;
   Claude also takes a full name under "Other…") and how hard it thinks.
7. **Options** — **Fresh start** (a new agent conversation for the next message), **Auto-accept** and
   **Auto-next** (of the next plan, or of the work in phases that is open), and the **permission
   mode** of this message — Read only / Standard / Auto / Dangerously skip permissions
   (section 6.2). A dot on Options says something in it differs from the defaults.
7. **Send ⌘ Enter**.

Quiet lines above the bar say what holds for the next message: that it starts afresh, why an
automatic run stopped, and — amber — that permissions are skipped (its **Change** opens Options).

**What you choose stays with the session.** The agent, model, effort, apps, permission mode,
template and mode (Talk / Plan first / Work) a message is sent with go with every next message of
that session until a message changes them; opening the session again brings them back into the
bar, and a new session starts from the defaults. Only Fresh start, the material you add and an
answer to a quiz or an offer hold for one message. With a template, every later work message is
told that it goes on with that template's work (its brief, fields, formats and checks) rather than
starting it over; the chip's × takes the template off from the next message on. The same holds
from the terminal and MCP: what `craftcrew session send` leaves out stays as the session's last
message was sent (`--no-template`, `--work` and `--model default` change it back).

A session is one conversation with **one agent for all** the apps it needs: each message continues
the agent's own session (section 6.7). So there is no "Agent per app" or "Both" in the bar — those
start separate, parallel agents that could not continue one conversation. They stay in the CLI
(`craftcrew run --mode per_app`, `craftcrew run --agent both`) and in recipes ("Better of two").

### Screens

| Screen | What it is for |
|---|---|
| **Sessions** | Conversations with an agent. **New session** starts one; the list on the left shows them, the one used last first. The open session reads like a chat: each message, what the agent did (collapsed), its screenshots and answer, and **Retry** under a message that failed; the approvals it waits for stay at the bottom of the chat. The header has the session's settings (folder, agent mode, skills, narrator, each app agent's context) **Files · N** (what the session made and the rest of its folder, on the right), **Open folder** and **More**: **Rename**, **Cancel project…**, **Delete** (the files stay). |
| **Apps** | Every app, in groups (Images & design, Video & audio, Documents, 3D & CAD): installed version, running with CraftCrew's channel or not, a live preview, what an agent is doing in each right now. Start, stop or restart an app with its channel; install missing ones. |
| **Tasks** | Statistics, filters (app, agent, state, mode, time, text search) and the history of all tasks. Open one to see its live activity per app, approvals, screenshots, material folders, files, the final text, and **Continue** to go on in the same session. |
| **Transfer** | Move the active document of one app into another: pick the source document and format, the target and whether to *place* it into the open document or *open* it as new; *Without AI* (direct) or *With an agent*. |
| **Recipes** | Built-in and your own recipes: variables, permission mode for the whole recipe and per step, **Dry run** (shows every step, app, prompt and mode without running), **Run**, an editor with validation, and the live graph of a run (with the judge's decision for "Better of two"). |
| **Updates** | Official releases of all apps from GitHub: install, update (checked with SHA256), roll back to the previous version. An app set to build from source (Settings › Per app › Source, or `craftcrew build <app>`) is marked "from source": its update builds the new release's tag (git and Rust needed), shows the build's steps, and "Open build log" opens its log. |
| **Settings** | Everything from `~/.craftcrew/config.toml`: default agent, way of working for `craftcrew run`, permission, turns, concurrency, the limits of long work, per-app settings (ports, read/write roots, default mode, always-on channel), updates, notifications. At the bottom, **Health**: what `craftcrew doctor` found on this computer in one line each — whether `config.toml` reads (an unusable file stops every task, and is also said on every screen the moment it happens), the free Edge voices, `afconvert` and `afplay` (without `afplay` voice previews and sounds make no sound), API key variables found in the environment (their names; agents never get them), your own MCP servers that Antigravity and Codex load, and whether the media tools are ready. **Check again** asks anew. |
| **Audit** | Append-only log of runs in dangerous mode, installs, updates, rollbacks, approval decisions and changed permission settings, each with who did it. |

### Looking at pictures

A click on a picture (a screenshot in a message or a task, a preview of a phase) opens the
**viewer** over the window:

- its name, which one it is of how many, its pixels and its size on disk;
- **←** and **→** (or the round buttons at the sides) go through the pictures of that message,
  task or phase; **Esc** closes;
- **Fit** and **100%** (the keys **0** and **1**), the wheel zooms where the pointer is, a drag
  moves the picture, a double click goes between the two; a transparent picture lies on a
  checkerboard;
- **Compare** puts a second picture beside it (**Side by side**, moved and zoomed together) or
  under a line you drag (**Slider**): the version before it, else the picture before it, or any
  other one from the **with …** menu;
- pictures that are versions of one another — `logo-v1.png` and `logo-v2.png`, or the same name
  in `vectorcraft/v1/` and `vectorcraft/v2/` — are one tile with their count in the strip at the
  bottom, with a chip per version and **Compare last two**;
- **Show in Finder**, **Transfer to…** (the Transfer screen with this file), **Use as material**
  (the picture joins the next message's material; the button then reads **In the material** and
  takes it out again) and **Change this…** (the composer gets the picture and the start of the
  request, "Change logo.png: ").

## 5. A first task, step by step

1. Open VectorCraft from CraftCrew (Apps → Start) or let the task start it.
2. On the Sessions screen press **New session**, and in the prompt bar write: *"Draw a round logo
   for the Sarajevo Jazz festival and export it as PNG."*
3. Leave only **VectorCraft** selected, **Claude**, **Standard**.
4. Press **⌘ Enter**.
5. Watch the agent in the chat: each command it runs (under *Activity*), its notes, screenshots of
   the app. The Tasks screen shows the same message as a task, in more detail.
6. If it wants to do something risky, an approval card appears: **Approve**, **Deny** or **Always
   for this task**.
7. When it is done: the final text says what was made and where; files are under **Files** (Show,
   Transfer to…), screenshots under **Screenshots**, everything in
   `~/CraftCrew/tasks/<id>/`.
8. Want a change? Write the next message in the bar — the same agent goes on in the same folder.

## 6. Key ideas

### 6.1 Tasks, batches and folders

- A **task** is one agent working on one prompt in one or more apps. It has an id (e.g.
  `k3x9q2`), a state (queued, running, waiting for approval, done, failed, waiting for plan limit,
  cancelled) and its own folder `~/CraftCrew/tasks/<id>/` with results and `screenshots/`.
- Tasks started together (agent per app, Both) form a **batch**.
- `~/CraftCrew/exchange/` is where files go when they move between apps.

### 6.2 Permission modes

| Mode | What the agent may do |
|---|---|
| **Read only** | Look only: read files and app state, take screenshots. Nothing is changed. |
| **Standard** (default) | All app commands; risky actions ask you first. The agent may edit files only inside `~/CraftCrew`. |
| **Auto** | All commands; risky actions are refused without asking. |
| **Dangerously skip permissions** | Everything is allowed, nothing is asked (Claude and Gemini get `--dangerously-skip-permissions`, Codex `--dangerously-bypass-approvals-and-sandbox`). The desktop app asks for confirmation first; every such run is written to the audit log. An app you opened yourself (it has no control channel) is restarted with the channel without asking too; it quits the normal way, so it still asks you about unsaved changes. |

The mode comes from (first match wins): your choice for this task → a recipe step's mode → the
app's `default_permission` → the global `default_permission`. `craftcrew permissions --app
photocraft` shows what a task would get and why.

### 6.3 Approvals

Risky actions — quitting an app, closing without saving, overwriting an existing file outside
`~/CraftCrew`, deleting, plug-ins — wait for your answer in Standard mode. Answer in the desktop
app (task card), in the terminal (`craftcrew approve <id>` / `--deny` / `--always`, or the live
`y/n/a` question of `craftcrew run`), or from your own Claude via MCP. No answer within
`approval_timeout_s` (5 minutes) counts as *deny*. The audit says through which of them each
answer came (`by craftcrew-app`, `by craftcrew`, `by craftcrew-mcp`). The agent that asked cannot
answer for you: `craftcrew approve`, `craftcrew config set`, `craftcrew permissions` and
`--dangerously-skip-permissions` run by a task's own agent are refused, unless that task is in
Dangerously skip permissions mode, where nothing is asked anyway.

### 6.4 Material folders

Mark the folders and files that hold what the task should work from — a shoot of RAW photos,
logo variants, a brief:

- desktop app: **+** › **Add files…** / **Add folders…** (several at once) or drop them onto the window;
- CLI: `craftcrew run "…" --folder ~/Pictures/Concert --folder ~/Documents/brief.pdf`;
- MCP: `run_task` with `folders`.

**Pictures the agent sees.** A picture you attach as a file (PNG, JPEG or WebP; not one inside an
attached folder) is shown to the agent together with your message, so "make the sky in this photo
warmer" starts from the photo itself. Up to 4 pictures per message; a large one is sent as a
smaller copy (1568 px), your file stays as it is. From the terminal: `craftcrew run "…" --image
photo.jpg` (also `craftcrew session send`). Claude Code and Codex get the picture; Gemini cannot be
handed one and is told to open the file. If a picture cannot be shown (another format, too large,
more than four), the message's stream says which and why.

The agent gets a list of the files in each folder (with sizes) in its instructions, reads them,
and the apps open files directly from there. **Originals are never changed**: results go to the
task folder, and overwriting an existing file outside `~/CraftCrew` needs your approval. A
continued task keeps its folders.

VectorCraft and PhotoCraft can read only below their *read root* (your home folder by default). A
folder elsewhere (an external disk) is refused with a hint: add it under Settings →
`apps.<app>.automation_read_roots`.

### 6.5 Turns, limits and continuing

- **Turns:** an agent may take at most `max_turns` steps per task (40 by default). If it runs out,
  the task says so; press **Continue** (or `craftcrew continue <id> "continue"`) and raise the limit
  for big multi-app jobs: `craftcrew config set max_turns 100`.
- **Turns in a session:** a message, a step of a crew and a phase each get `sessions.max_turns`
  (80). One that runs out is not a failure yet: CraftCrew sends it on by itself in the same
  conversation, at most `sessions.auto_continue` times (2), so a step that needed a little more
  still finishes and the steps that need it still run. Only then it fails, saying how often it
  went on; **Continue** (or `craftcrew resume <id>`) gives it the same again. For bigger work in
  one go: `craftcrew config set sessions.max_turns 120`. `sessions.auto_continue 0` turns it off.
- **Plan limits:** when your subscription's usage limit is reached, the task waits ("waiting for
  plan limit") and continues by itself after the reset; the other agent keeps working.
- **When CraftCrew stops in the middle:** a message, a step or a phase of a session that was
  working goes on by itself the next time CraftCrew starts, in the same conversation, and the
  rest of its message follows (the next steps, the answer, the phase's report). If CraftCrew
  stops under the same one a second time it is marked as interrupted, and **Continue** (or
  `craftcrew resume <id>`) goes on. A task outside a session is marked as interrupted the first
  time.
- **A message that looks stuck:** a part of a session whose agent gives no sign of life for
  `sessions.stall_minutes` (20) — no text, no tool call, no progress of an export — is marked as
  **stalled**, with the tool call it made last. It is not stopped: a slow model or a long script
  may still be working, and the mark goes away with its next sign; cancel it if it hangs. An
  export or render CraftCrew follows reports its progress and may be quiet for `job_minutes`
  (60). `craftcrew session list` shows how far a working message is ("2 of 3 done") and, for a
  part that has not started, what it waits for (its app, the steps it needs, the agent's usage
  limit). To stop any run after a fixed time, set `sessions.max_minutes`
  (`craftcrew config set sessions.max_minutes 120`): the part fails as timed out, what it made
  stays, and **Continue** goes on. Both limits are also in Settings › Limits (**Mark as stalled
  after**, **Stop a run after**).
- **How far a working message is, in the window:** a message that works has one line: what its
  agent does now, the steps so far and how long it has run ("Cutting the silences. · 4 steps ·
  1 min 35 s"); a crew's says the step that works and "2 of 3 steps done", work in phases adds
  "phase 2 of 4". An export or render CraftCrew follows adds its percentage and a bar that
  moves; however many reports the job sends, it is one line of the activity. Under the line are
  the parts the daemon tells of: for a crew every step that has not ended (what it does, or what
  it waits for), for one agent only what is worth knowing (stalled, silent for a while, held by a
  busy app or a usage limit). The **Stop** button of a message asks first, like its shortcut.
- **What works now, from any screen:** the number beside **Tasks** in the sidebar is a button:
  it lists every task that runs or waits with what it does, how far its followed job is and how
  long it has run. A row opens the task's session (the task itself when it has none); **All
  tasks** opens the Tasks screen.
- **Continue on a step or a phase:** a crew's step that failed or was cancelled goes on, the steps
  that were skipped for it run, and the message gets a new answer (the old one stays in the
  history). A phase's task takes its phase back to work and its report is written again. What has
  been built on since is not reopened: a step of an earlier message asks for a new message, a
  task of an earlier run of a phase for **Improve**.

### 6.6 Transfers

A transfer exports the active document of one app to `~/CraftCrew/exchange/` and places it into
(or opens it in) another app; it can also start from a file (one a task made, fetched or
generated), which is copied there first. *Without AI* uses the apps' own commands; if a step
cannot be done that way (a format the app does not export, a command its version lacks), an
agent does it. Every transfer is a task with a screenshot of the target. An agent has the same
as its `transfer` tool: `from_app` and `format`, or `from_file` for a file inside `~/CraftCrew`
or the task's material.

**Placing an image into PhotoCraft.** With its window, PhotoCraft refuses the Place commands
(Place Embedded, Place Linked) under automation. A transfer with *place* does it without AI
(and without asking about the close, since the document it closes is the one it opened): the
image lands centred in the active document as a new layer. By hand it is three calls: `app.open
{path}` opens it as a document of its own; `layer.copyToDocument {document: <the target's index>,
source: <the opened image's index>, center: true}` (or `at: [x, y]`) copies it into the target as
a new layer; `file.close {document: <the opened image's index>, save: "discard"}` closes the
opened image (the file itself is untouched; closing may ask for your approval). Agents are told
this in their instructions and in the skill `craftcrew-basics`; in a recipe of your own, give the
placing to an agent step. PhotoCraft's `app.save` takes a JPEG `quality` of 0–12 (12 the best),
not 0–100.

### 6.7 Sessions

A **session** is a conversation: you write a message, the agent answers or works, you write the
next one, and it goes on from there.

#### Talk or work

You talk to a session as to a colleague, so the agent first decides what a message wants:

- **Talk** — a question, an opinion you ask for, an idea to think through, a remark on what it
  made. It answers in words, in your language, and makes nothing: no app is opened, no file saved.
- **Work** — you tell it to make, change, fix or export something, or you answer its question
  about the work. It does the work.
- **Not sure** — it reads both ways ("a poster for the sale would be nice"). It does not start:
  it answers, says what it would make, and asks whether to start. The window shows that as a card
  with **Start working** (one click says yes, with anything you typed below; the yes goes to the
  agent that offered, whatever the composer is set to). Writing anything else simply goes on with
  the talk. In the terminal it prints `Proposed: …`; answer `go`.

**Talk** in the composer's mode switch (`craftcrew session send --talk`, `sessions.send {talk: true}`) takes
the decision from the agent: the message is answered read only and with no app's tools, so nothing
can start or change. In a session with an agent per app, a message for several apps is read by the
coordinator: talk it answers itself, with no plan and no app started.

- Every message of a session works in **one folder**, `~/CraftCrew/sessions/<id>/`: whatever app
  makes a file and whichever message asks for it, it is saved there, and files moved between apps
  in the session go there too (not to `exchange/`).
- The next message **continues the agent's own session** (Claude `--resume`, Codex `exec resume`,
  Gemini `--conversation`),
  so it remembers what was said and done and works on the same files. If you switch agent in the
  middle, the other agent starts its own session and is told what was asked and answered before.
- **An agent per app.** A session can instead have its own agent for each app: every message is
  for one app, and that app's agent continues its own conversation (it gets only that app's tools,
  so its context stays small); what the other agents did comes from the journal. **New sessions
  work this way by default** (Settings › New sessions, `sessions.default_mode`); switch with
  **One agent / Agent per app** in the session's settings (the sliders next to its title; for a
  new session, above the composer before its first message; a change counts from the next
  message). The same popover lists each app agent — its messages, its context, a spinner while it
  works; click one to see only that agent's messages ("Only PhotoCraft's messages · Show all"
  above the chat leads back). The prompt bar then needs the apps of the message and says where it
  goes: one app — "Goes to the VectorCraft agent"; several — "A coordinator plans it and the app
  agents do the steps". From the terminal: `craftcrew session send --per-app --app vectorcraft "<message>"` starts such a session,
  `craftcrew session send --id <id> --app photocraft "<message>"` goes on in it,
  `craftcrew session mode <id> single|per-app` switches (from the next message on) and
  `craftcrew session agents <id>` lists each app's agent: messages, context, state.
- **A message for several apps** in such a session (or one that names no app) is done by a crew.
  A coordinator, which works in no app, splits it into steps, each for one app's agent, with what
  each step needs from the others (at most 8). The agents do the steps — the ones that do not wait
  for each other at the same time — and each step gets the results and file names of the steps
  it needs. When a step fails, the steps that need it are skipped. Then the coordinator writes the
  answer. Every step is in the journal (`## Step logo of message 3`). The session is busy until
  the answer is there; **Cancel** on the message cancels all of it. In the chat it is one message:
  your text, a **Plan** with each step (its id, app, what it is to do, and *waiting*, *running*,
  *done*, *failed* or *skipped*), each step's activity and screenshots folded under it with what it
  took, then the answer and what the whole message took. A cheaper model can plan:
  `craftcrew config set sessions.coordinator_model claude-haiku-5-5`.

  For example, with VectorCraft and PhotoCraft chosen: *"Put the logo on the concert photo as a
  poster, with a square badge of the logo in the corner."* The plan has two steps — `badge`
  (VectorCraft: a square badge of `logo.svg`, saved as `badge.png`) and `poster` (PhotoCraft,
  needs `badge`: place `badge.png` on the photo, export `poster.png`); the PhotoCraft agent starts
  when the badge is done, and the answer says where `poster.png` is.
- **A fresh start when the conversation grows too big.** Every resumed step reads the whole
  conversation again, so it gets slower and uses more of your plan. When the last step of the
  agent's conversation read more than **Fresh start after (tokens)** (Settings,
  `sessions.fresh_after_tokens`, 150,000 by default; 0: never), the next message starts a fresh
  agent conversation instead: the agent reads the session's journal and finds the files in the
  folder. The bar says so beforehand ("The next message starts a fresh agent conversation
  (context 281K > 150K)"), and the message shows "New agent conversation — the last one had 281K
  tokens of context". Tick **Fresh start** in the bar to do it yourself for the next message
  ("New agent conversation, as you asked"); it turns off once the message is sent. From the
  terminal: `craftcrew session send --id <id> --fresh "<message>"`. Codex does not report the size
  of its context, so with Codex only **Fresh start** does it (the same for Gemini when `agy` does
  not report it).
- **The session's journal, `crew.md`.** After every message, however it ended, CraftCrew adds an
  entry to `crew.md` in the session's folder: the message's number, when, which agent and apps,
  how it ended, what was asked, the result and the files it made or changed. An agent that does
  not remember a message (another agent, or a new agent session) is given the newest entries and
  told to read it. CraftCrew only ever adds to the end; you may write notes of your own between
  the entries and they stay.
- **Sessions are independent**: a new session has its own folder and its own agent session, and
  knows nothing of the others.
- One message at a time: while the agent works on one, the bar says so until it is done (or you
  cancel it).
- **Approvals at the bottom.** When the agent wants to do something risky, the approval card
  (**Approve**, **Deny**, **Always for this task**) appears at the bottom of the chat, just above
  the prompt bar, so you see it however long the conversation is.
- **What it took.** Under every message that ended: how long it took, the tokens the agent CLI
  reported (input, which includes Claude's cached context, and output) and the number of turns.
  When the agent reported them, it goes on with `context 281K` — what the agent read in its last
  step (Claude only; Codex does not say) — and `cache 95%` — the share of all it read that came
  from the prompt cache (hover for the same explanation). The same line is under a finished task
  on the Tasks screen. The tokens count against your subscription's limits; nothing is billed per
  token.
- **Retry.** A message that failed (or was cancelled) has **↻ Retry** under it: it sends the same
  message again, with the same apps, agent, permission and material, as the next message of the
  session. What you are typing in the bar stays.
- **What a message made, in its answer.** The pictures a message made are shown under its answer
  as thumbnails with their names (results first; a click enlarges one), its other files as chips
  (a click shows the file in the file manager; a secondary click offers Transfer to…). An answer
  shows six at most; **+N more** opens the session's files.
- **Videos and sounds.** A video a message made is a card with a frame of it, its length and a
  play mark: a click plays it in your system's player, the icon beside its name shows it in the
  file manager. A sound (a narration, a track) is a row with **play** and **stop** and its
  length; one sound plays at a time. The session's files, a task's files and a phase's report
  show the same in small. This needs FFmpeg: without it a video is a plain tile that still plays
  and says **Install media tools**, which opens the Settings.
- **Files on the right.** **Files · N** in the session's header lists what the agents made and
  everything else in the session's folder, with what is in its subfolders: the results' folders
  first, pictures as thumbnails, each file with its folder and size (Show, Transfer to…). The
  panel can be made wider; the same button (or the ✕) puts it away. On a small window it opens
  over the chat.
- **Only the apps it needs.** The app chips say which apps the agent *may* use (none chosen: any
  installed app). It starts an app only when it first uses it, so a message that only needs
  VectorCraft never opens PhotoCraft.
- **Skills.** The agent gets how-tos for common jobs in the session's folder
  (`.claude/skills/` for Claude, `.agents/skills/` for Codex and Gemini; hidden from the file
  list): the ones that fit each message (**Skills · auto**). **Skills** in the session's settings (or above a new session) shows
  which those are and chooses them for this session (**Skills · N**); the choice counts from the next message, and **Auto** goes back
  to the ones that fit. Add your own, or use the ones you keep for Claude Code (section 6.8).
- **Quick questions before it starts.** When a request can go clearly different ways (the look,
  the hook of a video, the format) or your own material would make the result far better (a photo
  of the real product, your logo, footage), the agent may answer with a short quiz instead of
  guessing. Pick an option for each question, or **Not sure: do what you think is best**; for a files
  question **Add files…** (they go with your answer) or **I don't have it**; then **Send answers**.
  **Decide for me** leaves every choice to the agent, and you can also just type an answer. It asks
  once per request, then does the work. Turn it off in Settings › Questions before starting
  (`[sessions] ask_first`).
- **References from the web.** Agents may search the web for a template, a mock-up, a stock photo,
  a sound or a font to start from, and save it with `fetch_file` into the session's
  `assets/references/`, with where it came from and its license in `SOURCES.md` there. Check the
  licenses before you publish.
- **Pictures from code.** What is laid out rather than drawn (a quote card, a chart, a price
  table, a title card, a diagram) the agent can write as an HTML or SVG file and turn into a PNG
  of the exact size with `render_html`: the page is rendered by a Chromium browser on this
  computer (Chrome, Chromium, Edge or Brave), headless, with its own empty profile and no
  network, so everything the page shows comes from the session's folder. The picture lands next
  to the page and is then used in the apps like any other. Without such a browser the agent is
  told so and builds the picture in an app instead (`craftcrew agents capabilities` shows which
  browser was found).
- **Pictures from a prompt.** When a picture has to be invented (a scene, a background, a key
  frame, an illustration), the agent asks `generate_image`, and CraftCrew has it made by an agent
  CLI's own image tool, on **your** subscription: today that is Codex on a ChatGPT plan. No API
  key is used and none is ever asked for; Claude's agents ask the same tool, so a picture can be
  made whoever does the work. `craftcrew agents capabilities` says whether this computer has a
  generator.
  - Each picture is saved in the session's `assets/generated/`, never over a file, and
    `GENERATED.md` there lists every one with its prompt, references and time. Codex keeps its
    own copy in `~/.codex/generated_images/`; CraftCrew copies from there and removes nothing.
  - A picture takes from about twenty seconds to a few minutes. You ask for a shape (square,
    landscape, portrait); the generator chooses the pixels, and the agent cuts the picture to
    the exact size in the app.
  - A message makes at most **8** pictures (`images.max_per_message`); each further one asks you
    first (in **Auto** it is refused, in **Dangerously skip permissions** nothing is asked).
    `images.generate = false` turns generating off; a session can say otherwise for itself.
  - Pictures count against your plan's own image allowance. When it is used up the agent is told
    when it resets and goes on without generating.
  - Words, logos and your real product are never generated: text is set in the apps and the
    product is your photo (skill `image-generation`).
  - Without a generator the agent builds the picture another way (from code, in an app, from
    stock) or hands you the prompt, as it does for video.
  - **In the window.** Every generated picture is a card in the conversation: the picture (a
    click opens the viewer), "Generated by Codex", its real size, which picture of the message
    it is and how long it took, the prompt with **Copy prompt**, and **Use as material** (it
    joins your next message's material). **Options › Images** in the composer has **Generate
    images** and **Limit per message** for this session's next messages (the session keeps
    them); with no generator the switch is off and says why. One more picture than the limit
    asks in the approvals at the bottom of the chat ("One more picture? It would be picture 9 of
    this message; the limit is 8."). **Settings › Subscriptions** shows for each agent
    **Images: yes / no / unknown** with how or why, **Video: no**, and "Makes CraftCrew's
    pictures" on the agent whose image tool is run.
  - **Clips you make.** When a session asked you for clips (its `handoff.md`), the end of its
    conversation has a card with the state ("Waiting for your clips (2 of 3)"), every clip with
    its takes and **Copy prompt**, **Reveal folder** (`assets/takes/`) and **Continue with these
    takes**, which sends the new files on as the session's next message without touching what
    you are writing in the composer.
- **Video from a prompt is yours to make.** No agent CLI makes a clip on a subscription: the
  agent writes the prompts into `handoff.md`, you run them in your own tool and put the clips in
  the session's `assets/takes/`, and the session goes on with them.
- Deleting a session takes it off the list; its messages stay in Tasks and its files on disk.
- From the terminal: `craftcrew session list`, `craftcrew session send "<message>"` (a new session)
  and `craftcrew session send --id <id> "<message>"`.

#### Working in phases

A big request (a promo video with its voice-over and music, a brand kit, a deck) can be done in
phases, each one checked before the next starts. Send the message with **Plan first**
(`sessions.send {plan_first: true}`):

1. **The plan.** The agent reads the request, your material and the skills (their `## Phases`
   tables) and writes a plan without touching any app: a brief, 1–12 phases (what each delivers,
   what you review, when it is done, which apps — none for a phase that only writes —, which
   phases it builds on), the material that is missing and what it assumed. It is saved as
   `plan.md` in the session's folder. It may ask a quick quiz first, or answer in words when your
   message was a question rather than a job: your next message goes on with it. A plan that is
   not valid goes back to the agent once; a second one ends the work with the reason.
2. **Your decision on the plan:** **Approve** (phase 1 starts), **Improve** with a comment (a new
   version of the plan; the one before stays in `phases/plan-v<K>.md`) or **Decline** (`plan.md`
   goes to `_declined/plan-v<K>.md` and the session is free again).
3. **Each phase** is a message of its own, by default in a fresh agent conversation
   (`[sessions] phase_fresh`): the plan, the reports of the approved phases it builds on and
   `crew.md` carry what it needs. It works only in its own apps (in a session with an agent per app:
   that app's agent, or a crew for several apps; with no app, one agent that only writes) and
   ends with a report — done, **not done**, files, previews — saved as
   `phases/NN-<id>/report-v<K>.md`. Every phase is shown what you asked for in your own words
   (and the template's brief, when you picked one). A phase done by a crew is judged by what its
   steps did: a step that did not finish is in **not done**, whatever the answer says.
4. **Your decision on a phase:** **Approve** locks it (CraftCrew remembers a hash of every file it
   made; a later phase that changes one says so in its report: "Locked file changed: …"), then
   **Start next phase**; **Improve** with a comment runs it again, saving into the next version
   folders (`<app>/v<K+1>/`); **Decline** moves its version folders to `_declined/<app>/v<K>/`
   (nothing is deleted) — then Improve starts it over, or cancel the work. A phase that did not
   finish (its agent failed, was cancelled, or the app was closed under it) offers **Run again**
   (Improve with no comment): it goes on from what the run before made. A phase that is **stale**
   (one it builds on changed) can be kept as it is (Approve) or run again (Improve).

**Talking while a decision waits.** A message you send while the plan or a phase waits is talk
about it: the agent answers in that conversation and changes nothing. A change you ask for it
offers back as a card with **Improve with this** — one click runs the plan or the phase again with
that as the comment. Deciding stays on the cards (Approve, Improve, Decline). While the plan is
written or a phase works, the session takes no message; **Cancel project** (`phases.cancel`, after
a question) closes the work. Every plan, phase and decision has its entry in `crew.md` (`## Phase 02 voice (v1) · …`).
The daemon's methods: `phases.get`, `phases.decide {session, target: "plan" | <n>, decision:
approve | improve | decline, comment}`, `phases.start_next`, `phases.set_auto` and `phases.cancel`.

From the terminal:

```sh
craftcrew session send --plan-first [--auto-accept] [--auto-next] [--wait] "A 15 s promo video with a voice-over"
craftcrew session phases <id> [--json]          # the plan, each phase, the latest report, why it stopped
craftcrew session decide <id> plan approve --wait
craftcrew session decide <id> 2 improve --comment "Slower, warmer voice" --wait
craftcrew session next <id> [--wait]            # without Auto-next
craftcrew session auto <id> --accept on --next on
craftcrew session cancel-project <id>
```

`--wait` follows the work until it stops at a decision or ends, then prints the report; from your
own Claude the same is `session_send`, `session_phases` and `decide_phase` (section 9).

**Auto-accept and Auto-next.** When you don't know exactly what you want yet, let CraftCrew go on
by itself and review everything at the end:

- **Auto-accept**: the plan and every phase that ends well are approved by themselves (as
  Approve; locked by hashes the same way).
- **Auto-next**: after an approval (yours or automatic) the next phase starts by itself; without
  it, it waits for `phases.start_next`.
- Both: CraftCrew works from the plan to the last phase without stopping.

New projects take them from `[sessions] auto_accept` and `auto_next` (both `false`); a message can
choose otherwise (`sessions.send {plan_first, auto_accept, auto_next}`), and `phases.set_auto
{session, auto_accept, auto_next}` changes them while the work goes on, from the next decision on
(turning Auto-accept off stops at the next report). With Auto-accept the plan never asks: the agent
writes its assumptions in `plan.md`.

An automatic run **stops** and waits for you, with the reason (`stopped_reason`), when a phase
failed or was cancelled, when the agent of a phase asked questions, when a report says something
was **not done** or names a file that is not there, when a step of a crew's phase did not finish,
when a report says a locked file changed, when a report is missing or not valid, and when the
plan is not valid even after its correction. (Approving a phase accepts the locked files that
changed meanwhile: the same change is not reported again.) The auto modes never answer an approval: a risky action (closing without saving,
deleting, …) waits for you as always.

**A later look.** Every phase Auto-accept approved is marked (`auto_approved`; "4 phases approved
automatically — review them") and stays yours to review, also once the work is done: **Approve**
confirms it, **Improve** runs it again and then, once it is approved again, every phase that
builds on it (each as a new run, by the current auto settings), **Decline** moves its folders to
`_declined/` and leaves the phases that build on it waiting (`stale`) until you improve it. The
phases that do not build on it stay as they are, and stay locked; only the phase and the ones that
build on it are unlocked.

### 6.8 Skills

A **skill** is a how-to the agent reads before a job it fits: what a good result looks like, the
steps, which commands of which app, a checklist. It holds no programs: the agent still works only
through CraftCrew's tools in the apps.

- A skill for a bigger result (`promo-video`, `brand-kit`, `pitch-deck`, `ui-screens`…) has a
  `## Phases` table (phase, deliverable, what you review, when it is done): when a session works
  in phases, the agent builds its plan from it.
- **Which ones the agent gets.** Not all of them: an agent reads the description of every skill
  it is given before it opens one, so a long list hides the right one. A session that chose none
  (**Skills · auto**) gets `craftcrew-basics`, your own skills, up to seven built-in ones for
  the message — the ones for its apps (a FilmCraft message gets the video skills, not the ones
  for decks or drawings), first the ones its words fit ("a content calendar" brings
  `campaign-plan`), then each app's everyday ones (the ad and the edit before the logo sting,
  also when the message is not in English) — and the few skills those point to (`typography`, `social-formats`…): at
  most eleven built-in ones. A template brings exactly the skills it names, and what they point
  to. Choose them yourself under **Skills** when you want another set: your choice is given
  whole.
- Before every task CraftCrew copies the skills to the agent's working folder
  (`<task or session folder>/.claude/skills/<name>/` for Claude Code,
  `.agents/skills/<name>/` for Codex and Gemini), where each agent finds them by itself and picks
  one by its description. A copy that did not change is left as it is.
- Built in:
  - `craftcrew-basics` — how to work in the apps through CraftCrew;
  - `brand-kit` — the brand's colors, fonts, logo versions and tone in `brand.json` in the session
    folder (plus a `brand-sheet.png`), which the other marketing skills follow; the tone is read
    from texts the brand really published (rules, words to use and to avoid, quoted samples and
    their source), or marked as assumed;
  - `marketing-strategy` — before anything is designed: which of five elements is broken
    (message, eyeballs, interest, leads, conversion), one position from a catalog (shelf test),
    a positioning statement, the copy voice, the brand world (characters, sets, events, plot), the
    economics of paid ads (break-even ROAS, target CPA) and a pressure test, in `strategy.md`,
    which `ad-creative` and `campaign-plan` build on;
  - `campaign-plan` — a campaign, launch or content program: the idea, the stages (teaser,
    campaign, unveil, sustain) across own and external channels, organic pillars, paid media
    (platform order, budget by funnel stage, Meta ad sets and a weekly test loop with 3–5 × CPA
    test budgets), creators with a modular brief, landing page and email/SMS flows, KPIs, UTMs and
    a weekly report, with an asset list for the production skills, in `campaign-plan.md`;
  - `ad-creative` — what an ad or post says before it is designed: the strategy in one sentence
    with a human insight, the obvious ideas set aside, the awareness stage, 3–5 angles, 15–20
    headlines, concepts with a key visual that pass a filter (the competitor's logo test) and a
    recommendation, prompts for the generated pictures (made with `generate_image`, or by you in your own tool), a layout from a library of proven static templates (founder message, product grid,
    demo, callout, FAQ card, before/after…), the hook, headlines and copy within each platform's
    limits, no generated-sounding phrases, every claim from real material (`proof.md`), in
    `concepts.md`; which format to make first (the ones that open new audiences and the ones that
    convert), a chat-style ad that reveals the product, and, for an account that already runs
    ads, a plan of what to test next sized to what can be made, with a monthly look back
    (`roadmap.md`);
  - `copywriting` — the words of any piece (a headline, a page, a caption, a CTA, screen and
    store text, or an edit of your draft): who reads it, what they believe now and the one action,
    two complete versions on two frameworks with a recommendation, seven editing sweeps and a
    self-check of generated-sounding patterns, in the language you wrote in, in `copy.md`; the
    skills that write text (`ad-creative`, `carousel`, `graphic-design`, `ui-screens`,
    `pitch-deck`…) and the video skills that write a script or text on screen (`promo-video`,
    `spec-ad`, `ugc-video`, `storyboard`) bring it along;
  - `web-images` — images for a website: the format per image (WebP, AVIF, JPEG, PNG, SVG), the
    shown size with a 2x file, weight targets, the link preview (`og.jpg`, 1200 × 630), the
    favicon and app icon set, names and alt text, exported from the apps into `web/` with
    `alt.md` and every file measured;
  - `revision-notes` — what to do with feedback on a delivered file: each note sorted into
    revision, new request or vague, a vague one ("make it pop") turned into a choice between two
    concrete changes, only what was asked changed in a new version, and every round logged in
    `revisions.md`;
  - `graphic-design` — how a static post or ad is laid out so it looks designed: one focal point,
    a reading order, a grid with real margins, a type scale per canvas, brand colors 60/30/10,
    text over photos, generated pictures without generated text and errors, what never to do,
    one bright element with quiet chrome around it, and at least two rounds of looking at it at
    phone size and in grayscale and fixing it (`design-notes.md`);
  - `carousel` — carousels for Instagram, LinkedIn (PDF) and TikTok photo mode in one of five
    structures, a first slide that works alone, one template for every slide, numbered PNGs and
    the caption;
  - `social-formats` — sizes, safe zones and export settings per platform (Reels, TikTok, Shorts,
    feed, thumbnails, covers) and how to make every format from one master; before you publish,
    each file measured against its platform's limits, a title and text per platform and the
    choices that are yours, in `publish.md` (CraftCrew never uploads or posts);
  - `typography` — the fonts of any piece with text: text roles, a pairing, a size hierarchy per
    format, text over footage and captions, and the check that every app really used the font
    (a missing one is silently drawn in a fallback); it comes along with every skill that puts
    text on a piece;
  - `creative-review` — a marketing audit of a finished image or video (hook, message,
    readability, typography, safe zones, pacing, sound off, brand, CTA, technical; each 1–5) with the three
    changes that matter most, in `review-<file>.md`; for a video also a never-ship list and
    measured gates (the end hold, the last shot's share, each line's reading time); with a tone in
    `brand.json`, every line checked against the brand's voice, by severity, with the line before
    and after;
  - `promo-video` — a short promo in EffectCraft or FilmCraft: a storyboard table, hook / problem /
    product / proof / CTA, one remembered moment, 6 s bumper and 15–30–60 s cuts, each format
    framed for itself, generated clips from key frames, burned-in captions, a voice-over (`voice-over`) and
    then music from SoundCraft (`music-for-video`) when there is none, MP4 and a poster frame per cut;
  - `voice-over` — a narration written for the ear (about 2.5 words a second), recorded line by
    line with CraftCrew's narrator (`narrate`; the session's voice, another one per clip when the
    script asks), each clip's length checked against the script, placed on a voice track in
    FilmCraft or EffectCraft with captions from its `.srt` and the music ducked 12–18 dB under it;
  - `app-store-assets` — App Store and Google Play screenshots (sizes, a consistent set with
    device frames and benefit headlines in FigCraft), the Play feature graphic and an app preview,
    and the listing's text counted against Apple's and Google's limits (`listing.md`);
  - `ad-variants` — A/B variants of an ad from one master, one change each, named
    `…_<variant>_<w>x<h>` and listed with their hypotheses in `variants.csv`;
  - `product-photo` — a matching set of product photos: developed and matched in LightCraft (also
    a RAW shoot: you tune one photo per color, the agent matches the rest of each series to it and
    asks when a series splits into two colors), backgrounds, shadow, retouch and crops per channel
    (also 1600 × 2000 in 100 px margins), checked file by file; the originals stay as they are;
  - `photo-edit` — one photo fixed from start to finish: straightened and cropped, exposure and
    color in LightCraft, then the pixels in PhotoCraft (dust, an unwanted object, the background
    removed or replaced, a larger size within its limits), a named version before every step that
    cannot be undone, a before/after board, exports for the web, social or print, each checked;
  - `photo-batch` — the same thing done to a whole folder (resize, convert, rename, one look, a
    size limit): three sample photos through the whole chain first, then all, with a manifest of
    what went in and came out;
  - `ui-design-system` — a design system in FigCraft from the brand: color variables with Light and
    Dark modes, text styles, spacing and radius, core components with variants and states;
  - `ui-screens` — screens and flows in FigCraft for a website, web app, desktop app, mobile app,
    e-commerce store or productivity app: brief, flows, wireframes, high fidelity with every state,
    sizes, prototype and Dev Mode hand-off, with the rules of each product type and of the
    screens that ask for a decision (pricing page, paywall, popup, signup, first run), and a
    polish pass against a generated look (how much to change, a direction, nine passes in order);
  - `ux-review` — a UX/UI audit of a design, screenshots or a live product: heuristics,
    accessibility (WCAG AA, targets, focus), consistency, flow and platform rules, scored 1–5 with
    the problems ranked by severity and their fixes, in `ux-review-<name>.md`, with the signs of
    a generated look and their level (heavy, light, none);
  - `pitch-deck` — a presentation in DeckCraft from a storyline: brand theme and fonts, real charts,
    notes, every slide looked at; `.deckcraft`, `.pptx`, `.pdf` and a PNG per slide;
  - `business-documents` — a proposal, brief, case study, one-pager, report or letter in WordCraft with
    styles, contents, page numbers and tables; `.docx` and `.pdf`;
  - `data-report` — data to a checked GridCraft workbook (formulas, control totals, formats, a chart per
    question); `.xlsx`, `.csv`, `.pdf`; charts for decks are made in DeckCraft or WordCraft;
  - `pdf-delivery` — the final PDF in PdfCraft (headless): combined in order, bookmarks, labels, document
    info, fonts and pages checked, an email copy;
  - `product-3d` — a product in SolidCraft, its material in MaterialCraft, labels in TextureCraft, renders
    finished in PhotoCraft; PNG shots, GLB/USDZ, STEP/STL when it is made;
  - `technical-drawing` — plans, parts and dielines in CADCraft at 1:1 in mm with layers, dimensions and a
    title block; PDF and DXF;
  - `delivery-handoff` — the hand-off of a campaign or any job with several deliverables: finals in
    `deliverables/<platform or use>/`, projects in `source/`, posters, a contact sheet and a
    `README.md` of what is where, a last check; nothing deleted or overwritten;
  - `music-for-video` — background music for a video in SoundCraft with its built-in synth and
    drum synth (no loops ship with it): tempo and structure on the cuts, the peak on the CTA, the
    ending on the end card, a bounce at about −14 LUFS, stems and 15/30/60 s versions; a voice-over
    from the narrator is only a muted reference there, never in the music's bounce;
  - `spec-ad` — a premium spec ad, brand film or product reveal in EffectCraft as one continuous
    camera move through a 2.5D world: stations on a beat grid that picture and SoundCraft's music
    and sound effects share, depth of field, motion blur on the fast moves, whooshes on the
    camera's speed peaks, 16:9, 9:16, 1:1 and 4:5 from one scene, a half-resolution preview first;
  - `storyboard` — a shot-by-shot `storyboard.md` and numbered storyboard sheets in FigCraft or
    VectorCraft for approval before anything expensive is made; no clip before its panel is
    approved;
  - `video-prompts` — the motion prompt per clip for the AI video tool you bring (such as
    ArtCraft), in the shape the model reads, 2–3 takes judged, everything logged in `prompts.md`;
  - `image-generation` — a picture from a prompt with `generate_image`: when to generate and
    when to build it in the apps, the prompt and the references, a few takes and choosing one,
    never text, a logo or your real product in the picture, never an API key, and what to do
    when this computer has no generator; it comes with every template whose brief has prompts
    for an AI tool;
  - `ai-commercial` — a product commercial from generated stills and clips: a look bible, one
    approved presenter reference, the real product as the reference and its label composited,
    never generated, stills approved before image-to-video, the edit in FilmCraft;
  - `ugc-video` — UGC-style ads (review, try-on, tutorial, unboxing) from a real creator's footage
    or a fictional AI presenter that is never passed off as a real customer;
  - `product-scenes` — generated product photography in ten modes (studio, hero, lifestyle, flat
    lay, floating, close-up, on-model, seasonal, infographic, creative) around your real product,
    its packshot and label composited in PhotoCraft;
  - `broll-cutaways` — b-roll cutaways over a finished video in FilmCraft, timed to the
    transcript's words, the sound running on and the length unchanged;
  - `motion-direction` — how things move, for every video skill (it comes along with them): one
    motion character, easing by role, durations, stagger, reading time, transitions with a cause,
    depth and camera, and the moves that make a film look generated;
  - `talking-head-edit` — a raw recording of someone talking, edited in FilmCraft: the best take
    of each sentence chosen from the transcript, the cut list approved before any cut, pauses and
    fillers out, jump cuts hidden, graphics and cutaways while the voice runs; the recording
    itself is never changed;
  - `captions` — captions and subtitles from the transcript: page size, placement inside each
    format's safe zone, the spoken word emphasized when asked, burned in or as `.srt` / `.vtt`;
  - `shorts-cutdowns` — short vertical clips out of a long video: 8–12 candidates scored from the
    transcript with their time ranges, you pick, then each is cut on sentence ends, reframed to
    9:16 and captioned; nothing is posted;
  - `youtube-package` — a YouTube video's packaging in `youtube.md`: ten titles checked against the
    60 and 40 character cut-offs with two kept, a thumbnail of at most three words that never
    repeats the title (looked at 320 px wide), chapters from the transcript, the description,
    the end plate and a short sting;
  - `product-demo-video` — a demo or walkthrough built only from the product's real screens
    (your screenshots and recordings, or FigCraft frames): a step table, a storyboard, then a
    device frame, cursor and clicks, zooms, callouts, narration and music;
  - `explainer-video` — one idea explained in 30–90 s: the script, the narration recorded first,
    every scene timed from the narration's files, and diagrams that build as they are named;
  - `lower-thirds` — name straps over footage: one design in EffectCraft, a clip per name with
    an alpha channel, tested with the longest name, empty on the first and last frame, laid over
    the cut in FilmCraft;
  - `logo-sting` — the brand's mark drawn on or built on in 2–5 s, landing on a sound hit; as
    video, with alpha and as Lottie;
  - `data-video` — numbers from GridCraft or a CSV as a film: the still chart approved first,
    then revealed in reading order with counters and honest axes; every figure is in the data;
  - `photo-slideshow` — your photos as a film in FilmCraft: a planned order, a different slow
    move on every picture, changes on the beat, portrait and landscape mixed without stretching;
  - `video-editing` — editing footage you already have in FilmCraft: shortened and cleaned from
    its transcript (pauses, fillers, retakes), captioned, reframed for another format, the sound
    cleaned and leveled, graded, with chapters; a cut list you approve before anything is cut,
    a half-size preview, and every finished file measured (size, rate, length, loudness).
- `ad-creative` (refreshed from version 2.12.1), `carousel` and parts of `ad-variants`,
  `creative-review`, `promo-video` and `social-formats` adapt material from marketingskills by
  Corey Haines (MIT); `graphic-design`
  and `creative-review` also from Anthropic's `frontend-design` and `canvas-design` skills and
  Impeccable by Paul Bakaus (Apache 2.0). `marketing-strategy`, `campaign-plan` and the marketing
  parts of other skills are built from the training of Alex Cattoni, Joanna Wiebe, Oren John and
  Simplilearn's course. `storyboard`, `video-prompts`, `ai-commercial`, `ugc-video`,
  `product-scenes` and `voice-over`'s `directing.md` adapt superCMO-skills (Apache 2.0);
  `spec-ad` the method of marketing-videos by Sub Level and product-launch-video by Every
  (MIT); `broll-cutaways` agent-skills by NOVO SpA (MIT); `motion-direction` motionmaxxing by
  Tejas Makwana and HyperFrames by HeyGen (Apache 2.0), cinetic by Leonxlnx and bang-motion by
  Bang Tutorial (MIT), which the video gates of `creative-review` adapt too; `talking-head-edit`
  ghost-editor by kurbaitaev (MIT) and `captions` the caption reference of HyperFrames
  (Apache 2.0); `shorts-cutdowns` claude-shorts by Daniel Agrici (MIT);
  `product-demo-video` video-shotcraft by Vincentwei1021, `explainer-video` and `data-video` the
  explainer and data references of HyperFrames (Apache 2.0). `copywriting` adapts
  marketingskills and founder-skills by Ognjen Gatalo (MIT); `web-images` marketingskills and
  claude-seo by AgriciDaniel (MIT); `ui-screens`' conversion screens and `app-store-assets`'
  listing text marketingskills (MIT). The signs of a generated look in `ux-review`, the polish
  pass of `ui-screens` and the bright-element rule of `graphic-design` adapt unslop by Damir
  Sokolovsky (CC BY 4.0); the tone of `brand-kit` and the check before publishing of
  `social-formats` adapt ECC by Affaan Mustafa (MIT); the brand voice check of `creative-review`
  adapts Anthropic's knowledge-work-plugins (Apache 2.0). The licenses and sources are in
  `skills/NOTICE.md`.
- **Your own:** a folder `~/.craftcrew/skills/<name>/` with a `SKILL.md` that starts with

  ```markdown
  ---
  name: <name>
  description: What it does. Use it when … (at most 1024 characters; `description: >` over several lines is fine)
  ---
  ```

  and any other files it points to (a description with a colon and a space in it goes in quotes
  or under `description: >`: the frontmatter is YAML). One named like a built-in replaces it. The folder may be a
  link to a skill you keep elsewhere, and a link inside it may point to another file of the same
  skill. `craftcrew skills list` names every folder it left out, with why (no `SKILL.md`, no
  description, a name that is not the folder's, a link that leaves the skill).
- **On or off:** Settings › Skills, or `craftcrew config set skills.disabled <name>,<name>` (on:
  an agent may be given it for a message it fits; off: only a session or a template that names
  it). `craftcrew skills list` shows them all.
- **Per session:** the Sessions screen says **Skills · auto** until you choose: for every
  message the agent gets the skills that fit it, and the open panel shows which those are for
  the message you are writing, each with why (always, fits the message, with another, the
  template's, yours). Tick or untick one and the session has a choice, **Skills · N**: exactly
  those for every message, until **Auto**. From the command line: `craftcrew session send
  --skills <a>,<b>` (`none` for none), and `craftcrew skills preview --prompt "…" --apps
  filmcraft` to see what a message would be given without sending it.
- **Your Claude skills:** if you keep skills for Claude Code or other agents, CraftCrew can
  offer them to a session. Settings › Skills › **Look in my skill folders** (or `craftcrew
  config set skills.sources ~/.claude/skills,~/.agents/skills`; any folder of skills works)
  lists them with a search; `craftcrew skills list --all` does the same. The folders are only
  read, and none of these skills is given to an agent unless a session chooses it.
  - **text** skills (only `.md`, `.json`, `.csv` and `.txt` files) can be chosen: tick
    `claude:<name>` under Skills › Show all, or `--skills claude:<name>`. The agent gets a copy
    in the session's folder without the skill's `allowed-tools` and `hooks`: a skill is text to
    read and grants nothing. One named like a CraftCrew skill is given as `claude-<name>`, so
    both are there. Take the tick off and the copy is gone with the next message.
  - **needs programs** (scripts, a `package.json`, `allowed-tools: Bash`, anything that is not
    text) are listed with the reason and cannot be chosen: agents work only through the
    CraftCrew tools.
  - Marks say what a skill's text asks for: **names an API key** (CraftCrew gives agents no
    keys, so that part will not work), **asks to sign in**, **sends usage data**.
  - `craftcrew skills import claude:<name> [--as <new-name>]` copies a text skill into
    `~/.craftcrew/skills`, where it is yours like any other and no longer follows the original.
- **Do the commands still exist?** Apps rename commands between versions, and a skill goes on
  naming the old one. `craftcrew skills check` reads every skill, template and recipe (built-in
  and yours; `craftcrew skills check <name>` only that one) and holds each app command it names
  against the command lists of the versions you have installed:

  ```
  skill badge-maker
    ~/.craftcrew/skills/badge-maker/SKILL.md:8: `shape.rectangel` is not a command of any installed app (VectorCraft has `shape.rectangle`)
  ```

  It ends with 1 when it finds one. `--notes` also lists what it could not decide (an app the
  text names has no whole command list here); an app whose list was never read is named with
  the command that reads it. No app is started.
- A skill you put in a working folder's `.claude/skills/` or `.agents/skills/` yourself is never
  touched; CraftCrew replaces only its own copies (the ones with `.craftcrew-managed`).

### 6.9 Prompt templates

A template is a ready, detailed brief for one kind of work: a one-take 2.5D spot, a Reels ad, an
App Store preview, an AI commercial, a UGC review, b-roll over a talking head, product scenes, a
poster or a billboard, a static social ad, a storyboard or a motion prompt, a voice-over script, a
whole campaign, a photo to fix or a folder of photos to make ready, a recording to edit, a YouTube
package, a product demo or an explainer, name straps and a logo sting. CraftCrew has about 260 of
them in seventeen categories; you can add your own.

- **Use one:** on the Sessions screen, **Template** in the composer opens the list (search it, or
  pick a category chip; hover a template for its skills and the fields it fills). Pick one, then
  write what you want in your own words — the product, the brand, the audience, what to stress —
  and send. From the terminal: `craftcrew templates list [<search>]`, `craftcrew templates show
  <id>`, `craftcrew session send --template <id> "what you want"`.
- **It stays with the session:** the next messages of the session go with the same template until
  you take it off (× on the chip, `--no-template`) or pick another; each is told it goes on with
  that work, not to start the brief over. A Talk message goes without it and leaves it for the next
  work message.
- **What the agent gets:** the message stays your own words (the chat shows them with a small
  "Template: …" under them); the whole brief is copied to the session folder
  (`work/templates/<id>.md`), and every agent that works on the message is told of it when it
  runs: the one agent, or a crew's coordinator and each app's agent, or the planner and each
  phase. The agent fills every `{{FIELD}}` from your request, the material and `brand.json`,
  keeps the template's structure, sizes, formats, order of work and checks unless you ask
  otherwise, lists what it had to choose
  itself as ASSUMPTION, and never invents what can be checked in the real world (prices, ratings,
  results, reviews, dates, addresses, phone numbers, web addresses). It writes the copy in the
  language you wrote in.
- **Generic by design.** A template fixes the format and the craft (lengths, sizes, structure,
  safe zones, loudness, checks), never one job's content: the product, brand, market, language,
  occasion and every line of copy are fields filled from your words and material. Each lists its
  inputs, what it delivers, the order of work and the checks the agent runs before it hands over.
- **Templates that need an AI tool.** A template whose brief has prompts for an AI image, video
  or music tool says so in the list (hover it in the window; `*` in `craftcrew templates list`),
  in the words that fit this computer. With a picture generator (above: Pictures from a prompt)
  its stills are made in the session, and only the clips and the music are yours to generate.
  Without one, everything is: the agent writes the prompts to a file for you, builds everything
  that can be built in the apps, and says what is still to generate and where to put it. No
  video and no music is ever made from a prompt by CraftCrew.
- **Skills:** the template's skills go with that message's agents only; the session's own choice
  of skills stays as it is. The window says so above the chat when a template names a skill that
  does not exist.
- **Phases:** the full campaigns are made for **Plan first**: a message sent with one plans first
  (from the window, the terminal and MCP alike) unless you turn Plan first off (`--no-plan`).
- **A file of yours that is not listed** has a mistake in its frontmatter: `craftcrew templates
  list` names it, with why.
- **Your own:** `~/.craftcrew/templates/<id>.md` (sub-folders are fine; a leading `NN-` in the
  file name only orders them):

  ```markdown
  ---
  name: Cafe menu board
  category: My templates
  description: Our A3 menu with this week's dishes.
  skills: graphic-design, typography
  plan_first: false
  ---
  A3 menu for {{CAFE}}: {{DISHES}} with prices from prices.txt …
  ```

  One with a built-in's id replaces it. The built-in ones are in the repo's `templates/`, whose
  README has the rules they follow (a good start for your own). Add `generator: true` when your
  brief hands prompts to an AI tool.

## 7. Everyday workflows

**Poster from two apps**

```sh
craftcrew run "Make a poster for Sarajevo Jazz: logo in VectorCraft, photo in PhotoCraft, export a PNG" \
  --apps vectorcraft,photocraft --mode single
```

**The same job in every app at once**

```sh
craftcrew run "Export every open document as PDF and take a screenshot" --all --mode per_app
```

**A folder of photos without AI**

When only the files change (another format, another size, one ready look), no agent is needed:
the installed command line program of PhotoCraft or LightCraft does the whole folder.

```sh
craftcrew images convert ~/CraftCrew/shoot --format webp --quality 82
craftcrew images resize  ~/CraftCrew/shoot --long-edge 1600                       # proportions kept, never enlarged
craftcrew images resize  ~/CraftCrew/shoot --width 1080 --height 1350 --fit fill  # exactly 1080 × 1350, cut from the middle
craftcrew images develop ~/CraftCrew/raw --preset <preset id> --long-edge 2048    # LightCraft, RAW files too
craftcrew images actions ~/CraftCrew/shoot --actions ~/CraftCrew/border.json      # a recorded PhotoCraft action list
craftcrew recipe run resize-folder --var folder=$HOME/CraftCrew/shoot --var long_edge=1600
```

Each run is a task of its own (`craftcrew tasks`, `craftcrew cancel <id>`), and the results are new
files in its folder, `~/CraftCrew/tasks/<id>/<converted|resized|developed|actions>/`, named
`<name>_<width>x<height>.<format>`. A name that is taken gets `-2`: nothing is ever written over, and
the folder you gave is not touched. The command prints a row per file; one that fails does not stop
the others, is listed with the program's reason (also in `errors.txt` beside the results), and makes
the exit code 5. The files are read only inside `~/CraftCrew`. `convert`, `resize` and `actions` need
`photocraft-cli`, `develop` needs `lightcraft-cli`: without the program nothing runs and the message
says how to install it (`craftcrew install-cli photocraft`). An action list can run any PhotoCraft
command, so `actions` asks for your approval in the standard mode. Agents have the same batch as the
tool `images_batch`, and its results then go into their task's or session's folder.

**Work from a folder of material**

```sh
craftcrew run "Retouch every photo and lay them out on an A4 page with the title from brief.txt" \
  --apps photocraft,designcraft --mode single --folder ~/Pictures/Concert --folder ~/Documents/Brief
```

**Move a document between apps without AI**

```sh
craftcrew transfer vectorcraft photocraft --format png --as open
```

**Two agents, pick the better result**

```sh
craftcrew recipe run better-of-two --var task="Simplify the logo" --var input=~/Desktop/logo.svg
craftcrew recipe pick <run-id> b          # open the chosen result in the app
```

**Follow and continue**

```sh
craftcrew tasks                           # newest first
craftcrew show <id>                       # everything about one task
craftcrew attach <id>                     # follow it live
craftcrew continue <id> "Now a square version"
craftcrew open <id>                       # its folder in Finder
```

**From a script**

Every command that lists or shows something takes `--json`. How a command ended is in its exit
code, so a script does not have to read the text:

| Exit code | Meaning |
|---|---|
| 0 | Done. |
| 1 | Failed (anything not named below). |
| 2 | Wrong usage: an unknown command or option, a missing or invalid argument. |
| 3 | The daemon is not available: it does not run and cannot be started, does not answer, or is another version. |
| 4 | Not found: no task, session, recipe, recipe run, template, skill or approval with that name. |
| 5 | The work the command followed failed or was cancelled (`run`, `continue`, `resume`, `attach`, `session send`, `recipe run`, work in phases). |
| 6 | The work the command followed stopped for you: a plan or a phase waits for your decision, or the agent asked questions (or "shall I start?") instead of working. What waits is printed; this is not an error. |
| 130 | Left with a second Ctrl+C. |

With `--json` an error is one JSON object on stdout, where the script reads, and nothing on
stderr: `{"error": "no task \"ab12\"", "kind": "not_found", "exit_code": 4}` (`kind`: `failed`,
`usage`, `daemon_unavailable`, `not_found`, `task_failed`, `waits_for_user`). Stdout is always
one JSON document: a check that printed its rows and found something wrong (`craftcrew deps check
--json` with a required tool missing, `deps install --json` with a row that did not install) ends
with code 1 and prints nothing after the rows, which say what is wrong. Output that nobody
reads is dropped quietly: `craftcrew tasks --json | head -1` ends with 0.

```sh
craftcrew session send --plan-first --app vectorcraft "A fox logo"; code=$?
[ "$code" = 6 ] && echo "the plan waits for a decision"
```

## 8. Recipes

A recipe is a saved combination of steps across apps, in TOML. Built-in ones:

| Recipe | What it does |
|---|---|
| `same-prompt-everywhere` | The same prompt in every installed app (agent per app), then a summary with a screenshot from each. |
| `raw-to-pdf` | LightCraft develops a RAW photo, PhotoCraft retouches it, DesignCraft lays out a page and exports a PDF. |
| `logo-everywhere` | The active VectorCraft document as SVG, PDF and PNG in several sizes, then a preview in PhotoCraft. Without AI. |
| `better-of-two` | Claude and Codex each do the same task in headless sessions; a judge compares and suggests the better one; you pick. |
| `resize-for-platforms` | One visual re-laid out in FigCraft for every social format you list (feed, reels, stories, TikTok, thumbnails…), inside the safe zones; one file per format. Follows the `social-formats` skill. |
| `pitch-deck` | A deck from a brief in DeckCraft (`.pptx`, `.pdf`), then the final PDF with bookmarks and an email copy in PdfCraft. |
| `report-pack` | Data (`--var data=…`) to a checked GridCraft workbook, a DeckCraft deck with charts of the same numbers, and one combined PDF in PdfCraft. |
| `proposal-pdf` | A proposal written and laid out in WordCraft (`.docx`, `.pdf`), finished in PdfCraft. |
| `product-render` | A product modelled in SolidCraft, its material in MaterialCraft, labelled in TextureCraft, renders finished in PhotoCraft. |
| `captions-and-loudness` | Every video of a folder (`--var folder=…`) gets captions written from its speech and burned in, then its loudness set (`--var lufs=-14`). No app and no AI: the media tools do it. Needs a speech-to-text program (`craftcrew deps`). |
| `folder-to-contact-sheet` | A sheet of frames (`--var tiles=4x3`) for every video of a folder, then the list of the sheets with their sizes. No app and no AI. |
| `video-to-shorts` | Vertical shorts from one long video (`--var video=…`): the media tools find the scenes, an agent in FilmCraft (read-only) chooses the moments, and the media tools cut, crop and export each for `--var platform=shorts` (or `reels`, `tiktok`), with `--var captions=yes` burned in. |
| `convert-folder` | Every image of a folder in another format (`--var format=webp --var quality=82`), in the task's folder. Without AI; needs `photocraft-cli`. |
| `resize-folder` | Every image of a folder at a longer side you give (`--var long_edge=1600`), proportions kept, never enlarged, in the task's folder. Without AI; needs `photocraft-cli`. |
| `creative-audit` | A marketing audit of an image or video in the app you name (`--var app=…`, FilmCraft by default): scores per criterion and the three most important changes in `review-<file>.md`. Follows the `creative-review` skill; the original stays as it is. |

```sh
craftcrew recipe list
craftcrew recipe show raw-to-pdf
craftcrew recipe run raw-to-pdf --var raw=~/Pictures/IMG_0042.CR3 --var out=~/Desktop/poster.pdf --dry-run
craftcrew recipe run raw-to-pdf --var raw=… --var out=…
craftcrew recipe run resize-for-platforms --var source=~/Desktop/poster.png --var campaign=spring
craftcrew recipe run creative-audit --var file=~/CraftCrew/sessions/b3lq5m/promo-v2.mp4 --var placement="Instagram Reels, installs"
craftcrew recipe run captions-and-loudness --var folder=~/Movies/interviews --dry-run   # the command for each file
craftcrew recipe run video-to-shorts --var video=~/Movies/talk.mp4 --var platform=reels --var captions=yes
craftcrew recipe runs
craftcrew recipe resume <run-id>          # run the failed/cancelled steps again
```

Your own recipes live in `~/.craftcrew/recipes/<name>.toml` (one with a built-in's name replaces
it). The desktop app's Recipes screen has **New recipe** and **Make your own copy** with an editor
that checks the file and shows errors by line and column. A small example:

```toml
#:schema ./schema.json
name = "Logo, then poster"
description = "A logo in VectorCraft, placed into a PhotoCraft poster."

[vars.title]
description = "Text on the poster"
default = "Sarajevo Jazz"

[[steps]]
id = "logo"
kind = "agent"                 # agent | app (one command) | transfer | summary | images (a batch on files)
apps = ["vectorcraft"]
prompt = "Draw a logo for {{vars.title}} and export it as PNG."

[[steps]]
id = "to-photocraft"
kind = "transfer"
needs = ["logo"]               # runs after `logo`
from = "vectorcraft"
to = "photocraft"
format = "png"
as = "place"

[[steps]]
id = "poster"
kind = "agent"
needs = ["to-photocraft"]
apps = ["photocraft"]
permission = "auto"            # this step's own mode
prompt = "Make an A3 poster around the placed logo with the title {{vars.title}}."
```

Steps without `needs` between them run at the same time; `foreach` repeats a step per app
(`{{app}}`) or per value of a list such as `"{{vars.sizes}}"` (`{{item}}`);
`{{steps.<id>.output}}` and `{{steps.<id>.files}}` pass results on, and `{{workspace}}` is the
workspace folder as a whole path. An agent step may name its `agent` (`claude`, `codex` or
`gemini`), work `headless = true` (no app windows, on copies in its task folder) and take an
`input` file to work on a copy of; any step may carry a `fail_message` for the user. A step of
`kind = "images"` is a batch on image files without AI (see "A folder of photos without AI" in
§ 7): `command` is `convert`, `resize`, `develop` or `actions`, and `params` holds `inputs` and the
operation's own values, as in `params = { inputs = ["{{vars.folder}}"], long_edge = 1600 }`.
`recipes/schema.json` gives completion in editors.

**Work on files without AI.** A step of `kind = "tool"` runs one of the media tools itself: no
app is started and no agent runs, so it costs nothing of your subscription. With `foreach =
{ files = "…" }` it runs once for each file of a folder:

```toml
[vars.folder]
type = "folder"                # file | folder | choice | text; the window gives a file or a folder "Browse…"
description = "The folder with the videos"

[vars.captions]
type = "choice"
choices = ["no", "yes"]
default = "no"

[[steps]]
id = "sheets"
kind = "tool"
tool = "media_run"             # or "image_info" with arguments = { paths = [...] }
run = "look"                   # the media tool: caption, cut, export, fit, look, loudness, scenes…
foreach = { files = "{{vars.folder}}/*.{mp4,mov}" }
arguments = { input = "{{item}}", tiles = "4x3", output = "{{item.stem}}_sheet.png" }

[[steps]]
id = "captions"
kind = "tool"
tool = "media_run"
run = "caption"
needs = ["sheets"]
when = "{{vars.captions}} == 'yes'"      # otherwise skipped, and what needs it with it
foreach = { files = "{{vars.folder}}/*.{mp4,mov}" }
arguments = { input = "{{item}}", transcribe = true, output = "{{item.stem}}_captioned.mp4" }
```

`{{item}}` is the file's whole path (a name with spaces stays one file), `{{item.name}}` and
`{{item.stem}}` its name with and without the extension, `{{index}}` its number. The results go
to the step's own folder in the workspace (`{{steps.<id>.folder}}`, `{{steps.<id>.files}}` for
the next step); your folder is read, never written in. `--dry-run` prints the exact command for
each file. An empty argument is left out, so an optional variable with `default = ""` can be
passed straight through.

An agent step may choose more than its app: `skills = ["shorts-cutdowns"]` (instead of the ones
picked from the prompt), `template = "…"`, `model`, `effort` and `folders = ["{{vars.video}}"]`
(material it may read).

## 9. Using CraftCrew from your own Claude (MCP)

`craftcrew mcp` makes CraftCrew available to Claude Code or Claude Desktop. Your Claude hands
the work to CraftCrew and follows it; CraftCrew's agents do it in the apps, so your own
conversation stays short.

```sh
cargo install --path apps/craftcrew
claude mcp add craftcrew -- craftcrew mcp
```

Claude Desktop (`claude_desktop_config.json`):

```json
"mcpServers": { "craftcrew": { "command": "/Users/<you>/.cargo/bin/craftcrew", "args": ["mcp"] } }
```

Tools your Claude gets:

| Tool | Use |
|---|---|
| `apps_status` | which apps are installed and running |
| `run_task` | prompt, `apps` or `all_apps`, `folders`, `input` (one file to work on, copied into the task folder), `mode`, `agent` (claude, codex, gemini, both), `permission`, `wait_seconds` |
| `task_status` | state, final text, files (with subfolders, as full paths), screenshots, pending approvals, and how far a session's message is while it works; can wait up to 600 s |
| `task_result` | the same plus what it made as images your Claude can look at: the newest result pictures and the last screenshot, made small |
| `continue_task`, `cancel_task`, `list_tasks` | follow-ups |
| `list_recipes`, `run_recipe`, `recipe_status` | recipes, including the judge's decision |
| `transfer` | move a document between apps (`name` for the file, `agent` and `permission` when an agent does it) |
| `list_approvals`, `decide_approval` | answer risky actions (your Claude should ask you first): `approve`, `deny`, `always` for the rest of that task, `always_command` for that command from now on |
| `session_send` | a message to a session (`session`; none: a new one), answered as one thing however many agents did it: `prompt`, `apps`, `folders`, `agent`, `permission`, `template`, `talk` (only answer: nothing is made), `plan_first`, `auto_accept`, `auto_next`, `wait_seconds`. The agent tells talk from work; the result says what to do next: `questions` (a quiz before it starts), `proposed` (it was not sure and offers to start; how to say yes) |
| `session_message` | a session's message again (`session`, `task`; none: the last), waiting up to `wait_seconds` for its answer |
| `session_phases` | a session's work in phases: state, plan, each phase's latest report (files and previews as full paths), why an automatic run stopped; can wait up to 600 s |
| `decide_phase` | `approve`, `improve` (with `comment`) or `decline` the plan (`target: "plan"`) or a phase (its number), `next` to start the next phase; your Claude asks you first unless you told it to decide |
| `list_sessions` | your sessions, the latest first; one that works says how far it is, as `craftcrew session list` does |
| `session_files` | what a session made: per message, by app and version, each file with its path, kind and size |
| `get_file` | look at a file from the CraftCrew folder: an image comes as a small picture (`max_px`, default 1024), a video as its poster frame with size, length and codecs, a text file as text |
| `list_templates`, `list_skills` | the prompt templates (for `template` of `session_send`) and the skills the agents work with |
| `narrate` | speak a text with your narrator: a sound file and subtitles |
| `app_screenshot` | a picture of a running app's window |
| `health` | what `craftcrew doctor` checks: agents, apps, the settings file, the narrator, the programs media work needs |

Example of what to say to your Claude: *"Use CraftCrew to retouch the photos in
~/Pictures/Concert in PhotoCraft and make a contact sheet; wait for it and show me the result."*

Your Claude sees what was made, not just where it is: *"Show me what the last CraftCrew session
made"* is `list_sessions`, `session_files` and `get_file` for each picture. Pictures are made
small on the way (a 4K export does not fit in one answer); the files themselves stay as they are
in `~/CraftCrew`. `get_file` reads only there.

Or, for a big job in phases: *"Ask CraftCrew for a 15-second promo video for the app launch with a
voice-over, plan first; show me the plan and each phase's report, and ask me before you approve
anything."* Your Claude calls `session_send` with `plan_first`, shows you the plan from
`session_phases`, and `decide_phase` with your answer for the plan and for every phase.

## 10. Settings

Edit them on the Settings screen, with `craftcrew config set <key> <value>`, or in
`~/.craftcrew/config.toml` (comments are kept).

A mistake in the file is said, not swallowed. A setting CraftCrew does not know (a name typed
wrong, like `default_permision`) changes nothing, so the setting you meant keeps its default:
`craftcrew doctor`, the daemon's log (once) and the next `craftcrew config set` name it, with the
known setting that is closest. A file that cannot be read at all (it does not parse, or a setting
has a value that is not allowed) starts no task: `craftcrew doctor` says why and how many tasks
wait, and they start by themselves when the file is fixed.

The most useful ones:

| Key | Default | Meaning |
|---|---|---|
| `default_agent` | `claude` | agent when a task does not say: `claude`, `codex` or `gemini` |
| `agents.<agent>.model` / `agents.<agent>.effort` | empty | the model and effort an agent uses when a task does not choose (empty: the CLI's own); `craftcrew agents models` lists what each offers |
| `default_mode` | `per_app` | `per_app` or `single` |
| `default_permission` | `standard` | `read`, `standard`, `auto`, `dangerous` |
| `confirm_dangerous` | `true` | the desktop app asks before dangerous runs |
| `ask_before_restart_in_dangerous` | `false` | `true`: a task in Dangerously skip permissions mode asks before it restarts an app you opened yourself (the other modes always ask) |
| `max_turns` | `40` | turns per task |
| `approval_timeout_s` | `300` | seconds to wait for your approval |
| `isolate_mcp` | `true` | agents get only the CraftCrew hub, none of your other MCP servers: Claude Code with `--strict-mcp-config`, Codex with each server of `~/.codex/config.toml` turned off for the run (not possible for Gemini: `agy` always loads `~/.gemini/config/mcp_config.json`; `craftcrew doctor` names them) |
| `isolate_skills` | `true` | agents get only CraftCrew's skills (and the CLI's built-in ones), none of your own. Claude Code: none from `~/.claude`; your settings, `CLAUDE.md` and plugins there stay out too (`--setting-sources project,local`). Codex: none from `~/.agents/skills` and `~/.codex/skills`, and no plugins (their skills, hooks and MCP servers); its own skills such as `imagegen` stay. Gemini has no such switch. `craftcrew doctor` says what a Codex task leaves out or loads |
| `approval_timeout_s` | `300` | seconds to wait for your approval (a task's connection to the apps waits this long on top of the app's own time, however high you set it; a task that is running takes a change with its next start) |
| `isolate_mcp` | `true` | agents get only the CraftCrew hub, none of your other MCP servers (not possible for Gemini: `agy` always loads `~/.gemini/config/mcp_config.json`; `craftcrew doctor` names them) |
| `isolate_skills` | `true` | Claude Code agents get only CraftCrew's skills (and Claude Code's built-in ones), none of your own from `~/.claude`; your `~/.claude` settings, `CLAUDE.md` and plugins stay out too (`--setting-sources project,local`). Codex and Gemini read no `~/.claude` skills |
| `concurrency.global` / `per_app` / `claude` / `codex` / `gemini` | 3 / 1 / 2 / 2 / 1 | how many tasks at once |
| `apps.<app>.default_permission` | — | a mode for one app only |
| `apps.<app>.automation_read_roots` | your home | where VectorCraft/PhotoCraft may read files |
| `apps.<app>.always_on` | `false` | keep the control channel even when opened from the Dock |
| `updates.check_every_hours` | `6` | how often to look for new releases |
| `updates.self_release_url` | GitHub `mmuminovic/craftcrew` latest release | where CraftCrew's own newest release is read (the top bar's Update button) |
| `apps_lifecycle.quit_on_daemon_stop` | `true` | quit the apps CraftCrew started (not yours) when the daemon stops |
| `apps_lifecycle.idle_quit_minutes` | `0` | quit them after this many minutes with no task running; `0`: never; the next task starts them again |
| `ui.notifications` | `false` | macOS notifications (done, failed, approval, limit, new release) |
| `skills.disabled` | `[]` | skills agents are not given unless a session or a template names them (section 6.8) |
| `skills.sources` | `[]` | folders of your own skills a session may choose from, e.g. `~/.claude/skills`, `~/.agents/skills`; only read (section 6.8) |
| `sessions.default_mode` | `per_app` | how a new session works: `per_app` (an agent per app, several apps through a coordinator) or `single` (one agent for every app) (section 6.7) |
| `sessions.fresh_after_tokens` | `150000` | a session's next message starts a fresh agent conversation when the last one's context is bigger; `0`: never (section 6.7) |
| `sessions.coordinator_model` | `""` | the model of the coordinator of a crew's message (section 6.7); empty: the message's own |
| `sessions.coordinator_effort` | `""` | the coordinator's effort; empty: the message's own |
| `sessions.auto_accept` | `false` | work in phases, for new projects: the plan and every phase that ends well are approved by themselves (section 6.7) |
| `sessions.auto_next` | `false` | work in phases, for new projects: after an approval the next phase starts by itself (section 6.7) |
| `sessions.max_turns` | `80` | turns per run of a message, a step or a phase of a session (section 6.5) |
| `sessions.auto_continue` | `2` | how many times a part of a session that ran out of turns goes on by itself before it fails; `0`: never (section 6.5) |
| `sessions.stall_minutes` | `20` | a running part of a session whose agent gives no sign of life for this long is marked as stalled (not stopped); `0`: never (section 6.5) |
| `sessions.max_minutes` | `0` | stop a part of a session whose run takes longer than this many minutes (it fails as timed out and can be continued); `0`: no limit (section 6.5) |
| `sessions.phase_fresh` | `true` | in work in phases, each phase starts a fresh agent conversation (the plan, the reports and `crew.md` carry the context); `false`: it goes on with the one before (section 6.7) |
| `history.keep_events_days` | `0` | days the steps of a task are kept (what the agent reported as it worked: most of the database); `0`: for good. Older tasks still show their prompt, answer and files (section 11) |
| `history.keep_days` | `0` | days app commands (tasks of one command), the prompt files of ended tasks and the command lists of old app versions are kept; `0`: for good |
| `images.generate` | `true` | agents may make a picture from a prompt with `generate_image` (Codex's own image tool, on your ChatGPT plan; no key); `false`: never. A session can say otherwise (Options › Images) |
| `images.max_per_message` | `8` | how many pictures one message may make before each further one asks you; `0`: every picture asks. In "Auto" the pictures past the limit are refused, in "Dangerously skip permissions" nothing is asked |
| `narration.provider` | `edge` | who speaks voice-overs: `edge` (Microsoft Edge TTS, free) or `elevenlabs` (your key, Settings › Narrator or `craftcrew tts key set`; skill `voice-over`) |
| `narration.edge.voice` / `language` | `en-US-AriaNeural` / `en-US` | Edge TTS's voice and language (`craftcrew tts voices --provider edge`) |
| `narration.elevenlabs.voice` / `model` | — / `eleven_multilingual_v2` | ElevenLabs' voice (a voice_id) and model; the key itself is never in this file |

```sh
craftcrew config path                     # where config.toml is
craftcrew config get max_turns
craftcrew config set max_turns 100
```

## 11. Where things are

| Path | Contents |
|---|---|
| `~/CraftCrew/tasks/<id>/` | one folder per task: results, `screenshots/`, a headless task's `material/` copies |
| `~/CraftCrew/sessions/<id>/` | one folder per session: every file of all its messages, `screenshots/` |
| `~/CraftCrew/exchange/` | files moved between apps (clean old ones with `craftcrew exchange clean --older-than 30`) |
| `~/.craftcrew/config.toml` | settings |
| `~/.craftcrew/craftcrew.db` | tasks, events, approvals, audit, recipe runs (it only grows until you say how long to keep things: below) |
| `~/.craftcrew/prompts/` | what each task's agent was started with (`<task>.system.md`, its MCP settings); of no use once the task has ended |
| `~/.craftcrew/recipes/` | your recipes |
| `~/.craftcrew/skills/` | your skills (section 6.8) |
| `~/.craftcrew/templates/` | your prompt templates (section 6.9) |
| `<task or session folder>/.claude/skills/`, `.agents/skills/` | the skills the agent got (CraftCrew's copies): Claude's, and Codex's and Gemini's |
| `~/.craftcrew/bin/` | official `<app>-cli` binaries |
| `~/.craftcrew/old-versions/` | previous app versions for rollback |
| `~/.craftcrew/logs/` | daemon and app logs; `daemon.log` is put aside as `daemon.log.1` at 10 MB, so the two take 20 MB at most |

**Keeping the history small.** CraftCrew keeps everything until you say otherwise. After weeks
of work most of the database is the steps of old tasks (every tool call an agent made).

```sh
craftcrew history prune --older-than 30 --dry-run   # what would go, and how much
craftcrew history prune --older-than 30             # remove it; the database file gets smaller
craftcrew config set history.keep_events_days 30    # or: the daemon does it once a day
craftcrew config set history.keep_days 90
```

What goes: the steps (events) of tasks older than that, tasks that are one command sent to an
app (a screenshot, `craftcrew app call`), the files in `~/.craftcrew/prompts/` of tasks that
ended, and the command lists of app versions beyond the newest five. What never goes: the audit,
a task's prompt, answer and error, every file in `~/CraftCrew`, the steps of each session's last
message and of tasks that have not ended. `prune` uses one number for both settings.

## 12. Safety and privacy

- Agents run only as the `claude` / `codex` / `agy` programs on your subscription; API keys in the
  environment are removed before an agent starts, and an agent signed in with an API key is
  refused.
- Agents see only the CraftCrew hub and the apps of their task (unless you turn off
  `isolate_mcp`; Gemini also sees your own `agy` MCP servers, which `agy` always loads), and
  Claude Code agents only CraftCrew's skills, not your own from `~/.claude` (unless you turn off
  `isolate_skills`).
- Apps are never quit by force: they quit normally and ask about unsaved changes.
- Your material folders and documents are not changed without your approval; results go to
  `~/CraftCrew`.
- Dangerous mode, installs, updates, rollbacks, approval decisions (with the program the answer
  came through) and every change of a permission setting (`default_permission`,
  `apps.<app>.default_permission`, `confirm_dangerous`, `ask_before_restart_in_dangerous`: from what
  to what, by whom) and an app restarted without asking in Dangerous mode are in the
  audit log (`craftcrew audit`, Audit screen), which cannot be edited or deleted. Each record
  carries the hash of the one before it: `craftcrew audit --verify` follows them and, if a record
  was changed or removed around CraftCrew, ends with code 1 and names it.

## 13. Troubleshooting

| Problem | What to do |
|---|---|
| "… is running without the control channel" | The app was opened from the Dock. CraftCrew asks to restart it with the channel (it quits normally, asking about unsaved changes); a task in Dangerously skip permissions mode restarts it without asking and writes that to the audit (to be asked there too: `craftcrew config set ask_before_restart_in_dangerous true`). Or set `apps.<app>.always_on`, and it has the channel however it is opened. |
| Screenshot fails: "no frame was presented" | The screen is locked or the app window is minimized or covered. Unlock or bring the window forward. |
| "The agent used up its maximum number of turns" | Press **Continue**; raise `max_turns` for big jobs. |
| A task waits with "waiting for plan limit" | Your subscription limit was reached; it continues by itself after the reset. |
| "VectorCraft reads files only below …" | The material folder is outside the app's read root; add it to `apps.vectorcraft.automation_read_roots` or move the material. |
| `craftcrew run --agent both`: "needs <app>-cli" | Install the app's official CLI: `craftcrew install-cli <app>`. |
| An app's card says "CLI 0.20.1, app 0.22.0" | The app was updated outside CraftCrew and its CLI stayed behind, so agents miss the app's official tools. Press **Install matching CLI** on the card (or **Install matching** on the Updates screen), or run `craftcrew install-cli <app>`. |
| "Claude Code is not signed in through a subscription" | `claude auth login` and choose your Claude.ai account; for Codex `codex logout`, then `codex login` with ChatGPT. |
| "Gemini (Antigravity CLI) is not signed in with a Google account" | Run `agy` once in a terminal and sign in with your Google AI Pro/Ultra account; `craftcrew doctor` shows the result. |
| "the old Orkestar daemon is still running" | `ork daemon --stop`, then start CraftCrew again. |
| Tasks stay queued and nothing starts | `craftcrew doctor`: if it starts with "Settings (config.toml) … the settings cannot be used", fix the line it names in `~/.craftcrew/config.toml`; the tasks start by themselves. |
| A setting you changed in `config.toml` has no effect | Its name may be typed wrong: `craftcrew doctor` lists settings it does not know, with the one you probably meant. |
| "Speech to text is not ready: Speech model is missing" | An agent wanted the words of a recording (for captions, removing pauses, picking short clips) and whisper.cpp or its model is not installed. Install it in Settings › Media tools or with `craftcrew deps install whisper whisper-model` (the model is a download of about 150 MB), then send the message again. Nothing is sent anywhere: the recording is transcribed on this computer, into an `.srt`, a `.words.json` and a `.txt` in the session's assets. |
| Something else | `craftcrew doctor`; logs in `~/.craftcrew/logs/`. For a more detailed daemon log, start it with `CRAFTCREW_LOG=debug craftcrew daemon` (after `craftcrew daemon --stop`). |
