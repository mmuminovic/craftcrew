# Manual checks with real apps

Automated tests only use fake `.app` bundles (`craftcrew-testkit`) and never launch the real
apps (`AGENTS.md`). This file records manual checks with the apps installed in
`/Applications`.

## How to check without touching the user's work

- Only an app that is **not running** gets checked. If the user is working in it, only its
  state is recorded; their app is not quit or relaunched.
- `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` point to a temporary folder, so the real
  `~/.craftcrew` and `~/CraftCrew` are not created. `HOME` stays real, so `/Applications` is found.
- The app gets an isolated profile (`VECTORCRAFT_CONFIG_DIR` set to a temporary folder through
  the daemon's environment, or `open --env`). That way the user's settings, `Data Recovery` and
  libraries are not touched.
- `launchctl setenv` is undone right away (`craftcrew apps always-on … --off`, `launchctl unsetenv`).
- At the end, check that the app is not running and that no variables are left behind.

## How to check an agent's image tool (`cargo xtask smoke --generate`)

CraftCrew makes a picture from a prompt only with an agent CLI's own image tool, on the user's
subscription (docs/ARCHITECTURE.md › AI generation). Four facts the hub tool `generate_image`
rests on need one real run each to confirm. **For Codex they are answered** (the section of
2026-12-08 at the end of this file: codex-cli 0.171.0, one picture in 23 s, nothing asked), and
`image_command` and `image_output` are built on those answers; for `agy` they are not, and it is
not used as a generator. The run spends a little of the plan's image allowance, so **the user
starts it, by hand**; no agent and no `ci` step does.

```sh
cargo xtask smoke --generate codex     # ChatGPT plan, Codex's built-in image tool
cargo xtask smoke --generate gemini    # Google AI plan, agy's generate_image
```

Before: `craftcrew agents capabilities` says `image: yes` for that agent. A Codex that does not
list the `image_generation` feature is too old: the smoke sends nothing and says so (`codex
update`). No app needs to run, and the real `~/.craftcrew` and `~/CraftCrew` are not used. For
Both runs show up as one conversation in the CLI's own history, and the picture stays in the CLI's
own folder (for Codex `~/.codex/generated_images/<thread_id>/`).

What it does: checks the sign-in (subscription only), sends **one** prompt asking for **one**
picture (a red circle; the file is to stay where the tool saved it), waits at most 5 minutes, and
appends a section to this file. For Codex the command is the very one the hub's `generate_image`
starts for a picture (`craftcrew_agents::codex::image_command`: a task's command with the image
tool on, your own skills, plugins and MCP servers off, Codex's own skills on, no hub), so the run
answers for that command too, and the section has a line "What `generate_image` reads from these
events": the conversation, the folder CraftCrew's own reader (`image_output`) looks in, and the
files the answer names. The picture under "Pictures that appeared" lying in that folder means the
tool works as built; a picture somewhere else, or "conversation unknown", means the reader must be
changed to what the run really did (answers 2 and 3). For `agy` the command is the one
of a standard task without apps. Everything the CLI
printed stays in the temporary folder the section names: `events.jsonl` (stdout), `stderr.txt`,
`command.txt`. It deletes nothing, also not the picture.

The section has, filled in by the run: the CLI's path and version, the exact command, how it
ended and after how many seconds, every kind of event with its count, the events about a picture,
the pictures that appeared (path, size, inside or outside the run's folder), the lines about a
permission, and the agent's answer. **Then write the four answers** at its end, from the section
and `events.jsonl`:

1. **Is the image tool offered in a headless run?** Yes when a picture appeared or an event of the
   tool is there; the agent answering `no image tool` means no. Write the tool's name as the
   events spell it.
2. **Which event carries the picture?** The kind (`item.completed/…` for Codex,
   `step_update/tool:…` for agy) and the field with the file's path or the picture's data. Copy
   that one line from `events.jsonl` under the answer (cut long base64 data short).
3. **Where did the file land?** The full path, and whether it is inside the run's folder or in
   the CLI's own (`$CODEX_HOME/generated_images/…`, under `~/.gemini/…`). "Pictures that
   appeared: none" with an event that names a file means the run did not look in that place:
   write the path the event names.
4. **Was a permission asked?** Whether a line about a permission is there, what the headless run
   did (went on, refused, waited until the limit), and, if it was refused, the rule or flag the
   line names.

If the run stops at the limit or the CLI ends with an error, keep the section as it is and write
what happened under answer 1: that is a result too. One run per agent is enough; run it again only
after a new CLI version or to try a rule answer 4 points to.

## 2026-10-12 — VectorCraft 0.9.0: launch with the channel, quit, `always-on`

Environment: macOS 27.0.1, `/Applications/VectorCraft.app` 0.9.0. Before the check VectorCraft
was not running, and port 7979 was free.

```sh
S=$(mktemp -d)
craftcrew() { env CRAFTCREW_HOME=$S/h CRAFTCREW_WORKSPACE=$S/w VECTORCRAFT_CONFIG_DIR=$S/vc-profile craftcrew "$@"; }
```

### 1. Launch with the channel, attach, clean quit

```
$ craftcrew apps status vectorcraft
VectorCraft: not running
  version:  0.9.0
  path:     /Applications/VectorCraft.app
  channel:  7979 (not responding)
  vectorcraft-cli: not installed
$ craftcrew apps start vectorcraft
VectorCraft started with the channel on port 7979 (pid 27654)
$ ps -axww -o pid=,command= | grep VectorCraft.app/Contents/MacOS
27654 /Applications/VectorCraft.app/Contents/MacOS/VectorCraft --control 7979 --automation-read-root /Users/<user> --automation-write-root <S>/w
$ craftcrew apps status vectorcraft
VectorCraft: running with the channel
  …
  pid:      27654
  channel:  7979 (responding)
$ craftcrew apps start vectorcraft
VectorCraft is already running with the channel on port 7979 (pid 27654); CraftCrew uses it
$ craftcrew apps stop vectorcraft
VectorCraft quit (through the control channel)
```

In `~/.craftcrew/logs/apps/vectorcraft.log` VectorCraft logged:
- `control server listening on 127.0.0.1:7979`;
- `control channel confined to the automation roots: read Some("/Users/<user>"), write Some("<S>/w")`;
- at the end, `quitting`.

### 2. App opened without the channel (as from the Dock) and a confirmed relaunch

`open -a` launches the app through LaunchServices, like the Dock and Finder: with no arguments
and without the shell environment.

```
$ open --env VECTORCRAFT_CONFIG_DIR=<S>/vc-profile -a /Applications/VectorCraft.app
$ craftcrew apps status vectorcraft
VectorCraft: running without the control channel (`craftcrew apps restart vectorcraft` relaunches it with the channel)
  …
  pid:      27705
  channel:  7979 (not responding)
$ craftcrew apps start vectorcraft
error: VectorCraft is running without the control channel (pid 27705); `craftcrew apps restart vectorcraft` quits it (you will be able to save your changes) and launches it with the channel
$ craftcrew apps restart vectorcraft < /dev/null
error: VectorCraft is running without the control channel (pid 27705). I will quit it cleanly (you will be able to save your changes) and launch it with the channel. Continue?
confirmation needed: run in a terminal or add --yes
$ craftcrew apps restart vectorcraft --yes
VectorCraft relaunched with the channel on port 7979 (pid 27769)
```

Without the channel, a clean quit goes through macOS:

```
osascript -e 'if application "/Applications/VectorCraft.app" is running then' \
          -e 'ignoring application responses' \
          -e 'tell application "/Applications/VectorCraft.app" to quit' \
          -e 'end ignoring' -e 'end if'
```

VectorCraft (pid 27705) quit, and a new instance was launched with the channel. There were no
open documents, so there was no save prompt either.

### 3. `launchctl setenv` turns on the channel even when opened from the Dock

First a direct check, before the code:

```
$ launchctl setenv VECTORCRAFT_CONTROL_PORT 7979
$ launchctl setenv VECTORCRAFT_CONFIG_DIR <T>/vc-profile
$ open -a /Applications/VectorCraft.app
(process 17944: /Applications/VectorCraft.app/Contents/MacOS/VectorCraft — no arguments)
$ launchctl unsetenv VECTORCRAFT_CONTROL_PORT; launchctl unsetenv VECTORCRAFT_CONFIG_DIR
port 7979 open after ~2 s
→ {"id":1,"method":"ui.inspect","params":{}}
← {"id":1,"ok":true,"result":{"activeDocument":null,"background":[],…,"documents":[],…}}
→ {"id":2,"method":"app.quit","params":{}}
← {"id":2,"ok":true,"result":null}      (VectorCraft quit right away, port 7979 closed)
```

Then through `craftcrew`:

```
$ craftcrew apps stop vectorcraft
VectorCraft quit (through the control channel)
$ craftcrew apps always-on vectorcraft
VectorCraft: the channel turns on even when the app is opened from the Dock or Finder (port 7979).
Takes effect from the next launch; an app that is already running must be relaunched. The daemon restores this after the computer restarts.
  launchctl setenv VECTORCRAFT_CONTROL_PORT 7979
  launchctl setenv VECTORCRAFT_AUTOMATION_READ_ROOT /Users/<user>
  launchctl setenv VECTORCRAFT_AUTOMATION_WRITE_ROOT <S>/w
$ open --env VECTORCRAFT_CONFIG_DIR=<S>/vc-profile -a /Applications/VectorCraft.app
$ craftcrew apps always-on vectorcraft --off
VectorCraft: the channel no longer turns on when opened from the Dock or Finder.
$ launchctl getenv VECTORCRAFT_CONTROL_PORT
(empty)
$ craftcrew apps status vectorcraft
VectorCraft: running with the channel
  …
  pid:      27808
  channel:  7979 (responding)
$ craftcrew apps stop vectorcraft
VectorCraft quit (through the control channel)
```

At the end: VectorCraft is not running, there are no `launchctl` variables, the daemon is
stopped, and the temporary folders are deleted.

### What was not checked

- PhotoCraft was not launched; its token and quitting through macOS are covered by tests with
  a fake bundle.
- The save prompt on quit was not triggered, because no documents were open. The behavior with
  a modified document (the app asks and waits, `craftcrew` reports after 30 s that it is waiting for
  the user) is covered by tests.
- Opening without `VECTORCRAFT_CONFIG_DIR` (with the user's real profile) was not done, so the
  user's data stays untouched.

## 2026-10-12 — VectorCraft 0.9.0: `craftcrew app` (`call`, `inspect`, `screenshot`)

Same environment as above: temporary `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` and
`VECTORCRAFT_CONFIG_DIR`. Before the check VectorCraft was not running, and port 7979 was free.

### 1. Requests through the daemon

```
$ craftcrew apps start vectorcraft
VectorCraft started with the channel on port 7979 (pid 61935)
$ craftcrew app vectorcraft inspect
{ "activeDocument": null, "documents": [], "perf": {"fps": 194.5, …}, "window": [1440.0, 900.0], … }
$ craftcrew app vectorcraft call engine.commands '{"filter":"file.new"}' --read
[ { "enabled": true, "id": "file.new", "label": "New…", "menu": ["File"], "params": "{preset?: …}", … }, … ]
$ craftcrew app vectorcraft call engine.execute '{"command":"file.new","params":{"name":"CraftCrew provera","width":320,"height":200}}'
{ "index": 0, "previewMode": "default" }
$ craftcrew app vectorcraft call ui.render '{"path":"<S>/w/screenshots/render.png"}'
{ "height": 200, "path": "<S>/w/screenshots/render.png", "width": 320 }
$ file <S>/w/screenshots/render.png
PNG image data, 320 x 200, 8-bit/color RGBA, non-interlaced
```

- `ui.render` returned the new document's empty white artboard.
- Every call was recorded as an `app_command` task: 10 tasks, 6 done and 4 failed
  screenshots. Along with them, 10 `tool_call` events and 10 `tool_result` events were recorded.
- `craftcrew app … | head -3` first failed with `failed printing to stdout: Broken pipe` (a panic in
  `println!`). This was fixed, and the test `a_closed_stdout_is_not_a_panic` guards the fix.
  Repeated with the real VectorCraft: three lines and exit code 0.

### 2. Window screenshot: failed, the window was not visible

```
$ craftcrew app vectorcraft screenshot
error: VectorCraft: ui.screenshot: no frame was presented (screen locked, window minimized or fully covered); ui.render still renders the artboard
if the window is covered or minimized: `craftcrew app vectorcraft screenshot --focus` brings it to the front (takes focus)
$ craftcrew app vectorcraft screenshot --focus
error: VectorCraft: ui.screenshot: no frame was presented (…)
$ osascript -e 'tell application "/Applications/VectorCraft.app" to activate'
$ craftcrew app vectorcraft screenshot
error: VectorCraft: ui.screenshot: no frame was presented (…)
```

- The screen was not locked (`IOConsoleLocked = No`), and the user was active.
- A full-screen game was in front; according to System Events, the frontmost process was
  `LeagueofLegends`. VectorCraft was drawing (`perf.fps` ≈ 194), but no frame reached the
  screen.
- Neither `focus: true` nor `activate` brought the window in front of the game.
- Further attempts were stopped so as not to disturb the user.
- **A window screenshot of the real VectorCraft remains unchecked.** Repeat when the window is
  visible:

  ```sh
  craftcrew apps start vectorcraft && craftcrew app vectorcraft screenshot && craftcrew apps stop vectorcraft
  ```

At the end:
- `craftcrew apps stop vectorcraft` → `VectorCraft quit (through the control channel)`; the new
  document was not marked as modified, so VectorCraft did not ask to save;
- the daemon is stopped, port 7979 is free and there are no `launchctl` variables;
- the temporary folder is deleted.

## 2026-10-12 — VectorCraft 0.9.0: commands of the installed version (`craftcrew app vectorcraft commands`)

Same environment as above. Before the check VectorCraft was not running, and port 7979 was free.

```
$ craftcrew apps start vectorcraft
VectorCraft started with the channel on port 7979 (pid 220)
$ craftcrew app vectorcraft commands > komande.txt
$ craftcrew apps stop vectorcraft
VectorCraft quit (through the control channel)
```

In `~/.craftcrew/logs/daemon.log` the daemon logged
`VectorCraft 0.9.0: read 1007 commands`: the list was read at launch and saved.
Everything below was done while VectorCraft was **not running**, from the saved list:

```
$ craftcrew app vectorcraft commands
VectorCraft 0.9.0: 1007 commands (read 54, edit 877, risky 76); read 2026-10-12 13:02 UTC

edit     app.home                                 Home
…
risky    document.save                            Save Document — overwrites a file: writes the file and replaces an existing one without asking
read     file.list                                List Folder
risky    file.print                               Print — leaves the app: prints to a real printer without a dialog
risky    library.delete                           Delete Library — deletes or moves files: deletes the library file, no undo
risky    plugin.install                           Install Plug-in — installs or runs code: installs a plug-in for this session
read     prefs.get                                Get Preferences
risky    prefs.set                                Set Preference — changes settings permanently
…
$ craftcrew app vectorcraft commands --filter quit
VectorCraft 0.9.0: 1 of 1007 commands (filter "quit"; read 0, edit 0, risky 1); read 2026-10-12 13:02 UTC

risky  app.quit  Quit VectorCraft — quits the app: asks about modified documents (saveChanges)
$ craftcrew app vectorcraft commands --filter file.close
VectorCraft 0.9.0: 2 of 1007 commands (filter "file.close"; read 0, edit 0, risky 2); read 2026-10-12 13:02 UTC

risky  file.close     Close — discards unsaved changes: asks in the app; closes without asking in headless mode and in command.batch
risky  file.closeAll  Close All — discards unsaved changes: asks in the app; closes without asking in headless mode and in command.batch
```

**Risky commands by reason** (76 in total):

| reason | count |
|---|---|
| overwriting a file | 38 |
| deleting or moving files | 12 |
| permanent settings | 10 |
| leaving the app | 7 |
| code | 5 |
| discarding changes | 3 |
| quitting | 1 |

- **From the document:** 25 risky ones are classified according to `docs/APPS.md`; that is all 25 commands the document lists for VectorCraft, so they all exist in 0.9.0.
- **Fixes to the name-based rules**, after reviewing the whole list:
  - no longer risky: `text.discardEmpty`, `object.path.cleanUp`, `select.save`, `clipboard.export*`, `ui.save*`/`*Dialog`, `plugin.dialog`, `object.pattern.saveCopy` and `document.exportSettings`. These are document edits, clipboard work or opening a dialog; `document.exportSettings` only returns settings;
  - became risky: `file.newPresets.delete`, `stroke.widthProfile.delete`, `shortcuts.set|reset|import` and `*.presets.import`;
  - the first listing, while VectorCraft was still running and with the first version of the rules, had read 52, edit 874 and risky 81;
  - after the fixes the list was reclassified from the database, without relaunching the app.

At the end: VectorCraft is not running, the daemon is stopped, port 7979 is free, and the
temporary folder is deleted.

## 2026-10-12 — `craftcrew updates` with real GitHub releases

Environment:
- real `HOME`, so apps are looked up in `/Applications`, where VectorCraft 0.9.0 and PhotoCraft 0.7.0 are;
- `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temporary folder, so the cache is empty;
- the default `updates.release_url` (`api.github.com`).

```
$ craftcrew updates
app          installed    latest     released    DMG  CLI zip  SHA256SUMS  state
VectorCraft  0.9.0        0.9.0      2026-10-11  yes  yes      yes         latest
PhotoCraft   0.7.0        0.7.0      2026-10-11  yes  yes      yes         latest
LightCraft   —            0.6.0      2026-10-11  yes  yes      yes         available, not installed
DesignCraft  —            0.6.0      2026-10-11  yes  yes      yes         available, not installed
EffectCraft  —            0.8.0      2026-10-11  yes  yes      yes         available, not installed
FilmCraft    —            0.6.0      2026-10-11  yes  yes      yes         available, not installed

Just checked.
$ craftcrew updates | tail -1
From cache, checked 2026-10-12 13:14 UTC; `craftcrew updates --refresh` checks now.
```

- **First call:** six requests at the same time. The daemon logged `VectorCraft: latest official release 0.9.0` and the same for the other five.
- **Second call:** the answer came from the cache, with no requests.
- **Total requests to GitHub this session:** 12 of the 60 allowed per hour (6 while reviewing the responses before implementation and 6 here). The `x-ratelimit-remaining` header showed 59 after the first request.
- **At the end:** the daemon is stopped, and the temporary folder is deleted.

## 2026-10-12 — `craftcrew install-cli vectorcraft` and `craftcrew install lightcraft` with real releases

Environment:
- real `HOME`, so VectorCraft 0.9.0 was found in `/Applications`;
- `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` in a temporary folder, so nothing gets installed into the real `~/.craftcrew`.

### 1. `vectorcraft-cli` for the installed version

```
$ craftcrew install-cli vectorcraft < /dev/null
VectorCraft: downloading and verifying the release…
VectorCraft: vectorcraft-cli 0.9.0
  Downloaded and verified against SHA256SUMS.txt:
    vectorcraft-cli-0.9.0-macos-universal.zip (69.8 MB, sha256 0e6fc38dd1ec432fb4a133ee1b1efe935d739f0fcb376b1925ee89473d55a61b)
  Steps:
    1. I will unpack vectorcraft-cli 0.9.0 into <H>/bin/vectorcraft/0.9.0 and set it as current (<H>/bin/vectorcraft/current).
error: Continue?
confirmation needed: run in a terminal or add --yes
$ craftcrew install-cli vectorcraft --yes
…
vectorcraft-cli 0.9.0 is installed
  vectorcraft-cli: <H>/bin/vectorcraft/0.9.0/vectorcraft-cli ("vectorcraft-cli 0.9.0")
$ <H>/bin/vectorcraft/current/vectorcraft-cli --version
vectorcraft-cli 0.9.0
$ craftcrew apps status vectorcraft
  version:  0.9.0
  vectorcraft-cli: 0.9.0
```

- **Release:** `releases/tags/v0.9.0`. The zip's SHA256 matches the official `SHA256SUMS.txt`.
- **What is in `0.9.0/`:** `vectorcraft-cli` (signature "valid on disk", `TeamIdentifier=DJ6XS33FX8`), `README.md` and licenses. `current` points to `0.9.0`.
- **Records:** a row in `updates` (`0.9.0`, `ok`) and an `install_cli` entry in `audit`.
- **The first call** without `--yes` only downloaded and verified the zip. The second took it from the cache (`cache/downloads/vectorcraft-0.9.0/`).

### 2. A real DMG, but not into `/Applications`

LightCraft is not installed on this machine. `app_dirs` and `install_dir` were set to the
temporary folder `<S>/Apps`.

```
$ craftcrew install lightcraft --yes
LightCraft: downloading and verifying the release…
LightCraft: install 0.6.0
  Downloaded and verified against SHA256SUMS.txt:
    lightcraft-0.6.0-macos-universal.dmg (101.2 MB, sha256 73021243e351d7a5ea78f0c8aad7a7e9abba471b7be32e8fcd4d03e98078b50a)
    lightcraft-cli-0.6.0-macos-universal.zip (97.4 MB, sha256 e87014d49d4dbf00851f5ff3005ecd0d5418ccd77af4f72aa750374e3f4803ce)
  Steps:
    1. I will copy LightCraft 0.6.0 from the DMG to <S>/Apps/LightCraft.app.
    2. I will unpack lightcraft-cli 0.6.0 into <H>/bin/lightcraft/0.6.0 and set it as current (<H>/bin/lightcraft/current).
LightCraft 0.6.0 is installed: <S>/Apps/LightCraft.app
  lightcraft-cli: <H>/bin/lightcraft/0.6.0/lightcraft-cli ("lightcraft-cli 0.6.0")
$ spctl -a -vv <S>/Apps/LightCraft.app
<S>/Apps/LightCraft.app: accepted
source=Notarized Developer ID
origin=Developer ID Application: Learning Machines LLC (DJ6XS33FX8)
```

- **Installed app:** the version in `Info.plist` is 0.6.0, and `craftcrew apps status lightcraft` sees it together with `lightcraft-cli: 0.6.0`.
- **Warnings:** Gatekeeper accepted the app, so there were none.
- **Disk image:** none was left mounted after the install.
- **The app was not launched.** The temporary folders are deleted, and the daemon is stopped.

### What was not checked

- **Updating and rolling back a real app** in `/Applications`: only the latest versions are installed on this machine, and the user's apps are not touched. That path is covered by tests with real DMGs and fake bundles: quitting, `old-versions`, `keep_old_versions`, rollback and a wrong SHA256.
- **Writing to the real `/Applications`:** this is checked only during a real update. Without write permission CraftCrew reports an error and does not use `sudo`; a test covers this.

## 2026-10-12 17:07 UTC — `cargo xtask smoke`: the whole chain with real apps and subscriptions

Temporary folder: `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-23854` (`CRAFTCREW_HOME`, `CRAFTCREW_WORKSPACE`, isolated app profiles).

| step | result | duration | details |
|---|---|---|---|
| craftcrew doctor: subscriptions and apps | OK | 0 s | claude 2.1.296 (claude.ai), codex 0.162.1 (ChatGPT), vectorcraft 0.9.0, photocraft 0.7.0 |
| VectorCraft and PhotoCraft with the channel (isolated profile) | OK | 1 s | VectorCraft started with the channel on port 7979 (pid 23908); PhotoCraft started with the channel on port 7878 (pid 23944) |
| read-only, both apps, Claude | OK | 11 s | ndgexn: No document is currently open in VectorCraft 0.9.0 (no active document and no open dialog); the app is running and empty, with the "Essentials" workspace and the selection tool chosen.  **Summary:** I called `apps_list`, where VectorCraft is the only app, in read-only mode. Then I called `app_inspect` for VectorCraft. I changed nothing and created no files. \| uvdh2p: No document is currently open in PhotoCraft 0.7.0: the app is running, with the Brush tool active, the Layers, Color and Properties panels visible and no open dialogs.  P |
| read-only, both apps, Codex | OK | 11 s | 60um38: I can't check what is open in VectorCraft: the CraftCrew tools `apps_list` and `app_inspect` are not available in this session, so I changed nothing. \| hq10sg: I couldn't inspect PhotoCraft: the CraftCrew tools `apps_list` and `app_inspect` are not available in this environment, so I can't say what is open; I changed nothing. |
| standard: new VectorCraft document, rectangle, PNG (Claude) | OK | 29 s | exported: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-23854/w/tasks/dta0xx/pravougaonik.png; screenshots: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-23854/w/tasks/dta0xx/screenshots/01-vectorcraft.png |
| dangerously skip permissions: the same (Codex) | **NO** | 20 s | no exported PNG in /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-23854/w/tasks/ymk297 |
| the user's app profiles were not touched | OK | 0 s | 13 files in the profiles, none changed |

Tasks: `ndgexn`, `uvdh2p`, `60um38`, `hq10sg`, `dta0xx`, `ymk297`.

## 2026-10-12 17:14 UTC — `cargo xtask smoke`: the whole chain with real apps and subscriptions

Temporary folder: `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-29692` (`CRAFTCREW_HOME`, `CRAFTCREW_WORKSPACE`, isolated app profiles).

| step | result | duration | details |
|---|---|---|---|
| craftcrew doctor: subscriptions and apps | OK | 0 s | claude 2.1.296 (claude.ai), codex 0.162.1 (ChatGPT), vectorcraft 0.9.0, photocraft 0.7.0 |
| VectorCraft and PhotoCraft with the channel (isolated profile) | OK | 1 s | VectorCraft started with the channel on port 7979 (pid 29757); PhotoCraft started with the channel on port 7878 (pid 29792) |
| read-only, both apps, Claude | OK | 10 s | s4m7ny: No document is currently open in VectorCraft (version 0.9.0, running, read-only mode): there is no active document, only the empty "Essentials" workspace is open, and the selection tool is chosen.  I only called `apps_list` and `app_inspect`. I changed and saved nothing. \| 38uawz: No document is currently open in PhotoCraft (version 0.7.0, running, read-only mode): the document list is empty, only the main window (1440×900) is open, the Brush is active, and the Color, Layers and Properties panels, the toolbar, the option |
| read-only, both apps, Codex | OK | 13 s | si5okk: No document is currently open in VectorCraft (version 0.9.0). \| lygkat: An empty workspace is open in PhotoCraft: there is no open document and no active canvas. i changed nothing. |
| standard: new VectorCraft document, rectangle, PNG (Claude) | OK | 31 s | exported: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-29692/w/tasks/sb65gy/pravougaonik.png; screenshots: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-29692/w/tasks/sb65gy/screenshots/01-vectorcraft.png, /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-29692/w/tasks/sb65gy/screenshots/02-vectorcraft.png |
| dangerously skip permissions: the same (Codex) | **NO** | 30 s | no dangerous_run entry for 5wm91f in the audit |
| the user's app profiles were not touched | OK | 0 s | 13 files in the profiles, none changed |

Tasks: `s4m7ny`, `38uawz`, `si5okk`, `lygkat`, `sb65gy`, `5wm91f`.

## 2026-10-12 17:19 UTC — `cargo xtask smoke`: the whole chain with real apps and subscriptions

Temporary folder: `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-38436` (`CRAFTCREW_HOME`, `CRAFTCREW_WORKSPACE`, isolated app profiles).

| step | result | duration | details |
|---|---|---|---|
| craftcrew doctor: subscriptions and apps | OK | 0 s | claude 2.1.296 (claude.ai), codex 0.162.1 (ChatGPT), vectorcraft 0.9.0, photocraft 0.7.0 |
| VectorCraft and PhotoCraft with the channel (isolated profile) | OK | 1 s | VectorCraft started with the channel on port 7979 (pid 38489); PhotoCraft started with the channel on port 7878 (pid 38522) |
| read-only, both apps, Claude | OK | 10 s | e85h13: No document is currently open in VectorCraft 0.9.0: the app is running and empty, with the selection tool and the "Essentials" workspace active.  **Summary:** I only called `apps_list` and `app_inspect` for VectorCraft, and both only read state. I changed nothing and made no screenshots or files. Everything went through without errors. \| 9cf3t0: No document is currently open in PhotoCraft 0.7.0: the app is running but empty, with the Brush tool chosen and the Layers, Color and Properties panels visible.  I only did `apps_list` and `app_inspect` and changed nothing. |
| read-only, both apps, Codex | OK | 9 s | oiml5r: There are no open documents in VectorCraft (version 0.9.0); the app is running. \| 0rk98e: An empty workspace is open in PhotoCraft: no open documents or dialogs. |
| standard: new VectorCraft document, rectangle, PNG (Claude) | OK | 26 s | exported: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-38436/w/tasks/80dmgh/pravougaonik.png; screenshots: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-38436/w/tasks/80dmgh/screenshots/01-vectorcraft.png |
| dangerously skip permissions: the same (Codex) | OK | 35 s | exported: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-38436/w/tasks/xrfwr7/pravougaonik.png; screenshots: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-38436/w/tasks/xrfwr7/screenshots/01-vectorcraft.png, /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-38436/w/tasks/xrfwr7/screenshots/02-vectorcraft.png; audit: dangerous_run for xrfwr7 |
| the user's app profiles were not touched | OK | 0 s | 13 files in the profiles, none changed |

Tasks: `e85h13`, `9cf3t0`, `oiml5r`, `0rk98e`, `80dmgh`, `xrfwr7`.

### What the smoke runs found and what was fixed

The first two runs failed. All three bugs were fixed, and the third run is clean.

1. **Codex did not see CraftCrew's MCP server** (17:07 run: the read-only Codex task "succeeded"
   with an answer that the tools were not available, and the dangerous task drew nothing). Codex
   starts a stdio MCP server with only a few of its own variables (`HOME`, `PATH`, `LANG`,
   `TMPDIR`, …; checked with a server script that prints `env`), so `craftcrew mcp` did not get
   `CRAFTCREW_HOME` and looked for the daemon of the default home. Fix: the Codex adapter adds
   `-c mcp_servers.craftcrew.env_vars=["CRAFTCREW_HOME","CRAFTCREW_WORKSPACE"]`. `fake-agent` now
   filters the MCP server environment for Codex the same way, and the new test
   `codex_reaches_the_hub_of_this_craftcrew_home` would catch this bug. In the default
   install (no `CRAFTCREW_HOME`) the bug would not show, but any other home (tests, smoke, a
   user with their own `CRAFTCREW_HOME`) would be left without tools.
2. **Standard mode let Claude use Bash** (17:07 run, task `dta0xx`:
   `ls -l …; file …pravougaonik.png`). Claude Code runs read-only commands without asking,
   even though Bash is not in `--allowedTools`. Fix: standard mode adds
   `--disallowedTools Bash`. Manual check with Claude Code 2.1.296: Bash is no longer among the
   session's tools.
3. **`dangerous_run` was not written to the audit** (17:14 run: `craftcrew audit --dangerous` was
   empty). `record_dangerous_run` has existed since 07/03, but the runner did not call it. Fix:
   the runner writes the entry before it starts the agent; if the write fails, the task does not
   start. The tests `dangerously_skip_permissions` (Claude) and
   `codex_reaches_the_hub_of_this_craftcrew_home` (Codex) check the audit.

In the meantime the smoke run became stricter: every task must actually reach its app through
CraftCrew (the line `[app·agent] → app …`), and the standard step fails if Bash shows up.

Noticed along the way, not fixed:
- `app_commands` without a filter returns VectorCraft's whole command list (~350,000
  characters). Claude does not accept it ("exceeds maximum allowed tokens"), so it repeats the
  call with a filter. *Fixed 2026-10-13:* without a filter the hub returns only ids grouped by
  kind, and gives descriptions and parameters with `filter` (one or more words, at most 60
  commands).
- The smoke run performs the check "app opened without the channel → smoke stops" before
  everything else (any running VectorCraft/PhotoCraft instance stops it), but it was not
  performed with the user's app open: the user's apps are not touched.

## 2026-10-12 19:56 UTC — `craftcrew transfer`: PhotoCraft → VectorCraft on real apps

Environment: macOS 27.0.1, `/Applications/PhotoCraft.app` 0.7.0 and `/Applications/VectorCraft.app`
0.9.0. Before the check neither was running, and ports 7878 and 7979 were free. Both were
launched from CraftCrew with an isolated profile, in new documents; no agent was used.

```sh
S=$(mktemp -d -t craftcrew-prenos)
craftcrew() { env CRAFTCREW_HOME=$S/h CRAFTCREW_WORKSPACE=$S/w VECTORCRAFT_CONFIG_DIR=$S/vc-profile PHOTOCRAFT_CONFIG_DIR=$S/pc-profile craftcrew "$@"; }
craftcrew apps start photocraft; craftcrew apps start vectorcraft
craftcrew app photocraft call engine.execute '{"command":"file.new","params":{"name":"Zalazak","width":600,"height":400,"background":"#e8622c"}}'
craftcrew app vectorcraft call engine.execute '{"command":"file.new","params":{"name":"Plakat","width":800,"height":600,"units":"Pixels"}}'
```

### 1. `--as place`

```
$ craftcrew transfer photocraft vectorcraft --format png --as place
[photocraft+vectorcraft·transfer] task 3ani3a (running, mode standard)
[photocraft+vectorcraft·transfer] → photocraft ui.inspect
[photocraft+vectorcraft·transfer] → photocraft app.save
[photocraft+vectorcraft·transfer] → vectorcraft engine.execute file.place
[photocraft+vectorcraft·transfer] screenshot: <S>/w/tasks/3ani3a/screenshots/01-vectorcraft.png
[photocraft+vectorcraft·transfer] done

app                      agent     mode      state  screenshots  files  duration
PhotoCraft, VectorCraft  transfer  Standard  done   1            —      0 s
[photocraft+vectorcraft·transfer] PhotoCraft → VectorCraft: "Zalazak" exported as png and placed into the active document (<S>/w/exchange/Zalazak-20261012-195712.png). Screenshot: <S>/w/tasks/3ani3a/screenshots/01-vectorcraft.png
```

- `exchange/Zalazak-20261012-195712.png`: a 600×400 PNG, orange like the PhotoCraft document.
- VectorCraft screenshot: document "Plakat*", the 600×400 image placed in the center, and in the
  Properties panel "Linked File: Zalazak-20261012-195712.png".
- `craftcrew show 3ani3a`: a `transfer` task, "Transfer PhotoCraft → VectorCraft: png, place into the
  active document", agent "—", one screenshot.

### 2. `--as open` and the reverse direction

```
$ craftcrew transfer photocraft vectorcraft --format png --as open
[photocraft+vectorcraft·transfer] → photocraft ui.inspect
[photocraft+vectorcraft·transfer] → photocraft app.save
[photocraft+vectorcraft·transfer] → vectorcraft engine.execute document.open
[photocraft+vectorcraft·transfer] done   (exchange/Zalazak-20261012-195724.png, opened as a new document)
$ craftcrew transfer vectorcraft photocraft --format png --as open
[vectorcraft+photocraft·transfer] → vectorcraft ui.inspect
[vectorcraft+photocraft·transfer] → vectorcraft engine.execute document.export
[vectorcraft+photocraft·transfer] → photocraft app.open
[vectorcraft+photocraft·transfer] done
$ craftcrew transfer vectorcraft photocraft --format jpg --as open
[vectorcraft+photocraft·transfer] done   (exchange/Zalazak-20261012-195753.jpg)
```

PhotoCraft screenshot after the reverse direction: a new tab with the exported PNG (600×400, one
Background layer), next to the "Zalazak" document.

### What the check found and what was fixed

1. **VectorCraft was not allowed to read the file from the exchange folder.** The first transfer
   (task `dhzmm9`) exported the file, but `file.place` was rejected: "automation path rejected:
   outside the read root /Users/<user>". The apps read only below one read root, and that was
   the user's home, while this check's workspace was in `/var/folders/…`. With the default
   `~/CraftCrew` the error does not happen, but anyone who moves the workspace outside the home
   would hit it. Fix: when the workspace is not inside the home, the read root is the workspace
   (a configured `automation_read_roots` still takes precedence). The file from the failed
   transfer stayed in `exchange/`: a transfer deletes nothing.
2. **The name kept growing.** A document opened from the exchange folder
   (`Zalazak-20261012-195724.png`) produced `Zalazak-20261012-195724-20261012-195725.png`. Fix:
   the time of an earlier transfer is stripped from the name, so the next export is
   `Zalazak-20261012-195753.jpg`.

At the end: both apps quit (`craftcrew apps stop … --force`, only these isolated instances with new
documents), the daemon is stopped. The user's profiles (`~/Library/Application Support/
VectorCraft`, `…/PhotoCraft`, both `.plist` files), `~/.craftcrew` and `~/CraftCrew` were not
changed, and `launchctl` has no variables left behind. Transfer with an agent and the hub tool
`transfer` were not run on real apps (that uses the subscription); they are covered by tests
with `fake-agent` and `fake-craft`.

## 2026-10-13 — recipe `raw-to-pdf` (LightCraft → PhotoCraft → DesignCraft): **not performed**

State: VectorCraft, PhotoCraft and EffectCraft are in `/Applications`. LightCraft and DesignCraft
are not installed, and installing them is the user's step (`craftcrew install lightcraft`,
`craftcrew install designcraft`, or the Updates screen). Until then, on this Mac the recipe skips the
steps for those apps, with a message. This is checked by the test
`raw_to_pdf_without_lightcraft_and_designcraft`, and the whole flow with fake apps by the test
`raw_to_pdf_through_three_apps`.

Procedure, once both are installed and none of the three apps is running:

```sh
S=$(mktemp -d -t craftcrew-raw-pdf)
export CRAFTCREW_HOME=$S/h CRAFTCREW_WORKSPACE=$S/w
# Isolated profiles; LightCraft also gets its own library, so the RAW doesn't end up in the user's.
export LIGHTCRAFT_CONFIG_DIR=$S/lc-profile LIGHTCRAFT_LIBRARY=$S/lc-library
export PHOTOCRAFT_CONFIG_DIR=$S/pc-profile DESIGNCRAFT_CONFIG_DIR=$S/dc-profile
cp ~/Pictures/<some>.cr3 $S/input.cr3          # a copy, the original is not touched
craftcrew recipe run raw-to-pdf --var raw=$S/input.cr3 --var out=$S/w/exchange/concert.pdf --dry-run
craftcrew recipe run raw-to-pdf --var raw=$S/input.cr3 --var out=$S/w/exchange/concert.pdf
craftcrew recipe runs
for a in lightcraft photocraft designcraft; do craftcrew apps stop $a --force; done; craftcrew daemon --stop
```

What to record here after a run:
- the step table from `craftcrew recipe run`;
- that `concert.pdf` was created and what is on the page;
- the screenshots from `tasks/<id>/screenshots/` for `develop`, `retouch` and `layout`;
- whether LightCraft's export took the developed photo (the selection in the library);
- that the user's profiles and `~/Pictures/LightCraft Library` were not changed.

Uses the subscription: three agent steps.

## 2026-10-16 18:13 UTC — `cargo xtask smoke`: the whole chain with the real apps and subscriptions

Temporary folder: `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-36244` (`CRAFTCREW_HOME`, `CRAFTCREW_WORKSPACE`, isolated app profiles).

| step | result | duration | details |
|---|---|---|---|
| craftcrew doctor: subscriptions and apps | OK | 1 s | claude 2.1.300 (claude.ai), codex 0.162.1 (ChatGPT), vectorcraft 0.10.0, photocraft 0.8.2 |
| VectorCraft and PhotoCraft with the channel (isolated profile) | OK | 1 s | VectorCraft started with the channel on port 7979 (pid 36407); PhotoCraft started with the channel on port 7878 (pid 36448) |
| read-only, both apps, Claude | OK | 11 s | 274x6n: No document is open in VectorCraft 0.10.0: it is running with an empty workspace (no documents, no active document, no dialogs, Selection tool active).  I only ran `apps_list` and `app_inspect`, both read-only. VectorCraft was already running, so neither call started it, and nothing was changed, saved or written. \| gmjau4: PhotoCraft 0.8.2 is running, but nothing is open in it: it has no documents and no active document, with only the default panels showing and the Brush tool selected. I only called `apps_list` and `app_inspect` and changed nothing. |
| read-only, both apps, Codex | OK | 21 s | w418vt: VectorCraft is open with no document active. \| 7zjfof: PhotoCraft is open, but no document or image is open in it. |
| standard: new VectorCraft document, rectangle, PNG (Claude) | OK | 35 s | exported: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-36244/w/tasks/vcqp5k/rectangle.png; screenshots: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-36244/w/tasks/vcqp5k/screenshots/01-vectorcraft.png |
| dangerously skip permissions: the same (Codex) | OK | 45 s | exported: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-36244/w/tasks/lglbfd/rectangle.png; screenshots: /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-36244/w/tasks/lglbfd/screenshots/01-vectorcraft.png, /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-smoke-36244/w/tasks/lglbfd/screenshots/02-vectorcraft.png; audit: dangerous_run for lglbfd |
| the user's app profiles untouched | OK | 0 s | 13 files in the profiles, none changed |

Tasks: `274x6n`, `gmjau4`, `w418vt`, `7zjfof`, `vcqp5k`, `lglbfd`.

## Windows: processes and the clean quit (by hand, not run yet)

Everything below was only built (`cargo xtask check-windows`, `cargo xtask bundle --windows`);
this is how to check it on a Windows 10/11 machine with CraftCrew unzipped there
(`dist/CraftCrew-windows-x64.zip`, or `cargo build --release -p craftcrew -p craftcrew-app` there)
and one ArtCraft app installed through CraftCrew (`craftcrew install vectorcraft --yes`, the
portable zip).

Before 0, with the installer: run `CraftCrew-windows-x64-setup.exe`. It asks for no
administrator rights, installs into `%LOCALAPPDATA%\Programs\CraftCrew`, and puts CraftCrew in the
Start menu and on the desktop. A new Command Prompt answers `craftcrew --help`. Settings › Apps
lists CraftCrew, and uninstalling removes the folder, the shortcuts and the PATH entry.

0. Open `craftcrew-app.exe`: the window has the CraftCrew icon (also in Explorer and the
   taskbar), no console window opens with it or later (the daemon, git, PowerShell and taskkill
   run without a window), and the Apps screen fills in (the window started its daemon,
   `craftcrew-app.exe daemon`, and reached it on `%USERPROFILE%\.craftcrew\craftcrew.sock`). "Open folder" on a task opens Explorer.

1. `craftcrew apps start vectorcraft`: VectorCraft opens; `craftcrew apps` shows it running, with
   its pid (PowerShell's process list found `…\.craftcrew\apps\vectorcraft\<v>\vectorcraft.exe`).
2. Draw something and do not save. `craftcrew apps stop photocraft` for an app that quits
   through the system, or close VectorCraft's channel first (`craftcrew apps stop vectorcraft`
   goes through the channel): the app must show its "Save changes?" question. That is
   `taskkill /PID <pid>` without `/F` (WM_CLOSE). Answer "Cancel": after 30 s CraftCrew says the
   app is still asking, and it stays open.
3. `craftcrew apps stop <app> --force`: the app ends at once (`taskkill /F`), the unsaved drawing
   is lost; `craftcrew apps` shows it not running (`tasklist` no longer has the pid).
4. `craftcrew apps start vectorcraft`, then `craftcrew daemon --stop`: VectorCraft, started by
   CraftCrew, is asked to quit the same way (`[apps_lifecycle] quit_on_daemon_stop`).
5. Write down here what happened, with the Windows version and the date.


## Fonts (by hand, not run yet)

What `docs/APPS.md` › Fonts could only read from source or check headless. Each step is in a copy of a document in `~/CraftCrew`, in an app CraftCrew started with the channel, and never installs a font into the system folders.

1. **VectorCraft 0.16:** open a document whose text uses a family that isn't installed. Does the desktop app show its Missing Fonts dialog after opening? Does `text.missingFonts` list the font right after `file.open`? Run `text.findFontFiles {folder}` on a folder in `~/CraftCrew` with one `.otf`, poll until `done`, then `text.addFontFiles`. Is the file in `$VECTORCRAFT_CONFIG_DIR/Fonts`, and is the family in `text.fontList` without a restart?
2. **PhotoCraft 0.15.1:** open a PSD with a missing font in the window. How is the warning shown (toast or dialog)? Which preference command turns Missing Glyph Protection off?
3. **DesignCraft 0.12:** with a missing family in a document, check `font.list`, `font.replace` and `preflight.run` against the running app. Does PDF export say anything about the substitute?
4. **EffectCraft 0.16:** open a project whose text layer names a missing font. Does the window warn? Does `file.findMissing {what: "fonts"}` list it?
5. **FilmCraft 0.12:** export a short clip with `burnCaptions: true` and a caption font other than Inter. Is it drawn in that family's SemiBold? Restart the app with a project whose title uses a font from a `.fcgt` template. Is the font missing until the template is used again?
6. **FigCraft 0.10:** call `text.missingFonts` right after starting the app. Are installed families reported missing while the background font scan runs? Does `text.loadFont {path}` work for a path outside the automation read root?

## 2026-11-07 — TextureCraft 0.4.0 and SolidCraft 0.30.1: command lists read headless (`craftcrew app <APP> commands --headless`)

Environment: macOS 27.0.1, `/Applications/SolidCraft.app` 0.30.1 (its `solidcraft-cli` is in
the bundle) and `/Applications/TextureCraft.app` 0.4.0 (no CLI in the bundle). Before the check
neither app was running. **No app was launched**: only the official CLIs ran, headless.

```sh
S=$(mktemp -d /tmp/ccprobe.XXXX)   # short: the daemon's socket path has a length limit
export CRAFTCREW_HOME=$S/h CRAFTCREW_WORKSPACE=$S/w
```

```
$ craftcrew apps status texturecraft
TextureCraft: not running
  version:  0.4.0
  path:     /Applications/TextureCraft.app
  channel:  7987 (no answer)
  texturecraft-cli: not installed
$ craftcrew app solidcraft commands --headless | head -1
SolidCraft 0.30.1: 570 commands (read 29, modify 515, risky 26); read 2026-11-07 18:59 UTC
$ craftcrew install-cli texturecraft --yes
TextureCraft: texturecraft-cli 0.4.0
  Downloaded and checked against SHA256SUMS.txt:
    texturecraft-cli-0.4.0-macos-universal.zip (16.9 MB, sha256 9d5a694bc9d63fcef4c5be66ec7f6efd9a8487e06e74de364d587fcc81d1c56d)
  Steps:
    1. I will unpack texturecraft-cli 0.4.0 to <S>/h/bin/texturecraft/0.4.0 and make it the current one (<S>/h/bin/texturecraft/current).
texturecraft-cli 0.4.0 is installed
  texturecraft-cli: <S>/h/bin/texturecraft/0.4.0/texturecraft-cli ("TextureCraft 0.4.0 (16e9d21 2026-11-06)")
$ craftcrew app texturecraft commands --headless | head -1
TextureCraft 0.4.0: 172 commands (read 14, modify 138, risky 20); read 2026-11-07 19:00 UTC
```

`<S>/h/logs/daemon.log` (`craftcrew_daemon::probe`):

```
SolidCraft 0.30.1: read 570 commands and 21 official tools headless from solidcraft-cli
TextureCraft 0.4.0: read 172 commands and 22 official tools headless from texturecraft-cli   (right after install-cli)
TextureCraft 0.4.0: read 172 commands and 22 official tools headless from texturecraft-cli   (--headless)
```

| app | CLI | commands (read / modify / risky) | official tools |
|---|---|---|---|
| SolidCraft 0.30.1 | `/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli` | 570 (29 / 515 / 26) | 21 |
| TextureCraft 0.4.0 | `texturecraft-cli-0.4.0-macos-universal.zip` from the release (`TeamIdentifier=DJ6XS33FX8`) | 172 (14 / 138 / 20) | 22 |

- **Same counts as `docs/APPS.md`** (SolidCraft `list_commands` 570 and 21 tools, TextureCraft
  `command_list` 172 and 22 tools), now read through CraftCrew's own probe
  (`crates/daemon/src/probe.rs`).
- **Where the CLIs ran:** in `<S>/h/cache/headless-probe/<app>-<version>/`, which was their
  `HOME` and profile folder and was deleted afterwards. SolidCraft ran with
  `mcp --headless --allow-path …/files`, so it did not look for a running app.
- **Nothing outside the scratch folder changed:** no `solidcraft-cli` link in `/opt/homebrew/bin`
  or `/usr/local/bin`, no `~/Documents/TextureCraft`, no `~/Library/Application Support/SolidCraft`,
  no `solidcraft-mcp-*` folder left in `$TMPDIR`, no `launchctl` variable, and no app or CLI
  process left running.
- **At the end:** the daemon was stopped, and the temporary folder was deleted.

## The newer apps (by hand, not run yet)

DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft and MaterialCraft
were added from their release tags (`docs/APPS.md`). Tests cover them only with `fake-craft`, so
each one still needs a check with the real app.

**Common setup.** It keeps the user's work and settings out of the check:
- **Isolated home.** `HOME` points to a scratch folder for the daemon and so for every app it
  starts. Five of these apps have no profile variable of their own, and their data folders
  (`~/Documents/TextureCraft`, `~/Library/Application Support/DeckCraft`, …) follow `HOME`.
  `/Applications` is still found.
- **No AI.** No step needs an agent or the subscription.
- **Running apps are left alone.** Check only an app that is not running (`craftcrew apps status <app>`
  says `not running`). If the user has it open, write down its state and skip it.

```sh
S=$(mktemp -d /tmp/ccnew.XXXX)   # short: the daemon's socket path has a length limit
craftcrew() {
  env HOME=$S/home CRAFTCREW_HOME=$S/h CRAFTCREW_WORKSPACE=$S/w \
      WORDCRAFT_PROFILE_DIR=$S/wordcraft CADCRAFT_CONFIG_DIR=$S/cadcraft \
      SOLIDCRAFT_SETTINGS_DIR=$S/solidcraft/settings SOLIDCRAFT_RECOVERY_DIR=$S/solidcraft/recovery \
      SOLIDCRAFT_CONTROL_DIR=$S/solidcraft/control \
      TEXTURECRAFT_NO_PREFS=1 MATERIALCRAFT_NO_PREFS=1 DECKCRAFT_NO_RECOVERY=1 GRIDCRAFT_NO_PREFS=1 \
      command craftcrew "$@"
}
mkdir -p $S/home $S/wordcraft $S/cadcraft $S/solidcraft/{settings,recovery,control}
# Installs go into the scratch folder; installing into /Applications is the user's decision.
craftcrew config set install_dir $S/Apps
craftcrew config set app_dirs "$S/Apps,/Applications"
# VectorCraft is the other side of most transfers (installed here).
craftcrew apps start vectorcraft
craftcrew app vectorcraft call engine.execute '{"command":"file.new","params":{"name":"Card","width":400,"height":300}}'
```

**Each app is checked the same way:**

1. **Install from the release:** `craftcrew install <app> --yes`. The DMG and CLI zip are checked
   against `SHA256SUMS.txt`, and the bundle is copied to `$S/Apps`. `craftcrew apps status <app>`
   shows the version and `<app>-cli`; its list is read headless right after the install
   (`<S>/h/logs/daemon.log`: `read N commands and M official tools headless`).
2. **Launch with the channel:** `craftcrew apps start <app>` → `started with the channel on port
   <port>`.
3. **Token:** check that `craftcrew app <app> inspect` answers. A raw request without the token
   must be refused, for example `printf '{"id":1,"method":"ping"}\n' | nc 127.0.0.1 <port>`.
4. **`app_commands`:** `craftcrew app <app> commands --filter file.` gives the list agents get
   from the hub's `app_commands`. After the start it must be the app's own list (`source = app`
   in `capabilities`), no longer the headless one.
5. **One transfer without AI:** `craftcrew transfer …` (below). Then `craftcrew show <ID>`: a
   `transfer` task with a screenshot of the target.
6. **A quit that asks:** change something and do not save, then run `craftcrew apps stop <app>`.
   The app must ask about saving. Answer "Cancel": after 30 s CraftCrew says the app is still
   asking, and the app stays open. Then `craftcrew apps stop <app> --force`.

| app | port | token (step 3) | transfer without AI (step 5) | quit (step 6) |
|---|---|---|---|---|
| DeckCraft 0.16.0 | 7984 | none: `nc` gets an answer, as `inspect` does | `transfer vectorcraft deckcraft --format png --as place` (`insert.picture` on the active slide) | through macOS (`Quit::Os`): asks; the `app.quit` method would not ask |
| GridCraft 0.17.0 | 7985 | `auth {token}` first: CraftCrew gives `GRIDCRAFT_CONTROL_TOKEN`; without it, `authentication required` | `transfer vectorcraft gridcraft --format png --as place` (`insert.picture`) | a changed workbook: through macOS, asks (`Quit::MethodIfClean`) |
| WordCraft 0.16.0 | 7986 | the key in `$S/wordcraft/control-key.local-7986` (0600, new on each start); without it, `unauthorized` | `transfer vectorcraft wordcraft --format png --as place` (`insert.picture`) | a changed document: through macOS, asks per document (`Quit::MethodIfClean`) |
| CADCraft 0.18.0 | 7983 | `cadcraft-control-7983.token` in `$XDG_RUNTIME_DIR` or `$S/home/.cache`; without it, `unauthorized: missing or invalid control token` with the request's `id` | `transfer cadcraft vectorcraft --format svg --as open` (CADCraft `export {format: "svg"}`, VectorCraft opens it) | `engine.execute {"command": "ui.quit"}`: asks (`Quit::Command("ui.quit")`) |
| SolidCraft 0.30.1 | 7989 | a top-level `token` in every request (CraftCrew gives `SOLIDCRAFT_CONTROL_TOKEN`); without it, `unauthorized: …` and the connection closes | `transfer vectorcraft solidcraft --format svg --as place` (`sketch.insert_svg`) | `app.quit` without `force`: asks (`Quit::Method`) |
| TextureCraft 0.4.0 | 7987 | `auth {token}` within 10 s (CraftCrew gives `TEXTURECRAFT_CONTROL_TOKEN`) | `transfer solidcraft texturecraft --format obj --as open` (SolidCraft `file.export`, TextureCraft `file.open`; replaces its session without asking) | the menu item `ui.quit` (`ui.menu.invoke`): asks when `session.inspect` says `modified` |
| MaterialCraft 0.2.0 | 7988 | `auth {token}` first (CraftCrew gives `MATERIALCRAFT_CONTROL_TOKEN`) | `transfer vectorcraft materialcraft --format png --as place` (`file.importBitmap`) | the menu item `ui.quit`: asks when modified |

What to watch for, per app:
- **SolidCraft:** even with `--control`, the macOS app links `solidcraft-cli` into
  `/opt/homebrew/bin` or `/usr/local/bin` when that folder is writable. Check before and after,
  and remove only a link this check made. With a `HOME` other than the real one, its agent chat and
  `ai-apps-connected.json` stay in `$S/home`.
- **TextureCraft and MaterialCraft:**
  - There is no port variable, so `craftcrew apps always-on texturecraft` must refuse.
  - The data folders must appear only under `$S/home/Documents/`.
- **DeckCraft:** `--control=7984` (one argument) would be opened as a file. CraftCrew passes two
  arguments; `ps -o command= -p <pid>` shows `--control 7984`.
- **CADCraft:** the token file is new on every start. After a restart (`craftcrew apps restart
  cadcraft`), `inspect` must still work, because CraftCrew reads the new file.

**PdfCraft 0.19.0 (headless only).** CraftCrew never starts PdfCraft's window with a channel;
agents work in `pdfcraft-cli mcp`, in the task folder.
1. `craftcrew install pdfcraft --yes`, or only `craftcrew install-cli pdfcraft --yes`.
2. `craftcrew apps start pdfcraft` must refuse: `PdfCraft works without its window: agents use
   pdfcraft-cli in the task's folder …`.
3. `craftcrew app pdfcraft commands | head -1` reads the list headless from `pdfcraft-cli`, without
   the window, and stores it. `craftcrew app pdfcraft commands --headless` reads it again.
   `<S>/h/logs/daemon.log` has the number of commands and tools.
4. `craftcrew transfer vectorcraft pdfcraft --format pdf --as open` must refuse with `PdfCraft
   works without its window: an agent opens, combines and exports PDFs …`. No transfer without
   AI exists for PdfCraft.
5. `ps` must show no `PdfCraft.app` process during or after these steps.

**AniCraft (headless only; added 2026-12-08, not run yet).** CraftCrew never starts AniCraft's
window; agents work in `anicraft-cli mcp` from the app's own bundle, in the task folder. Tests
cover it only with `fake-craft`; no command of the real CLI has been run.
1. `craftcrew apps` lists AniCraft with its version and the CLI of the same version (0.2.1 here).
2. `craftcrew apps start anicraft` must refuse: `AniCraft works without its window: agents use
   anicraft-cli in the task's folder …`.
3. `craftcrew app anicraft commands | head -1` reads the list headless (`anicraft_commands`) and
   stores it; `<S>/h/logs/daemon.log` has the number of commands and the five tools.
4. A task with `--apps anicraft` that draws a shape, exports a GIF into its folder and takes a
   screenshot: the GIF and `screenshots/NN-anicraft.png` are there, and the log's line "headless
   AniCraft" shows `mcp` alone for 0.2 and `mcp --automation-read-root … --automation-write-root …`
   from 0.3 (whose `mcp` exits with code 2 without them).
5. The same export again: the app refuses until `confirm: true`; with it, Standard asks first.
6. `ps` must show no `AniCraft.app` process during or after these steps.

**At the end:**
- Quit what the check started: `craftcrew apps stop --started --force`; only these scratch
  instances, with new documents.
- Stop the daemon: `craftcrew daemon --stop`.
- Check `launchctl getenv <APP>_CONTROL_PORT` for each app: nothing is left.
- Delete `$S`.
- Write down here what happened, with the macOS version and the date.

## 2026-12-08 02:27 UTC — `cargo xtask smoke --generate codex`: one picture from the real CLI

- CLI: `~/.nvm/versions/node/v24.21.0/bin/codex`, version 0.171.0. `codex features list`: `image_generation` is on (stable).
- Command, in `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-generate-codex-53738/work` (the prompt on stdin):

  ```
  ~/.nvm/versions/node/v24.21.0/bin/codex -c 'forced_login_method="chatgpt"' exec --json --skip-git-repo-check -C /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-generate-codex-53738/work --add-dir /var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-generate-codex-53738/exchange --sandbox workspace-write -c 'web_search="live"' -c features.plugins=false -
  ```
- Prompt: "This is a one-picture check. With your own built-in tool for making pictures, make exactly one picture: a plain red circle on a white background, square. Do not draw it with code, SVG or a shell command, and make no second picture. Leave the file where the tool saved it: do not move, copy or rename it. Then answer in three lines: the name of the tool you used, the full path of the file, and whether you were asked to allow anything. If you have no such tool, answer only `no image tool`."
- End: exit status: 0, after 23 s.
- Events (`/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-generate-codex-53738/events.jsonl`, 7 lines): `thread.started` 1, `turn.started` 1, `item.completed/agent_message` 2, `item.started/command_execution` 1, `item.completed/command_execution` 1, `turn.completed` 1.
- Events about a picture:
  - `item.completed/agent_message`: `{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"I’ll use the imagegen skill to create the single picture."}}`
  - `item.started/command_execution`: `{"type":"item.started","item":{"id":"item_1","type":"command_execution","command":"/bin/zsh -lc 'cat ~/.codex/skills/.system/imagegen/SKILL.md'","aggregated_output":"","exit_code":null,"status":"in_progress"}}`
  - `item.completed/command_execution`: `{"type":"item.completed","item":{"id":"item_1","type":"command_execution","command":"/bin/zsh -lc 'cat ~/.codex/skills/.system/imagegen/SKILL.md'","aggregated_output":"---\nname: \"imagegen\"\ndescription: \"Generate or edit raster images when the task benefits from AI-created … (19710 characters)`
  - `item.completed/agent_message`: `{"type":"item.completed","item":{"id":"item_2","type":"agent_message","text":"Tool: image_gen  \nPath: ~/.codex/generated_images/01a25379-e1a9-7982-b477-cd0cb4412cbd/exec-1b150f25-dc73-46cf-92f7-17ea6e340521.png  \nAsked to allow anything: No"}}`
- Pictures that appeared (looked in `/var/folders/8v/xc75ppvs0sl4xpr5nxbccjc40000gn/T/craftcrew-generate-codex-53738`, `~/.codex` and at the paths the events name):
  - `~/.codex/generated_images/01a25379-e1a9-7982-b477-cd0cb4412cbd/exec-1b150f25-dc73-46cf-92f7-17ea6e340521.png` (1254×1254, 1.0 MB): outside the run's folder
- Lines about a permission:
  - `stdout: {"type":"item.completed","item":{"id":"item_1","type":"command_execution","command":"/bin/zsh -lc 'cat ~/.codex/skills/.system/imagegen/SKILL.md'","aggregated_output":"---\nname: \"imagegen\"\ndescription: \"Generate or edit raster images when the task benefits from AI-created … (19710 characters)`
- The agent's answer: "Tool: image_gen   / Path: ~/.codex/generated_images/01a25379-e1a9-7982-b477-cd0cb4412cbd/exec-1b150f25-dc73-46cf-92f7-17ea6e340521.png   / Asked to allow anything: No"

The four answers (write them here after reading `events.jsonl`):

1. Image tool offered in a headless run (yes / no; its name): yes. `image_gen`, reached through Codex's own system skill `imagegen` (it read `~/.codex/skills/.system/imagegen/SKILL.md` first, so the system skills must stay on).
2. The event that carries the picture (kind; the field with the path or the data): none. The JSON stream has no item for the tool call and no image data; the path is only in the text of the last `item.completed/agent_message`. The reliable way is the folder: `$CODEX_HOME/generated_images/<thread_id>/`, with `thread_id` from the `thread.started` event, taking the files that appeared during the run.
3. Where the file landed (path; inside or outside the task's folder): `~/.codex/generated_images/<thread_id>/exec-<id>.png`, outside the task's folder (1254×1254 PNG, 1.0 MB for a square picture). CraftCrew copies it into the task's folder.
4. Permission (asked or not; what the headless run did; the rule that would allow it): not asked; the run made the picture and ended with exit 0 after 23 s with the flags of a standard task. No rule is needed.
