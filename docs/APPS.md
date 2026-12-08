# Official ArtCraft apps

How each ArtCraft app CraftCrew drives is packaged, launched with the control channel, isolated from the user's profile, and driven through the channel and through `<app>-cli mcp`. App launching, the control channel client, the permission policy, the CraftCrew MCP hub, file transfer and `fake-craft` are all built from this document.

## How to read the sources

- The document was first written from each repo at the HEAD in the table below (11–15 Oct 2026). The repos are in `~/Desktop/experiments/<app>/` and were only read; none was changed (see [Verification](#verification)).
- **Refreshed on 2026-10-24 for the installed versions** (the "refreshed against" column): what changed up to those tags was read from GitHub without touching the local repos (`docs/control-protocol.md`, `docs/mcp.md`, `docs/agents.md` and sources at the tag, and the release notes of every release in between), and checked with the installed `<app>-cli --help` and headless `mcp` `tools/list` (`~/.craftcrew/bin/<app>/<version>/`). Each app's section has a "Since …" part with what changed; a claim that no longer holds is marked there and where it stands ("changed in 0.13.0: …"), not deleted.
- Every claim has a source: a path relative to `~/Desktop/experiments/` with a line (`vectorcraft/apps/vectorcraft/src/main.rs:597`), a range (`:598-600`) or a section (`lightcraft/docs/control-protocol.md` § When the library can't be saved). Such a path is the local checkout (the old HEAD). A path with `@v<version>` is the file at that tag on GitHub (`lightcraft/docs/control-protocol.md@v0.13.0:21`, i.e. `https://raw.githubusercontent.com/storytold/lightcraft/v0.13.0/docs/control-protocol.md`); `#1234` is a pull request of the app's repo (`https://github.com/storytold/<app>/pull/1234`), named in its release notes.
- `:123` without a path means the same file as the last path in the same item, and in a table the file from the column header.
- When the documentation and the code differ, the code wins. The differences are listed in each app's "Notes".
- **Installed versions may differ from this document.** That is why CraftCrew does not depend on it for the command list at run time: it reads the list of each installed version itself, headless right after installing and from the running app (§ How CraftCrew knows what each version can do).

| app | first written from (HEAD) | version in repo then | refreshed against (tag, published UTC) | installed (2026-10-24) |
|---|---|---|---|---|
| VectorCraft | `2ac3ba2b` (2026-10-12) | 0.9.0 (`vectorcraft/Cargo.toml:6-7`) | `v0.16.0` = `10190753`, 2026-10-23 01:01 ([release](https://github.com/storytold/vectorcraft/releases/tag/v0.16.0)) | 0.16.0 |
| PhotoCraft | `308ef632` (2026-10-11) | 0.7.0 (`photocraft/Cargo.toml:6-7`) | `v0.15.1` = `60c87b98`, 2026-10-23 22:44 ([release](https://github.com/storytold/photocraft/releases/tag/v0.15.1)) | 0.15.1 |
| LightCraft | `76b53778` (2026-10-11) | 0.6.0 (`lightcraft/Cargo.toml:5-6`) | `v0.13.0` = `23e18128`, 2026-10-23 00:35 ([release](https://github.com/storytold/lightcraft/releases/tag/v0.13.0)) | 0.13.0 |
| DesignCraft | `835edae` (2026-10-11) | 0.6.0 (`designcraft/Cargo.toml:6-7`) | `v0.12.0` = `5e8ef678`, 2026-10-22 20:50 ([release](https://github.com/storytold/designcraft/releases/tag/v0.12.0)) | 0.12.0 |
| EffectCraft | `0b2d85b8` (2026-10-12) | 0.8.0 (`effectcraft/Cargo.toml:6-7`) | `v0.16.0` = `9581b53c`, 2026-10-23 00:35 ([release](https://github.com/storytold/effectcraft/releases/tag/v0.16.0)) | 0.16.0; **0.25.1** on 2026-12-08 (`v0.25.1` = `f5ce0dc5`, 2026-11-23 21:25, [release](https://github.com/storytold/effectcraft/releases/tag/v0.25.1); § EffectCraft › Since 0.16.0) |
| FilmCraft | `0800a8b0` (2026-10-11) | 0.6.0 (`filmcraft/Cargo.toml:7`) | `v0.12.0` = `274c4cf8`, 2026-10-23 00:35 ([release](https://github.com/storytold/filmcraft/releases/tag/v0.12.0)) | 0.12.0; **0.20.1** on 2026-12-08 (`v0.20.1` = `cedf0c9b`, 2026-11-12 00:26, [release](https://github.com/storytold/filmcraft/releases/tag/v0.20.1); § FilmCraft › Since 0.12.0) |
| FigCraft | `833f0d2` (2026-10-14, "Release 0.6.0") | 0.6.0 (`figcraft/Cargo.toml`) | `v0.10.0` = `80f91632`, 2026-10-22 20:44 ([release](https://github.com/storytold/figcraft/releases/tag/v0.10.0)) | 0.10.0 |
| SoundCraft | `f3a1948` (2026-10-15) | 0.7.0 (release `v0.7.0`, 2026-10-14) | `v0.12.1` = `e85a4801`, 2026-10-22 20:30 ([release](https://github.com/storytold/soundcraft/releases/tag/v0.12.1)) | 0.12.1; **0.20.1** on 2026-12-08 (`v0.20.1` = `a52bbdcc`, 2026-11-12 00:57, [release](https://github.com/storytold/soundcraft/releases/tag/v0.20.1); § SoundCraft › Since 0.12.1) |
| VectorCraft | `2ac3ba2b` (2026-10-12) | 0.9.0 (`vectorcraft/Cargo.toml:6-7`) | `v0.16.0` = `10190753`, 2026-10-23 01:01 ([release](https://github.com/storytold/vectorcraft/releases/tag/v0.16.0)) | 0.16.0; **0.24.1** on 2026-12-08 |
| PhotoCraft | `308ef632` (2026-10-11) | 0.7.0 (`photocraft/Cargo.toml:6-7`) | `v0.15.1` = `60c87b98`, 2026-10-23 22:44 ([release](https://github.com/storytold/photocraft/releases/tag/v0.15.1)) | 0.15.1; **0.23.1** on 2026-12-08 |
| LightCraft | `76b53778` (2026-10-11) | 0.6.0 (`lightcraft/Cargo.toml:5-6`) | `v0.13.0` = `23e18128`, 2026-10-23 00:35 ([release](https://github.com/storytold/lightcraft/releases/tag/v0.13.0)) | 0.13.0; **0.21.1** on 2026-12-08 |
| DesignCraft | `835edae` (2026-10-11) | 0.6.0 (`designcraft/Cargo.toml:6-7`) | `v0.12.0` = `5e8ef678`, 2026-10-22 20:50 ([release](https://github.com/storytold/designcraft/releases/tag/v0.12.0)) | 0.12.0; **0.22.0** on 2026-12-08 |
| EffectCraft | `0b2d85b8` (2026-10-12) | 0.8.0 (`effectcraft/Cargo.toml:6-7`) | `v0.16.0` = `9581b53c`, 2026-10-23 00:35 ([release](https://github.com/storytold/effectcraft/releases/tag/v0.16.0)) | 0.16.0 |
| FilmCraft | `0800a8b0` (2026-10-11) | 0.6.0 (`filmcraft/Cargo.toml:7`) | `v0.12.0` = `274c4cf8`, 2026-10-23 00:35 ([release](https://github.com/storytold/filmcraft/releases/tag/v0.12.0)) | 0.12.0 |
| FigCraft | `833f0d2` (2026-10-14, "Release 0.6.0") | 0.6.0 (`figcraft/Cargo.toml`) | `v0.10.0` = `80f91632`, 2026-10-22 20:44 ([release](https://github.com/storytold/figcraft/releases/tag/v0.10.0)) | 0.10.0; **0.19.0** on 2026-12-08 |
| SoundCraft | `f3a1948` (2026-10-15) | 0.7.0 (release `v0.7.0`, 2026-10-14) | `v0.12.1` = `e85a4801`, 2026-10-22 20:30 ([release](https://github.com/storytold/soundcraft/releases/tag/v0.12.1)) | 0.12.1 |
| DeckCraft | — (added 2026-11-07 from the tag) | — | `v0.16.0` = `a3e2254d`, 2026-11-06 20:21 ([release](https://github.com/storytold/deckcraft/releases/tag/v0.16.0)) | not installed |
| GridCraft | — (added 2026-11-07 from the tag) | — | `v0.17.0` = `a6a6a49a`, 2026-11-06 20:21 ([release](https://github.com/storytold/gridcraft/releases/tag/v0.17.0)) | not installed |
| WordCraft | — (added 2026-11-07 from the tag) | — | `v0.16.0` = `02a802cb`, 2026-11-06 20:22 ([release](https://github.com/storytold/wordcraft/releases/tag/v0.16.0)) | not installed |
| PdfCraft | — (added 2026-11-07 from the tag) | — | `v0.19.0` = `8c572792`, 2026-11-06 20:21 ([release](https://github.com/storytold/pdfcraft/releases/tag/v0.19.0)) | not installed |
| CADCraft | — (added 2026-11-07 from the tag) | — | `v0.18.0` = `32238e83`, 2026-11-06 20:21 ([release](https://github.com/storytold/cadcraft/releases/tag/v0.18.0)) | not installed |
| SolidCraft | — (added 2026-11-07 from the tag; a community app) | — | `v0.30.1`, 2026-11-02 17:21 ([release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.30.1)) | **0.30.1** (`/Applications/SolidCraft.app`, read with `plutil`, not launched) |
| TextureCraft | — (added 2026-11-07 from the tag) | — | `v0.4.0` = `16e9d215`, 2026-11-06 20:22 ([release](https://github.com/storytold/texturecraft/releases/tag/v0.4.0)) | **0.4.0** (`/Applications/TextureCraft.app`, read with `plutil`, not launched) |
| MaterialCraft | — (added 2026-11-07 from the tag) | — | `v0.2.0` = `a1bbd4a8`, 2026-11-06 20:21 ([release](https://github.com/storytold/materialcraft/releases/tag/v0.2.0)) | not installed |
| AniCraft | — (added 2026-12-08 from the tags `v0.2.1` and `v0.3.0`, read on GitHub) | — | `v0.3.0`, 2026-11-28 08:56 ([release](https://github.com/storytold/anicraft/releases/tag/v0.3.0)) | **0.2.1** on 2026-12-08 (`/Applications/AniCraft.app`, read with `PlistBuddy`, not launched) |

- The tag's commit and time are the release's `target_commitish` and `published_at` (`https://api.github.com/repos/storytold/<app>/releases`, read 2026-10-24).
- The installed versions are `CFBundleShortVersionString` of `/Applications/<App>.app/Contents/Info.plist` (read with `plutil`, 2026-10-24); all eight were installed by `craftcrew update` that day.
- **The five image apps were read again on 2026-12-08** (`plutil`, the apps not launched): VectorCraft 0.24.1, PhotoCraft 0.23.1, LightCraft 0.21.1, DesignCraft 0.22.0, FigCraft 0.19.0. Their sections have a second "Since …" part, written only from the command lists CraftCrew stored for those versions and from `<app>-cli --help`; the repos and GitHub were not read for it, and each part says what that leaves unchecked. The other apps' rows are as on 2026-10-24.

The installed apps were only read: `plutil -p` on `Info.plist` and a listing of `Contents/MacOS`. None was launched (also not for the refresh of 2026-10-24: only their `<app>-cli` ran, headless).

## Summary table

Every app has two more facts in the catalog (`crates/craft/src/catalog.rs`): its **owner**, the GitHub account of its repository and releases (`storytold` for the official apps), and its **group** (`CraftApp::group()` in `craftcrew-proto`), which the Apps screen and the app picker show: Images & design (VectorCraft, PhotoCraft, LightCraft, FigCraft), Video & audio (EffectCraft, FilmCraft, SoundCraft), Documents (DesignCraft) and 3D & CAD.

| app | control channel | default port | token | automation roots | isolated profile | `<app>-cli mcp` | sources |
|---|---|---|---|---|---|---|---|
| VectorCraft | `--control <port>` / `VECTORCRAFT_CONTROL_PORT` | **none**; the MCP client defaults to `127.0.0.1:7979` | none | **yes**, on the channel: `--automation-read-root`, `--automation-write-root` / `VECTORCRAFT_AUTOMATION_READ_ROOT`, `VECTORCRAFT_AUTOMATION_WRITE_ROOT`; in `mcp` only headless | `VECTORCRAFT_CONFIG_DIR` | headless; `--connect ADDR`; without the flag it tries 7979 and then silently falls back to headless. **No** `--bridge` | `vectorcraft/apps/vectorcraft/src/main.rs:597`, `:614`; `vectorcraft/crates/mcp/src/lib.rs:33`; `vectorcraft/docs/control-protocol.md:18-19`; `vectorcraft/apps/vectorcraft/src/automation_args.rs:18-46`; `vectorcraft/apps/vectorcraft/src/profile.rs:10-14`; `vectorcraft/apps/vectorcraft-cli/src/main.rs:151-200` |
| PhotoCraft | `--control <port>` / `PHOTOCRAFT_CONTROL_PORT` | **none**; `7878` in the documentation | **yes**: `--control-token`, `--control-token-file` / `PHOTOCRAFT_CONTROL_TOKEN`, `PHOTOCRAFT_CONTROL_TOKEN_FILE`; the first request on every connection is `auth` | **yes**, on the channel and **required**, because without roots all file access is closed: flags + `PHOTOCRAFT_AUTOMATION_*_ROOT` (desktop), flags only (`mcp` headless) | `PHOTOCRAFT_CONFIG_DIR` | headless; `--bridge ADDR` with a token. **No** `--connect` | `photocraft/apps/photocraft/src/main.rs:142-153`, `:239`, `:263-265`; `photocraft/docs/control-protocol.md:14`; `photocraft/crates/automation/src/security.rs:104-171`, `:234-238`; `photocraft/crates/automation/src/workspace.rs:38-43`; `photocraft/apps/photocraft/src/app_dirs.rs:4-11`; `photocraft/apps/photocraft-cli/src/lib.rs:117-120`, `:533-541` |
| LightCraft | `--control PORT` / `LIGHTCRAFT_CONTROL_PORT` | **none**; documentation and CLI use `7980` | none | **none**; only protection of catalog originals | `LIGHTCRAFT_CONFIG_DIR` **and** `--library DIR` (the library is separate) | headless; `--connect [ADDR]` (default `127.0.0.1:7980`); `--headless`. **No** `--bridge` | `lightcraft/apps/lightcraft/src/main.rs:722`, `:730`, `:858-861`; `lightcraft/crates/mcp/src/lib.rs:31`; `lightcraft/docs/control-protocol.md:21`, `:32-33`; `lightcraft/crates/engine/src/originals.rs:86-95`; `lightcraft/apps/lightcraft-cli/src/main.rs:305-316`, `:341-361` |
| DesignCraft | `--control <port>` / `DESIGNCRAFT_CONTROL_PORT` | **none**; `7979` by convention, **same as VectorCraft** | none | **none** (since 0.9.0 in headless `mcp` only: `--automation-read-root`, `--automation-write-root`, #604) | `DESIGNCRAFT_CONFIG_DIR` | headless; `--connect PORT\|HOST:PORT`. **No** `--bridge` or `--headless` | `designcraft/apps/designcraft/src/main.rs:222`, `:228`, `:226-236`, `:306-309`; `designcraft/crates/mcp/src/lib.rs:28-29`; `designcraft/docs/control-protocol.md:24-25`; `designcraft/apps/designcraft/src/profile.rs:10-14`; `designcraft/apps/designcraft-cli/src/main.rs:136-157` |
| EffectCraft | `--control <port>` / `EFFECTCRAFT_CONTROL_PORT` | **none**; `9877` in the documentation | none | only in `mcp` (`--automation-read-root`, `--automation-write-root`); **the raw channel bypasses them** | `EFFECTCRAFT_CONFIG_DIR` | headless; `--bridge PORT\|host:port`. **No** `--connect` | `effectcraft/apps/effectcraft/src/main.rs:63-71`, `:75-80`; `effectcraft/docs/control-protocol.md:22-23`; `effectcraft/apps/effectcraft-cli/src/main.rs:324-361`, `:609-613`; `effectcraft/crates/automation/src/backend.rs:62-76`; `effectcraft/crates/host/src/lib.rs:98-113` |
| FilmCraft | `--control <port>` / `FILMCRAFT_CONTROL_PORT` | **none**; `9876` in the documentation | none up to 0.12; **since 0.13.0 required**: `FILMCRAFT_CONTROL_TOKEN` (env only, 64 hex), sent as a top-level `token` in **every** request (§ FilmCraft › Control channel) | **none** | `FILMCRAFT_DATA_DIR` (fully) or `--data-dir` (without models) | headless; `--bridge ADDR`. **No** `--connect` | `filmcraft/apps/filmcraft/src/args.rs:8-9`, `:16-17`, `:155-156`; `filmcraft/docs/control-protocol.md:16-17`; `filmcraft/docs/agents.md:17-19`; `filmcraft/crates/engine/src/transcript.rs:34`; `filmcraft/apps/filmcraft-cli/src/main.rs:466-480` |
| FigCraft | `--control <port>` / `FIGCRAFT_CONTROL_PORT` | **none**; `7979` in the documentation, **same as VectorCraft** (CraftCrew uses 7982) | none | **none** (0.6.0); **since 0.7.0** `--automation-read-root` / `--automation-write-root`, flags only, on the window and the channel (`figcraft/docs/control-protocol.md@v0.10.0:60-84`) | none (settings in `Application Support/FigCraft`) | headless; `--attach PORT\|HOST:PORT`. **No** `--connect` or `--bridge` | `figcraft/apps/figcraft/src/args.rs:52`; `figcraft/apps/figcraft/src/main.rs:109`; `figcraft/docs/control-protocol.md:6-8`; `figcraft/docs/mcp.md:17-20`; `figcraft/apps/figcraft/src/services.rs:26-30` |
| SoundCraft | `--control <port>` (`0` picks a free one, printed as `SOUNDCRAFT_CONTROL_PORT=…`) / `SOUNDCRAFT_CONTROL_PORT` | **none**; `7801` in the documentation | none | only in headless `mcp` (`--automation-read-root`, `--automation-write-root`); **the app's channel has none** | `SOUNDCRAFT_CONFIG_DIR` (settings, Autosave, Presets, logs); `SOUNDCRAFT_NO_PREFS` | headless; `--connect PORT\|HOST:PORT` (roots refused with it) | `soundcraft/apps/soundcraft/src/main.rs:215-222`; `soundcraft/docs/control-protocol.md`; `soundcraft/docs/mcp.md`; `soundcraft/apps/soundcraft-cli/src/main.rs:11-16`, `:408-417` |
| DeckCraft | `--control PORT` (two arguments only) / `DECKCRAFT_CONTROL_PORT` | **none**; `7979` in the documentation (VectorCraft's), `7990` in the README (CraftCrew's own); CraftCrew uses **7984** | none | only in headless `mcp` (`--automation-read-root`, `--automation-write-root`, flags only) | **none** (settings in `Application Support/DeckCraft`; `HOME` isolates it); `DECKCRAFT_NO_PREFS`, `DECKCRAFT_NO_RECOVERY`, `DECKCRAFT_NO_AUDIO` | headless; `--connect PORT\|HOST:PORT` (fails at once when the app does not listen) | `deckcraft/apps/deckcraft/src/main.rs@v0.16.0:7`, `:84`, `:98`, `:175-193`; `deckcraft/crates/mcp/src/lib.rs@v0.16.0:28-34`; `deckcraft/docs/mcp.md@v0.16.0:25-70`; `deckcraft/apps/deckcraft-cli/src/main.rs@v0.16.0:690-718` |
| GridCraft | `--control <port>` / `GRIDCRAFT_CONTROL_PORT` | **none**; `7979` in the documentation (VectorCraft's); CraftCrew uses **7985** | **yes, always**: `auth {token}` first on every connection; the token only from `GRIDCRAFT_CONTROL_TOKEN` (or `--control-token`, which `ps` shows), else the app writes its own to `~/.cache/gridcraft/control-<port>.token`. **No token-file flag** (`TokenStyle::AuthFirstEnv`) | **none** (not even in headless `mcp`; only the macro sandbox) | **none** (`HOME` isolates it); `GRIDCRAFT_NO_PREFS` | headless (not confined); `--connect PORT\|HOST:PORT` (needs the app and the token at start; retries a failed call once) | `gridcraft/apps/gridcraft/src/main.rs@v0.17.0:270-312`; `gridcraft/apps/gridcraft/src/control_server.rs@v0.17.0:57-126`; `gridcraft/crates/mcp/src/control_auth.rs@v0.17.0:56-140`; `gridcraft/crates/mcp/src/backend.rs@v0.17.0:20-46` |
| WordCraft | `--control <port>` / `WORDCRAFT_CONTROL_PORT` (a bad port exits 2) | **none**; `7981` in the documentation (DesignCraft's here); CraftCrew uses **7986** | **yes, made by the app**: a new key on every start in `<profile>/control-key.local-<port>`, sent as a top-level `key` in every request (`TokenStyle::AppFile`) | only in headless `mcp` (`--automation-read-root`, `--automation-write-root`, each once, flags only) | `WORDCRAFT_PROFILE_DIR` (prefs, logs, key files, recovery, fonts, templates); `WORDCRAFT_NO_PREFS` | headless; `--connect HOST:PORT` (host required; reads the key file or `WORDCRAFT_CONTROL_KEY`) | `wordcraft/docs/control-protocol.md@v0.16.0:3-51`; `wordcraft/apps/wordcraft/src/main.rs@v0.16.0:455-491`; `wordcraft/crates/control-key/src/lib.rs@v0.16.0:7-50`; `wordcraft/apps/wordcraft-cli/src/main.rs@v0.16.0:603-640` |
| PdfCraft | **not a port**: `--control <file>`; the app picks a random loopback port and writes `{port, token, pid}` there; **JSON-RPC 2.0**, only `ui.*`. **CraftCrew does not use it**: agents work headless (`CraftApp::works_headless`) | — (the catalog's 7991 is never used) | the control file's token, `auth` first | only in headless `mcp` (`--automation-read-root`, `--automation-write-root`, `--root`; flags only) | **none** (`HOME` isolates it) | **headless only** (no `--connect`): that is how CraftCrew uses it | `pdfcraft/apps/pdfcraft/src/main.rs@v0.19.0:19-22`, `:434-437`, `:495-561`; `pdfcraft/docs/mcp.md@v0.19.0:3-9` |
| CADCraft | `--control PORT` / `CADCRAFT_CONTROL_PORT` (an unknown option exits 2) | **none**; `7979` in the documentation (VectorCraft's); CraftCrew uses **7983** | **yes, made by the app**: a new token on every start in `$XDG_RUNTIME_DIR` or `~/.cache/cadcraft-control-<port>.token`, a top-level `token` in every request (`TokenStyle::AppFile`) | **none**, not even in headless `mcp` | `CADCRAFT_CONFIG_DIR` (empty: no autosave and no update check); window state only under `HOME` | headless; `--connect HOST:PORT` (host required; reads the token file) | `cadcraft/apps/cadcraft/src/launch_args.rs@v0.18.0:1-103`; `cadcraft/crates/mcp/src/control_token.rs@v0.18.0:14-128`; `cadcraft/apps/cadcraft/src/env.rs@v0.18.0:11-73`; `cadcraft/docs/mcp.md@v0.18.0:16-27` |
| SolidCraft | `--control PORT` / `SOLIDCRAFT_CONTROL_PORT`; without them it listens on **27878–27893** by itself | `7878` in the documentation (PhotoCraft's); CraftCrew uses **7989** | **yes, always**: `SOLIDCRAFT_CONTROL_TOKEN` (≥ 32 characters) or its own per launch; a top-level `token` in every request (`TokenStyle::EveryRequest`) | none at launch; per request `allow_paths`; headless `mcp` `--allow-path DIR` | `SOLIDCRAFT_SETTINGS_DIR` (absolute), `SOLIDCRAFT_RECOVERY_DIR`, `SOLIDCRAFT_CONTROL_DIR`; `SOLIDCRAFT_UPDATE_CHECK=0` | **bridges to a running app by itself unless `--headless`**; `--connect HOST:PORT` | `solidcraft/apps/solidcraft/src/main.rs@v0.30.1:730-733`, `:898-941`; `solidcraft/crates/engine/src/control_auth.rs@v0.30.1:12-138`; `solidcraft/apps/solidcraft-cli/src/main.rs@v0.30.1:703-770`; `solidcraft/docs/mcp.md@v0.30.1:18-152` |
| TextureCraft | **only** `--control <port>` (**no env**: no channel from the Dock); the **`command.run` dialect** | **none**; `7878` in the documentation (PhotoCraft's); CraftCrew uses **7987** | **yes**: `auth {token}` first within 10 s, the token from `TEXTURECRAFT_CONTROL_TOKEN` (else the app writes its own to `$TMPDIR`) (`TokenStyle::AuthFirstEnv`) | only in headless `mcp` (`--read-root`, `--write-root` = `--automation-*`) | **none**: `TEXTURECRAFT_NO_PREFS` + `HOME` (data in `~/Documents/TextureCraft`) | headless; `--bridge <port>` (+ `--token`) | `texturecraft/apps/texturecraft/src/main.rs@v0.4.0`; `texturecraft/docs/control-protocol.md@v0.4.0:67-106`; `texturecraft/apps/texturecraft-cli/src/main.rs@v0.4.0:41-99` |
| MaterialCraft | **only** `--control <port>` (two arguments; `--control=PORT` refused; **no env**); the **`command.run` dialect** | **none**; `7878` in the README (PhotoCraft's); CraftCrew uses **7988** | **yes**: `auth {token}` first, the token from `MATERIALCRAFT_CONTROL_TOKEN` (else the app writes its own to `$TMPDIR`) (`TokenStyle::AuthFirstEnv`) | only in headless `mcp` (`--read-root`, `--write-root` = `--automation-*`) | **none**: `MATERIALCRAFT_NO_PREFS` + `HOME` | headless; `--bridge <port>` — **the port alone** (`McpAddr::Port`); bridged, no file tools | `materialcraft/docs/control-protocol.md@v0.2.0`; `materialcraft/apps/materialcraft-cli/src/main.rs@v0.2.0:120-127`; `materialcraft/crates/automation/src/server/material_craft_mcp.rs@v0.2.0:97-108` |
| AniCraft | 0.2: **none** (the window takes no requests). 0.3: `anicraft --control <port>`. **CraftCrew does not use it**: agents work headless (`CraftApp::works_headless`) | — (the catalog's 7992 is never used) | 0.3: the run's token in `control.json` in the settings folder (not used) | 0.2: none; from 0.3 `--automation-read-root` / `--automation-write-root`, required by `mcp` | **none**: `HOME` | headless: `mcp [file\|--sample]` (0.3 also `--bridge <port>`, not used); the CLI is in the app's bundle | `anicraft/crates/cli/src/lib.rs@v0.2.1:222-228`; `anicraft/docs/mcp.md@v0.2.1`, `@v0.3.0` |

**Common to all six:**
- the channel listens only on `127.0.0.1`;
- when the bind fails, the app runs without the channel and reports it only on stderr (`vectorcraft/apps/vectorcraft/src/control_server.rs:28-35`; `photocraft/apps/photocraft/src/control_server.rs:20-25`; `lightcraft/apps/lightcraft/src/control_server.rs:28-34`; `designcraft/apps/designcraft/src/control_server.rs:28-33`; `effectcraft/apps/effectcraft/src/control_server.rs:28-33`; `filmcraft/apps/filmcraft/src/control_server.rs:27-33`);
- `-cli` is not in the `.app`; it comes as a separate zip in the same release (see the package table).

### Packages and releases

| app | `.app` → executable | bundle id | DMG | CLI zip | sources |
|---|---|---|---|---|---|
| VectorCraft | `VectorCraft.app` → `Contents/MacOS/VectorCraft` | `ai.storyteller.vectorcraft` | `vectorcraft-<v>-macos-universal.dmg` | `vectorcraft-cli-<v>-macos-universal.zip` | `vectorcraft/packaging/macos/Info.plist.in:13-16`; `vectorcraft/packaging/macos/package.sh:4-5`, `:43-44` |
| PhotoCraft | `PhotoCraft.app` → `Contents/MacOS/PhotoCraft` | `ai.storyteller.photocraft` | `photocraft-<v>-macos-universal.dmg` | `photocraft-cli-<v>-macos-universal.zip` | `photocraft/packaging/macos/Info.plist.in:13-16`; `photocraft/packaging/macos/package.sh:4-5`, `:43-44`; `photocraft/docs/releasing.md:51` |
| LightCraft | `LightCraft.app` → `Contents/MacOS/LightCraft` | `ai.storyteller.lightcraft` | `lightcraft-<v>-macos-universal.dmg` | `lightcraft-cli-<v>-macos-universal.zip` | `lightcraft/packaging/macos/Info.plist.in:13-16`; `lightcraft/packaging/macos/package.sh:4-5`, `:43-44` |
| DesignCraft | `DesignCraft.app` → `Contents/MacOS/DesignCraft` | `ai.storyteller.designcraft` | `designcraft-<v>-macos-universal.dmg` | `designcraft-cli-<v>-macos-universal.zip` | `designcraft/packaging/macos/Info.plist.in:13-16`; `designcraft/packaging/macos/package.sh:4-5`, `:43-44`; `designcraft/README.md:201-206` |
| EffectCraft | `EffectCraft.app` → `Contents/MacOS/EffectCraft` | `ai.storyteller.effectcraft` | `effectcraft-<v>-macos-universal.dmg` | `effectcraft-cli-<v>-macos-universal.zip` | `effectcraft/packaging/macos/Info.plist.in:13-16`; `effectcraft/packaging/macos/package.sh:4-5`, `:43-44`; `effectcraft/docs/releasing.md:55` |
| FilmCraft | `FilmCraft.app` → `Contents/MacOS/FilmCraft` | `ai.storyteller.filmcraft` | `filmcraft-<v>-macos-universal.dmg` | `filmcraft-cli-<v>-macos-universal.zip` | `filmcraft/packaging/macos/Info.plist.in:13-16`; `filmcraft/packaging/macos/package.sh:4-5`, `:43-44`; `filmcraft/docs/releasing.md:26`, `:47` |
| FigCraft | `FigCraft.app` → `Contents/MacOS/FigCraft` | `ai.storyteller.figcraft` | `figcraft-<v>-macos-universal.dmg` | `figcraft-cli-<v>-macos-universal.zip` | `figcraft/packaging/macos/Info.plist.in`; `figcraft/docs/releasing.md` |
| SoundCraft | `SoundCraft.app` → `Contents/MacOS/SoundCraft` | `ai.storyteller.soundcraft` | `soundcraft-<v>-macos-universal.dmg` | `soundcraft-cli-<v>-macos-universal.zip` | `soundcraft/packaging/macos/Info.plist.in:13-16`; `soundcraft/README.md` › Downloads |
| DeckCraft | `DeckCraft.app` → `Contents/MacOS/DeckCraft` | `ai.storyteller.deckcraft` | `deckcraft-<v>-macos-universal.dmg` | `deckcraft-cli-<v>-macos-universal.zip` | `deckcraft/packaging/macos/Info.plist.in@v0.16.0:13-16`; `deckcraft/packaging/macos/package.sh@v0.16.0:4-5`, `:42-44` |
| GridCraft | `GridCraft.app` → `Contents/MacOS/GridCraft` | `ai.storyteller.gridcraft` | `gridcraft-<v>-macos-universal.dmg` | `gridcraft-cli-<v>-macos-universal.zip` | `gridcraft/packaging/macos/Info.plist.in@v0.17.0:37-40`; `gridcraft/packaging/macos/package.sh@v0.17.0:5`, `:44`, `:116-118` |
| WordCraft | `WordCraft.app` → `Contents/MacOS/WordCraft` | `ai.storyteller.wordcraft` | `wordcraft-<v>-macos-universal.dmg` | `wordcraft-cli-<v>-macos-universal.zip` | `wordcraft/packaging/macos/Info.plist.in@v0.16.0:13-16`; `wordcraft/packaging/macos/package.sh@v0.16.0:4-5`, `:44`, `:151` |
| PdfCraft | `PdfCraft.app` → `Contents/MacOS/PdfCraft` | `ai.storyteller.pdfcraft` | `pdfcraft-<v>-macos-universal.dmg` | `pdfcraft-cli-<v>-macos-universal.zip` | `pdfcraft/packaging/macos/package.sh@v0.19.0:42`, `:154` |
| CADCraft | `CADCraft.app` → `Contents/MacOS/CADCraft` | `ai.storyteller.cadcraft` | `cadcraft-<v>-macos-universal.dmg` | `cadcraft-cli-<v>-macos-universal.zip` | `cadcraft/packaging/macos/Info.plist.in@v0.18.0:13-16`; `cadcraft/packaging/macos/package.sh@v0.18.0:5`, `:42-44` |
| SolidCraft | `SolidCraft.app` → `Contents/MacOS/SolidCraft` (+ `Contents/MacOS/solidcraft-cli`) | `io.tangencylabs.solidcraft` (was `ai.storyteller.solidcraft`, `ai.storyteller.solvecraft`) | `solidcraft-<v>-macos-universal.dmg` (also an unversioned `solidcraft-macos-universal.dmg`) | `solidcraft-cli-<v>-macos-universal.zip` | `solidcraft/packaging/macos/package.sh@v0.30.1:4-7`, `:157-174`; `solidcraft/docs/compatibility.md@v0.30.1:132-141` |
| TextureCraft | `TextureCraft.app` → `Contents/MacOS/TextureCraft` | `ai.storyteller.texturecraft` | `texturecraft-<v>-macos-universal.dmg` | `texturecraft-cli-<v>-macos-universal.zip` | `/Applications/TextureCraft.app/Contents/Info.plist` (0.4.0); `texturecraft/packaging/macos/package.sh@v0.4.0` |
| MaterialCraft | `MaterialCraft.app` → `Contents/MacOS/MaterialCraft` | `ai.storyteller.materialcraft` | `materialcraft-<v>-macos-universal.dmg` | `materialcraft-cli-<v>-macos-universal.zip` | `materialcraft/packaging/macos/package.sh@v0.2.0` |
| AniCraft | `AniCraft.app` → `Contents/MacOS/AniCraft` (+ `Contents/MacOS/anicraft-cli`) | `ai.storyteller.anicraft` | `anicraft-<v>-macos-universal.dmg` | in the bundle; also `anicraft-cli-<v>-macos-universal.zip` | `/Applications/AniCraft.app` 0.2.1 (`ls Contents/MacOS`); the release `v0.3.0` |

**Which package CraftCrew takes, per platform** (`crates/craft/src/releases.rs::parse_for`, `Release::package` in `craftcrew-proto`)

| platform (`Platform`: `std::env::consts::{OS, ARCH}`) | package | CLI |
|---|---|---|
| macOS (any processor) | `<app>-<v>-macos-universal.dmg` (`Release.dmg`) | `<app>-cli-<v>-macos-universal.zip` (`Release.cli_zip`) |
| Linux `x86_64` / `aarch64` / `riscv64` | `<app>-<v>-linux-<arch>.tar.gz` (`Release.portable`): a tree of `bin/` and `share/` | in the package (`bin/<app>-cli`) |
| Windows `x86_64` / `x86` / `aarch64` | the official installer `<app>-<v>-windows-<x64\|x86\|arm64>.msi` (`Release.msi`), else `<app>-<v>-windows-<x64\|x86\|arm64>-portable.zip` (`Release.portable`) | in the package (`<app>-cli.exe`) |

- The names come from `vectorcraft/docs/releasing.md:48-54` (the other apps use the same pattern, `docs/APPS.md` › Releases of each app); riscv64 is made only for Linux, and only as a tar.gz.
- On Windows the MSI is used, so an app CraftCrew installs is the same as one installed from getartcraft.com (§ Windows installs); the portable zip only when a release has no MSI. On Linux only the portable package is used: no `.deb`, `.rpm`, `.AppImage` or `.flatpak`, so nothing needs root. `dmg` and `cli_zip` stay empty there.
- `Release.platform` records the platform the files were picked for; releases cached before it existed have none and are macOS ones.
- When a release has no package for the platform, `craftcrew updates` and the Updates screen say so: "no package for linux-riscv64 in VectorCraft v0.9.0".
- `CRAFTCREW_PLATFORM=<os>-<arch>` (`linux-x86_64`, `windows-aarch64`, `macos-aarch64`) makes the daemon read releases for another platform: the tests use it, and it shows what another system would get.

**What holds for releases**
- Every release has `SHA256SUMS.txt`.
- A draft release `<App> v<v>` with tag `v<v>` (the tag is created when the draft is published) is confirmed for VectorCraft, PhotoCraft, LightCraft, EffectCraft and FilmCraft (`filmcraft/docs/releasing.md:5-6`, `:29`). For DesignCraft this can't be seen from the repo.
- The CLI zip contains the folder `<app>-cli-<v>-macos-<arch>/` with the executable `<app>-cli`, packed with `ditto --keepParent` (e.g. `vectorcraft/packaging/macos/package.sh:180-187`).
- The DMG volume carries only the app name, without the version (e.g. `vectorcraft/packaging/macos/package.sh:158`; `lightcraft/packaging/macos/package.sh:161`).
- Per-app sources are in the "Releases" section.

**Where the names can be checked**
- Only VectorCraft and LightCraft have the whole release workflow in the repo (`vectorcraft/.github/workflows/release.yml:104`, `:483`; `lightcraft/.github/workflows/release.yml:461-464`). **Changed since:** both now call `craft-common-actions` (`vectorcraft/.github/workflows/release.yml@v0.16.0:23-30`; `lightcraft/.github/workflows/release.yml@v0.13.0:23-29`, #1980).
- The other four call the external `storytold/craft-common-actions/.github/workflows/release.yml@main` (`photocraft/.github/workflows/release.yml:21-28`; `designcraft/.github/workflows/release.yml:23-28`; `effectcraft/.github/workflows/release.yml:23`; `filmcraft/.github/workflows/release.yml:23`). For them the names come from `releasing.md`, the README and `package.sh`.

### Connection limits

| app | max connections | idle connection | response deadline | max request line | sources |
|---|---|---|---|---|---|
| VectorCraft | 16 | not closed up to 0.10; from 0.11 **closed after 5 min** without a message, and a started request line has 30 s (`vectorcraft/apps/vectorcraft/src/control_server.rs@v0.16.0:49-57`) | 60 s, then `timeout`; the request still runs later (from 0.11 the timeout says whether it will still run) | 4 MiB; response not limited | `vectorcraft/apps/vectorcraft/src/control_server.rs:20-24`, `:59-66`; `vectorcraft/crates/ui-egui/src/lib.rs:681-694` |
| PhotoCraft | 16 | **closed after 30 s**, also before `auth` | 60 s; a request still in the queue is rejected, a started job is not interrupted | 1 MiB; response at most 8 MiB | `photocraft/crates/automation/src/security.rs:16-23`; `photocraft/crates/automation/src/budgets.rs:13`; `photocraft/crates/ui-egui/src/control.rs:46-57` |
| LightCraft | 16 | not closed up to 0.11; from 0.12 **closed after 5 min** without incoming bytes, with an error line without `id` first | 60 s; the request stays in the queue (0.8+: a request not started by then is dropped and never runs, #1070) | 4 MiB | `lightcraft/apps/lightcraft/src/control_server.rs:20-24`, `:58-66`, `:64`; `IDLE_TIMEOUT` there (v0.13.0) |
| DesignCraft | 16 | not closed | 60 s; `ui.screenshot` also has an 8 s deadline | 4 MiB | `designcraft/apps/designcraft/src/control_server.rs:20-24`, `:58-66`, `:64`; `designcraft/crates/ui-egui/src/lib.rs:1003-1008` |
| EffectCraft | 16 | not closed | 60 s; the request is not cancelled | 4 MiB | `effectcraft/apps/effectcraft/src/control_server.rs:19-23`, `:57-65`, `:63` |
| FilmCraft | 16 | not closed | 60 s; the request may run later | 4 MiB | `filmcraft/apps/filmcraft/src/control_server.rs:19-23`, `:71-79`, `:77` |
| FigCraft | **8** (more are closed at once); at most 8 requests queued | **closed after 60 s** without reading or writing | 60 s, then a timeout error; a request still queued is dropped | 32 MiB | `figcraft/docs/control-protocol.md:24-38`; `figcraft/apps/figcraft/src/control_server.rs`; the same in 0.10.0 (`figcraft/apps/figcraft/src/control_server.rs@v0.10.0:15-18`) |
| SoundCraft | 16 | not closed | 90 s, then `timeout`; the request is not cancelled | 64 MiB of base64 + 1 MiB | `soundcraft/apps/soundcraft/src/control_server.rs@v0.12.1:16-24`, `:58-61`, `:126` (0.12.1; added 2026-10-24) |
| DeckCraft | 16 (the 17th: `busy: too many control connections`, no `id`); 64 queued | **closed after 10 min** without a byte, silently | 60 s; a request still queued is never run, a started one may still finish | 256 MiB in the code (the documentation says 16 MiB) | `deckcraft/apps/deckcraft/src/control_server.rs@v0.16.0:29-48`, `:245`, `:276-289` (added 2026-11-07) |
| GridCraft | no cap once authenticated; at most 16 waiting to authenticate (10 s, a 4 KiB first line) | not closed after `auth` | 60 s; a request not started is never run, a started one may finish | 64 MiB | `gridcraft/apps/gridcraft/src/control_server.rs@v0.17.0:23-29`, `:88-126`, `:187-272` (added 2026-11-07) |
| WordCraft | no cap (a thread per connection) | a connection with no authorised request within **30 s** is closed; after that never | 60 s, then `timeout`; the request stays queued and still runs | 1 MiB (`line too long`, closed) | `wordcraft/apps/wordcraft/src/control_server.rs@v0.16.0:18-22`, `:106-115`, `:178-245` (added 2026-11-07) |
| PdfCraft | at most 8 waiting to authenticate; then unlimited | not closed after `auth` (10 s before it) | 30 s (`-32002`) | 4 KiB before `auth`, unlimited after | `pdfcraft/crates/ui-egui/src/app/control/transport.rs@v0.19.0` (the window's channel; CraftCrew does not use it; added 2026-11-07) |
| CADCraft | 16 (the 17th: `too many control connections`); 64 queued | **closed after 10 min** without a byte, silently | 60 s; the reply says whether it ran (`not-run` / `may-have-run`) | 256 MiB | `cadcraft/apps/cadcraft/src/control_server.rs@v0.18.0:41-52`, `:115-120`, `:286-315` (added 2026-11-07) |
| SolidCraft | 16 (the 17th: `too many connections`) | 5 s to send the token, then never closed | 60 s (3600 s for `engine.batch`), then `running: true` + `timeout`; the request goes on (`control.pending`) | 16 MiB | `solidcraft/apps/solidcraft/src/control_server.rs@v0.30.1:19-28`, `:136-140`, `:692-711` (added 2026-11-07) |
| TextureCraft | 16 | **closed after 10 min** (10 s before `auth`) | 120 s (a bake runs synchronously) | 8 MiB | `texturecraft/apps/texturecraft/src/control_server.rs@v0.4.0` (added 2026-11-07) |
| MaterialCraft | 16 | **closed after 600 s** (10 s before `auth`) | 120 s | 8 MiB | `materialcraft/apps/materialcraft/src/control_server.rs@v0.2.0` (added 2026-11-07) |

**What happens when a limit is exceeded**
- The seventeenth connection gets an error (`too many control connections`; in PhotoCraft `connection limit reached`) and is closed.
- Invalid line:
  - In five apps the connection is also closed for a line that is not a valid request: not JSON, no string `method`, invalid UTF-8 or too long. This check protects against HTTP smuggling.
  - PhotoCraft answers bad JSON with `bad JSON: …` and `id: null` and leaves the connection open (`photocraft/apps/photocraft/src/control_server.rs:101`). It closes it only for an overlong line and invalid UTF-8.
- Sources are in each app's "Connection limits" section.

## Common protocol

All six channels use the same shape: TCP on `127.0.0.1`, one JSON object per line in both directions (`vectorcraft/docs/control-protocol.md:3-4`; `photocraft/docs/control-protocol.md:26-37`; `lightcraft/docs/control-protocol.md:3-10`; `designcraft/docs/control-protocol.md:3-4`; `effectcraft/docs/control-protocol.md:9-13`; `filmcraft/docs/control-protocol.md:9-11`):

```text
→ {"id": 1, "method": "engine.execute", "params": {"command": "<command id>", "params": {…}}}
← {"id": 1, "ok": true, "result": …}
← {"id": 1, "ok": false, "error": "<text>"}
```

**Request and response**
- `id` is arbitrary JSON and is returned unchanged; `params` defaults to `{}`.
- **There are no numeric error codes**, `error` is always text. Only the MCP side has codes: JSON-RPC, e.g. `-32602` (`photocraft/docs/mcp.md:29-33`; `designcraft/crates/mcp/src/server.rs:11-19`; `filmcraft/crates/automation/src/server.rs:234`).
- On one connection, responses arrive in order.

**Handling on the UI thread**
- Requests from all connections go to the UI thread and run between frames (e.g. `vectorcraft/crates/ui-egui/src/lib.rs:681-708`; `designcraft/crates/ui-egui/src/lib.rs:996-1011`).
- A long synchronous command or a native dialog therefore blocks the whole channel.

**Methods present in all six**

| method | VC | PC | LC | DC | EC | FC |
|---|---|---|---|---|---|---|
| `engine.commands` | yes | yes | yes | yes | yes | yes |
| `engine.execute` | yes | yes | yes | yes | yes | yes |
| `ui.menu.invoke` | yes | yes | yes (alias of `engine.execute`) | yes | yes | yes |
| `ui.inspect` | yes | yes | yes | yes | yes | yes |
| `ui.screenshot` | yes | yes | yes | yes | yes | yes |
| `ui.click`, `ui.key` | yes | yes | yes | yes | yes | yes |
| `app.quit` | yes | yes | yes | yes | yes | yes |
| `document.inspect` | yes | — | — | yes | — | — |
| `ui.render` | yes | — | yes | yes | — (`render.frame`) | — |
| `app.open`, `app.save` | yes | yes | — | yes | — | — |
| `app.export` | yes | — | UI command | yes | — | — |
| jobs | — (`background` in `ui.inspect`) | methods `jobs.list`, `jobs.cancel` | `activity.list`, `activity.cancel` (commands) | — | `jobs.*`, `renderQueue.*` (commands) | `jobs.*`, `export.queue.*` (commands) |
| `auth` | — | **first request** | — | — | — | — |

FigCraft (not in the table): `engine.commands`, `engine.execute`, `ui.menu.invoke`, `ui.inspect`, `ui.screenshot`, `ui.render`, `document.inspect`, `node.get`, `ui.pointer`, `ui.key`, `ui.type`, `ui.input`, `ui.set`, `window.new`/`list`/`focus` and `app.quit`; no `app.open`/`app.save`/`app.export`, no jobs, no `auth` (`figcraft/docs/control-protocol.md` › Methods). Every method takes an optional `window`.

Sources are in each app's "Methods" table.

**The `command.run` channel** (`Dialect::CommandRun` in the catalog; TextureCraft and MaterialCraft): the same envelope, but commands run as `command.run {id, params}` and are listed with `command.list {filter?}`; there is no `engine.*`, no `app.quit`/`app.open`/`app.save`/`app.export`, and `ui.screenshot` takes no params and answers `{width, height, png}` (base64). CraftCrew's hub, adapters and policy still say `engine.execute` / `engine.commands`; the control client renames them on the wire (`crates/craft/src/control.rs::wire`), the screenshot is written from the base64, and the reply deadline is 125 s because these apps wait up to 120 s themselves (a bake).

**Difference between `engine.execute` and `ui.menu.invoke`.** `engine.execute` runs a command programmatically, in most apps without a dialog and without asking about unsaved changes. `ui.menu.invoke` works like a menu click and may open a dialog. Exceptions:
- LightCraft: `ui.menu.invoke` is just an alias of `engine.execute` (`lightcraft/crates/ui-egui/src/control.rs:177-183`).
- FilmCraft: both methods go through `menus::invoke`, so a command **without parameters** opens a dialog (`filmcraft/crates/ui-egui/src/control.rs:103-106`).

**For the installed versions (refreshed 2026-10-24)** the shape and the methods above hold in all eight; what changed, with sources, is in each app's "Since …" part:
- No method was removed. New: DesignCraft `ui.ime`, `ui.paste` (`designcraft/crates/ui-egui/src/control.rs@v0.12.0:235`, `:300`); PhotoCraft `ui.demosaic` and `ui.gpu.simulateLoss {destroy}`; VectorCraft `window.panel.*` commands.
- **An unknown key in a command's `params` is an error before anything runs** in VectorCraft (`vectorcraft/docs/control-protocol.md@v0.16.0:91`) and DesignCraft (#803); in PhotoCraft only for the commands of its `STRICT` list (#4364). The others still ignore unknown keys.
- **The 60 s deadline**: VectorCraft 0.11+ and LightCraft 0.8+ drop a request not started by then (it never runs), and PhotoCraft 0.15 says so too (`timeout: not run`); a started request may still finish everywhere.
- **A line that is not JSON**: FigCraft 0.7+ now closes the connection after the error (#589); SoundCraft answers without `id` and keeps it open (`soundcraft/apps/soundcraft/src/control_server.rs@v0.12.1:132`).
- **Idle connections** are now closed by VectorCraft 0.11+ (5 min, no message) and LightCraft 0.12+ (5 min, an error line without `id`), besides PhotoCraft (30 s) and FigCraft (60 s) (§ Connection limits).

## Risky actions

This is the summary of the exact commands for the permission policy (`docs/ARCHITECTURE.md` § Permission modes). The full lists with sources are in each app's "Risky actions" section.

| app | quitting | closing without saving | writing over an existing file | deleting files | plug-ins and code |
|---|---|---|---|---|---|
| VectorCraft | `app.quit` (asks: `saveChanges`) | `ui.dialog.set {field:"discard",value:true}` + `ui.dialog.confirm`; engine `file.close`/`file.closeAll` in headless mode and in `command.batch`; `file.revert {confirmed:true}` | every save/export with `path` (no `overwrite`) | `library.delete`, `file.recovery.discard`, `flattener.presets.delete`, `pdf.preset.delete`, `print.presets.delete`, `perspective.presets.delete` | `plugin.install`, `ui.installPlugin`, opening a `.wasm`, `plugin.remove`, `plugin.run`; `file.print` |
| PhotoCraft | `app.quit` (**does not ask**); 0.13+: `ui.gpu.simulateLoss {destroy: true}` closes the app (unsaved work goes to Recovery) | `engine.execute` with `file.close`, `file.closeAll`, `file.closeOthers` (they don't ask); 0.15: `ui.dialog.confirm {dialog: "discard", choice: "dontSave"}` on the unsaved-changes prompt | `app.save {path}`, `ui.screenshot {path}`; 0.15: confirming the `__replaceSaved` prompt of the save dialog | no command | `plugin.install {data}`, `plugin.remove`, `plugin.run`; `prefs.set`, `prefs.reset`; saved contours (in the preferences, 0.15+): `layer.layerStyle.contours.delete`, `layer.layerStyle.contours.load {mode:"replace"}` |
| LightCraft | `app.quit` (`quitPrompt`) → `button:quitAnyway` | `button:quitAnyway`, `button:libraryTemporary` | `app.export {path}`, `conflict:"overwrite"`, `ui.screenshot`/`ui.render {path}`, `export.contactSheet` | `library.import {mode:"move"}`, `photo.moveToFolder`, `folder.move`/`rename`/`create`, `photo.rename`, `profile.deleteImported`, `faces.models.remove`, `denoise.models.remove`, `denoise.clear` | no plug-ins; `*.models.download`, `segment.model.download`; `photo.editInPhotoCraft`/`photo.editInExternal` **launch another app** |
| DesignCraft | `app.quit` (**does not ask**) | `engine.execute file.close` (doesn't ask); `file.revert` | `file.save`, `file.saveAs`, `file.saveACopy`, all `file.export*`, `file.package` | no command | no plug-ins; `script.run`, `file.print`, `book.paginate`, `book.syncStyles`, `links.copyTo` |
| EffectCraft | `app.quit {force:true}` (without `force` it asks) | `engine.execute` with `file.open`, `file.newProject`, `file.closeProject`, `file.revert`, `file.openDemoProject` (they don't ask) | `file.save`, `file.saveAs`, `file.saveCopy`, render outputs, `templates.saveAs` (`overwrite` defaults to true) | `roto.model.remove`, `face.model.remove`, `file.uninstallScript`, `templates.delete`, `renderQueue.deleteTemplate`, `edit.purge` | `effect.plugins.load`, `file.installScript`, `file.installScriptUIPanel`, `*.model.install`/`download`; `script.run`, `file.runScript`, `file.executeFile` |
| FilmCraft | method `app.quit` (**does not ask**); command `app.quit` asks | `file.closeProject {force:true}`, `file.closeAllProjects {force:true}`; without a check `file.open`, `file.newProject`, `file.openDemoProject`, `file.import {replace:true}`, `file.revert` | `file.save`, `file.saveAs`, `file.exportMedia`, `file.exportFrame {path}` | `media.makeOffline {deleteFiles:true}`, `mediaCache.clean`, `file.discardRecovery`, `presets.delete`, `export.presets.delete`, `graphics.template.remove`, `lut.remove`, `transcript.delete` | no plug-ins; `graphics.template.install`, `transcript.downloadModel`, `tts.downloadVoices` |
| FigCraft | `app.quit` (**does not ask**: closes every window) | `file.close {force:true}`; `file.revert` | `file.save {path}`, `file.saveAs`, `file.export {path}`, `file.exportSvg {path}`, `file.exportFramesPdf {path}`, `file.exportLayers {dir}`, `variable.export {path}`, `codeConnect.export {path}`, `component.playground {path}` (without a path they return the data and write nothing) | `plugin.remove` | `plugin.import`, `plugin.run`, `plugin.event`, `widget.insert`, `plugins.runLast`, `plugin.directory.install`; **reaches outside**: `collab.host`, `collab.share`, `collab.publish`, `collab.join`, `collab.removePerson`, `library.publishToServer`, `plugin.directory.publish`; `collab.registerLinks` (system links), `app.preferences`, `pref.autoSave`, `pref.publishServer` |
| SoundCraft | `app.quit` (asks to save a changed session in the app; not verified. **Checked for 0.12.1:** the method does not ask and drops unsaved changes; quitting through macOS asks) | `session.close`, `session.revert`, `session.new`/`session.open` over a changed session (ask in the app) | `file.bounce_mix`, `file.bounce_stems`, `file.export_*`, `track.save_preset`; `session.save*` only with `replace: true` | no command | `clap:`/`vst3:`/`au:` plug-ins in `mix.insert`/`mix.instrument` (native code); **microphone**: `mix.record_arm`, `mix.input_monitor`, `transport.record` |
| DeckCraft | `app.quit` (**does not ask**; `{save: true}` opens a Save panel for an untitled deck) | `file.close` (doesn't ask), `file.revert` | every `file.save {path}` / `saveAs` / `saveTemplate` / `export`, `app.save`, `app.export`, `ui.screenshot`/`ui.render {path}` (no `overwrite` flag; `file.save` to `.pdf` moves the deck's path there) | `file.recovery.discard` | no plug-ins; `font.add` loads a font file; **reaches outside**: `app.print` (opens the system PDF viewer), `app.checkUpdates`, a link clicked in a running show opens the browser |
| GridCraft | `app.quit` (**does not ask**, no recovery copy) | `file.close {force: true}`, `window.close {force: true}` | `file.save {path}`, `file.saveAs`, `file.exportPdf`/`Csv`/`Html`, `file.print {path}`, `app.save {path}`, `ui.screenshot {path}` (no `overwrite` anywhere) | no command | macros and scripts: `macro.run`, `macro.debug`, `control.press`, `automate.runScript`, `automate.trustScripts` (declarative, sandboxed; VBA is never run); **reaches outside**: `ui.printSubmit` (a real printer, no dialog), `app.checkForUpdates` |
| WordCraft | `app.quit {force: true}` (without `force` it **refuses** while something is unsaved) | `file.close {force: true}`, `file.closeDocument {force: true}` | `file.save {path}`, `file.saveAs`, `file.saveTemplate`, `file.exportPdf`, `file.exportPng`, `file.printPdf` (no `overwrite` flag) | `file.rename` (renames on disk), `font.remove` | no plug-ins; macros are recorded command lists; `font.add` installs a font; **reaches outside**: `proof.installPack` (downloads), `ui.checkForUpdates`, `ui.printSubmit` |
| PdfCraft (headless tools / registry ids) | the window's `ui.quit` asks (CraftCrew never starts it) | `doc_close {discard_changes: true}` (`file.close`) | `doc_save {path}` replaces any file there (`file.save`), every export (`export.*`), `doc_combine {out}` (`page.combine`), `doc_print {path}` | none; content removed for good once saved: `redact_apply` (`redact.apply`), `doc_remove_hidden` (`protect.remove_hidden`, `redact.sanitize`), `doc_unprotect` (`protect.remove`) | JavaScript: `js_run` (`tools.js_console`), `js_set_document_script` (`tools.document_js`); **reaches outside**: `doc_print` (a printer), `sign_document` with the system keychain (`sign.digital`), `help.check_updates` |
| CADCraft | `app.quit` (**does not ask**); `engine.execute {command: "ui.quit"}` asks | `close`, `closeall` from a request (don't ask) | `qsave`, `saveas` (keeps `.bak`), `export`, `exportpdf`, `plot`, `publish`, `pdfbook`, `wblock`, `tableexport`, `ui.render`/`ui.screenshot {path}` (no `overwrite` flag) | `drawingrecovery {action: "discard"}` | **AutoLISP**: `lisp`, `appload`, `script`, `cmdline.script`, `reinit` (read and write any file); `ui.updates.check` |
| SolidCraft | `app.quit {force: true}` (without `force` it asks) | `ui.documents {action: "close", force: true}` / `{answer: "dont_save"}`, `file.new` (replaces the active design), `doc.recover {discard: true}` | `file.save_as` (keeps `.bak`), `file.save {path}`, every `file.export*`, `file.save_mesh`, `sketch.export_dxf`, `parameters.export`, `motion.export_animation` | `doc.recovery_discard`, `diagnostics.crash_reports.clear` | no plug-ins run; **reaches outside**: `file.open_in_easyprint` (**uploads the model to Printables**), `file.send_to_slicer` / `file.save_mesh {slicer}` (open another program), `ui.agent_chat` (AI agents or an AI service) |
| TextureCraft | no quit method; `ui.menu.invoke {id: "ui.quit"}` asks | through `command.run`: `file.close`, `file.open`, `file.new`, `project.new`, `project.sample` replace the project **without asking** | `file.save`, `file.saveAs`, `file.saveCopy`, `file.exportTextures`, `file.exportMesh`, `material.save`, `brush.preset.save` (silent) | `export.preset.remove` | no plug-ins; **runs another program**: `material.link.*` and a `.mcraft` `material.load` start `materialcraft-cli` |
| MaterialCraft | no quit method; `ui.menu.invoke {id: "ui.quit"}` asks | through `command.run`: `file.newPackage` and `file.open` replace the package **without asking** | `file.save`, `file.saveAs`, `file.export {dir}` (every output), `file.exportMaterial` (silent) | no command | no plug-ins; `file.sendToTextureCraft` writes into TextureCraft's library (`~/Documents/TextureCraft/library`), outside any chosen folder |
| AniCraft (ids for `anicraft_run`) | the window is the user's (CraftCrew never starts it) | with `confirm: true`: `file.new`, `file.new_sample`, `file.open`, `file.open_recent`, `file.recover` over unsaved changes | with `confirm: true`: `file.save`, `file.save_as`, every `file.export_*`, `file.publish`; `file.autosave {dir}` | `file.discard_recovery` (an autosaved document), `plugin.remove` (the plug-in's file) | `plugin.install`, `plugin.reload`, `plugin.run` (WebAssembly plug-ins); in 0.2 any `ffmpeg` param (the program a video export runs); `prefs.recent_clear`, `prefs.recent_remove` |

## Where the code differs from `ARCHITECTURE.md`

This is what the code at HEAD shows, and the tasks that follow should take it into account:

1. **No app has a built-in default port.**
   - Without `--control`/the env variable the channel does not start.
   - The numbers from the architecture (7979, 7980, 7878, 9876, 9877) are conventions from the documentation or MCP client defaults (summary table).
   - That is why CraftCrew **always** sets the port itself. DesignCraft must get a different number, because 7979 is also VectorCraft's.
2. **"Some close an idle connection after 30 s" holds only for PhotoCraft.** FigCraft closes one after 60 s, VectorCraft 0.11+ after 5 min without a message (`vectorcraft/apps/vectorcraft/src/control_server.rs@v0.16.0:49-57`) and LightCraft 0.12+ after 5 min (with an error line without `id`, then the close); the others keep idle connections open and accept at most 16, so CraftCrew must close connections it does not use.
3. **`<app>-cli mcp --connect` / `--bridge` depends on the app.**
   - VectorCraft, LightCraft and DesignCraft have `--connect`.
   - PhotoCraft, EffectCraft and FilmCraft have `--bridge`.
   - VectorCraft without `--connect` silently falls back to headless.
4. **File confinement exists only in VectorCraft and PhotoCraft** (on the channel) and in EffectCraft `mcp` (the raw channel bypasses it). For LightCraft, DesignCraft and FilmCraft the CraftCrew MCP hub must check paths. **Since then:** FigCraft 0.7+ confines its window and channel (`figcraft/docs/control-protocol.md@v0.10.0:60-84`), and DesignCraft 0.9+ its headless `mcp` (#604).
5. **A failed bind is not visible in the exit code.** After launching, CraftCrew must connect and call `ui.inspect` (in PhotoCraft `auth` first) before it declares the app ready.
   - **Listening is not ready.** A channel may listen while the app still loads and answer every request with "<App> is still starting; send the request again" (seen with FilmCraft: its command list was not read five times, and a restart after an install was once taken for a dead channel). `craftcrew_craft::probe::readiness` tells that apart: a start waits until `ui.inspect` is answered, and the control client sends a request refused that way again (it was not run) for up to 30 s (`ControlClient::with_starting_wait`).
   - **Who answers on the port.** Several apps document the same port (7979: VectorCraft, FigCraft, DesignCraft), and an app whose bind failed keeps running without a channel. So when an app runs and its port answers, CraftCrew asks the system who listens there (`lsof -nP -iTCP:<port> -sTCP:LISTEN -Fp`; without `lsof`, `ss -H -ltnp`; Windows `netstat -ano -p tcp`). A listener that is another program makes the app "running without the channel", with the problem "port 7979 is answered by another program (pid 4242, `FigCraft`), not by VectorCraft", and nothing is sent to it. Where no tool can say who listens, the answer is trusted as before.
6. **The 60 s deadline does not cancel the request** (except in PhotoCraft, for a request still waiting in the queue; since then also VectorCraft 0.11+ and LightCraft 0.8+, whose timeout says whether the request will still run: `vectorcraft/docs/control-protocol.md@v0.16.0:50-54`, `lightcraft/apps/lightcraft/src/control_server.rs@v0.13.0:127-131`). Edits are therefore never repeated automatically after a `timeout`.
   - The VectorCraft and LightCraft MCP clients send the same request once more after a read error (`vectorcraft/crates/mcp/src/backend.rs:81-90`; `lightcraft/crates/mcp/src/backend.rs:91-100`), so a double execution is possible. **Changed since:** neither sends a written request again (VectorCraft 0.10.0, #1246; LightCraft 0.8.0, #1574; `vectorcraft/crates/mcp/src/backend.rs@v0.16.0:68-85`; `lightcraft/crates/mcp/src/backend.rs@v0.13.0:70-96`).
7. **Always send paths.** Commands without `path` open file dialogs:
   - DesignCraft and FilmCraft open a synchronous native dialog that **blocks the UI thread**, so all following requests time out (`designcraft/crates/ui-egui/src/menus.rs:1508-1513`; `filmcraft/crates/ui-egui/src/menus.rs:548-559`).
   - VectorCraft and LightCraft immediately return `"cancelled"` or `null` respectively, and the dialog stays open waiting for the user (`vectorcraft/docs/control-protocol.md:83`; `lightcraft/crates/ui-egui/src/pick.rs:1-11`).
   - EffectCraft, through `ui.menu.invoke`, opens a sheet that waits for the user (`effectcraft/docs/control-protocol.md:36`).
8. **`ui.screenshot` takes focus and needs a visible window.**
   - In VectorCraft, PhotoCraft and DesignCraft `focus` defaults to `true` (`vectorcraft/crates/ui-egui/src/control.rs:318-320`; `photocraft/crates/ui-egui/src/control.rs:1089-1105`; `designcraft/crates/ui-egui/src/control.rs:319-325`), so CraftCrew sends `"focus": false`.
   - When the window is covered or hidden, the screenshot fails:
     - EffectCraft returns an error right away (`effectcraft/crates/ui-egui/src/lib.rs:1455-1457`);
     - DesignCraft returns an error after 8 s and points to `ui.render` (`designcraft/crates/ui-egui/src/lib.rs:1054-1058`);
     - PhotoCraft handles requests only while it draws frames, so all requests time out then (`photocraft/crates/ui-egui/src/control.rs:52-57`).
9. **An isolated profile per app.**
   - At launch the env from the summary table is set, and for LightCraft also `--library` + `--no-demo`.
   - Without it the user's profile and recovery open: DesignCraft opens documents from Recovery on its own, and LightCraft may open the user's library.

## Windows installs (the official installer)

On Windows CraftCrew installs, updates and rolls back an app with its official MSI, as the user does when they download it from getartcraft.com (`crates/craft/src/windows.rs`; `crates/craft/src/install.rs`: `prepare_msi`, `change_msi`). The apps' WiX files are `<app>/packaging/windows/<app>.wxs`.

- **What the MSI does:** per machine (`Scope="perMachine"`), `Program Files\<App>\` (or the folder an earlier install was put in) with `<app>.exe` and `<app>-cli.exe`, a Start menu shortcut, an entry in Settings › Apps, `HKLM\…\App Paths\<app>.exe` (Win+R `<app>`) and the app's file types under "Open with". So the app is found and started from the Start menu without CraftCrew, and removed from Settings › Apps.
- **Finding it:** `reg query "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\<app>.exe" /ve` (then `HKCU`): the default value is the `.exe`; the version is what `<app>-cli.exe --version` beside it says (asked again only when the file changes). The answer is reused for 5 s, forgotten after each `msiexec`. An official install comes before a portable one CraftCrew unpacked earlier (`apps.<app>.path` before both). `reg.exe` is `%SystemRoot%\System32\reg.exe` (`ScanConfig.reg`, `CRAFTCREW_REG`); the registry is never written.
- **Install and update:** the MSI is downloaded into `~/.craftcrew/cache/downloads/<app>-<v>/` and checked against `SHA256SUMS.txt` like every package; after confirmation (and the app's regular quit, if it runs) `msiexec /i <msi> /passive /norestart /l*v <downloads>/msiexec-install.log`. `/passive` shows the installer's progress and lets Windows ask for an administrator's permission (UAC), which CraftCrew never works around; a major upgrade replaces the installed version, the settings in `%APPDATA%` stay. The MSI is then kept in `~/.craftcrew/old-versions/<App>-<v>.msi`; the newest `keep_old_versions` besides the current one stay.
- **Rollback:** `msiexec /x <ProductCode>` (the key in `HKLM\…\Uninstall` whose `DisplayName` is `<App>`, as Settings › Apps removes it), then `msiexec /i` the newest other kept MSI. If that install fails, the removed version's kept MSI is installed again.
- **`msiexec`'s exit codes:** 0; 3010 and 1641 (a restart is needed: a warning); 1602 (cancelled or the permission prompt declined: nothing changed); 1618 (another installation is running); 1625, 1925 (not allowed for this user); others name the log.
- **A portable copy unpacked before** (`~/.craftcrew/apps/<app>/`) stays, unused; the plan says so, because a portable install keeps its settings inside its folder.
- **A release without an MSI** is installed as a portable package (§ Portable installs); an app the MSI installed is only updated with an MSI.
- **Tests:** `crates/craft/tests/install_msi.rs`, with a fake `msiexec` and `reg` on the Mac.

## Portable installs (Linux, Windows)

On Linux and Windows there are no `.app` bundles. CraftCrew unpacks the official portable package (§ Packages and releases) into its own folder and finds the apps there (`crates/craft/src/discover.rs`: `locate`, `find_portable`, `read_portable`). macOS uses the same layout when it has no bundle (an app built from source).

```
~/.craftcrew/apps/<app>/<version>/                         the unpacked package
~/.craftcrew/apps/<app>/<version>/bin/<app>                Linux (and macOS): the app; bin/<app>-cli beside it
~/.craftcrew/apps/<app>/<version>/<app>.exe                Windows: the app; <app>-cli.exe beside it
~/.craftcrew/apps/<app>/<version>/craftcrew-install.json   what CraftCrew installed there
~/.craftcrew/apps/<app>/current                            the version in use, one line (a file, not a link: Windows)
```

- **The packages:**
  - the Linux tar.gz holds one folder `<app>-<v>-linux-<arch>/` with `bin/` and `share/` (`vectorcraft/packaging/linux/package.sh:84-90`);
  - the Windows zip holds one folder `<app>-<v>-windows-<arch>-portable/` with `<app>.exe`, `<app>-cli.exe` and the licences (`vectorcraft/packaging/windows/package.ps1:145-162`);
  - CraftCrew unpacks that folder's contents into `<version>/`.
- **`craftcrew-install.json`:** `{"app", "version", "source": "release" | "git", "asset", "sha256", "installed_at", "commit"?}`. The version comes from here (there is no `Info.plist`); `app` must be the app.
- **Which version:** the one `current` names, when its folder exists; else the newest folder named like a version (numbers compared as numbers). Other folders (`.staging-…`) are ignored.
- **Problems, never a panic:** no or broken manifest, a manifest of another app, no version, no executable. They are shown as the app's `problem`, as for a broken bundle.
- **`apps.<app>.path`** may name the executable (`…/bin/vectorcraft`, `…\vectorcraft.exe`) or the folder holding `bin/` (or the `.exe`). A manifest there is optional; without one the version is unknown.
- **The CLI** comes in the same package: CraftCrew uses `bin/<app>-cli` (`<app>-cli.exe`) of the install, at the app's version, unless `apps.<app>.cli_path` says otherwise. `~/.craftcrew/bin/` stays for macOS.
- **`app_dirs` and `install_dir`** are for macOS only. Elsewhere the first `config.toml` has `app_dirs = []` and `install_dir = ""` (`craftcrew_core::config::default_toml`).
- **Processes:** CraftCrew starts the executable by its full path (`~/.craftcrew/apps/<app>/<v>/bin/<app> --control <port>`), so `ps -axww -o pid=,command=` shows that path; procps-ng on Linux accepts these BSD options. There is no `/private` on Linux; `executable_forms` also tries the resolved path, which covers a `~/.craftcrew` reached through a link.
- **Platform:** `CRAFTCREW_PLATFORM=<os>-<arch>` makes CraftCrew look for another platform's layout (tests).
- Installing, updating and rolling back these packages: § How CraftCrew installs, updates and rolls back.

## How CraftCrew launches and quits apps

### What the catalog can say about an app (`crates/craft/src/catalog.rs`)

The apps added after the first eight do not all fit the first ways, so the catalog says, per app:

- **Token** (`TokenStyle`): `AuthFirst` — CraftCrew's token file with `--control-token-file`, `auth {token}` first (PhotoCraft); `AuthFirstEnv` — CraftCrew's token itself in `token_env` (for the app and its CLI), `auth {token}` first, for an app with no token-file flag, which would open the flag's path as a document; `EveryRequest` — CraftCrew's token in `token_env`, a top-level `token` in every request (FilmCraft 0.13+); `AppFile` — **the app makes its own token on every start** and writes it to a file CraftCrew only reads: the first folder of a list (an env variable such as `XDG_RUNTIME_DIR`, or a path under `HOME`) and a name with `{port}`; every request carries it in the app's field (`token`, `key`). CraftCrew reads it again while waiting for a freshly started channel, and `apps.new_token` refuses (a restart makes a new one). A token refusal that keeps the request's `id` (`unauthorized: …`) is still a refusal, never an app error: the request was not taken.
- **Port**: `port_env` may be `None`; such an app gets its channel only from `--control <port>` when CraftCrew starts it, and `craftcrew apps always-on` says it cannot (`ManageError::NoPortEnv`).
- **MCP address** (`McpAddr`): `127.0.0.1:<port>` or the port alone, for a flag that takes only one of them.
- **Launch environment** (`launch_env`): variables CraftCrew sets when it starts the app (for example no update check).
- **Quit**: besides the method `app.quit`, `Quit::Command(<id>)` (`engine.execute`, FilmCraft `app.quit`) and `Quit::Menu(<id>)` (`ui.menu.invoke {id}`, for an app without a quit method).
- `--control` always goes as two arguments: several apps take `--control=<port>` (or any unknown argument) as a file to open, and some exit on an unknown one.

This is what `craftcrew apps start|stop|restart|always-on` does (`crates/craft/src/manage.rs`).

### Launching

- **Command:** `<App>.app/Contents/MacOS/<exe> --control <port>`; a portable install: `~/.craftcrew/apps/<app>/<v>/bin/<app> --control <port>` (Windows `<app>.exe`, § Portable installs). It is started in a new process group, and output goes to `~/.craftcrew/logs/apps/<app>.log`. CraftCrew then waits at most 20 s for the channel to answer `ui.inspect` (summary table; § Common protocol).
- **Port:**
  - Taken from `apps.<app>.control_port`, and if it is missing, from the catalog: vectorcraft 7979, photocraft 7878, lightcraft 7980, designcraft **7981**, effectcraft 9877, filmcraft 9876. No app has its own default port (§ Where the code differs); DesignCraft's documented 7979 is also VectorCraft's.
  - If the port is taken or belongs to another app, the next free one is used and written to the config.
- **Environment:** `<APP>_CONTROL_PORT`, `PHOTOCRAFT_CONTROL_TOKEN`/`_FILE`, `FILMCRAFT_CONTROL_TOKEN` and `<APP>_AUTOMATION_*_ROOT` are removed from the environment so they don't contradict the flags. PhotoCraft rejects a token and a token file together (§ PhotoCraft › Notes).
- **PhotoCraft:**
  - gets `--control-token-file ~/.craftcrew/tokens/photocraft.token`; CraftCrew creates the file itself (0600, 64 hex characters from `/dev/urandom`) if it doesn't exist;
  - the first request on every connection is `auth` (§ PhotoCraft › Control channel).
- **FilmCraft:**
  - gets `FILMCRAFT_CONTROL_TOKEN` in its environment, the token from `~/.craftcrew/tokens/filmcraft.token` (made like PhotoCraft's; `apps.filmcraft.token_file` names another file). It has no flag for it, and the value never goes on the command line, which `ps` shows;
  - every request carries `"token"`, also from the probe and the official MCP bridge; a FilmCraft before 0.13.0 ignores it (§ FilmCraft › Control channel).
- **Automation roots:**
  - VectorCraft, PhotoCraft and FigCraft (0.7.0+ honours them, 0.6 ignores them) get `--automation-read-root` and `--automation-write-root`. The values are the first root from `apps.<app>.automation_*_roots`, by default `~` for reading and `~/CraftCrew` for writing. When the workspace is not under home (`CRAFTCREW_WORKSPACE` somewhere else), the read root is the workspace itself, because the app must read the file in `exchange/` that another app has just exported.
  - One root of each kind is used, because VectorCraft rejects a repeated flag (true up to 0.14; 0.15.0 and later accept the flags more than once, #3631).
  - The roots must exist, otherwise VectorCraft doesn't start, so CraftCrew creates them (§ VectorCraft › Control channel).
- **An app that is already running:**
  - with a channel: CraftCrew just attaches; it reads the port from `--control <port>` on the process command line if present, otherwise from the config;
  - without a channel: CraftCrew only reports the state. Only `craftcrew apps restart` quits it cleanly and starts it with the channel, after confirmation (`--yes` for scripts).

### Clean quit

CraftCrew picks the way that leaves the user a chance to save changes. It sends SIGTERM only with `--force`. After the request it waits at most 30 s; if the app is still running (it is asking the user), it reports that and interrupts nothing.

| app | how | why | source |
|---|---|---|---|
| VectorCraft | method `app.quit` | for a modified document it opens `saveChanges` and waits | `vectorcraft/crates/ui-egui/src/unsaved.rs:37-50` |
| PhotoCraft | macOS (`osascript … quit`) | method `app.quit` quits **without asking** (`allow_close = true`); closing the window from the OS goes through `guard_window_close`, which asks | `photocraft/crates/ui-egui/src/control.rs:1152-1156`; `photocraft/crates/ui-egui/src/discard_ui.rs:111-136` |
| LightCraft | method `app.quit` | goes through `may_close` and, if needed, `quitPrompt` | `lightcraft/crates/ui-egui/src/panels/notices.rs:20-57` |
| DesignCraft | method `app.quit` if no document is modified (`ui.inspect` → `documents[].dirty`), otherwise macOS | doesn't ask either way; unsaved work is written to Recovery (at most 30 s back) and restored on the next start | `designcraft/crates/ui-egui/src/control.rs:355-358`; `designcraft/crates/ui-egui/src/lib.rs:975`; `designcraft/apps/designcraft/src/main.rs:293-303` |
| EffectCraft | method `app.quit` (without `force`) | for a modified project it asks Save / Don't Save / Cancel | `effectcraft/crates/ui-egui/src/control.rs:438-445` |
| FilmCraft | `engine.execute {"command": "app.quit"}` | method `app.quit` quits without asking, and the menu command asks (`quit.save`/`quit.dontSave`/`quit.cancel`) | `filmcraft/crates/ui-egui/src/control.rs:463-468`; `filmcraft/crates/ui-egui/src/panels/keyboard.rs:216-219` |
| FigCraft | macOS (`osascript … quit`) | method `app.quit` closes every window **without asking** about unsaved changes; closing a window asks when a file has unsaved changes | `figcraft/docs/control-protocol.md` (`app.quit`, Windows) |
| SoundCraft | macOS (`osascript … quit`) | whether the channel's `app.quit` asks is not verified (`ask_to_save` covers it in the UI); macOS's quit goes through the window. **Checked for 0.12.1:** the method does not ask (`soundcraft/crates/ui-egui/src/control.rs@v0.12.1:235-237`; `soundcraft/apps/soundcraft/src/main.rs@v0.12.1:59-62`), so macOS is the right way | `soundcraft/crates/ui-egui/src/control.rs:235-238`; `soundcraft/crates/ui-egui/src/dialogs.rs:155-170` |
| DeckCraft | macOS (`osascript … quit`) | method `app.quit` quits **without asking**; macOS's quit closes the window, which shows Save / Don't Save / Cancel for a changed deck | `deckcraft/crates/ui-egui/src/control.rs@v0.16.0:367-375`; `deckcraft/crates/ui-egui/src/body.rs@v0.16.0:288-318` |
| GridCraft | method `app.quit` if no workbook is modified (`ui.inspect` → `documents[].dirty`), otherwise macOS | the method closes without asking and loses unsaved work; macOS's quit asks about each unsaved workbook | `gridcraft/crates/ui-egui/src/control.rs@v0.17.0:494-499`; `gridcraft/apps/gridcraft/src/apple_events.rs@v0.17.0:48-54`; `gridcraft/crates/ui-egui/src/app/quit.rs@v0.17.0:6-52` |
| WordCraft | method `app.quit` if no document is modified (it refuses otherwise), else macOS | macOS's quit asks Save / Don't Save / Cancel for each document; the method with `force: true` would drop them | `wordcraft/crates/ui-egui/src/control/handler.rs@v0.16.0:123-134`, `:395-403`; `wordcraft/apps/wordcraft/src/apple_events.rs@v0.16.0:37-61` |
| PdfCraft | not started by CraftCrew; opened by the user: macOS (`osascript … quit`) | `ui.quit` and macOS's quit both ask Save / Don't save / Cancel | `pdfcraft/crates/ui-egui/src/app/control/requests.rs@v0.19.0:9-92` |
| CADCraft | `engine.execute {"command": "ui.quit"}` | the method `app.quit` quits without asking; the menu command `ui.quit` (⌘Q) and macOS's quit go through the close prompt | `cadcraft/crates/ui-egui/src/control.rs@v0.18.0:220`, `:524-530`; `cadcraft/crates/ui-egui/src/menus.rs@v0.18.0:139`, `:541-544`; `cadcraft/crates/ui-egui/src/closing.rs@v0.18.0:67-80` |
| SolidCraft | method `app.quit` | asks about unsaved designs (`{quitting: false, asking: true}`); `force: true` would not | `solidcraft/crates/ui-egui/src/control.rs@v0.30.1:1319-1330`; `solidcraft/crates/ui-egui/src/documents.rs@v0.30.1:638-663` |
| TextureCraft | `ui.menu.invoke {"id": "ui.quit"}` | there is no quit method; the menu item asks to save changed work | `texturecraft/crates/ui-egui/src/menus.rs@v0.4.0:136-141` |
| MaterialCraft | `ui.menu.invoke {"id": "ui.quit"}` | there is no quit method; the menu item shows Save / Discard / Cancel in the window for a changed package | `materialcraft/crates/ui-egui/src/menus.rs@v0.2.0:154` |
| AniCraft | not started by CraftCrew; opened by the user: macOS (`osascript … quit`) | not checked: the app was not launched | — |

- **Without a channel** (opened from the Dock) every app is quit through macOS:
  `osascript -e 'if application "<.app path>" is running then' -e 'ignoring application responses' -e 'tell application "<.app path>" to quit' -e 'end ignoring' -e 'end if'`
  - The app is addressed by path, so some other copy can't be hit.
  - `ignoring application responses` is needed because the app may be waiting for the user.
  - `is running` keeps a quit app from being launched.
  - Verified with VectorCraft 0.9.0 (`docs/SMOKE.md` § 2026-10-12, step 2).
- **Not verified:** PhotoCraft's behavior when quit through macOS is derived from the code, not from a check.
- **Linux** (where the table says "macOS", and for an app without a channel; `manage::os_quit`):
  - with an X display (`DISPLAY` set: X11, or an app under XWayland): `wmctrl -lp` lists the windows with their pid, and `wmctrl -i -c <id>` closes each window of the app's process. That is `_NET_CLOSE_WINDOW`, like a click on the window's close button, so the app asks about unsaved changes; CraftCrew does not wait for the answer (then the usual 30 s, § above). Other processes' windows are never touched. `wmctrl` comes from `PATH` (`CRAFTCREW_WMCTRL` in tests).
  - without `wmctrl`: "install wmctrl (`sudo apt install wmctrl`) so CraftCrew can close <App> the regular way, or close <App>'s window yourself (it asks about unsaved changes); `--force` ends it without asking".
  - Wayland without an X display, or a process with no X window: there is no common way to close another program's window, so CraftCrew says so and asks the user to close it, or to use `--force`.
  - Nothing is ever ended with a signal without `--force` (SIGTERM would end a winit/egui app without asking).
  - `craftcrew apps always-on` (`launchctl setenv`) is for macOS only and says so; on Linux CraftCrew starts the apps with the channel itself.
  - `craftcrew apps stop` then reports "<App> quit (its windows closed through the window manager)" (`QuitHow::WindowManager`).
- **Windows** (`crates/craft/src/process.rs`, `manage::os_quit`; checked with `cargo xtask check-windows`, not yet run on Windows):
  - the running processes: `powershell -NoProfile -NonInteractive -Command "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"`; lines without a command line (system processes) are skipped, and the answer is reused for 0.8 s, since PowerShell is slow to start;
  - an app's executable is found on a command line with or without quotes around it, whatever its case;
  - is a pid alive: `tasklist /FI "PID eq <pid>" /NH /FO CSV` has a row for it;
  - the clean quit (where the table says "macOS", and for an app without a channel): `taskkill /PID <pid>` **without** `/F`. Windows sends WM_CLOSE to the process's windows, as the close button does, so the app asks about unsaved changes; then the usual 30 s. If it fails: "close <App>'s window yourself …; `--force` ends it without asking";
  - `--force`: `taskkill /F /PID <pid>`, and only then; `taskkill` comes from `PATH` (`CRAFTCREW_TASKKILL` in tests);
  - an app is started from its portable install (`<app>.exe`, § Portable installs) in a process group of its own (`CREATE_NEW_PROCESS_GROUP`), its output in `~/.craftcrew/logs/apps/<app>.log`, as elsewhere.

### Apps CraftCrew started (`apps.stop_started`)

CraftCrew remembers which app processes it started itself, so it can quit just those and leave the user's own alone (`crates/daemon/src/started.rs`, table `started_apps`).

- **Recorded:** when `apps.start` (the CLI, the window, or the hub when an agent needs the app) really starts the app, its pid, port and time go into `started_apps` (one row per app). An app CraftCrew only attached to (already running with its channel) is not recorded. A restart (`apps.restart`) or an install that starts the app again keeps the row with the new pid only if the app was CraftCrew's before; an app the user opened stays the user's.
- **Checked when read:** a row holds only while its pid is the process running the app's executable (`status.pid` from the process list, as in § Launching). Pids are reused: a row whose pid is gone, or now runs something else, is dropped (and logged). `AppStatus.started_by_craftcrew` says which apps hold.
- **Forgotten** after any successful quit through `apps.stop` or `apps.stop_started`.
- **`apps.stop_started {force?}`** quits them one after another, the regular way (§ Clean quit; `force`: SIGTERM). The result is one `StartedStopped {app, pid, outcome, message}` per app: `stopped`, `still_running` (it is probably asking about unsaved changes; nothing is killed) or `failed`. Each one is written to `audit` (`app_stop`, `reason: "started_by_craftcrew"`, `outcome`).
- **Where:** `craftcrew apps stop --started [--force]`; `craftcrew apps` shows "running: yes (pid N, started by CraftCrew)"; the Apps screen marks such cards "started by CraftCrew" and has the button "Quit apps CraftCrew started", enabled only while there is one.

### The channel when an app is opened from the Dock (`launchctl setenv`)

**Verified 2026-10-12** (macOS 27.0.1, VectorCraft 0.9.0; `docs/SMOKE.md` § 2026-10-12, step 3): `launchctl setenv VECTORCRAFT_CONTROL_PORT 7979` turns the channel on even when the app is opened through LaunchServices. An example is `open -a`, like the Dock and Finder: the process has no arguments, and the channel on 7979 answers after about 2 s. All apps also read the port from `<APP>_CONTROL_PORT` (summary table).

- **Command:** `craftcrew apps always-on <app>` sets:
  - `<APP>_CONTROL_PORT=<port>`;
  - for PhotoCraft also `PHOTOCRAFT_CONTROL_TOKEN_FILE`;
  - for FilmCraft also `FILMCRAFT_CONTROL_TOKEN`, the token itself (FilmCraft has no file variable); the command's output names only the token's file, and a failed `setenv` is reported without the value;
  - for VectorCraft and PhotoCraft also `<APP>_AUTOMATION_READ_ROOT` / `_WRITE_ROOT`.

  It also writes `apps.<app>.always_on = true`. `--off` runs `launchctl unsetenv`.
- **Duration:** the variables apply to apps launched after `setenv`, until logout or a restart of the computer. An app that is already running must be relaunched. That is why the daemon applies `always_on` again on every start.
- **Scope:** all processes that launchd starts in that session see the variables, but only that app reads `<APP>_*`.

## How CraftCrew sends requests

This is what `craftcrew app <app> call|inspect|screenshot` does through the daemon (`crates/craft/src/control.rs`, `crates/daemon/src/app_calls.rs`).

- **Connection:**
  - the daemon holds one connection per app, and requests to one app go one at a time;
  - before sending it reads, without waiting, whatever already waits on the connection (in its own buffer first, then on the socket). The end of the stream, or an error line without `id` (or with `id: null`) that came before anything was asked, means the app gave the connection up, and the request goes out on a new one at once: LightCraft 0.12+ sends `{"ok": false, "error": "control connection idle read timed out; closing the connection"}` and closes a connection idle for 5 min (logged as info, not as an error). Late replies to earlier requests are skipped; half a line is left for later. This needs no catalog entry, so an app version that starts doing the same is handled as it is;
  - it replaces a PhotoCraft or FigCraft connection that has been idle for 25 s with a new one, because those close it after 30 s / 60 s without a word (§ Connection limits; `closes_idle` in the catalog);
  - on every new PhotoCraft connection the first request is `auth`.
- **Response deadline:** 55 s, before the app's 60 s run out.
- **Transport errors** (§ Risky actions, point 6):
  - **"request not sent"** means the request did not reach the app:
    - there is no connection;
    - the app refused the connection (`too many control connections`) or the token;
    - the app dropped the connection with a reset before any response. An app that has read the whole line closes the connection cleanly, so a reset means the request was not read.
    - Note on the connection limit: the app writes an error line and closes the connection without reading the request (`vectorcraft/apps/vectorcraft/src/control_server.rs:43-47`). If the request was already sent, macOS answers with a reset, which often wipes that line too.
    - The daemon repeats such a request once on a new connection, with the port from the app's current state (it may have been relaunched on another port).
  - **"the operation may have been done — check the document"**: the connection broke after sending, or the response did not arrive within 55 s. An edit is then never sent again. A read method (`ui.inspect`, screenshot, `call --read`) gets one more attempt.
  - A response that arrives later is recognized by its `id` and skipped.
- **Long jobs** (`craftcrew_craft::catalog::Follow`, `ControlClient::call_following`): work that takes minutes is started and then followed, never waited for on one reply: every channel answers `timeout` after 60 to 120 s while the work goes on, which CraftCrew could only report as "may have been done". Following only reads, so nothing is sent twice.
  - **PhotoCraft** gets `"wait": false` for `engine.execute`, `ui.menu.invoke`, `ui.dialog.confirm` and `app.save`, unless the caller sets `wait` itself; the job is tracked through the method `jobs.list` for at most 10 min.
  - **FilmCraft**: `file.exportMedia`, `export.queue.add`, `export.quick`, `media.createProxies`, `clip.sceneEditDetection` and `tts.render` are sent with `"wait": false` among the command's own params, also when the caller wrote `true`; the job the reply names is tracked through the command `jobs.list`, and the answer is the job's result (with the `path` the command named). A caller's own `"wait": false` is left alone: it gets `{job, …}` at once and follows the job itself (`app_wait`). A reply without a job (an export only added to the queue) is the answer as it is.
  - **EffectCraft**: `renderQueue.render` is sent with `"wait": false` (its default `true` blocks the app's UI thread and the channel), and the queue is tracked through `renderQueue.list` until nothing renders. The answer is the queue as it ended, each item with its output and status; a failed item or a stopped render is an error.
  - **SoundCraft**: `file.bounce_mix`, `file.bounce_stems` and `track.bounce` answer only when done and there is no job to ask about. The reply is waited for 95 s, past the app's own 90 s; when the app answers `timeout` first, the file at `path` is followed until it has not grown for 3 s (`{path, bytes, followed}`).
  - A job that failed or was cancelled is an error, with the app's message.
  - **How long:** the video and audio apps' jobs are followed for `[hub] job_minutes` (60). Past that the error says the job still runs in the app, where its state is (`jobs.list`, `renderQueue.list`) and what stops it (`jobs.cancel`, `renderQueue.stop`); the hub's `app_wait {app, job?, path?, timeout_s?}` follows it further. `craftcrew mcp` and `craftcrew app <app> call` wait for the daemon that long and two minutes more.
  - **How often:** every 250 ms for the first 5 s, every second up to a minute, every 2 s up to two, then every 5 s.
  - **Whose connection:** the daemon follows a long command of these three apps on a connection of its own, so the app's shared connection stays free meanwhile for another call, a screenshot, or `jobs.cancel` / `renderQueue.stop`.
  - **Progress:** at each look the job's task gets a `progress` event (`AgentEvent::Progress {text, done?, total?}`, e.g. "FilmCraft: file.exportMedia 42% (job 3, 35 s)" with `done` 42 of `total` 100), at most one a second; `craftcrew run` prints it. A task that was cancelled or has ended stops the following; the job in the app is left alone.
  - **What is read from the lists:** jobs under `jobs` (or a bare list) with `id` or `job`; `state` or `status` as a word (`done`, `finished`, `completed`; `failed`, `error`; `cancelled`, `stopped`; anything else still runs), else the flags `done` / `cancelled` and a text `error`; `progress` from 0 to 1 (or a percentage); the result under `result`. Queue items under `items` with `status` (`queued`, `rendering`, `done`, `failed`, `userStopped`) and the queue's `rendering`. A job that is no longer listed counts as done only when its file is there. **Not checked against the installed apps:** the commands and their `wait` parameters are in the stored command lists (FilmCraft 0.20.1, EffectCraft 0.25.1, SoundCraft 0.20.1), the reply shapes of `jobs.list` and `renderQueue.list` are not; `fake-craft` answers in the shapes above (`FAKE_JOB_MS`).
  - The other apps have no jobs API.
- **Screenshot (`craftcrew app <app> screenshot [--out FILE] [--focus]`):**
  - the app writes a PNG to `~/CraftCrew/screenshots/<app>-<YYYYMMDD-hhmmss>.png` (UTC), which is under the write root; with `--out` the file is then moved;
  - VectorCraft, PhotoCraft and DesignCraft get `"focus": false`, so the window does not come in front of the user's work;
  - `--focus` sends `"focus": true`; for the other apps it sends `ui.focus` before the screenshot;
  - if the app rejects the path (e.g. a different write root in the config), the screenshot is requested as base64 (for VectorCraft with `data: true`);
  - a covered or minimized window gives no screenshot (point 8).
  - **Verified 2026-10-12** (`docs/SMOKE.md`): while a full-screen game was in front, VectorCraft gave no screenshot either with `focus: true` or after `tell application … to activate`. `ui.render` still produced a PNG.
- **Record:**
  - every call is an `app_command` task, or part of the task given as `task_id`;
  - a call records the `tool_call` and `tool_result` events, and a successful screenshot also `screenshot`;
  - the daemon also sends the events to subscribers;
  - an app without a channel is refused before that, without a record.

## How CraftCrew knows what each version can do

This is what `craftcrew app <app> commands|diff` does (`crates/craft/src/capabilities.rs`, `crates/daemon/src/commands.rs`, `crates/daemon/src/probe.rs`).

- **The app provides the list.** CraftCrew reads it:
  - **after install:** after a successful `craftcrew install|update|rollback|install-cli` or a build from source, if nothing is stored for the installed version yet, its `<app>-cli` (from the same release) runs headless: `<app>-cli mcp` with the arguments of § `<app>-cli mcp` (VectorCraft `--headless`, else it looks for the app on 7979), `tools/list`, then the command list (the table below). Its `HOME`, the profile variables (`*_CONFIG_DIR`, `FILMCRAFT_DATA_DIR`), XDG and AppData folders and the automation roots point into `~/.craftcrew/cache/headless-probe/<app>-<version>/`, which is deleted afterwards. The running app and the user's profile are not touched. Each step may take 20 s (initialize, `tools/list`, the list), and the process is ended in any case. A failure is a warning of the install ("the command list of VectorCraft 0.16.0 was not read: …; it is read when the app first runs with its channel"), never a failed install. The probe runs inside the install (under the apps lock), which takes a few seconds longer;
  - after `craftcrew apps start|restart`, and after an install that started the app again. There CraftCrew also checks the channel (connection, PhotoCraft `auth`, `ui.inspect`): `channel_check` in the result and in the audit record (`"ok"` or the error; a failure is a warning);
  - on every new connection to the app, if the list for the installed version is not saved yet, or only the headless one is. That way an update is noticed even when the app was reopened outside CraftCrew;
  - **on demand, headless:** `craftcrew app <app> commands --headless` (`app.commands {headless: true}`) runs the same probe for the installed version now, without the window. Use it for an app installed outside CraftCrew that has never run with the channel. It is stored unless the app's own list is (an `app` list is kept, and the answer is the CLI's list). Only the installed version can be read; `--refresh` and `--headless` don't go together.
- **Headless list per app** (`capabilities::headless_list`; the releases of 2026-10-24, CLI / window counts):

  | app | how | shape |
  |---|---|---|
  | VectorCraft 0.16.0 | MCP tool `command_list` | array `{id, label, menu, params, shortcut, enabled, disabled_reason, host}`; 802 / 1121 (the window's commands are missing) |
  | PhotoCraft 0.15.1 | MCP tool `command_list` | array with `disabledReason`, `needsDocument`, `keywords`; 935 / 935 |
  | LightCraft 0.13.0 | MCP tool `command_list` | array with `disabled_reason`; 371 |
  | DesignCraft 0.12.0 | MCP tool `list_commands` | `{"commands": [...]}`; 527 (`designcraft-cli commands --json` takes `--json` as a filter and prints `[]`) |
  | EffectCraft 0.16.0 | MCP tool `list_commands` | array with `why`, `params` only where there are some; 731 |
  | FilmCraft 0.12.0 | MCP tool `command_list` | array with `defaultShortcut`, `shortcuts`; 701 |
  | FigCraft 0.10.0 | `figcraft-cli commands --json` | array with `undoable`, `menu` one string (`"Edit/Select all with same"`) or null; 569 / 569 (its `list_commands` tool answers in prose) |
  | SoundCraft 0.12.1 | MCP tool `list_commands` | array with `disabled_reason`; 480 (`soundcraft-cli commands` prints only a text table) |

  Each is turned into the shape of `engine.commands` before it is stored (a `menu` string becomes a list), so `diff` and the classification work the same.
- **Storage:** the list is stored per (app, version) in the `capabilities` table, so it is visible even when the app is not running. The version is `CFBundleShortVersionString` of the installed bundle. `--refresh` reads the list again from the running app. The column `source` says where the list came from: `app` (`engine.commands` of the running app; rows from before migration 15 too) or `cli` (headless, after installing). A `cli` list is replaced by the app's whole list at the first connection or start, keeping the stored tools; an `app` list is never replaced by a headless one.
- **Shape:** all apps return an array of `{id, label, menu, shortcut, params, enabled}`, and some also `ui: true` for UI commands (fixtures in `crates/testkit/fixtures/craft/`: `commands.json` as the app gives it, `headless-commands.json` as its CLI does).
- **Classification** for the permission policy: read, edit or risky, and for risky ones also the reason. The reasons follow the columns of § Risky actions: quitting, discarding changes, writing over a file, deleting or moving files, code, persistent settings, and leaving the app. The first rule that matches wins:
  1. **Commands this document lists** in each app's "Risky actions" section, with the condition from the document (e.g. "with `force: true`"). They are copied into `capabilities.rs`, and a test checks that each one is listed in its app's section. This also covers commands the document describes as harmless even though their name sounds dangerous (LightCraft `photo.deletePermanently` deletes only from the catalog).
  2. **Rules by name:**
     - read: the last part starts with `inspect`, `list`, `get`, `info`, `query`, `describe`, `count`, `stats`, `status`, `commands` or `screenshot`, or ends with `List`;
     - risky:
       - `*.quit`;
       - `file|document|project|app.close*` and `.discard*`;
       - `*.revert`;
       - `*.save*` and `*.export*`, except in `ui`, `clipboard`, `select`, `view` and `object` and except `*Settings`;
       - deleting saved things (`<preset|model|librar|template|profile|cache|recovery|script|lut|transcript|font|workspace>….delete|remove`);
       - `*.uninstall*`, and `clean`/`purge` only on saved things;
       - `plugin.*`, `script.*`, `*.install*`, `*.download*`, `*.runScript`, `*.executeFile`;
       - `prefs.set|reset`, `shortcuts.set|reset|import` and preset import;
       - `*.print`, `*.reveal`, `*.openUrl`, `*.editIn*`;
     - opening a dialog (`*.dialog`, `*Dialog`) is not risky; confirming it is.
  3. **Everything else is an edit.** Deleting a layer, shape or swatch is a document edit that can be undone.
- **Static classification:** it doesn't look at parameters. A command that is risky only with some parameters (`force`, a `path` outside `~/CraftCrew`) is listed as risky, with the condition in a note. Parameter checks are done by the permission policy.
- **What's new:** `craftcrew app <app> diff <old> <new>` compares two saved versions: new, removed and changed commands (parameters, label, classification). `enabled` is not compared, because it depends on the open document.
- **What a version brought, by itself** (`crates/daemon/src/reviews.rs`): whenever a version's list is stored (headless after installing, and again when the app's own list replaces it), it is compared with the previous version: the `from_version` of the last install, update or rollback to it, else the newest older version stored. A first version is compared with nothing. The summary (`CommandsSummary`: ids of the new, removed and changed commands, the suspicious new ones, the removed documented ones) is kept in `capabilities.diff_json` and written to the audit as `commands_diff` (counts, `suspicious`, `removed_documented`). Going back to an older version is compared for information only: nothing is suspicious then.
- **Suspicious new commands** (`capabilities::suspicious`): a new command that the rules classify as an edit only by default (`basis` "unknown → modify"), with one of these words in its id (its segments and their camelCase or snake_case words): `delete`, `remove`, `replace`, `reset`, `clear`, `wipe`, `erase`, `purge`, `overwrite`, `restore`, `load`, `import`, `rename`, `sync`, `publish`, `upload`, `share`, `send`, `install`, `run`, `exec`; or in its parameters' text one of `delete`, `remove`, `replace`, `reset`, `clear`, `wipe`, `erase`, `purge`, `overwrite` (the other words are too common in their prose). `move` is left out: in the design apps it moves guides, brushes and objects, which can be undone. Calibrated on the updates of 2026-10-24: VectorCraft 0.14.0 → 0.16.0 has 31 new commands with an unknown basis, 3 suspicious (`variable.loadLibrary`, `type.ruby`, `effect.lightingPreset`); PhotoCraft 0.12.0 → 0.15.1 has 7, none suspicious now that its `contours.delete`/`.load` are documented (before, both were caught); DesignCraft 0.11.0 → 0.12.0 has 6, none suspicious; the other five brought no new commands.
- **Waiting for review:** a suspicious command of any stored version's summary that the installed version still has and the user has not reviewed is risky (`Risk::Unreviewed`, "new in 0.15.1 and not reviewed yet") in the command list the policy reads: Standard asks, Auto refuses, Dangerously skip permissions allows (`docs/ARCHITECTURE.md` § Permission modes). The user reviews it once, per (app, command id), for every version from then on (`command_reviews`; audit `command_review`): `craftcrew app <app> review <id> --as edit|risky` (`--reset <id>` forgets it), the Edit / Risky buttons on the Updates screen, or "Allow always for this command" in an approval (`craftcrew approve <id> --always-command`), which reviews it as an edit; Deny records nothing. A review applies only to commands the rules do not know; the document and the name rules come first. `craftcrew app <app> unreviewed` lists the waiting commands with the version they came in and the word.
- **Shown:** `craftcrew updates` and the Updates screen show, for an app updated in the last 14 days or with commands waiting, "New in 0.15.1: 11 new, 0 removed, 28 changed (since 0.12.0); 2 waiting for review", the waiting commands, and a warning for each documented risky command the version no longer has ("documented risky command `x` no longer exists in <App> <v>": a command of § Risky actions or of § How the permission policy looks at parameters). The desktop app tells it once per version in a notification when the update brought commands to review.
- **Verified 2026-10-12** (`docs/SMOKE.md`): VectorCraft 0.9.0 has 1007 commands, of which 54 are read, 877 edit and 76 risky. All 25 commands this document lists for VectorCraft exist in 0.9.0.

## How the permission policy looks at parameters

This is done by `crates/core/src/policy.rs`; the mode table is in `docs/ARCHITECTURE.md` § Permission modes.

- **Conditions from the "Risky actions" sections:** a command that is risky only with a parameter is an edit without it:
  - VectorCraft: `file.revert {confirmed:true}`;
  - PhotoCraft: `edit.keyboardShortcuts {reset:true}`, `layer.layerStyle.contours.load {mode:"replace"}` (without `mode`, or with `"append"`, it adds contours and keeps the saved ones);
  - LightCraft: `library.import {mode:"move"}`, `library.xmpPreferences {autoWrite}`;
  - FilmCraft: `file.closeProject`/`file.closeAllProjects`/`file.newProjectFromTemplate {force:true}`, `file.import {replace:true}`, `media.makeOffline {deleteFiles:true}`, `file.projectManager {overwrite:true}`, `file.exportFrame {path}`, `graphics.template.thumbnail {path}`, `lumetri.presetThumbnails {path}`, `tts.preview {path}`, `clip.extractAudio {dir}`;
  - FigCraft: `file.save`, `file.export`, `file.exportSvg`, `file.exportFramesPdf`, `variable.export`, `codeConnect.export`, `component.playground` with `path`, `file.exportLayers {dir}` (without them they return the data), `file.close {force:true}`.

  PhotoCraft and LightCraft `ui.screenshot` (and LightCraft `ui.render`) without `path` stay read.
- **Calls that are risky only because of their parameters:** VectorCraft `ui.dialog.set {field:"discard", value:true}`, LightCraft `ui.clickWidget {id:"button:quitAnyway"|"button:libraryTemporary"}`, PhotoCraft `ui.dialog.confirm {dialog:"discard", choice:"dontSave"}` (0.15: "Don't Save" on the unsaved-changes prompt) and `ui.gpu.simulateLoss {destroy:true}` (closes the app).
- **Can't be told from the call:** PhotoCraft's replace prompt `__replaceSaved` (0.15) is a dialog with a number for its id, so confirming it is `ui.dialog.confirm {dialog: <n>}`, like the OK of any other dialog; the policy decides calls without the app's state and treats it as an edit. It follows a save dialog (e.g. "save" on the unsaved-changes prompt of an untitled document, `photocraft/docs/control-protocol.md@v0.15.1:69-70`).
- **Paths:**
  - keys `path`, `file`, `filePath`, `filename`, `out`, `output`, `outPath`, `outputPath`, `outFile`, `outputFile`, `dest`, `destination`, `destPath`, `saveTo`, `dir`, `directory`, `folder`, `outDir`, `outputDir` (case-insensitive; a list of paths yields each one);
  - for writing (risk "writing over a file", or save/export/screenshot/render/write/package/copyTo by name) all of them are checked, and for other commands only the output ones (`out…`, `dest…`, `saveTo`), so `file.open {path}` stays an edit;
  - an existing file outside `~/CraftCrew` is a risky write over a file. The path is checked after resolving `..` and symbolic links;
  - a folder outside `~/CraftCrew` is risky only with `conflict:"overwrite"` or `overwrite:true`;
  - in `~/CraftCrew`, or a new file where people keep files (`~/Pictures`, a folder with the user's material): edit;
  - a new file where it changes how the computer or its programs behave is risky too ("persistent settings"; `Policy::sensitive`): among the home folder's dot-files (`~/.zshrc`, `~/.config/…`, `~/.ssh`, `~/.claude`, `~/.codex`, `~/.craftcrew`), in `~/Library/LaunchAgents` and `LaunchDaemons` (on Windows the Startup folder), in CraftCrew's own folder (`CRAFTCREW_HOME`), in `/Applications`, `/System`, `/Library`, `/usr`, `/bin`, `/sbin`, `/etc`, `/opt`, `/boot`, `/lib`, `/dev`, `/proc`, `/sys`, `/var/root`, `/var/db` (on Windows `%SystemRoot%`, `%ProgramFiles%`, `%ProgramData%`). Temporary folders are not among them. A link that leads there counts. 13 of the apps do not confine writes themselves (point 4), and several export text (WordCraft, DesignCraft `exportText`, SVG, JSON), so this is the only check between an agent and a start-up file;
  - before an allowed call is sent, the hub makes the folder of each file it writes inside `~/CraftCrew`, and each folder it writes into (`Policy::folders_needed`); outside `~/CraftCrew` it makes nothing, and the app answers as it does for a missing folder;
  - without a path, with a relative path or with a reference like `$1.path` it can't be checked, so the command stays risky as classified (e.g. `file.save` in place).
- **One form for a command** (`craftcrew_core::policy::normalize`): the apps take a command as `engine.execute {command}`, with `id` (or `command_id`) for `command`, as the method `command`, and TextureCraft and MaterialCraft as `command.run {id}`. Before anything is decided or sent the hub turns each into `engine.execute {command, params}` (`ui.menu.invoke {command, …}` stays a menu choice; on the wire it also carries `id`, which PhotoCraft, TextureCraft and MaterialCraft document). A command call that names no command, or two different ones, is refused in every mode but Dangerous, where the call goes as the agent wrote it. A method no rule knows that is a command of the app's list (GridCraft takes any command id as a method) is classified as that command.
- **Batch** (`command.batch {commands:[{command, params}]}`, `steps:[{id, params}]`, `calls:[…]`; a step may also be a request `{method, params}` or a bare id): each step is decided separately, a batch inside a batch too (eight deep), and the strictest decision wins. A batch (`command.batch`, `engine.batch`, the official `batch` tools) with a step that names no command is refused. VectorCraft batch steps go straight to the engine and close without asking.
- **A render by where its queue writes:** EffectCraft's `renderQueue.render` names no file, so by the call alone it is risky ("render outputs are not checked"). In Standard and Auto the hub reads `renderQueue.list` first: when the queue has items, every one names its output, and each output is inside the task's own folders (its folder, results, assets, the exchange folder; links resolved), the render is decided as a change, like an export there. One output elsewhere, an empty queue or an item without an output: asked about (Standard) or refused (Auto) as before.
- **An app that asks by itself:** AniCraft refuses what would lose work or replace a file until the params carry `confirm: true`. So the flag is the risk: on a command of `file.`, `plugin.`, `publish.`, `prefs.` or `macro.` it is risky wherever the path is (asked about in Standard, refused in Auto), and `file.new`/`file.open`/`file.recover` without it are changes (the app refuses to drop unsaved work). `confirm: true` on an edit of the session's own document is a change (`edit.undo`). A command with an `ffmpeg` param is risky as code (§ AniCraft › Risky actions).
- **Added from the newer command lists** (they run code, fetch from the network or delete; `craftcrew_craft::capabilities`): VectorCraft `script.run`, `ui.runScript`, `ui.runInstalledScript`; EffectCraft `library.install`, `library.update`, `library.preview`, `library.refresh`, `effect.plugins.install`, `effect.helpers.load`, `effect.helpers.scan`, `file.runStartupScripts`, `file.runShutdownScripts`; LightCraft `lens.downloadDatabase`; FigCraft `font.download`; DesignCraft `layout.alternate.delete`, and `links.unembed` as a write (its `dir` is checked). LightCraft `app.export {dir, conflict: "overwrite"}` and FigCraft `file.save {path, overwrite}` are decided by the path rules below. No official server is started with VectorCraft's `--allow-plugin-grants` (a test holds that).
- **Real input** (`ui.key`, `ui.click`, and the official servers' `key`, `ui_key`, `press_key`, `click`, `ui_click`; `craftcrew_craft::capabilities::{key_risk, click_risk, unsaved_dialog}`):
  - a key press that is a quit or close shortcut is risky as the command it stands for: Cmd+Q, Ctrl+Q, Alt+F4 (quitting); Cmd+W, Ctrl+W, Ctrl+F4, with Shift or Alt too (closing). The keys are read in every form the apps take: `{key, modifiers: […]}`, `{key, cmd, ctrl, alt, shift}`, `{key, mods: {…}}` and one chord (`"Cmd+Q"`);
  - a click that names what it clicks (`id`, `widget`, `button`, `choice`, `field`) is risky when that is the button that drops unsaved work (`dontSave`, `discard`, `quitAnyway`, "without saving") in any app, besides the per-app rules above;
  - a click by coordinates (`ui.click {x, y}`) and any other key press can't be told from the call, so in Standard and Auto the hub reads `ui.inspect` first: while a prompt about unsaved work is open (a `dialog`, `dialogs`, `modal`, `sheet`, `prompt` or `pending` entry named `saveChanges`, `unsavedChanges`, `discard`, `quitPrompt`, …), the input is asked about (Standard) or refused (Auto) as closing without saving is. Escape goes through. With nothing open it is an edit. That is one more `ui.inspect` before each such input.

## How CraftCrew forwards the official MCP

This is done by the CraftCrew MCP hub (`crates/daemon/src/official.rs`, `crates/core/src/hub.rs`).

- `<app>-cli` is used only if it is from the same release as the installed app. Otherwise the hub tells the agent and the log "not from the app's release" and suggests `craftcrew install-cli <app>`.
  - An app updated outside CraftCrew (its own updater, a new DMG) leaves its CLI behind, and the official tools then go missing without a word on screen. So the status says it: `AppStatus.cli_matches` (`apps.list`, `craftcrew apps --json`) is `false` when the CLI CraftCrew would use has another version than the app, `true` when they are the same, and missing when there is no app, no CLI, or a configured CLI whose version is not known. The Apps card shows "CLI <cli>, app <version>" with **Install matching CLI**, the Updates row marks the CLI and offers **Install matching**; both ask for the plan of `install-cli` (the release of the installed version) and install once it is confirmed.
  - The log says "not from the app's release" once per app and pair of versions, not on every call that lists the tools.
- Launch: `<app>-cli mcp --connect 127.0.0.1:<port>` (VectorCraft, LightCraft, DesignCraft) or `--bridge 127.0.0.1:<port>` (EffectCraft, FilmCraft with `FILMCRAFT_CONTROL_TOKEN` in its environment, and PhotoCraft also with `--control-token-file`), to the app running with CraftCrew's channel.
- One process per app, shared by all its tasks; after a crash it is relaunched before the next call. A call during which the process crashed is not repeated.
- **A short list, every tool reachable.** A server may offer hundreds of tools (LightCraft 0.21: 409, 236 KB of definitions; PdfCraft 0.21: 208, 260 KB; all apps together about 770 KB), more than an agent's context holds. The agent's tool list carries at most `hub.official_tools` (12) of one app, in at most `hub.official_tools_kb` (16) kilobytes (`craftcrew_core::hub::official_short_list`): the app's own high-level tools first, the kinds in turn (one that inspects, one that opens, one that saves, one that reads, one that changes), a tool named for the document before one named for a part; then the tools that give real input in the window; then the ones CraftCrew's own tools repeat (`command_run`, `command_list`, …). A description longer than 1500 characters is cut there. The tools that are one command under another name (LightCraft's `cmd_<id with . as _>`, 392 of its 409) are never listed: `app_execute` runs them. Every tool stays reachable: `app_tools {app, filter?}` gives all names by kind, and with a filter the descriptions and arguments of up to 20 tools; `app_tool {app, tool, arguments}` calls any of them, through the same permission check as a listed one.
- Tools are offered as `<app>__<tool>` and stored per version in `capabilities.tools_json`, with a classification. They are known without starting anything: read from the headless `<app>-cli mcp` right after the version is installed (§ How CraftCrew knows what each version can do), else from the server once the app runs with its channel. A stored list of tools is kept when the app's own command list replaces the headless one:
  - a risky word in the name (quit, close, delete, save, export, plugin, script, install, print…) makes it risky; for save/export the policy also checks the path;
  - `readOnlyHint` or a tool from the read list (`command_list`, `doc_inspect`, `render_preview`, `ui_inspect`, `ui_screenshot`, …) makes it read;
  - everything else is an edit. The CLIs mark almost everything as `destructive` (including `ui_click`), so `destructiveHint` alone does not mean risky;
  - `command_run`/`run_command`/`invoke_menu`/`ui_menu_invoke`/`execute`/`execute_command` are decided as the command they run (refused without its id), `command_batch`/`batch` step by step, `ui_control`/`control_call` as a channel method;
  - a tool named `cmd_<id with . as _>` whose command is in the app's list is decided as that command with the tool's arguments as its parameters (so `cmd_library_import {mode: "move"}` asks as `library.import` does), not by the words of its name.
- **An app used only headless** (`CraftApp::works_headless()`): its official tools come from the task's own headless session (`<app>-cli mcp` with automation roots on the task folder, one process per task, ended with the task), never from a server shared through its window, and `app_execute` / `app_inspect` go to the session's tools too (`crates/daemon/src/hub.rs::headless_call`). See `docs/ARCHITECTURE.md` › Apps used only headless.
- **Verified 2026-10-12:** the real `vectorcraft-cli` 0.9.0 provides 32 tools (same as the table above), all are in the hub's `tools/list`, and `doc_inspect` reaches the app.

## How CraftCrew checks official releases

This is what `craftcrew updates [--refresh] [--json]` does (`crates/craft/src/releases.rs`, `crates/daemon/src/updates.rs`).

- **Query:** `curl -fsSL --max-time 20 -H "User-Agent: craftcrew" <updates.release_url>`, with the system `curl` (no TLS crates).
  - The default `release_url` is `https://api.github.com/repos/{owner}/{app}/releases/latest`; `{owner}` is the app's GitHub account (`CatalogEntry::owner`: `storytold` for the official apps, the community app's own one otherwise) and `{app}` the app name. A `release_url` written before `{owner}` existed (`…/repos/storytold/{app}/…`) is read with the app's own account for a community app (`crates/craft/src/releases.rs::release_url`); `release_tag_url` works the same way.
  - Tests use local `file://` fixtures instead (`crates/testkit/fixtures/releases/`, real responses from 2026-10-11, trimmed).
  - Every app is checked at the same time (`CraftApp::ALL`; six when this was first written).
- **From the response:**
  - it reads `tag_name` (the version is the tag without `v`), `name`, `published_at`, `html_url` and `assets[].name`/`browser_download_url`/`size`;
  - files are recognized by exact name, ignoring case, for the platform CraftCrew runs on (§ Packages and releases): on macOS `<app>-<v>-macos-universal.dmg` and `<app>-cli-<v>-macos-universal.zip`, on Linux and Windows the portable package; always `SHA256SUMS.txt`;
  - a CLI zip of another version doesn't count, because the app and the CLI always come from the same release.
- **Comparison:** semver (`0.9.0 < 0.10.0`; a pre-release comes before the release; `+build` is ignored). The states are:
  - "latest";
  - "update available";
  - "available, not installed";
  - "installed is newer than official";
  - "unknown", when the release is not known or the versions can't be compared.
- **Cache** (the `releases` table):
  - GitHub without login allows 60 requests per hour, so a release is read again only after `updates.check_every_hours` hours (default 6) or when `release_url` changes;
  - `--refresh` reads right away;
  - when the check fails (no network, 403 because of the rate limit, no release), the last known release is shown along with the error, and a new check happens only after 15 minutes, unless `--refresh` is given.
- **Verified 2026-10-12** with the real GitHub (`docs/SMOKE.md`):

  | app | tag | published (UTC) |
  |---|---|---|
  | VectorCraft | `v0.9.0` | 2026-10-11 00:56 |
  | PhotoCraft | `v0.7.0` | 2026-10-11 02:12 |
  | LightCraft | `v0.6.0` | 2026-10-11 00:54 |
  | DesignCraft | `v0.6.0` | 2026-10-11 00:51 |
  | EffectCraft | `v0.8.0` | 2026-10-11 02:10 |
  | FilmCraft | `v0.6.0` | 2026-10-11 00:28 |

  - Every release has 24 files, among them the DMG, the CLI zip and `SHA256SUMS.txt` for macOS, plus packages for Linux, Windows, FreeBSD and the web.
  - The release name is `<App> v<v>`, which for DesignCraft confirms what could not be seen from the repo (§ Packages and releases).
- **Checked again 2026-10-24** for the installed versions (`https://api.github.com/repos/storytold/<app>/releases`):

  | app | tag | published (UTC) | files |
  |---|---|---|---|
  | VectorCraft | `v0.16.0` | 2026-10-23 01:01 | 28 |
  | PhotoCraft | `v0.15.1` | 2026-10-23 22:44 | 28 |
  | LightCraft | `v0.13.0` | 2026-10-23 00:35 | 28 |
  | DesignCraft | `v0.12.0` | 2026-10-22 20:50 | 28 |
  | EffectCraft | `v0.16.0` | 2026-10-23 00:35 | 28 |
  | FilmCraft | `v0.12.0` | 2026-10-23 00:35 | 28 |
  | FigCraft | `v0.10.0` | 2026-10-22 20:44 | 30 (also `figcraft-server-<v>-linux-{x86_64,aarch64}.tar.gz`) |
  | SoundCraft | `v0.12.1` | 2026-10-22 20:30 | 28 |

  - Every package CraftCrew uses is there in all eight: the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz, and the Windows `x64`/`x86`/`arm64` MSI and portable zip.
  - **No FreeBSD aarch64** in any of them: since the releases of 2026-10-21 the notes say "FreeBSD aarch64 is dropped from this release … flagged for a future fix in storytold/craft-common-actions#39. FreeBSD x86_64 and every other platform are included" (e.g. [vectorcraft v0.14.0](https://github.com/storytold/vectorcraft/releases/tag/v0.14.0), [photocraft v0.13.0](https://github.com/storytold/photocraft/releases/tag/v0.13.0), [soundcraft v0.11.0](https://github.com/storytold/soundcraft/releases/tag/v0.11.0)); the last releases with it were PhotoCraft v0.11.1, DesignCraft v0.10.0, FigCraft v0.8.0 and SoundCraft v0.10.0 (2026-10-20). CraftCrew does not use FreeBSD packages, so nothing changes for it.

## How CraftCrew installs, updates and rolls back

This is what `craftcrew install <app>`, `craftcrew update <app>|--all`, `craftcrew install-cli <app>` and `craftcrew rollback <app>` do, always with `--yes` or a confirmation in the terminal (`crates/craft/src/install.rs`, `crates/daemon/src/install.rs`).

1. **Download and verification, before any change:**
   - `install` and `update` take the latest release, queried right away;
   - `install-cli` takes the release of the installed version (`updates.release_tag_url`, default `…/releases/tags/v{version}`), so the app and the CLI are always from the same release;
   - files go to `~/.craftcrew/cache/downloads/<app>-<v>/` (`curl -fL`) and are checked against `SHA256SUMS.txt` of the same release (SHA-256 computed by CraftCrew itself, crate `sha2`, on every platform; no `shasum`);
   - a file that doesn't match is deleted, and everything stops without changes; a file missing from `SHA256SUMS.txt` is not installed;
   - then the files, their SHA256 and numbered steps are shown;
   - after confirmation CraftCrew builds the plan again from the same files (checks them again) and proceeds only if the versions are the same as in the plan shown.
2. **A running app** is quit cleanly (§ Clean quit), so the user can save changes.
   - If it doesn't quit within 30 s, everything stops without changes; SIGTERM is not sent.
   - After the replacement it is relaunched with the channel, and the daemon reads the new version's commands.
3. **`.app` from the DMG:**
   - `hdiutil attach -nobrowse -readonly -noautoopen -mountpoint <our folder>`;
   - `ditto <App>.app` into the hidden folder `.craftcrew-<app>-<v>` next to the destination;
   - `hdiutil detach`, also when something fails (with `-force` if needed);
   - a check that the copy is exactly that app and version (`Info.plist`).
   - **Replacement:**
     - the old `.app` goes to `~/.craftcrew/old-versions/<App>-<v>.app`, and the new one takes its place;
     - if the new one can't be put in place, the old one is restored;
     - the newest `updates.keep_old_versions` (default 2) are kept, older ones are deleted.
   - The destination is the location of the installed app, and for a new install `install_dir` (default `/Applications`; it should also be in `app_dirs`).
4. **Gatekeeper:**
   - `spctl -a -vv` on the new `.app` is only informational;
   - when it rejects it, the user gets a warning, and CraftCrew does not change Gatekeeper settings;
   - downloading through `curl` doesn't add `com.apple.quarantine`, so macOS doesn't ask on first open as it does for a file from a browser. That is why CraftCrew asks `spctl` itself.
5. **CLI:**
   - `ditto -x -k` into a temporary folder;
   - the contents of the folder `<app>-cli-<v>-macos-universal/` (the executable and licenses) become `~/.craftcrew/bin/<app>/<v>/`;
   - `~/.craftcrew/bin/<app>/current` points to the version in use (`craftcrew apps status` shows it), and older CLI versions stay.
6. **Rollback:**
   - `craftcrew rollback` restores the newest saved version from `old-versions`, and the current one goes there;
   - `current` for the CLI goes back to that version if it is saved.
7. **Privileges:** nothing goes through `sudo`. When CraftCrew has no write permission for the folder, the message suggests an `install_dir` it can write to (e.g. `~/Applications`) or a manual install from the DMG.
8. **Record:**
   - every change is a row in `updates` (`started` → `ok`/`failed`) and an entry in `audit` (`install`, `update`, `install_cli`, `rollback`);
   - the row in `apps` is refreshed;
   - after a successful change, downloads of other versions of that app are deleted (every release is several hundred MB).
- **Verified 2026-10-12** with real releases (`docs/SMOKE.md`):
  - `vectorcraft-cli` 0.9.0 was installed and `--version` works;
  - LightCraft 0.6.0 was installed from the real DMG into a temporary `install_dir`: `LightCraft.app` is at the root of the DMG, and `spctl` says "accepted, source=Notarized Developer ID";
  - the CLI zip contains the executable, `README.md` and licenses.

### Windows: the official installer

§ Windows installs: the same order (download and check, plan, confirmation, regular quit, change, start again), with `msiexec` instead of unpacking.

### Linux and Windows: portable packages

The same commands, the same order (download and check, plan, confirmation, regular quit, change, start again), but no installer and no `.app` (`crates/craft/src/install.rs`: `prepare_portable`, `change_portable`; layout in § Portable installs):

1. **Download and check:** `SHA256SUMS.txt` and the platform's portable package (`Release.portable`, § Packages and releases) go to `~/.craftcrew/cache/downloads/<app>-<v>/`. A package missing from `SHA256SUMS.txt`, or one whose SHA-256 does not match (it is deleted), stops everything without changes. A release without a package for the platform says "release <App> <v> has no package for linux-riscv64".
2. **The steps**, for example:
   - "I will unpack vectorcraft-0.10.0-linux-x86_64.tar.gz into ~/.craftcrew/apps/vectorcraft/0.10.0."
   - "VectorCraft 0.10.0 becomes the current version (~/.craftcrew/apps/vectorcraft/current); 0.9.0 stays in ~/.craftcrew/apps/vectorcraft/0.9.0 for a rollback."
   - "I will delete older kept versions (`keep_old_versions` = 2): VectorCraft 0.7.0."
3. **Unpacking:**
   - `tar -tf` lists the package first; an absolute name, a drive letter or a `..` anywhere refuses it ("… has an entry outside its folder (../x); nothing was installed");
   - when every entry is in one folder (`<app>-<v>-linux-<arch>/`, `<app>-<v>-windows-<arch>-portable/`), `--strip-components 1` drops it;
   - `tar -xf <package> -C ~/.craftcrew/apps/<app>/.staging-<v>`: `/usr/bin/tar` (GNU tar on Linux, which detects gzip by itself), on Windows `%SystemRoot%\System32\tar.exe` (bsdtar, Windows 10 and newer), which reads zips;
   - the app must be there (`bin/<app>`, `<app>.exe`), else the staging folder is removed and nothing changes.
4. **Putting it in place:** `craftcrew-install.json` is written (`app`, `version`, `source: "release"`, `asset`, `sha256`, `installed_at` in unix ms), the staging folder is renamed to `<v>/`, then `current` gets the version (a new file renamed over the old one).
5. **Kept versions:** the newest `updates.keep_old_versions` folders besides the current one stay; older ones are deleted. The current version is never deleted.
6. **Rollback** only writes `current`: the newest other version folder, checked first (its manifest must name that version). The app is quit before and started again after, if it ran.
7. **The CLI** comes in the package (`bin/<app>-cli`): `craftcrew install-cli` says "on this platform <app>-cli comes in <App>'s package; it is installed and updated with the app" and changes nothing. `~/.craftcrew/bin/` and `~/.craftcrew/old-versions/` are not used.
8. **Records:** the same rows in `updates` and `audit` as on macOS.
9. **Tests:** `crates/craft/tests/install_portable.rs` and `apps/craftcrew/tests/install.rs::a_portable_package_as_on_linux` install fake portable releases (`craftcrew_testkit::make_fake_portable_release`: a real tar.gz) with `CRAFTCREW_PLATFORM=linux-x86_64`, on the Mac as well.

## Building from source

For developers: instead of an official package, CraftCrew builds an app from its git repository at a release's tag and puts it where a portable install goes (`crates/craft/src/source.rs`). On with `apps.<app>.source = "git"` (then `craftcrew install` and `update` build), or once with `craftcrew build <app> [--ref <tag>] [--yes]`.

- **Settings** (`[apps.<app>]`): `source = "release" | "git"` (anything else is refused), `repo` (default `https://github.com/<owner>/<app>`), `git_ref` (the tag; empty: `v<version>` of the latest release). `craftcrew build --ref` wins over `git_ref`.
- **The clone** is CraftCrew's own, `~/.craftcrew/src/<app>` (`git clone --filter=blob:none <repo>`, later `git fetch --tags --force origin`). A developer's checkout (`~/Desktop/experiments/*craft`) is never touched.
- **The tag, not `HEAD`:** `git checkout --detach <tag>`, because the control protocol is documented per version (this file). A tag that is not there: "<repo> has no v9.9.9; the newest tags: v1.1.0, v1.0.0".
- **The build:** `cargo build --release --locked -p <app> -p <app>-cli` in the clone, with `CARGO_TARGET_DIR=~/.craftcrew/src/<app>/target`. Every repository has `apps/<app>` and `apps/<app>-cli` as its default members (e.g. `vectorcraft/Cargo.toml:4`, `photocraft/Cargo.toml:4`). The output of git and cargo goes to `~/.craftcrew/logs/build/<app>-<version>.log`; the steps (clone or fetch, checkout, build, copy) go to the Updates screen and the CLI.
- **The result:** `<CARGO_TARGET_DIR>/release/<app>` and `<app>-cli` (`.exe` on Windows) are copied into `~/.craftcrew/apps/<app>/<version>-src/` in the portable layout (`bin/` on macOS and Linux) with `craftcrew-install.json`: `{"app", "version", "source": "git", "repo", "git_ref", "commit", "installed_at"}` (`commit` from `git rev-parse HEAD`). On macOS too it is a bare program, not a `.app`: with `source = "git"` CraftCrew looks for the app there, not in `/Applications`.
- **Only a finished build counts:** the programs are put together in `.staging-<version>-src` and renamed; `current` changes last. A failed clone, checkout or build changes nothing; the message ends with the last 20 lines of the log and its path (on Linux also a hint about the system's development libraries).
- **Missing tools:** no `cargo` → "cargo was not found: install Rust from https://rustup.rs, then try again"; no `git` likewise. `CRAFTCREW_GIT` and `CRAFTCREW_CARGO` replace them (tests: a local `git init` repository and a `cargo` stand-in, `craftcrew_testkit::{make_fake_git_repo, fake_cargo}`).
- A running app is quit the regular way before the switch and started again after, as in an install. The previous version's folder stays (`keep_old_versions`).
- **Updating:** with `source = "git"`, `craftcrew update <app>` (and `--all`) still reads the latest release; when it is newer than the installed version, the plan builds its tag `v<new>` instead of downloading (the app is quit the regular way before the build and started again after). Recorded as `build` in `updates` and `audit` (with `build: {repo, git_ref, log}` in the details).
- **Rolling back** goes from folder to folder, whatever their source: `current` back to the previous `<version>` or `<version>-src` (`updates.list` → `previous` names that folder; on a Mac too for an app built from source).
- **Where it shows:** `AppStatus` and `updates.list` carry `source` (`release` | `git`) and the short `commit`; `updates.list` also the `build_log` of the build an update would make. The Updates screen marks such an app "from source", its button says "Build v<new>", the build's steps show while it runs, and "Open build log" opens the log. Settings › Per app › Source switches between "Official package" and "Build from source" (`apps.<app>.source`).

## Fonts

How each app lists fonts, takes new ones, reports the missing ones, replaces them, sets them on text, and draws text whose font is missing. Read at the installed versions (the tags in the table at the top; paths are `<app>/<path>@v<version>:<line>`), checked with the installed `<app>-cli` (`run`/`exec`/`describe`, headless, with `HOME` and the profile variable in a scratch folder) where it says "checked", 2026-10-24. No app was launched. What still has to be seen in a running app is in `docs/SMOKE.md` › Fonts.

| app | list | adding | missing (how it is reported) | replace | text whose font is missing |
|---|---|---|---|---|---|
| VectorCraft 0.16 | `text.fontList {}` → families; `{family}` → styles + variable axes (an unknown family is an **error**) | `text.findFontFiles {folder}` → `text.addFontFiles {files}` (into `<profile>/Fonts`); `text.rescanFonts` | `text.missingFonts`, `text.fonts` (`status: missing\|substitute`), warnings of PDF/PNG/EPS exports; **not** `document.open` | `text.replaceFont` (errors on an unavailable target) | drawn in **Source Sans 3**; a missing style in the closest style; the name is kept |
| PhotoCraft 0.15.1 | `type.fonts {}` → families; `{family}` → faces with `postscriptName`, `weight`, `italic`, axes | **no command**: install into the OS, then a new process | `warnings` of every `type.*` call and of `doc.open`/`doc.save`; `type.resolveMissingFonts {}` | `type.resolveMissingFonts {map}`, `type.replaceAllMissingFonts` (→ Inter) | drawn in **Inter** (then coverage fonts); the name is kept |
| LightCraft 0.13 | **no font list on the channel**: there is no font choice | **not possible** (fonts compiled in) | nothing to miss; characters no face has are **silent boxes** | not applicable | always **Inter SemiBold** (CJK from bundled Japanese fonts) |
| DesignCraft 0.12 | `font.list` → only the **document's** fonts (no list of installed fonts) | no command: install + `font.reload`, or a `Document Fonts/` folder next to the file before `file.open` | `font.list` (`missing`, `styleMissing`), `preflight.run` (`missingFont` = error); **not** `file.open` warnings | `font.replace` (errors on an unavailable target) | drawn in a metric twin (Calibri→Carlito …) or **Source Sans 3**; glyph fallback off by default (boxes) |
| EffectCraft 0.16 | `text.fonts {query?, variable?, rescan?}` / MCP `list_fonts` → `{family, styles, origin, variable}` | no command: `EFFECTCRAFT_FONT_DIRS=<dir>` at start, or install + `text.fonts {rescan: true}` | `file.findMissing {what: "fonts"}`; `text.fontFeatures {font}` → `missing` | **no command**: `layer.setText {font}` per layer | drawn in a metric alias if installed, else **Inter** |
| FilmCraft 0.12 | `fonts.list {system?}` → `{family, styles}` | no command; a `.fcgt` template with embedded fonts (per process) | `graphics.fonts.used` → `missing: true` | `file.replaceFonts {from, to}` (does **not** check `to`) | drawn in **Inter**; PostScript names don't resolve |
| FigCraft 0.10 | `text.fonts` → families; `{family}` → styles; `{family, axes: true}` / `features: true` (an unknown family answers for Inter) | `text.loadFont {path\|data}` (this session only); `text.rescanFonts` | `text.missingFonts` (families only; also opens a window in the app); `figcraft-cli info` | **no command**: `select.sameFont` + `text.style`, or the text style | drawn in **Inter Regular**; a missing style in the nearest one, silently |
| SoundCraft 0.12.1 | **no font list on the channel**: no text, no fonts | not possible | not applicable | not applicable | the score SVG uses a generic `serif` |
| DeckCraft 0.16 | **no list of installed fonts**; `font.used` → the deck's families; `font.rescan` → counts only | `font.add {data}` (base64 TTF/OTF/TTC, this session only) | `file.open` → `missingFonts` | `font.replace {from, to}` | Office names are substituted (Calibri → Carlito, Arial → Liberation Sans, Aptos/Segoe → Inter, …) |
| GridCraft 0.17 | **no font list** on the channel (the window's font box scans installed fonts) | no command | no command | no command | `home.fontName` takes any name; **PDF export uses only the 14 standard PDF fonts** (not embedded) |
| WordCraft 0.16 | `font.list {all: true}` → every installed family (1956 on this Mac); `font.list {}` → the added ones | `font.add {path\|data}` (into the user font folder: permanent) | `font.missing` → `{shownAs, metricCompatible}` | no command; `format.font` / `styles.modify` | drawn with a substitute (`font.missing` says which) |
| PdfCraft 0.19 | no font list; new text only in the 3 standard families | not possible | `doc_inspect` / `fonts` reports what the PDF embeds | not possible | **new text only in Western European characters** (WinAnsi): `ć`, `š` and the like are refused |
| CADCraft 0.18 | **no font list**; text styles: `style.list` | system fonts are scanned at start; SHX read too | **not reported**: `style {font}` with a missing font succeeds with `trueType: false` | `style {name, font}` | drawn with FONTALT or the single-stroke `CADCraft Stroke` |
| SolidCraft 0.30 | **no font list** (only the window's picker) | `SOLIDCRAFT_FONT_DIRS`, or a `.ttf`/`.otf` path as the font | `sketch.text` with an unknown family **fails** (`unknown font …`) | — | — (text becomes sketch curves) |
| TextureCraft 0.4 | `text.fonts {}` → `{builtIn, installed: [{family, styles}]}` | no command (system font folders, scanned) | an unknown family is an error (`no font family …`) | — | — (text becomes an image resource) |
| MaterialCraft 0.2 | **no font list**: only a built-in single-stroke font in the `text` node | not possible | a `fontdata` reference is an error | — | — |

**Common to all:** setting an unknown family never fails. The name is stored as given and the text draws in the fallback; only the "missing" report shows it (VectorCraft `vectorcraft/crates/engine/src/cmd/typecmd.rs@v0.16.0:774-781`; PhotoCraft `photocraft/crates/engine/src/type_cmds.rs@v0.15.1:801`, `:893`; DesignCraft `designcraft/crates/engine/src/cmd/text.rs@v0.12.0:1519-1527`; EffectCraft `effectcraft/crates/keyframe/src/text_doc.rs@v0.16.0:1028-1031`; FilmCraft `filmcraft/crates/engine/src/graphics.rs@v0.12.0:981-984`; FigCraft `figcraft/crates/engine/src/cmd/props.rs@v0.10.0:970-983`). No document format carries font files except DesignCraft's `Document Fonts/` folder and FilmCraft's `.fcgt` templates. No MCP server has a font tool except EffectCraft's `list_fonts`; elsewhere fonts go through `run_command`/`command_run`/`execute`.

### VectorCraft 0.16.0
- **List:** `text.fontList {}` → `{families}` (bundled, added and system; hidden dot-families left out); `{family, style?}` → `{family, styles, axes: [{tag, name, min, default, max, value, hidden}]}`; an unknown family is an error `font family … is not available`. No PostScript names or weight numbers (`vectorcraft/crates/engine/src/cmd/fonts.rs@v0.16.0:472-500`; checked: 314 families). `text.fonts {selectionOnly?}` lists the document's fonts with `status: exact|substitute|missing`, `resolved` and `missingGlyphs` (`:359-398`).
- **Sources:** bundled Source Sans 3, Source Serif 4, Inter, JetBrains Mono (`vectorcraft/crates/text/src/fontdb.rs@v0.16.0:22-35`), Japanese, Arabic, Thai, Georgian and CJK craft-fonts in releases (`vectorcraft/crates/text/src/craft_fonts.rs@v0.16.0:1-6`, `:76-95`), the system folders (`fontdb.rs@v0.16.0:1455-1518`), the app's `<profile>/Fonts` (`$VECTORCRAFT_CONFIG_DIR/Fonts` when set; `vectorcraft/apps/vectorcraft/src/prefs_dir.rs@v0.16.0:17-24`) and the pref `fontsFolder` (`vectorcraft/crates/engine/src/cmd/prefscmds.rs@v0.16.0:197`). Fonts embedded in an imported PDF/AI/SVG are not loaded; only their names are matched (`vectorcraft/crates/pdf/src/import_text.rs@v0.16.0:5-7`; not tested with a real PDF).
- **Adding:** `text.findFontFiles {folder, fonts?, maxSeconds?}` searches (poll until `state: done`), then `text.addFontFiles {files}` copies only files that search found, into the app's Fonts folder without overwriting, and rescans (`vectorcraft/crates/engine/src/cmd/fontfiles.rs@v0.16.0:73-81`, `:328-392`; read from source, not run). Risky for CraftCrew (Profile; `crates/craft/src/capabilities.rs`). `text.rescanFonts` → `{families, faces}` (`fonts.rs@v0.16.0:503-530`).
- **Missing:** `text.missingFonts {}` → `{fonts: [{family, style, status, resolved}], count}`: `missing` draws in Source Sans 3, `substitute` in the closest style (`fontdb.rs@v0.16.0:19-21`, `:923-941`; checked). `document.open` says nothing (checked: `warnings: []`). PDF, PNG, EPS, EMF and WMF exports warn ("fonts that aren't available were written in the fallback font, Source Sans 3: …"); plain SVG does not and keeps the name (`fonts.rs@v0.16.0:312-347`; checked). A PDF export bakes the fallback in (checked).
- **Setting:** `font` (family) and `style` (a style name; no numeric weight) on `text.create`, `text.setStyle`, `text.setRangeStyle`; `fontAxes` and `features` too. Names resolve by any of the font's names, PostScript included (`fontdb.rs@v0.16.0:2046-2104`). The size is silently clamped to 0.1–1296 pt (`typecmd.rs@v0.16.0:733-736`, `:771`; checked). `text.replaceFont {from, to, selectionOnly?}` errors on an unavailable target (`fonts.rs@v0.16.0:400-450`).
- **Special:** `text.fitHeadline` sets the first paragraph's tracking so it fills one line of area type (`typecmd.rs@v0.16.0:1947-1985`); `features: ["dlig", "-liga"]` (`vectorcraft/crates/text/src/features.rs@v0.16.0:5-15`); `fontAxes: {"wght": 650}` clamped to the axis, unknown tags dropped (`vectorcraft/crates/engine/src/cmd/textedit.rs@v0.16.0:302-345`; checked). Headless sees the same fonts; there is no flag to turn system fonts off (`vectorcraft/apps/vectorcraft-cli/src/main.rs@v0.16.0:136-143`; checked).

### PhotoCraft 0.15.1
- **List:** `type.fonts {}` → `{families}`; `{family}` → `{faces: [{family, style, postscriptName, weight, italic, axes: [[tag, min, default, max]]}]}`; an unknown family gives `{faces: []}`, no error; no document needed (`photocraft/crates/engine/src/type_cmds.rs@v0.15.1:1096-1111`; `photocraft/crates/text/src/fonts.rs@v0.15.1:166-178`, `:447-476`; checked: 309 families). For a variable face `weight` is not a CSS weight (checked: Skia → 5.0).
- **Sources:** bundled Inter and JetBrains Mono (`fonts.rs@v0.15.1:40-45`), Japanese craft-fonts in releases (`photocraft/crates/text/src/craft_fonts.rs@v0.15.1:1-9`), the system folders and what Core Text reports (`fonts.rs@v0.15.1:253-287`, `:886-916`). No Fonts folder of its own. PSD text keeps PostScript names, matched to installed faces on open (`photocraft/crates/io/src/text_import.rs@v0.15.1:25-55`). `PHOTOCRAFT_NO_SYSTEM_FONTS` leaves only the bundled ones (`photocraft/crates/text/src/lib.rs@v0.15.1:143-153`).
- **Adding:** **no command**; install into the OS and start a new process, since the system scan runs once per process (`fonts.rs@v0.15.1:254-256`).
- **Missing:** the warning `font '<Family>' is not installed; text may render using a fallback face` in `type.create`/`type.setStyle`/`type.edit` results and in headless `doc.open`/`doc.save` (`type_cmds.rs@v0.15.1:801`, `:893`; `photocraft/crates/automation/src/headless.rs@v0.15.1:118`, `:272`; checked). The family stays in the document; the text draws in Inter, then coverage fonts (`fonts.rs@v0.15.1:20`, `:60`, `:362-365`). An unknown `fontStyle` is silent (checked). An unknown camel-case family comes back split after a PSD round trip (`NoSuchFamily123` → `No Such Family123`; checked).
- **Replacing:** `type.resolveMissingFonts {}` lists, `{map: {"Missing": "Installed"}}` replaces; `type.replaceAllMissingFonts` → Inter (`photocraft/crates/engine/src/type_extra_cmds.rs@v0.15.1:620-671`, `:755-759`; checked).
- **Setting:** `font` (alias `family`; a PostScript name works), `fontStyle`, `weight` 100–900, `italic`, `size` 0.1–1296 pt, `features`, `variations` on `type.create`, `type.edit` (`runs`), `type.setStyle`, character and paragraph styles (`type_cmds.rs@v0.15.1:250-284`, `:869`). New text is Inter (checked).
- **Special:** `type.openType.*`, anti-alias modes, `type.warpText`, type on a path; the Missing Glyph Protection preference (`fonts.rs@v0.15.1:194-197`). Headless uses the same fonts (checked).

### LightCraft 0.13.0
- **No font list on the channel and no font choice:** watermarks, slideshow identity plate, text overlays and titles, contact-sheet captions and print page info all draw in **Inter SemiBold**, with the bundled Japanese/CJK fonts as fallback; system fonts are never read (`lightcraft/crates/engine/src/text.rs@v0.13.0:1-26`; `lightcraft/crates/engine/src/fonts.rs@v0.13.0:43-52`).
- **No adding, no replacing, nothing missing:** fonts are compiled in (`text.rs@v0.13.0:13`).
- **`font`/`fontFamily` keys are errors** (`unknown watermark key`, `unknown key`) (checked with `app.export` and `slideshow.overlays`).
- **Characters no face has** (Thai, Arabic, Georgian, …) draw as boxes **without a warning** (`text.rs@v0.13.0:7-8`; checked). Text size is a fraction of the short edge, not points (the 0.13.0 command list).
- For another font: make a transparent PNG in another app and pass it as `watermark.image` / `identityPlate.image` (the 0.13.0 command list).

### DesignCraft 0.12.0
- **List:** `font.list {}` → the **open document's** fonts only: `[{family, style, characters, missing, styleMissing, source, matchStatus, resolvedFamily, resolvedStyle, replacementFamily, replacementStyle}]`. **No list of installed fonts on the channel** (`designcraft/crates/engine/src/cmd/fonts.rs@v0.12.0:17`, `:84-152`).
- **Sources:** bundled Source Serif 4 (the default), Source Sans 3, Inter, JetBrains Mono (`designcraft/crates/fonts/src/fontdb.rs@v0.12.0:26-40`), Japanese craft-fonts, the system folders, Office's fonts and Core Text-registered files (`:769-828`), and a `Document Fonts/` folder next to the opened file, for that document (`:74-79`; `designcraft/crates/engine/src/cmd/file.rs@v0.12.0:483-534`). IDML keeps names only.
- **Adding:** no command; install + `font.reload {}` → `{cataloged, changed}` (`fonts.rs@v0.12.0:29-52`), or `Document Fonts/` before `file.open` (`documentFonts` in its result).
- **Missing:** `file.open` warnings do **not** name missing fonts; `font.list` and `preflight.run` (`missingFont`, `missingFontStyle` as errors) do (`designcraft/crates/engine/src/cmd/preflight.rs@v0.12.0:212-241`). A missing family draws in a metric twin (Calibri→Carlito, Arial→Liberation Sans, …) or **Source Sans 3** (`fontdb.rs@v0.12.0:17-18`, `:1699-1718`). `glyphFallback` is off for new documents: characters the font lacks are boxes (`designcraft/crates/doc/src/lib.rs@v0.12.0:386-391`). PDF export embeds the substitute without a warning (`designcraft/crates/pdf/src/text.rs@v0.12.0:180-192`).
- **Replacing:** `font.replace {family, style?, toFamily, toStyle?, redefineStyles?: true}` → `{changed}`; errors on an unavailable target (`fonts.rs@v0.12.0:167-250`).
- **Setting:** `type.char {attrs: {fontFamily, fontStyle, size, …, otfFeatures}}` and paragraph/character styles; no `fontWeight` (the weight is the style name); variable axes in the style name, `"Regular {wght:650}"` (`designcraft/crates/doc/src/attrs.rs@v0.12.0:1005-1171`; `fontdb.rs@v0.12.0:1981-2008`). An unknown attribute is an error, an unknown family is not.
- **Special:** `type.openType`, `type.feature`, `type.createOutlines`; no flag to turn system fonts off. Headless sees the installed fonts (`fontdb.rs@v0.12.0:1116-1122`). Runtime behaviour was read from source; only `describe` was run.

### EffectCraft 0.16.0
- **List:** `text.fonts {query?, variable?, rescan?}` and MCP `list_fonts` (headless too) → `{count, families: [{family, styles, origin: bundled|system|user, variable, nativeName?}], added}`; no weights, axes or PostScript names (`effectcraft/crates/engine/src/commands/text_edit.rs@v0.16.0:505-528`; `effectcraft/crates/automation/src/tools.rs@v0.16.0:212-213`; checked).
- **Sources:** bundled Inter, JetBrains Mono, Noto Serif (`effectcraft/crates/text/src/fonts.rs@v0.16.0:20-30`), the system folders, and the folders in `EFFECTCRAFT_FONT_DIRS` (listed as `origin: system`) (`fonts.rs@v0.16.0:79-108`; checked). Projects and `.ectemplate` carry no font files.
- **Adding:** no command; `EFFECTCRAFT_FONT_DIRS` at start (documented, `effectcraft/docs/agents.md@v0.16.0:549-550`), or install + `text.fonts {rescan: true}` (`fonts.rs@v0.16.0:365-372`).
- **Missing:** family, then PostScript or full name, then a metric alias if installed (Calibri→Carlito, Arial→Liberation Sans, …), then **Inter**, flagged missing (`fonts.rs@v0.16.0:505-546`). Reported by `file.findMissing {what: "fonts"}` → `{fonts: [{comp, layer, font}]}` (`effectcraft/crates/engine/src/commands/file_more.rs@v0.16.0:358-371`; checked) and `text.fontFeatures {font}` → `missing`. No warning on open (not verified in the UI).
- **Replacing:** **no command**; `layer.setText {layer, font, style}` per layer, or `essential.set` on a Font control.
- **Setting:** `layer.newText` / `layer.setText {font, style, size, …, variations, ss01…}`; `font` takes a family, PostScript or full name (`effectcraft/docs/agents.md@v0.16.0:522-547`).
- **Special:** `text.fontFeatures` (which OpenType options a font really has), `text.animatorFontAxes {layer, axis}` (animated variable axes) (`text_anim.rs@v0.16.0:379-400`), `file.exportLottie {textAsShapes}`.

### FilmCraft 0.12.0
- **List:** `fonts.list {system?: true}` → `[{family, styles}]`; variable fonts show their default style only; no PostScript names (`filmcraft/crates/engine/src/graphics.rs@v0.12.0:1149-1154`; checked). `graphics.fonts.used {}` → `[{family, style, uses, missing}]` (`filmcraft/crates/engine/src/graphic_templates.rs@v0.12.0:1035-1061`).
- **Sources:** bundled Inter, JetBrains Mono, Noto Serif, Japanese craft-fonts (`filmcraft/crates/text/src/fonts.rs@v0.12.0:17-45`), the system folders, scanned once per process; no font-folder variable (`:86-125`, `:337-348`). `.fcgt` templates may embed fonts, registered in memory when used (`graphic_templates.rs@v0.12.0:119-132`). `.mogrt` is refused.
- **Adding:** no command and no rescan; install, then restart; or a `.fcgt` with embedded fonts (`graphics.template.install`, per process).
- **Missing:** family match, else **Inter** at the nearest style; PostScript names (`Helvetica-Bold`) don't resolve (`fonts.rs@v0.12.0:421-455`; checked). Reported only by `graphics.fonts.used` (`missing: true`). The `graphics.missingFontReplacement` preference is not wired (`filmcraft/crates/engine/src/settings.rs@v0.12.0:251`, `:894`).
- **Replacing:** `file.replaceFonts {from, to}` (layers, character runs, caption tracks; one undo step); `to` is **not checked** (`graphic_templates.rs@v0.12.0:1063-1121`; checked).
- **Setting:** `graphics.newText {font, fontStyle, size, …}`, `graphics.set {props: {font, font_style, …}}`, `graphics.setCharStyle`; captions `captions.setStyle {track, font, size, outline, …}` (`filmcraft/crates/engine/src/captions.rs@v0.12.0:295-360`). In 0.12.0 captions always draw the family's **SemiBold**; since then `captions.setStyle` also takes `fontStyle` (`"fontStyle":str="SemiBold" (Regular, Medium, Bold…)`, the command list of 0.20.1), so SemiBold is only the default: a track made by `transcript.createCaptions` in 0.20.1 reads back `font: "Inter"`, `fontStyle: "SemiBold"` (checked headless, 2026-12-08). The style matters only with `file.exportMedia {burnCaptions: true}`; SRT/VTT carry no font, TTML writes a generic family (`filmcraft/crates/captions/src/burn.rs@v0.12.0:52-56`; `filmcraft/crates/captions/src/ttml.rs@v0.12.0:178`).
- **Special:** no variable axes, no OpenType toggles beyond kerning and ligatures (`filmcraft/crates/text/README.md@v0.12.0:27-31`).

### FigCraft 0.10.0
- **List:** `text.fonts {family?, style?, features?, axes?}` → families; with `family` its styles; `axes: true` → `{axes, instances}`; `features: true` → tags. For an unknown family `axes`/`features` answer for Inter Regular, so check the returned `family` (`figcraft/crates/engine/src/cmd/text.rs@v0.10.0:457-482`; `figcraft/crates/text/src/fontdb.rs@v0.10.0:894-897`).
- **Sources:** about 20 embedded families (Inter, Roboto, Montserrat, Lato, Open Sans, Poppins, Nunito Sans, Merriweather, Playfair Display, Source Sans 3, Source Serif 4, Carlito, Caladea, Liberation, Japanese, Noto Sans Arabic) (`figcraft/ATTRIBUTION.md@v0.10.0:19-31`), and the system folders; **an embedded family wins over an installed one of the same name** (`fontdb.rs@v0.10.0:726-791`, `:928-932`). Files carry names only.
- **Adding:** `text.loadFont {path | data}` → `{families, refitted}` for **this session only** (`text.rs@v0.10.0:494-517`); `text.rescanFonts` for fonts installed meanwhile (`:483-493`).
- **Missing:** `text.missingFonts {}` → `{families: [{family, layers}]}`: families only, a missing style is never reported; it also opens the Missing fonts window in the app, and asked before the app's background font scan ends it reports installed families as missing (`figcraft/crates/engine/src/fonts.rs@v0.10.0:24-64`, `:132-136`). `figcraft-cli info <file>` prints `missing font "X"` (`figcraft/apps/figcraft-cli/src/files.rs@v0.10.0:169-205`). A missing family draws in **Inter Regular**, silently (`fontdb.rs@v0.10.0:643-651`).
- **Replacing:** **no command** (`figcraft/docs/file-format-parity.md@v0.10.0:162`); `select.sameFont` + `text.style {fontFamily}`, or update the text style.
- **Setting:** `text.create {props}`, `node.set {fontFamily, fontStyle, fontSize, features, fontVariations}`, `text.style {fontFamily, fontStyle, fontWeight 1–1000, …}` per range, text styles (`figcraft/crates/engine/src/cmd/props.rs@v0.10.0:970-995`). Default Inter Regular 12 px.
- **Special:** `text.setFeatures` (per layer), `text.setVariations` (per range), `text.refit` after fonts change; `--no-system-fonts` on every `figcraft-cli` subcommand and `FIGCRAFT_NO_SYSTEM_FONTS=1` (the app honours the variable, it has no flag) (`figcraft/docs/cli.md@v0.10.0:11-16`; checked with `figcraft-cli --help`). SVG export outlines text by default. Runtime behaviour was read from source; no session was run.

### SoundCraft 0.12.1
- **No text, no fonts:** none of the 480 commands and none of the 17 MCP tools is about fonts (checked with `soundcraft-cli commands`). The only text output, the Print Score SVG (`file.print_score`), uses a fixed generic `serif` (`soundcraft/crates/engine/src/score.rs@v0.12.1:348-361`).

### DeckCraft 0.16.0
- **Setting:** `format.font {family}`, `format.size {size}`, `format.fontDialog {family, size, bold, italic, …}` on the selection; theme fonts `design.fonts {major, minor}`; text with `text.set`, `text.insert`, `slide.new {layout, title, body}` (`deckcraft-cli commands` 0.16.0, 2026-11-07).
- **Bundled:** Inter, Lato, Montserrat, Poppins, Nunito Sans, Open Sans, Roboto, Source Sans 3, Source Serif 4, Merriweather, Playfair Display, Carlito, Caladea, Liberation Sans/Serif/Mono, the Noto Sans scripts and CJK faces (licences in the CLI zip); Office fonts map to them (`deckcraft/crates/fonts/src/fontdb.rs@v0.16.0:32-55`).

### GridCraft 0.17.0
- **Setting:** `home.fontName {range?, name}`, `home.fontSize`, `home.fontColor`, `home.bold`/`italic`/…, `home.formatCells {style: {font…}}`, theme fonts `pageLayout.themeFonts {major, minor}`; MCP `format_range {fontName, fontSize}` (`gridcraft-cli commands --json` 0.17.0, 2026-11-07).
- **No font list** among the 385 commands; the window's font box scans the installed fonts or offers a fixed list (Aptos, Arial, Calibri, Cambria, Consolas, Courier New, Georgia, Helvetica, Segoe UI, …) (`gridcraft/crates/ui-egui/src/fonts.rs@v0.17.0:1-11`; `gridcraft/crates/ui-egui/src/ribbon/home.rs@v0.17.0:587`).
- **PDF:** `file.exportPdf` draws with the PDF base-14 fonts (Helvetica, Times, Courier, Symbol), not embedded: brand fonts do not survive in a GridCraft PDF.

### WordCraft 0.16.0
- **List:** `font.list {all: true}` → `{families, folder, fonts}` (1956 families on this Mac, hidden `.`-prefixed ones included; checked with `wordcraft-cli run`); `font.missing` → the fonts the view substitutes, with `shownAs` and `metricCompatible`.
- **Setting:** `format.font {name}`, `format.size`, `format.set {props: {font, size, bold, color, …}}`, and styles: `styles.modify {style, chr?, para?}`, `para.style {style}` (`wordcraft/docs/mcp.md@v0.16.0:196-273`).
- **Adding:** `font.add {path|data}` installs into the user font folder (in the profile); `font.remove {family}` deletes it.

### PdfCraft 0.19.0
- **New text:** `page_add_text {doc, page, text, at|rect, font: helvetica|times|courier, size, bold, italic, color, align}` and `doc_header_footer {font: Helvetica|Times|Courier}`: only the three standard families, and only **WinAnsi** (Western European) characters — `the standard fonts can't draw "ć" (U+0107)` (checked with `pdfcraft-cli mcp`, 2026-11-07).
- **Existing text:** edited in the PDF's own embedded fonts where they cover the characters; otherwise make the text in the source app (WordCraft, DesignCraft, DeckCraft) and export the PDF again.

### CADCraft 0.18.0
- **Text** goes through a text style: `style {name, font?, height?, widthFactor?, oblique?, current?}`, `style.list`, `style.current`; `text {at, text, height?}`, `mtext {at, text, height?, width?, style?}`, `table`, dimensions. The default `Standard` style uses the single-stroke `CADCraft Stroke` (checked with `cadcraft-cli mcp`, 2026-11-07).
- **No font list**, and **a missing font is accepted silently**: `style {font: "NoSuchFontXYZ"}` succeeded with `trueType: false`, and text then draws with FONTALT or the stroke font. Check `trueType` in the `style` reply (`cadcraft/README.md@v0.18.0:145-170`).

### SolidCraft 0.30.1
- **Text:** `sketch.text {text, at, height?, font?, bold?, italic?, align?, letter_spacing?, path?}` turns text into sketch curves to extrude or cut; `font` is an installed family, a full name or a `.ttf`/`.otf` path; the default is the built-in Liberation Sans (`solidcraft/crates/sketch/src/fonts.rs@v0.30.1:1-14`).
- **No font list**; an unknown family fails clearly: `unknown font NoSuchFont123: not an installed font family, and not a .ttf/.otf file path` (checked with `solidcraft-cli mcp`, 2026-11-07).

### TextureCraft 0.4.0
- **List:** `text.fonts {}` → `{builtIn: ["Ubuntu Light", "Hack"], installed: [{family, styles}]}` (377 families on this Mac; it scans `/System/Library/Fonts`, `/Library/Fonts`, `~/Library/Fonts`) (`texturecraft/crates/engine/src/text_cmds.rs@v0.4.0:12`; `texturecraft/crates/formats/src/fonts.rs@v0.4.0:19-49`; checked with `texturecraft-cli run builtin:cube text.fonts`).
- **Text on a model:** `resource.text {text, font?, style?, size?, color?, name?}` draws it into an image resource, then `layer.add.decal {image}` puts it on the surface (or `tool.brush {alpha: {image}}` stamps it); a wrong family errors.

### MaterialCraft 0.2.0
- **Text** is a graph node: `graph.node.add {def: "text", params: {text, fontsize (0..1), position, alignment, color_mode}}`, edited with `graph.node.param {param: "text"}`; only a **built-in single-stroke font** (A–Z, a–z, 0–9, punctuation), and a font reference (`fontdata`) is an explicit error (`materialcraft-cli nodes`, def `text`, checked 2026-11-07).

### Font facts for skills
Short lines a skill can take as they are (the sources are above).

- **VectorCraft:** pick from `text.fontList {}`, confirm the style with `text.fontList {family}` (it errors on an uninstalled family); pass `font` + `style` exactly. After setting, `text.missingFonts {}` must be `count: 0`. Read the export's `warnings` for "fallback font" or "closest style". Weight is the style name or `fontAxes.wght`; size 0.1–1296 pt. Portable output: PDF embeds subsets, SVG needs `embedFonts` or `outlineText`.
- **PhotoCraft:** pick from `type.fonts`, take `style`/`postscriptName` from `type.fonts {family}`; pass `font` + `fontStyle`. Read `warnings` of every `type.*` call and of save/open. An unknown `fontStyle` is silent. Before handing over a PSD, `type.resolveMissingFonts {}`. Inter and JetBrains Mono always exist; a newly installed font needs a new process.
- **LightCraft:** no font choice. Never send `font`/`fontFamily` keys. Latin and CJK only; other scripts draw as boxes without a warning. For a brand font, make a PNG elsewhere and use it as `watermark.image`.
- **DesignCraft:** there is no list of installed fonts: use the bundled Source Serif 4 / Source Sans 3 / Inter / JetBrains Mono, or names the user gives. After setting, `font.list` (`missing`/`styleMissing`) or `preflight.run` must be clean. Weight is the style name; variable axes as `"Regular {wght:550}"`. Fix with `font.replace` (the target must exist).
- **EffectCraft:** `text.fonts {query}` / `list_fonts`; pass `family` + a listed style to `layer.setText {font, style}`. After setting, `file.findMissing {what: "fonts"}` must be empty. Check OpenType options with `text.fontFeatures`. For fonts that aren't installed, start with `EFFECTCRAFT_FONT_DIRS`.
- **FilmCraft:** `fonts.list`; pass `font` + `fontStyle` (or `font_style`). After setting, `graphics.fonts.used` must have no `missing: true`. No PostScript names. Captions draw the family's SemiBold unless `captions.setStyle` gives another `fontStyle` (0.20.1; in 0.12.0 always SemiBold), and need `burnCaptions: true` to show their font. Check `to` before `file.replaceFonts`.
- **FigCraft:** `text.fonts` / `text.fonts {family}`; an unknown family is accepted silently. After `file.open` and after setting, `text.missingFonts` (families only). Weight via `fontWeight` or `fontStyle`; axes via `text.setVariations`. A font that isn't installed: `text.loadFont {path}`; deterministic renders: `--no-system-fonts`.
- **SoundCraft:** no fonts; make text elsewhere.
- **DeckCraft:** no list of installed fonts: use a bundled family (Inter, Montserrat, Poppins, Lato, Open Sans, Roboto, Source Sans 3/Serif 4, Merriweather, Playfair Display) or one the user gives (`font.add`, this session only). After `file.open`, `missingFonts` must be empty; `font.used` shows what the deck uses. Set fonts with `format.font` or the theme's `design.fonts`.
- **GridCraft:** no font list; `home.fontName` takes any name, so use a font that is installed. Its PDF uses only Helvetica/Times/Courier: for a branded report, put the numbers in DeckCraft, WordCraft or DesignCraft and make the PDF there.
- **WordCraft:** `font.list {all: true}` for the installed families; set them in the styles (`styles.modify` on Heading 1–3 and Normal) rather than by hand, with `format.font` only for exceptions. After setting, `font.missing` must be empty. `font.add` installs for good: only with the user's font file and approval.
- **PdfCraft:** never write brand text in PdfCraft: new text is only Helvetica/Times/Courier and only Western European characters. Put text in the source document (WordCraft, DesignCraft, DeckCraft, VectorCraft) and use PdfCraft to combine, order, protect and check.
- **CADCraft:** text uses a text style: make one with `style {name, font}` and check that its reply says `trueType: true` (a missing font is accepted silently and drawn as a stroke font). Prefer a plain sans (Helvetica, Arial, Inter) for drawings; heights in drawing units.
- **SolidCraft:** `sketch.text {font}` takes an installed family or a font file path and fails on an unknown one; embossed or engraved lettering needs a sturdy face (Liberation Sans, Helvetica, Arial Black) and a height that survives printing (≥ 3 mm).
- **TextureCraft:** list with `text.fonts`, draw text with `resource.text {font, style}` into an image resource, and put it on the model with `layer.add.decal`. For a logo, import the brand's PNG with `resource.import` instead of setting type.
- **MaterialCraft:** no fonts: its `text` node draws a built-in stroke font for engravings and markings only. A brand mark goes in as an image (`file.importBitmap`, SVG or PNG) on a `bitmap`/`svg` node.

## VectorCraft

Repo `vectorcraft` HEAD `2ac3ba2b` (2026-10-12), version `0.9.0` (`vectorcraft/Cargo.toml:6-7`). `/Applications/VectorCraft.app` 0.9.0 is installed, the same version as HEAD.

### Since 0.9.0 (refreshed for 0.16.0, 2026-10-24)

Installed on 2026-10-24 (now 0.24.1, see the next part): 0.16.0 (`vectorcraft/Cargo.toml@v0.16.0:7`). Releases in between: 0.10.0, 0.11.0, 0.12.0, 0.13.1, 0.14.0, 0.15.0, 0.16.0. The rest of this section describes 0.9.0; what changed is here, and marked where it stood.

**Control channel**
- `--control` must be a port 1–65535, given once; `--control=PORT` works; a missing, `0`, non-numeric or repeated port, or a non-empty invalid `VECTORCRAFT_CONTROL_PORT`, stops the app before it starts (#1383, 0.11.0; `vectorcraft/apps/vectorcraft/src/automation_args.rs@v0.16.0:59-95`; `vectorcraft/apps/vectorcraft/src/main.rs@v0.16.0:770-805`; `vectorcraft/docs/control-protocol.md@v0.16.0:5-7`).
- **`--automation-read-root` / `--automation-write-root` may be given more than once** (desktop and `mcp`): a path inside any of the folders of its kind is allowed, and the first folder given on the command line replaces the env default (#3631 for #3546, 0.15.0; `vectorcraft/apps/vectorcraft/src/automation_args.rs@v0.16.0:22-50`; `vectorcraft/docs/control-protocol.md@v0.16.0:74-77`). Up to 0.14 a repeated flag stopped the start. Roots must exist only with `--control`; otherwise they are ignored with a warning (`vectorcraft/apps/vectorcraft/src/main.rs@v0.16.0:832-852`).
- Profile: `VECTORCRAFT_CONFIG_DIR` as before; without it, a `portable.txt` / `VectorCraft.portable` marker beside the executable (on macOS beside `VectorCraft.app`) puts the profile in `VectorCraftData` (#1406, 0.12.0; `vectorcraft/apps/vectorcraft/src/profile.rs@v0.16.0:23-39`). The profile now also holds the stores `Plug-ins`, `PDF Presets` and `Color Profiles`; `VECTORCRAFT_NO_PREFS` turns them off (#2168, #2174, #2541; `vectorcraft/apps/vectorcraft/src/prefs_dir.rs@v0.16.0:29-58`).
- `engine.execute`: an unknown key in `params` is an error naming the nearest key, before anything runs (`vectorcraft/docs/control-protocol.md@v0.16.0:91`). The UI thread runs at most 64 control requests per frame; synthetic input is limited (`ui.drag` ≤ 256 steps, `count` ≤ 16, one queue of 1,024 events) (#1815; `vectorcraft/crates/ui-egui/src/control.rs@v0.16.0:38-41`; `vectorcraft/docs/control-protocol.md@v0.16.0:38-48`).
- New panel commands `window.panel.move/float/dock/activate/close/layout`, and `window.panel.collapse {panel, collapsed?}` in 0.16.0 (`vectorcraft/docs/control-protocol.md@v0.16.0:843-877`).

**Connection limits** (changed in 0.11.0, #1726, #1797, #1862)
- An idle connection **is closed after 5 minutes**, without an error line; a started request line has 30 s to finish, and a reply 60 s to be written (`vectorcraft/apps/vectorcraft/src/control_server.rs@v0.16.0:49-57`; `vectorcraft/docs/control-protocol.md@v0.16.0:27-34`).
- The 60 s deadline answers `timeout: …` in two forms: a request not started yet is "withdrawn and will not run" (safe to send again), a started one is "still running; it may yet complete" (`vectorcraft/apps/vectorcraft/src/control_server.rs@v0.16.0:33-43`; `vectorcraft/docs/control-protocol.md@v0.16.0:50-54`).
- 16 connections and `too many control connections` as before (`vectorcraft/apps/vectorcraft/src/control_server.rs@v0.16.0:28`, `:74-83`).

**Document commands**
- The Save panel lists `ai` as a format, and for a template `template` and `ait`; a name with another extension becomes `.vectorcraft` (`vectorcraft/docs/control-protocol.md@v0.16.0:112`).
- A save or export through a save panel onto an existing file opens the new `replaceFile` dialog (`ui.dialog.confirm` writes, `ui.dialog.cancel` writes nothing); a save with `path` still writes at once (`:112`).
- `file.print` on the desktop returns at once (`{background: true, printed: false, …}`); the spooler's result is in `ui.inspect` (#1324, 0.10.0; `vectorcraft/docs/control-protocol.md@v0.16.0:702-713`).

**Risky actions**
- **`plugin.install` is now permanent**: the module is copied into `<profile>/Plug-ins` and installed again at every start; `plugin.remove` deletes that file (#2695 for #2541, 0.13.1; `vectorcraft/crates/engine/src/cmd/plugin.rs@v0.16.0:178-179`, `:264-267`; `vectorcraft/crates/engine/src/store.rs@v0.16.0:110-118`). Its own description still says "for this session".
- **`attributes.openUrl`, and `links.editOriginal` of a file that is not a placed document, now refuse every control, MCP and synthetic-input request** ("… opens another app: only the person at the keyboard can run it") (`vectorcraft/crates/ui-egui/src/lib.rs@v0.16.0:940-948`; `vectorcraft/crates/ui-egui/src/panels/links.rs@v0.16.0:203-215`; `vectorcraft/docs/control-protocol.md@v0.16.0:415-417`, `:617-619`). `file.reveal`, `links.reveal`, `file.saveForWeb.browser` and `print.printerSetup` still run (`vectorcraft/crates/ui-egui/src/io.rs@v0.16.0:952-960`; `vectorcraft/crates/ui-egui/src/menus.rs@v0.16.0:1819`, `:1835`).
- The engine now deletes files: `library.delete`, the recovery copies and the stores (`vectorcraft/crates/engine/src/cmd/library.rs@v0.16.0:400-401`; `vectorcraft/crates/engine/src/store.rs@v0.16.0:110-118`).
- New commands that delete or write over files: `color.removeProfile` (the kept profile copy), `file.newPresets.delete`, `webExport.presets.delete`, `document.exportPresets.delete`, `window.workspace.delete`, and `action.batch {destination: "saveAndClose"}`, which saves over every file of a folder (at most 500) (`vectorcraft/crates/engine/src/cmd/fileio/action_batch.rs@v0.16.0:40-75`, `:207-218`; `vectorcraft/docs/mcp.md@v0.16.0:1413-1419`, `:2527-2532`; the 0.16.0 command list).
- Unchanged: all 25 commands of § Risky actions below exist in 0.16.0; `app.quit`, `file.close` and `file.closeAll` ask (`saveChanges`) in the app and close without asking in the engine, so also in `command.batch` and `action.batch` (`vectorcraft/crates/ui-egui/src/menus.rs@v0.16.0:1662-1667`; `vectorcraft/crates/engine/src/cmd/fileio/batch.rs@v0.16.0:60-86`); `file.revert {confirmed: true}` and `ui.dialog.set {field: "discard", value: true}` as before (`vectorcraft/crates/ui-egui/src/menus.rs@v0.16.0:1264`; `vectorcraft/crates/ui-egui/src/unsaved.rs@v0.16.0:5-8`, `:99`).

**`vectorcraft-cli mcp`**
- **No more automatic retry**: a lost or garbled reply drops the connection and reports that the operation may have been done; before each call the client checks the socket and reconnects if the app closed it (#1246, 0.10.0; #1739, #1761, #1768; `vectorcraft/crates/mcp/src/backend.rs@v0.16.0:68-85`, `:146-170`; `vectorcraft/docs/mcp.md@v0.16.0:137-146`).
- JSON-RPC: `"jsonrpc": "2.0"` is required (`-32600`); a line is at most 16 MiB, a batch at most 64 messages; `notifications/cancelled` stops a call, `_meta.progressToken` gets `notifications/progress`, a call that arrives while another has run 2 s gets `-32003` (busy, not run) (#1764, #1768, #2546; `vectorcraft/docs/mcp.md@v0.16.0:134-157`, `:255-287`).
- Still 32 tools, with new arguments (`inspect_document {ids, kind, limit, offset}`, `command_list {query, menu, brief}`, `command_batch {atomic, label}`); `inspect_document` gives each artboard's `color` (`vectorcraft/docs/mcp.md@v0.16.0:309-380`, `:362`). New sections in `docs/mcp.md`: 3D lighting presets (`:1577`), Insert Kashidas (`:4112`), Character Direction (`:4271`); the old "Synchronous calls" part was replaced by long calls, cancellation and progress (`:255-305`).
- **Unconfined headless `mcp` and `run` share the profile's `Plug-ins`, `PDF Presets` and `Color Profiles` with the app** (a preset deleted from the CLI is gone in the app); confined `mcp` keeps nothing (`vectorcraft/apps/vectorcraft-cli/src/main.rs@v0.16.0:172-179`, `:215-226`; `vectorcraft/docs/mcp.md@v0.16.0:885-904`). CraftCrew's headless runs set `VECTORCRAFT_CONFIG_DIR` (§ How CraftCrew knows what each version can do).
- `vectorcraft-cli run --commands FILE|-`: steps from a JSON array or JSON Lines (`command`/`id` + `params`), the flag may repeat, at most 64 MiB / 100,000 steps (#3630 for #3147, 0.15.0; `vectorcraft/docs/mcp.md@v0.16.0:860-882`; checked with vectorcraft-cli 0.16.0 --help, 2026-10-24).
- `mcp` flags as before: `--connect ADDR`, `--headless`, the silent fallback to headless, no `--bridge` (checked with vectorcraft-cli 0.16.0, 2026-10-24: "unknown mcp option `--bridge`").

**Releases**
- `v0.16.0` (2026-10-23) has every package CraftCrew uses (§ How CraftCrew checks official releases); FreeBSD x86_64 only since 0.14.0 ([v0.14.0](https://github.com/storytold/vectorcraft/releases/tag/v0.14.0)).
- The release workflow now calls `storytold/craft-common-actions/.github/workflows/release.yml@main` like the others (`vectorcraft/.github/workflows/release.yml@v0.16.0:23-30`). The Windows MSI puts `vectorcraft-cli.exe` beside the app (`vectorcraft/docs/mcp.md@v0.16.0:55-70`).

### Since 0.16.0 (refreshed for 0.24.1, 2026-12-08, from the stored lists and `--help`)

Installed now: **0.24.1** (`CFBundleShortVersionString` of `/Applications/VectorCraft.app`, read with `plutil` on 2026-12-08; `~/.craftcrew/bin/vectorcraft/0.24.1/vectorcraft-cli --version` says `vectorcraft-cli 0.24.1`). Versions CraftCrew stored in between: 0.17.0, 0.18.0, 0.19.0, 0.20.0, 0.21.0, 0.21.1, 0.22.0, 0.23.0.

Sources of this part, and only these: **list 0.16.0** and **list 0.24.1** are the app's `engine.commands` as CraftCrew stored them (table `capabilities` of `~/.craftcrew/craftcrew.db`; both read from the running app, on 2026-10-24 and 2026-11-13), **tools** the official MCP tool lists stored with them, and **help** the text of `vectorcraft-cli --help` of `~/.craftcrew/bin/vectorcraft/<version>/`. A claim below is what a command's own parameter text or the help says. The repo and GitHub were not read: launch flags of the window, connection limits and release packages are as the part above and the sections below describe them for 0.16.0, not checked again.

**Command list** (list 0.16.0 → list 0.24.1)
- 1,119 → 1,429 commands: 310 added, none removed, the parameter text of 330 changed. Every command of both lists has a parameter text.
- Added, by family: `addon.*` 77 (`addon.arrange.*`, `addon.cleanup.*`, `addon.color.*`, `addon.pathtools.*`, `addon.pen.*`, `addon.shapes.*`, `addon.select.*`, `addon.type.*`, `addon.document.*`, `addon.contour.set`), `window.*` 43 (toolbars, window arrangement, symbol and brush library menus), `ui.*` 39 (style and action dialogs, `ui.runScript`), `view.*` 22, `text.*` 15 (`text.spelling.*`, `text.glyphAlternates`), `type.*` 14 (`type.compositeFonts.*`, bullets and numbers), `symbol.*` 12, `object.*` 11 (`object.compoundShape.*`, `object.pathfinder.trap`), `script.*` 7, `plugin.*` 6, `select.*` 6, `document.*` 5, `imageTrace.*` 5, `brush.*` 5, `svgFilter.*` 5, `gradient.*` 4, `artboard.*` 4, and 30 more in 17 families.
- For work on images and exports: `document.compare {path, artboard?, background?, threshold?, diffPath?}` renders an artboard at an image's size and compares the two (`rmse`, the pixels over the threshold, an optional difference PNG); `artboard.rename`, `artboard.deleteEmpty`, `artboard.switchOrientation`, `artboard.selectAll`; `document.exportPresets.import` / `.export` (a `.vcexportpresets` file); `assets.add3D`, `assets.set3DFormat`, `assets.export3D`; `imageTrace.presets.save` / `.delete`, `imageTrace.preview`; `gradient.presets.list` / `.apply` / `.save` / `.delete`; `svgFilter.list` / `.define` / `.delete` / `.import` / `.apply`; `document.switchUnits`; `engine.apiReference` (the command reference as Markdown, written from the parameter schemas).

**Document commands**
- CraftCrew's own picture exports (a transfer, a recipe's transfer step) therefore send `scale: 1` with `document.export` for `png`, `jpg`, `webp`, `gif`, `tiff`, `bmp` and `psd`: one pixel per point in every version.
- `document.export`: without `ppi` and `scale` a raster export now has **the document's raster effects resolution** (list 0.16.0 gave the defaults `ppi?: 72`, `scale?: 1`; list 0.24.1 gives `ppi?: number … without either, the document's raster effects resolution`). New `includeArtboardFill?: true`. A key no format takes, and an unknown key inside a PDF or EPS option's object, are refused; a key only another format takes is ignored. `#rrggbbaa` and `#rgba` are refused as `background` and `matte`.
- `document.exportForScreens`: new `artboard?: index`, `includeArtboardFill?: true`, `pdfs?: multiple|single`; the zip's files are deflated or stored, whichever is smaller (list 0.16.0: store-only); a row whose file would take another row's name gets `-2`, `-3…`, identical rows write one file; unknown keys are refused.
- `document.exportSelection`: new `ppi`; the bounds are those the renderer measures for the art. `document.exportDxf`: `dxfPreset?: custom|cnc`. `document.exportEps`: with two or more artboards also a central `{stem}.eps` of the whole document. `document.exportPdf`: pages longer than 14,400 pt (`longPagesInPoints`).
- `document.open`: a PSD's layers become layers (names, visibility, opacity, blend modes, groups, masks), `hiddenLayers?: false`, `legacyNameEncoding?` for the names in a `.ai` or EPS. `document.save` and `file.saveAs` also write `eps`; new `precision?: 0..9` (`document.save`, `file.saveAs`, `file.saveCopy`).
- All 30 commands this section's "Document commands" names are in list 0.24.1; the parameter text of 14 of them changed (those above, and `document.exportForWeb`, `file.exportForScreens`, `file.open`, `file.saveAsTemplate`).

**Risky actions** (for the policy; § Risky actions below is not changed here)
- Every command id § Risky actions names (26) is in list 0.24.1. The text of six changed: `plugin.install` (a module that lists permissions installs only with `grant`, a heavy filter only with `allowHeavy`, a module that would take another's place only with `replace`), `plugin.remove` (also deletes the plug-in's settings and cache), `plugin.run`, `ui.installPlugin` (asks the user before such an install), `prefs.set` (a new `recoveryFolder` or `pluginsFolder` is checked), `command.batch`.
- **New commands that run code:** `script.run {path? | source?, args?, answers?, maxFuel?}` runs a JavaScript file against the open documents ("any file it wrote stays written"); `ui.runScript` does the same after a warning dialog (`scriptRun`) unless that preference is off, `ui.runInstalledScript {path}` runs a script of the Scripts folder without the warning; `script.stop` puts every document back as it was before the run.
- **New commands that write files:** `addon.document.exportAllOpen {folder, format?}` (a copy of every open document), `addon.document.batchTraceFolder {folder, destinationFolder, …}` (opens, traces and saves up to 500 images), `addon.document.saveTimestampedCopy` — all three add `-2`, `-3…` "so no file is replaced"; `document.exportPresets.export`, `prefs.export`, `type.compositeFonts.export`, `symbol.saveLibrary`, `brush.saveLibrary`, `variable.saveLibrary`, `ui.actionSet.save`, `assets.export3D`, each with a `path` or `folder`; `document.compare {diffPath}`.
- **New commands that delete or replace what the app keeps:** `gradient.presets.delete`, `imageTrace.presets.delete`, `window.toolbar.delete`, `ui.actionSet.delete`, `ui.action.deleteStep`, `text.spelling.removeWord` and `text.spelling.editDictionary` (the custom dictionary is saved), `plugin.clearCache`, `script.engine.drop`; `prefs.import {path | data}` applies a preferences file; `document.exportPresets.import {replace?: false}` replaces saved presets of the same names only with `replace`; `plugin.setEnabled` turns a plug-in on or off for the next launch. In the document, as one undo step: `artboard.deleteEmpty`, `svgFilter.delete`, `type.compositeFonts.import` (a composite font of the same name is replaced).
- `file.openWith {importer: "plugin.<id>", path?}` opens a file with an importer plug-in.

**`vectorcraft-cli`** (help 0.16.0 → help 0.24.1)
- New `vectorcraft-cli --safe-mode SUBCOMMAND …`: no plug-in loads or runs; `--safe-mode mcp` serves a headless session and does not take `--connect`.
- `mcp`: still `[--connect ADDR | --headless]` and the two root flags, each repeatable; new **`--allow-plugin-grants`**, which lets `plugin.install`'s `grant` and `allowHeavy` take effect "with nobody approving them", implies `--headless` and cannot be used with the root flags. The same flag on `run`. CraftCrew never passes it (no occurrence in `crates/` or `apps/`).
- `run` and `convert`: new `--ppi N` (wins over `--scale`); without either a raster export has the document's raster effects resolution (help 0.16.0: `--scale`, default 1). `convert`: new `--legacy-name-encoding ENC` and `--preserve-editing` ("A PDF OUT omits the embedded native document unless --preserve-editing is given"). `perf`: new `--native-io [--artboards 1..4]`.
- Readable formats added: `.pns`, `.dib`, `.rle`, `.pcx`, `.pxr`, `.jpf`, `.jpx`, `.jp2`, `.j2k`, `.j2c`, `.jpc`, `.heic`, `.heif`, `.pdd`, `.jxl`.
- Official MCP tools: 32 → 33 (tools 0.16.0 → tools 0.24.1); the new one is `answer_dialog {set, action}`, which sets the fields of the app's open dialog and confirms or cancels it in one request. No tool was removed.

### Package (macOS)

- `.app`: `VectorCraft.app` (`vectorcraft/packaging/macos/package.sh:42`). The executable is `Contents/MacOS/VectorCraft`: `CFBundleExecutable` = `VectorCraft` (`vectorcraft/packaging/macos/Info.plist.in:13-14`; `vectorcraft/packaging/macos/package.sh:103-104`). `CFBundleName` and `CFBundleDisplayName` are `VectorCraft` (`vectorcraft/packaging/macos/Info.plist.in:9-12`).
- Bundle id: `ai.storyteller.vectorcraft` (`vectorcraft/packaging/macos/Info.plist.in:15-16`).
- `-cli` in the `.app`: **none**; only the desktop binary goes into the `.app` (`vectorcraft/packaging/macos/package.sh:115`). The CLI is a separate zip (`vectorcraft/docs/mcp.md:43`; `vectorcraft/packaging/macos/package.sh:178-187`).
- Versions: `vectorcraft --version` prints `vectorcraft <ver>` (`vectorcraft/apps/vectorcraft/src/main.rs:616-618`), and `vectorcraft-cli --version` prints `vectorcraft-cli <ver>` (`vectorcraft/apps/vectorcraft-cli/src/main.rs:136-139`).

### Control channel

**Enabling**
- Flag `--control <port>` or env `VECTORCRAFT_CONTROL_PORT`; the flag takes precedence (`vectorcraft/apps/vectorcraft/src/main.rs:597`, `:614`). The env is not described in `docs/control-protocol.md`; it exists only in the code (`vectorcraft/apps/vectorcraft/src/main.rs:9`).
- **There is no default port.** `7979` is the default address only for the MCP client (`DEFAULT_ADDR = "127.0.0.1:7979"`, `vectorcraft/crates/mcp/src/lib.rs:33`).
- Listens only on `127.0.0.1:<port>` (`vectorcraft/apps/vectorcraft/src/control_server.rs:28`; `vectorcraft/docs/control-protocol.md:3`).
- If the port can't be bound, a message goes to stderr and the app runs **without** the channel (`vectorcraft/apps/vectorcraft/src/control_server.rs:28-35`).
- `--control=PORT` **does not work**: it is treated as a file to open. An invalid value silently disables the channel (`vectorcraft/apps/vectorcraft/src/main.rs:613-620`). **Changed in 0.11.0:** `--control=PORT` works, and an invalid port stops the app (§ Since 0.9.0).

**Token**
- **None**: "The port has no authentication" (`vectorcraft/docs/control-protocol.md:18-19`).
- A line that is not a JSON object with a string `method` gets an error and closes the connection, as protection against HTTP smuggling (`vectorcraft/apps/vectorcraft/src/control_server.rs:81-104`, `:155-157`).

**Automation roots**
- Set with the flags `--automation-read-root <dir>` and `--automation-write-root <dir>` (the `--flag=<dir>` form also works) or with the env `VECTORCRAFT_AUTOMATION_READ_ROOT` and `VECTORCRAFT_AUTOMATION_WRITE_ROOT`. An empty env doesn't count, and the flag overrides the env (`vectorcraft/apps/vectorcraft/src/main.rs:598-600`; `vectorcraft/apps/vectorcraft/src/automation_args.rs:18-46`; `vectorcraft/docs/control-protocol.md:27-29`, `:39-42`).
- An invalid flag stops the app, even without `--control`: the value is missing or empty, another option stands in place of the value, or the flag is given twice (`vectorcraft/apps/vectorcraft/src/main.rs:604-611`). **Changed in 0.15.0:** a root flag given twice adds a folder (#3631); only `--control` twice is an error.
- With `--control` the roots must be existing folders, otherwise the app doesn't start; without `--control` they are ignored (`vectorcraft/apps/vectorcraft/src/main.rs:648-663`; `vectorcraft/docs/control-protocol.md:35-36`).
- They confine all reading (open, place, relink, libraries, plug-ins…) and all writing (save, export, package, screenshots…). This applies to channel requests, injected input (`ui.click`, `ui.key`…), background save/export jobs and window screenshots (`vectorcraft/docs/control-protocol.md:30-31`, `:44-46`).
- An omitted root grants no access at all (`vectorcraft/docs/control-protocol.md:35`).
- The confinement applies to the whole process, including worker threads (`vectorcraft/apps/vectorcraft/src/main.rs:805-810`).
- Not confined: the user at the keyboard and the app's own folders: prefs, Data Recovery, libraries, Fonts (`vectorcraft/docs/control-protocol.md:46-50`).
- Error texts: `automation path rejected: outside the write root …` and `automation filesystem access is not granted: write authority is absent: …` (`vectorcraft/crates/engine/src/file_access.rs:97-107`).

**Isolated profile**
- `VECTORCRAFT_CONFIG_DIR=<dir>`: settings go to `<dir>/ui.json`, without importing from the DrawCraft profile (`vectorcraft/apps/vectorcraft/src/profile.rs:10-14`).
- The same root covers:
  - `logs` (`vectorcraft/apps/vectorcraft/src/main.rs:191-194`);
  - `Swatches`, `Graphic Styles`, `Libraries` and `Data Recovery` (`vectorcraft/apps/vectorcraft/src/main.rs:759-775`);
  - `Fonts` (`vectorcraft/apps/vectorcraft/src/prefs_dir.rs:21-25`).
- An empty value disables all those paths (`vectorcraft/apps/vectorcraft/src/profile.rs:13`; `vectorcraft/docs/control-protocol.md:6-9`).
- `VECTORCRAFT_NO_PREFS` disables prefs, the log file (the log goes only to stderr), the default recovery folder and the libraries folder (`vectorcraft/apps/vectorcraft/src/main.rs:196-199`, `:638-646`, `:766-775`).

**Format**
- Request `{"id":1,"method":"ui.inspect","params":{}}`, response `{"id":1,"ok":true,"result":{…}}`, error `{"id":1,"ok":false,"error":"…"}` (`vectorcraft/docs/control-protocol.md:3-4`; `vectorcraft/crates/ui-egui/src/control.rs:60-71`).
- `id` and `params` are optional (`null` / `{}`), empty lines are skipped (`vectorcraft/apps/vectorcraft/src/control_server.rs:85-103`).
- There are no numeric codes; an error is just text (`vectorcraft/apps/vectorcraft/src/control_server.rs:46`, `:65`; `vectorcraft/crates/ui-egui/src/control.rs:141`, `:296`, `:361`; `vectorcraft/crates/ui-egui/src/lib.rs:690`). Typical texts: `"timeout"`, `"too many control connections"`, ``"unknown method `…`"``, ``"missing `command`"``, `"no dialog open"`, `"internal error: … (please report this bug)"`.
- An open dialog is not an error; the result is then `{"pending":"<dialog kind>"}` (`vectorcraft/crates/ui-egui/src/unsaved.rs:62-68`).

**Connection limits**
- At most 16 simultaneous connections; the next one gets an error line and is closed (`vectorcraft/apps/vectorcraft/src/control_server.rs:23-24`, `:43-47`).
- An idle connection is **not closed** (`vectorcraft/apps/vectorcraft/src/control_server.rs:59-66`, `:272-273`). **Changed in 0.11.0:** closed after 5 minutes without a message (§ Since 0.9.0).
- The response deadline is 60 s, after which `{"ok":false,"error":"timeout"}` arrives and the connection stays open (`vectorcraft/apps/vectorcraft/src/control_server.rs:65`). The UI thread still executes the request later (`vectorcraft/crates/ui-egui/src/lib.rs:681-694`).
- A line is at most 4 MiB; a longer one gives an error and closes the connection. Response size is not limited (`vectorcraft/apps/vectorcraft/src/control_server.rs:20-22`, `:123-124`).
- All requests from all connections go into one channel and are processed per frame on the UI thread (`vectorcraft/crates/ui-egui/src/lib.rs:681-708`).

**Methods**

| method | group | description | source (`vectorcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | read | all engine and UI commands (label, shortcut, params, enabled, `ui`) | `:73-79`, `:146` |
| `document.inspect {depth?, childLimit?}` | read | tree, selection, history | `:147` |
| `ui.inspect` | read | tool, UI, `documents[{title,dirty}]`, `activeDocument`, `background`, `fileDialog`… | `:81-111`, `:148` |
| `ui.menu.list`, `ui.contextMenu.list`, `ui.tool.list` | read | menus, context menu, tools | `:149-152` |
| `ui.render {path?, scale?, artboard?, data?}` | read | PNG of an artboard without the window | `:324-350` |
| `engine.execute`, `ui.menu.invoke`, `command` `{command\|id, params}` | edit | any command; `command` is an undocumented alias | `:140-145` |
| `app.open {path}` | edit | UI `file.open` | `:351` |
| `app.save {path?, svg?…}` | edit | `file.save` | `:352` |
| `app.export` | edit | with `path` writes a file; without it returns `{dataBase64, format, bytes}` | `:353-357` |
| `ui.tool.select {tool}` | UI | tool selection | `:151` |
| `ui.pointer {events:[{kind,x,y,space?,mods?,pressure?,holdMs?}]}` | UI | gesture; returns the selection, `key` and tool | `:153-187` |
| `ui.key`, `ui.text` | UI | synthetic keyboard | `:188-199`, `:246-250` |
| `ui.move`, `ui.click`, `ui.drag`, `ui.wheel` | UI | egui input in screen points (`ui.move` is not in the table in the docs) | `:200-245` |
| `ui.set {brightness?, panel?, rulers?, outline?, grid?, smartGuides?, boundingBox?, controlBar?}` | UI | also the undocumented `status` and `closePanel` | `:251-289` |
| `ui.dialog.set`, `.confirm`, `.cancel` | UI | the open dialog | `:290-302` |
| `ui.resize`, `ui.focus` | UI | window | `:303-312` |
| `ui.screenshot {path?, data?, focus?=true}` | UI / async | response only after a rendered frame, error after ~8 s | `:313-323`; `vectorcraft/crates/ui-egui/src/lib.rs:695-704` |
| — | jobs | there is **no** jobs API. A background save/export immediately returns `{path, background:true, status}`, and running jobs are in `ui.inspect` → `background` | `vectorcraft/docs/control-protocol.md:83-84`; `:106-109` |
| `app.quit` | other | quit (see Risky actions) | `:358-360` |

### Document commands

| action | ID / method and main parameters | source |
|---|---|---|
| open | `app.open {path}` (UI `file.open`; without `path` opens a dialog) → `{index,title,format,warnings,…}` or `null`. Engine: `document.open {path}` or `{name,dataBase64}`, plus `pages?`, `cropTo?`, `password?`, `textAs?`, `layers?`, `colorMode?`, `dxf?` | `vectorcraft/crates/ui-egui/src/menus.rs:61-66`, `:933-936`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:82-89` |
| open (other) | `file.newFromTemplate {path}`, `file.openRecent1`…`file.openRecent30`, `file.list {path}` (folder listing, within the read root) | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:631-637`; `vectorcraft/crates/ui-egui/src/menus.rs:79-88`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:91-97` |
| read formats | `vectorcraft`, `drawcraft`, `svg`, `svgz`, `pdf`, `ai`, `ait`, `png`, `jpg`, `jpeg`, `gif`, `webp`, `tif`, `tiff`, `bmp`, `psd`, `psb`, `vctemplate`, `dxf`, `emf`, `wmf`, `eps`, `af`, `afdesign`, `afpub` | `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:588-614` |
| new document | `file.new {preset?, name?, width?, height?, units?, orientation?, artboards?, colorMode?, …}` → `{index, previewMode}`; `file.newDialog {}` opens a dialog | `vectorcraft/crates/engine/src/cmd/edit.rs:17-24`; `vectorcraft/crates/ui-egui/src/menus.rs:168` |
| export | `app.export` / `document.export {path?, format?, artboard?, artboards?, range?, useArtboards?, scale?/ppi?, selectedOnly?, …}`. Formats: `svg`, `svgz`, `pdf`, `png`, `jpg`, `webp`, `gif`, `png8`, `txt`, `dxf`, `eps`, `emf`, `wmf`, `tiff`, `bmp`, `tga`, `psd`, `vectorcraft`, `template`. The document keeps its own path | `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:109-115`; `vectorcraft/docs/control-protocol.md:71-81` |
| export (special) | `document.exportPdf`, `document.exportDxf`, `document.exportEps`, `document.exportSelection`, `document.exportForScreens`, `document.exportForOffice`, `document.exportForWeb` | `vectorcraft/crates/engine/src/cmd/fileio/pdf.rs:108`; `vectorcraft/crates/engine/src/cmd/fileio/dxf.rs:20`; `vectorcraft/crates/engine/src/cmd/fileio/eps.rs:27`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:118`, `:127`, `:163`; `vectorcraft/crates/engine/src/cmd/webexport.rs:31` |
| export (dialogs) | `file.exportAs`, `file.export.svg`, `file.export.png`, `file.export.pdf`, `file.exportForScreens`, `file.saveForWeb`, `file.exportSelection`; without params they open a dialog | `vectorcraft/crates/ui-egui/src/menus.rs:155`, `:160`, `:162`, `:362`, `:594`, `:688`, `:700` |
| import / place | `file.place {path \| name+dataBase64, link?, text?, page?, …}`; the UI form `{path?\|paths?}` without a path opens the `place` dialog | `vectorcraft/crates/engine/src/cmd/place/mod.rs:56-62`; `vectorcraft/crates/ui-egui/src/menus.rs:73-78`; `vectorcraft/docs/control-protocol.md:77` |
| save | `app.save` → `file.save`; engine `document.save {path?, format?: vectorcraft\|template\|pdf\|svg\|svgz\|ai, options?, svg?, acknowledgeLoss?}` | `vectorcraft/crates/ui-egui/src/menus.rs:67-72`, `:939`; `vectorcraft/crates/engine/src/cmd/fileio/save.rs:23`, `:595-601` |
| save as, copy, template | `file.saveAs`, `file.saveCopy`, `file.saveAsTemplate` `{path?, format?, options?}` | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:604-628` |
| close | `file.close {index?}`, `file.closeAll {}` | `vectorcraft/crates/engine/src/cmd/edit.rs:25`; `vectorcraft/crates/engine/src/cmd/docmenu.rs:212`; `vectorcraft/crates/ui-egui/src/menus.rs:1259-1264` |
| revert to saved | `file.revert {confirmed?}` | `vectorcraft/crates/engine/src/cmd/fileio/save.rs:640-645` |
| quit | `app.quit` (method and UI command, Cmd+Q) | `vectorcraft/crates/ui-egui/src/menus.rs:369`, `:1265`; `vectorcraft/crates/ui-egui/src/control.rs:360` |

### Risky actions

**Quitting**
- `app.quit` opens a `saveChanges` dialog for each modified document and returns `{"pending":"saveChanges"}` (`vectorcraft/crates/ui-egui/src/unsaved.rs:37-50`). Answers (`vectorcraft/docs/control-protocol.md:71`):
  - `ui.dialog.confirm` saves;
  - `ui.dialog.set {field:"discard", value:true}` followed by `ui.dialog.confirm` discards the changes;
  - `ui.dialog.cancel` aborts the quit.
- Without changes it returns `null`, deletes the recovery copies and closes the window (`vectorcraft/crates/ui-egui/src/unsaved.rs:44-50`; `vectorcraft/apps/vectorcraft/src/main.rs:136-138`).
- While a file dialog is open, it is refused with the message `"A file dialog is open: choose there first"` (`vectorcraft/crates/ui-egui/src/picks.rs:131-133`; `vectorcraft/docs/control-protocol.md:83`).
- Closing the window from the OS asks the same (`vectorcraft/crates/ui-egui/src/lib.rs:985-994`).
- In headless MCP mode `app.quit` does nothing (`vectorcraft/crates/mcp/src/headless.rs:320`).

**Closing without saving**
- In the app, `file.close` and `file.closeAll` ask the same as quitting; discarding goes through `discard` (`vectorcraft/crates/ui-egui/src/unsaved.rs:1-8`, `:92`).
- The **engine** `file.close` and `file.closeAll` close without asking (`vectorcraft/crates/engine/src/cmd/edit.rs:120-126`; `vectorcraft/crates/engine/src/cmd/docmenu.rs:672-678`). That is how they behave in headless mode and inside `command.batch`, whose steps go straight to the engine (`vectorcraft/crates/engine/src/cmd/fileio/batch.rs:71`; `vectorcraft/crates/engine/src/lib.rs:1177-1184`; `vectorcraft/crates/engine/src/cmd/fileio/mod.rs:136-142`).
- `file.revert` discards changes. The app asks, except with `confirmed: true` (`vectorcraft/crates/ui-egui/src/menus.rs:948`).

**Writing over an existing file**
- Save and export with `path` write immediately, atomically (temporary file, then rename), without asking; an `overwrite` parameter **does not exist** (`vectorcraft/crates/format/src/atomic.rs:1-13`; `vectorcraft/apps/vectorcraft/src/main.rs:396-399`).
- Exception: writing over the file the document was opened from, when opening lost something.
  - The engine then refuses without `acknowledgeLoss: true` (`vectorcraft/crates/engine/src/cmd/fileio/load.rs:434-452`).
  - The app asks "Replace "…", the file this document was opened from?" (`vectorcraft/crates/ui-egui/src/io.rs:356-370`).
  - CLI `convert` refuses OUT = IN on loss without `--replace-lossy` (`vectorcraft/apps/vectorcraft-cli/src/main.rs:92-94`).

**Deleting**
- There is **no** general command for deleting files; there is also no `remove_file` in the engine, ui-egui and app code.
- The following commands delete:
  - `library.delete` deletes a library file, without undo (`vectorcraft/crates/engine/src/cmd/library.rs:487-493`);
  - `file.recovery.discard` deletes recovery copies (`vectorcraft/crates/engine/src/cmd/recovery.rs:927-933`);
  - `flattener.presets.delete`, `pdf.preset.delete`, `print.presets.delete` and `perspective.presets.delete` delete presets (`vectorcraft/docs/control-protocol.md:323`, `:331`, `:604-605`, `:688`).

**Plug-ins**
- `plugin.install {path | dataBase64, replace?}` installs only for this session (`vectorcraft/crates/engine/src/cmd/plugin.rs:224-230`; `vectorcraft/docs/mcp.md:2792`). **Changed in 0.13.1:** it stays installed, in the profile's `Plug-ins` (#2695).
- `ui.installPlugin {path?}` and opening or dragging in a `.wasm` file also install (`vectorcraft/crates/ui-egui/src/menus.rs:749-752`; `vectorcraft/docs/control-protocol.md:77`).
- `plugin.remove {id}` removes a plug-in (`vectorcraft/crates/engine/src/cmd/plugin.rs:232`), and `plugin.run` can delete objects (`vectorcraft/crates/engine/src/cmd/plugin.rs:215`).
- Permanent installation goes through the `pluginsFolder` pref, which automation may point only inside a root (`vectorcraft/docs/mcp.md:87-88`).

**Other**
- `file.print {settings?, printer?, toFile?, path?}` prints to a real printer without a dialog (`vectorcraft/docs/control-protocol.md:593-594`).
- `prefs.set` and `prefs.reset` permanently change settings (`vectorcraft/crates/engine/src/cmd/prefscmds.rs:568`, `:576`).
- `text.addFontFiles` copies fonts into the app's Fonts folder (`vectorcraft/crates/engine/src/cmd/fontfiles.rs:87-93`).
- `file.package` writes a folder (`vectorcraft/crates/engine/src/cmd/package.rs:23`).
- These launch external apps (**changed in 0.16.0:** `links.editOriginal` of a non-placed file and `attributes.openUrl` refuse every control and MCP request; § Since 0.9.0):
  - `file.reveal` (`vectorcraft/crates/ui-egui/src/menus.rs:643`);
  - `links.editOriginal` and `links.reveal` (`vectorcraft/docs/control-protocol.md:514-515`);
  - `attributes.openUrl` (`vectorcraft/docs/control-protocol.md:350`) and `file.saveForWeb.browser` (`:576`);
  - `print.printerSetup` (`vectorcraft/docs/control-protocol.md:594`) and `openLocation` in Export for Screens (`:85`).

### `vectorcraft-cli mcp`

**Modes** (`vectorcraft/apps/vectorcraft-cli/src/main.rs:151-200`; `vectorcraft/docs/mcp.md:9-14`, `:94-98`)
- `--connect ADDR` connects to the running app and fails loudly if it isn't there.
- `--headless` starts a session in-process.
- Without a flag it tries `127.0.0.1:7979` and **silently** falls back to headless; the mode is visible only on stderr (`vectorcraft/apps/vectorcraft-cli/src/main.rs:194-200`).
- `--automation-read-root` and `--automation-write-root` (and the `=DIR` form) imply headless; with `--connect` they are an error.
- `--bridge` **does not exist**; any other option gives ``unknown mcp option `…` `` (`vectorcraft/apps/vectorcraft-cli/src/main.rs:172`).
- Remote connection: an 800 ms deadline for connecting and 90 s for reading, with one retry on a new connection (`vectorcraft/crates/mcp/src/backend.rs:43-47`, `:81-90`). That retry sends the same line again, so double execution is possible. **Changed in 0.10.0:** no retry (#1246; § Since 0.9.0).

**Other subcommands** (all headless, without roots; `vectorcraft/apps/vectorcraft-cli/src/main.rs:3-11`, `:67-108`, `:124-141`)
- `run [--in F] [--cmd ID [--params JSON]]… [--export F]… [--scale N]`
- `convert IN OUT [--scale] [--artboard|--range] [--outline-text] [--replace-lossy]`
- `commands`, `info FILE`, `bench FILE`, `perf`, `help`

**Tools** (32)

| tool | description | source (`vectorcraft/crates/mcp/src/tools.rs`) |
|---|---|---|
| `command_list`, `list_commands` | command catalog (`filter`, `enabled_only`/`enabledOnly`) | `:83`, `:132` |
| `command_run`, `run_command`, `invoke_menu` | run a command by id | `:90`, `:142`, `:284`, `:748` |
| `command_batch` | steps in order, `atomic`, `$N.path` references | `:97` |
| `doc_inspect`, `inspect_document` | document overview | `:107`, `:152` |
| `render_preview` | PNG of an artboard | `:114` |
| `ui_inspect`, `inspect_ui`, `ui_screenshot` | UI state and window screenshot (remote only) | `:123`, `:125`, `:165` |
| `select_tool`, `pointer_gesture`, `press_key`, `type_text`, `open_panel` | tools and UI | `:172`, `:179`, `:267`, `:277`, `:291` |
| `draw_path`, `draw_shape`, `set_paint`, `add_text`, `apply_effect`, `pathfinder`, `transform`, `create_graph`, `text_wrap` | drawing and edits | `:204`, `:221`, `:252`, `:352`, `:374`, `:388`, `:401`, `:423`, `:443` |
| `screenshot` | PNG of an artboard or the window (`window: true`), `path?` | `:298` |
| `open_file` | `app.open` | `:313`, `:824` |
| `save_file` | `app.save {path?}` | `:323`, `:825` |
| `export` | `document.export`, all write formats | `:333` |
| `undo`, `redo` | `edit.undo`, `edit.redo` | `:457-458` |

The server also offers 5 prompts, 3 resources and 4 resource templates (`vectorcraft/docs/mcp.md:113-152`).

### Releases

- **Installed release, checked 2026-10-24:** [`v0.16.0`](https://github.com/storytold/vectorcraft/releases/tag/v0.16.0) (2026-10-23) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- macOS: `vectorcraft-<v>-macos-universal.dmg` and `vectorcraft-cli-<v>-macos-universal.zip` (`vectorcraft/packaging/macos/package.sh:4-5`, `:43-44`; `vectorcraft/.github/workflows/release.yml:104`; `vectorcraft/docs/releasing.md:47`).
- The DMG volume is named `VectorCraft`, without the version (`vectorcraft/packaging/macos/package.sh:158`).
- `SHA256SUMS.txt` covers all assets (`vectorcraft/.github/workflows/release.yml:483`).
- The tag is `v<ver>`, the title `VectorCraft v<ver>`, and the release is a draft (`vectorcraft/.github/workflows/release.yml:487-488`).
- Other platforms (msi, portable zip, AppImage, deb, rpm, tar.gz, flatpak, web zip): `vectorcraft/docs/releasing.md:44-57`.
- Unlike the others, the whole release workflow lives in this repo. **Changed by 0.16.0:** it calls `craft-common-actions` (`vectorcraft/.github/workflows/release.yml@v0.16.0:23-30`).

### Notes

**Port and MCP mode**
- A failed port bind is printed only to stderr (`vectorcraft/apps/vectorcraft/src/control_server.rs:31`). That is why CraftCrew assigns a unique port and checks the connection with a `ui.inspect` call.
- `vectorcraft/AGENTS.md:51` says that by convention all Craft apps use the same port 7979.
- CraftCrew always passes `--connect 127.0.0.1:<port>` explicitly, because without it MCP silently falls back to headless.

**Timeout and focus**
- A timeout doesn't cancel the command. After 60 s the client gets `timeout`, and the UI thread still executes the request later (`vectorcraft/crates/ui-egui/src/lib.rs:681-694`).
- `ui.screenshot` takes focus by default (`focus=true`), which is not documented (`vectorcraft/crates/ui-egui/src/control.rs:318-320`).
- On macOS a command without `path` immediately returns `"cancelled"` and leaves a sheet open. So `path` should always be passed (`vectorcraft/docs/control-protocol.md:83`).

**Differences between docs and code** (the code wins)
- `vectorcraft/apps/vectorcraft/src/control_server.rs:2` mentions `vectorcraft mcp --connect`, but the desktop binary has no `mcp` (`vectorcraft/apps/vectorcraft/src/main.rs:613-621`). The correct one is `vectorcraft-cli mcp`.
- `dockTab` from the comment at `vectorcraft/crates/ui-egui/src/control.rs:15` is not handled by the code.
- `vectorcraft/docs/releasing.md:47` lists the `macos-15` runner, while the workflow uses `macos-15-xlarge` (`vectorcraft/.github/workflows/release.yml:68`).
- The app's channel has no `document.node` or `document.json`; they go through `engine.execute`, while headless has them directly (`vectorcraft/crates/mcp/src/headless.rs:310-311`).

**Recovery and multiple instances**
- After a crash, a `recovery` dialog opens at startup (`vectorcraft/docs/control-protocol.md:543-548`).
- An isolated `VECTORCRAFT_CONFIG_DIR` avoids that dialog and the migration from the DrawCraft profile (`vectorcraft/apps/vectorcraft/src/profile.rs:11-15`).
- Several instances can run; recovery copies held by another running instance are not offered (`vectorcraft/docs/control-protocol.md:543-544`).

## PhotoCraft

Repo `photocraft` HEAD `308ef632` (2026-10-11), version `0.7.0` (`photocraft/Cargo.toml:6-7`). `/Applications/PhotoCraft.app` 0.7.0 is installed, the same version as HEAD.

### Since 0.7.0 (refreshed for 0.15.1, 2026-10-24)

Installed on 2026-10-24 (now 0.23.1, see the next part): 0.15.1 (`photocraft/Cargo.toml@v0.15.1:6-7`; `photocraft-cli --version` says `photocraft-cli 0.15.1 (60c87b988, 2026-10-23)`). Releases in between: 0.8.2, 0.9.0, 0.10.0, 0.11.1, 0.12.0, 0.13.0, 0.14.0, 0.15.1. The rest of this section describes 0.7.0; what changed is here, and marked where it stood.

**Control channel**
- Flags as before (`--control`, the token, the roots, `PHOTOCRAFT_CONFIG_DIR`), plus `--help`, `--new-instance` (`PHOTOCRAFT_NEW_INSTANCE`), `--present-mode`, `--frame-latency`, `--stroke-trace`; an unknown option, or a control or automation flag without a value, is a usage error with exit code 2 (#6435, #6499; `photocraft/apps/photocraft/src/main.rs@v0.15.1:1-11`, `:170-195`, `:258-286`).
- `--control 0` picks a free port, and the log names the bound one: `control server listening on 127.0.0.1:<port>` (#6468; `photocraft/apps/photocraft/src/control_server.rs@v0.15.1:28`, `:51-57`).
- **Single instance on Windows and Linux** (#3708): a plain launch hands its files to the running PhotoCraft and exits. Never with `--control` / `PHOTOCRAFT_CONTROL_PORT`, `PHOTOCRAFT_CONFIG_DIR`, portable mode or `--new-instance`; since #7242 (0.13.0) also not when only `PHOTOCRAFT_AUTOMATION_READ_ROOT` / `_WRITE_ROOT` are set (they count as flags). macOS has no lock (`photocraft/apps/photocraft/src/single_instance.rs@v0.15.1:1-22`, `:139-148`, `:188-215`; `photocraft/apps/photocraft/src/main.rs@v0.15.1:520-567`).
- Token: an **existing** token file must be a regular file without group or other permission bits (Unix), else `cannot configure control authentication`, exit 2 (#5459; `photocraft/crates/automation/src/security.rs@v0.15.1:146-162`); the token is accepted in any letter case (#6476; `:185-191`, `:214-221`).
- A connection must `auth` within **10 s** of connecting (#5229; `photocraft/crates/automation/src/security.rs@v0.15.1:24-27`); a second `auth` gets `already authenticated` and the connection stays (#3723; `:129-139`).
- Two timeouts: `timeout: not run — …` (never started, safe to send again) and `timeout: no reply in 60s — …` (may still be carried out) (#4256; `photocraft/crates/ui-egui/src/control.rs@v0.15.1:52-70`; `photocraft/docs/control-protocol.md@v0.15.1:41`).
- Paths are checked with capabilities (`cap-std`): a symbolic link out of a root is refused (`photocraft/crates/automation/src/workspace.rs@v0.15.1:1-35`, `:699-710`).
- `engine.commands` rows also have `disabledReason`, `needsDocument` and `keywords` (#3740, #3664; `photocraft/docs/control-protocol.md@v0.15.1:185-208`); `ui.set` takes 38 fields (`photocraft/crates/ui-egui/src/control.rs@v0.15.1:136`); `ui.pointer`, `ui.click`, `ui.move`, `ui.key` and `ui.screenshot` refuse unknown fields and wrong values before acting (#2656).
- Camera Raw: `ui.demosaic` (`ahd|mhc|bilinear`, only while a raw file opens) and the preference `rawDefaults.demosaic` (#7417; `photocraft/docs/control-protocol.md@v0.15.1:478`, `:489-502`).
- Recovery in the per-user folder is `%LOCALAPPDATA%\Photocraft\Recovery` (Windows) or `$XDG_STATE_HOME/photocraft/Recovery` (Linux); with `PHOTOCRAFT_CONFIG_DIR` it stays in `<dir>/Recovery` (#5648, #6612; `photocraft/apps/photocraft/src/app_dirs.rs@v0.15.1:71-110`).
- Unchanged: 16 connections, 30 s idle timeout, 1 MiB request line, 8 MiB response, 60 s deadline (`photocraft/crates/automation/src/security.rs@v0.15.1:17-23`; `photocraft/crates/ui-egui/src/control.rs@v0.15.1:49`).

**Document commands**
- `app.save {path?, tgaBits?, ddsCompression?, ddsMipmaps?, quality?, jpegFormat?, wait?}`: JPEG `quality` 0–12 and `jpegFormat` `baseline|optimized|progressive`, never a dialog (#7883; `photocraft/docs/control-protocol.md@v0.15.1:93`; `photocraft/crates/ui-egui/src/control.rs@v0.15.1:1321-1327`). Linked smart objects go into PSD/PSB **as pixels**, because only the target file is granted (#8680; `photocraft/crates/ui-egui/src/lib.rs@v0.15.1:2131-2133`).
- `document.pixel` and `document.sampleColor` return four numbers 0..1, no longer 0..255 (#3775; `photocraft/docs/control-protocol.md@v0.15.1:60`, `:122`).
- New: `channel.options {channel: index|name|"quickMask"|"mask", …}` (on `"mask"` it writes the mask overlay colour to the preferences, without undo) (#5644; `photocraft/docs/control-protocol.md@v0.15.1:111`); `layer.list`, `document.recent.list`/`.add`, `actions.toggle`, `window.panel.*` (`:114`, `:123-128`, `:139`, `:603-673`); the user contour library `layer.layerStyle.contours.*` (§ Risky actions below).
- #8680 (0.14.0): stricter folder checks for exporting data sets; re-rendering a linked file that needs a disk read stays refused (`photocraft/docs/control-protocol.md@v0.15.1:170-173`; [PR](https://github.com/storytold/photocraft/pull/8680)).
- The filter now also refuses the path forms of `layer.layerStyle.contours.load/save`, `actions.save`, `swatches.import/export` and `edit.keyboardShortcuts` (`photocraft/crates/automation/src/workspace.rs@v0.15.1:393-412`); `prefs.set` also refuses `fileHandling` and `fileHandling.lutFolder` (#6558; `:383-391`).
- Headless `serve`: `doc.place`, `doc.exportLayers`, `doc.exportDataSets`, `doc.importDataSets` (#3215, #3230, #7026; `photocraft/docs/control-protocol.md@v0.15.1:380-395`).

**Risky actions**
- Unchanged: `app.quit` quits **without asking** (`photocraft/crates/ui-egui/src/control.rs@v0.15.1:1328-1332`); `engine.execute` with `file.close`/`file.closeAll`/`file.closeOthers` does not ask (`:446-453`; `photocraft/crates/ui-egui/src/lib.rs@v0.15.1:1252-1270`); `app.save {path}` and `ui.screenshot {path}` still **silently replace** an existing file (`photocraft/crates/ui-egui/src/lib.rs@v0.15.1:2122-2150`; `photocraft/crates/automation/src/workspace.rs@v0.15.1:72-123`).
- **Changed:** the unsaved-changes prompt (through `ui.menu.invoke`) is now in `ui.inspect.dialogs` as `{"id": "discard", "kind": "unsavedChanges", …}` and is answered with `ui.dialog.confirm {"dialog": "discard", "choice": "save"|"dontSave"|"cancel"}` or `ui.dialog.cancel` (#4920, #4924; `photocraft/crates/ui-egui/src/control.rs@v0.15.1:935-952`; `photocraft/crates/ui-egui/src/discard_ui.rs@v0.15.1:346-364`; `photocraft/docs/control-protocol.md@v0.15.1:69`). `choice: "dontSave"` closes without saving; CraftCrew's policy treats that call as risky (§ How the permission policy looks at parameters). The pending command passes the filter first, so for quitting (`file.exit`) and `file.revert` only `cancel` works from automation (read in the code, not run).
- **New replace prompt `__replaceSaved`** (#7051): the interactive save dialog asks before writing over a file when PhotoCraft added or lowercased the extension and a file of that name exists; `ui.dialog.confirm` writes over it, `ui.dialog.cancel` stops (`photocraft/docs/control-protocol.md@v0.15.1:70`). `app.save {path}` does **not** go through it.
- #8680: `ui.dialog.set` and `ui.dialog.open` refuse to add the fields `__export`, `__replaceSaved` and `__diskChanged` (`` `…` is set only by the dialog it belongs to ``), and a dialog that writes files is judged as the file command it stands for (`photocraft/crates/ui-egui/src/control.rs@v0.15.1:903-907`, `:963-967`, `:2700-2740`).
- New way to close the app: `ui.gpu.simulateLoss {destroy: true}` destroys the GPU device; PhotoCraft saves unsaved documents to Recovery and **closes** (risky for CraftCrew's policy, as quitting) (#3438, #6464; `photocraft/crates/ui-egui/src/control.rs@v0.15.1:23-27`, `:1235-1240`; `photocraft/docs/control-protocol.md@v0.15.1:88`).
- New permanent profile changes: `edit.keyboardShortcuts` also edits saved shortcut sets (`useSet`, `saveSet`, `deleteSet`, `sets`) (`photocraft/docs/control-protocol.md@v0.15.1:235`); `channel.options {channel: "mask"}`; `actions.delete {action, step?}` can delete one step (`:138`). The user contour library is in the preferences: `layer.layerStyle.contours.delete`, `.load {mode: "replace"}` (§ Risky actions below).
- Headless `doc.exportLayers` refuses an existing file; `doc.exportDataSets` refuses colliding names before writing (`photocraft/crates/automation/src/server.rs@v0.15.1:639-641`, `:669-671`).

**`photocraft-cli mcp`**
- 25 tools (21 in 0.7.0); new `doc_place`, `doc_export_layers`, `doc_export_data_sets`, `doc_import_data_sets`. In bridge mode they send `file.*` commands the desktop filter refuses, so in practice they work headless only (`photocraft/crates/automation/src/server.rs@v0.15.1:612-711`; checked with photocraft-cli 0.15.1 `tools/list`, 2026-10-24).
- Hints: read-only `command_list`, `doc_inspect`, `session_list`, `render_preview`, `doc_render_preview`, `ui_inspect`, `ui_screenshot`; not destructive `doc_new`, `doc_open`, `doc_place`; everything else destructive, **including `jobs_list`** (`photocraft/crates/automation/src/server/conventions.rs@v0.15.1:15-21`).
- A stdio line that is not UTF-8 or not JSON gets `{"error": {"code": -32700, …}, "id": null}` and the session goes on; before, it ended the session (#8318; checked with photocraft-cli 0.15.1, 2026-10-24).
- **What CraftCrew offers a task that works in the window** (`craftcrew_craft::capabilities::tools_for_window`): not `doc_place`, `doc_select`, `doc_close`, `doc_export_layers` and `doc_replace_smart_object` (in the task history every call of them with the window failed: 67, 21, 7, 2 and 2), and `doc_save` / `doc_export` without `format`, `quality`, `tiffLayers`, `dpxBits` and `index`. Called anyway, the hub sends nothing and says what works instead (placing: `transfer` with `from_file` and `as: "place"`). A headless task gets the server's whole list, and the stored list (`capabilities.tools_json`) is whole too.
- Bridge `doc_save` forwards `path`, `tgaBits`, `ddsCompression`, `ddsMipmaps`; `format`, `quality`, `tiffLayers`, `dpxBits` and `index` need headless mode (`photocraft/crates/automation/src/server.rs@v0.15.1:1000-1047`). Bridge reconnects after 25 s idle, waits 55 s for a call, and repeats only reads (#2507; `photocraft/crates/automation/src/bridge.rs@v0.15.1:26-31`, `:129-141`).
- `mcp` flags unchanged: headless by default, `--bridge` with a token, no `--connect` (checked with photocraft-cli 0.15.1 --help, 2026-10-24).

**Releases**
- `v0.15.1` (2026-10-23) has the DMG, the CLI zip and `SHA256SUMS.txt`, and the Linux and Windows packages (§ How CraftCrew checks official releases); FreeBSD is x86_64 only since 0.13.0 ([v0.13.0](https://github.com/storytold/photocraft/releases/tag/v0.13.0)); Linux also `.pkg.tar.zst` and riscv64 `.deb`/`.rpm` (asset list of v0.15.1).

**Notes**
- `docs/control-protocol.md` still says `app.save` refuses absolute paths; the code accepts one inside the write root (`photocraft/docs/control-protocol.md@v0.15.1:93`; `photocraft/crates/automation/src/workspace.rs@v0.15.1:174-189`).
- The documentation shows the unsaved-changes prompt (`:69`) but not that `app.quit` and `engine.execute file.close*` skip it (`:93-99`).

### Since 0.15.1 (refreshed for 0.23.1, 2026-12-08, from the stored lists and `--help`)

Installed now: **0.23.1** (`CFBundleShortVersionString` of `/Applications/PhotoCraft.app`, read with `plutil` on 2026-12-08; `~/.craftcrew/bin/photocraft/0.23.1/photocraft-cli --version` says `photocraft-cli 0.23.1 (45066c482, 2026-11-12)`). Versions CraftCrew stored in between: 0.16.0, 0.17.0, 0.18.0, 0.19.0, 0.20.1, 0.20.2, 0.21.0, 0.22.0.

Sources of this part, and only these: **list 0.15.1** and **list 0.23.1** are the app's `engine.commands` as CraftCrew stored them (table `capabilities` of `~/.craftcrew/craftcrew.db`; both read from the running app, on 2026-10-24 and 2026-11-13), **tools** the official MCP tool lists stored with them, and **help** the text of `photocraft-cli --help` and `photocraft-cli <subcommand> --help` of `~/.craftcrew/bin/photocraft/<version>/`. A claim below is what a command's own parameter text or the help says. The repo and GitHub were not read: the window's launch flags, the token, the connection limits and the release packages are as the part above and the sections below describe them for 0.15.1, not checked again.

**Command list** (list 0.15.1 → list 0.23.1)
- 935 → 1,009 commands: 74 added, none removed, the parameter text of 161 changed, 13 labels changed (`filter.cameraRaw` is now "RAW Develop Filter…", `edit.preferences.rawDefaults` "RAW Defaults…", `layer.smartObjects.convertToEmbedded` "Embed Linked").
- Added: `type.*` 33 (`type.openType.numerals.*` 9, `type.openType.stylisticSets.set1`–`set20`, `type.setPathPlacement`, `type.fillPath`, `type.font.favorite`, `type.font.library`); `layer.*` 12 (`layer.frame.set` / `.info` / `.convert` / `.setContent` / `.fit`, `layer.smartObjects.exportSvg` / `.updateSvg` / `.updateVectorSource` / `.resetTransform` / `.embedAllLinked`, `layer.layerMask.moveTo`, `layer.copyCSS`); `actions.*` 9 (`actions.menuItem`, `.insertMenuItem`, `.insertPath`, `.allowToolRecording`, `.recordAgain`, `.duplicate`, `.newSet`, `.setHistory`, `.setPlayback`); `path.*` 6 (`path.addToSelection`, `.subtractFromSelection`, `.intersectWithSelection`, `.toShape`, `.mergeShapeComponents`, `.setOperation`); `brush.mixer.*` 4, `paint.mixerLoad`, `paint.artHistoryBrush`; `style.presets.importAsl` / `.exportAsl`, `shape.presets.importCsh`; `file.openAsSmartObject`, `file.approveMemory`; `history.options`, `help.checkForUpdates`, `updates.status`.
- **Changed defaults and parameters the skills use:** `select.subject`'s `sampleAllLayers` is now **`false`** by default (list 0.15.1: `true`): it "samples the selected layer; the composite when no pixel layer is selected". `layer.copyToDocument` has `selectionOnly`; `history.newSnapshot` has `replaceExisting`; `layerComp.apply` also takes `{index}`, `{id}` and `{ordinal}`; `image.imageSize` has `units` (`px` or `pt`) and `scaleStyles`; `paint.remove` and `paint.spotHealing` have `smoothing` and the target `filterMask`, and `paint.remove` takes strokes with their own size, hardness and spacing; `document.sampleColor` has `zoom`; `image.crop` crops to the selection's bounds without `x`/`y`/`width`/`height`; `file.new` has `artboard`.

**Document commands**
- The 12 engine commands this section's "Document commands" names are in list 0.23.1 (`file.open`, `file.save`, `file.saveAs` and `file.exit` are in neither list: they are the window's menu commands). Whether the automation filter still refuses the commands that table marks as refused cannot be read from a command list. Changed texts: `file.close` now has `save: "discard"|"ask"|false`, default `discard` ("ask refuses to close a changed document in headless playback"); `file.openAs`, `file.placeEmbedded` and `file.placeLinked` have `approveHighMemory`, the two place commands also `frame`; `file.saveACopy` has `tiffTransparency`, `tiffPyramid`, `maximizeCompatibility`, `pdfSpotPlates`, `pcraftFullComposite`; `document.activate` takes a zero-based tab index or `{index}` in one-based opening order.
- New: `file.openAsSmartObject {path, confirmDamage?}` "opens the file as a new untitled document … holding one embedded smart object layer named after the file"; `file.approveMemory {id, approve?, background?}` ("Approve High Memory PSD Import"), next to the `approveHighMemory` parameter ("explicitly approve high memory usage").
- Exports: `file.export.saveForWebLegacy` also writes `webp` (`lossless`) and takes `folder`; `file.export.layersToFiles` has `trim`; `file.automate.batch` has `action`, `set`, `source: "folder"|"open"`, `errorLog`, `suppressOpenOptions`, `suppressWarnings`.

**Risky actions** (for the policy; § Risky actions below is not changed here)
- All 16 commands of § Risky actions are in list 0.23.1; the text of one changed (`file.close`, above: without `save` it still discards).
- New commands that replace or write: `style.presets.importAsl {path | data, group?, replace: bool = true}` replaces a style group of the same name (built-in groups are never replaced); `style.presets.exportAsl {path?}` writes an `.asl` file (without `path` the bytes come back); `layer.smartObjects.updateSvg` and `.updateVectorSource` change a smart object's contents; `layer.smartObjects.embedAllLinked` embeds every linked smart object in one history step. `shape.presets.importCsh` "never replaces existing presets".

**`photocraft-cli`** (help 0.15.1 → help 0.23.1)
- The same eight subcommands: `convert`, `info`, `run`, `batch`, `droplet`, `commands`, `mcp`, `serve`. `--help` now prints only their list; each has its own `photocraft-cli <subcommand> --help` (help 0.15.1 printed one text for all).
- `mcp`: `--bridge <127.0.0.1:PORT>` ("a bare port means 127.0.0.1:<PORT>", also from `PHOTOCRAFT_CONTROL_PORT`), `--control-token`, `--control-token-file` ("a server creates it when missing"), `--automation-read-root <DIR>` ("repeat for more roots"), `--automation-write-root <DIR>`, and new `--gpu` / `--no-gpu`. "Bridge: set the roots on the desktop app; root flags are refused. The token flags require --bridge (or PHOTOCRAFT_CONTROL_PORT)." Still no `--connect`.
- Flags the help of 0.15.1 did not have: `--approve-high-memory`, `--gpu`, `--no-gpu`, `--tiff-transparency <on|off>`, `--tiff-pyramid`, `--pcraft-full-composite`, `--no-maximize-compatibility`, `--metadata <none|all>` (`run`, `convert`, `batch`); `--pdf-dpi`, `--pdf-editable`, `--pdf-pages` (`convert`); `--error-log`, `--naming`, `--recursive`, `--start-serial`, `--stop-on-error` (`batch`).
- Official MCP tools: 25 → 26 (tools 0.15.1 → tools 0.23.1); the new one is `doc_replace_smart_object {layer?, path, index?}`, which replaces a smart object's contents with a file beneath the read root. No tool was removed.

### Package (macOS)

- `.app`: `PhotoCraft.app` (`photocraft/packaging/macos/package.sh:42`). The executable is `Contents/MacOS/PhotoCraft`: `CFBundleExecutable` = `PhotoCraft` (`photocraft/packaging/macos/Info.plist.in:13-14`), into which the `photocraft` binary is copied (`photocraft/packaging/macos/package.sh:102-104`). `CFBundleName` and `CFBundleDisplayName` are `PhotoCraft` (`photocraft/packaging/macos/Info.plist.in:9-12`), and the minimum macOS is 11.0 (`:37-38`).
- Bundle id: `ai.storyteller.photocraft` (`photocraft/packaging/macos/Info.plist.in:15-16`; the same `APP_ID` in `photocraft/apps/photocraft/src/main.rs:55`).
- Version in the bundle: `CFBundleShortVersionString`, `PhotoCraftVersion` and `PhotoCraftBuildCommit` (`photocraft/packaging/macos/Info.plist.in:23-30`). `photocraft --version` prints `photocraft <version>` (`photocraft/apps/photocraft/src/main.rs:181-184`).
- `-cli` in the `.app`: **none**; "the only nested code is the main executable" (`photocraft/packaging/macos/package.sh:102-105`, `:117-118`).
  - The CLI is a separate zip with a `photocraft-cli-<ver>-macos-<arch>/` folder containing `photocraft-cli` and README/LICENSE (`photocraft/packaging/macos/package.sh:157-168`; `photocraft/packaging/env.sh:48-54`).
  - The CLI is signed as `ai.storyteller.photocraft-cli` (`photocraft/packaging/macos/package.sh:165`).

### Control channel

**Enabling**
- Flag `--control <port>` or env `PHOTOCRAFT_CONTROL_PORT`; the flag takes precedence (`photocraft/apps/photocraft/src/main.rs:142-149`, `:161-170`).
- **There is no default port**: without the flag and env the server doesn't start (`photocraft/apps/photocraft/src/main.rs:239`, `:263-265`). `7878` is only an example in the docs (`photocraft/docs/control-protocol.md:14`).
- Listens only on `127.0.0.1:<port>` (`photocraft/apps/photocraft/src/control_server.rs:20`; `photocraft/docs/control-protocol.md:11`).
- Invalid port: a message on stderr and exit code 2 (`photocraft/apps/photocraft/src/main.rs:96-107`, `:192-200`).
- If the bind fails (e.g. the port is taken), the app starts **without** the channel and prints `photocraft: control server failed to bind 127.0.0.1:<port>: …` to stderr (`photocraft/apps/photocraft/src/control_server.rs:20-25`).
- Readiness is reported on stderr: `photocraft: control server listening on 127.0.0.1:<port>` (`photocraft/apps/photocraft/src/control_server.rs:27`).
- Port `0` is accepted, but the log then prints `:0`, not the actual port (`photocraft/apps/photocraft/src/main.rs:124`).
- Other flags: `--control-token`, `--control-token-file`, `--automation-read-root`, `--automation-write-root`, `--safe-gpu`, `--in-window-menus`, `--version` and positional files (`photocraft/apps/photocraft/src/main.rs:1-16`, `:161-190`).

**Token** (the only app that requires one)
- Sources:
  - the flags `--control-token <64 hex>` and `--control-token-file <path>`;
  - the env `PHOTOCRAFT_CONTROL_TOKEN` and `PHOTOCRAFT_CONTROL_TOKEN_FILE`.

  For the same kind, the flag takes precedence over the env (`photocraft/crates/automation/src/security.rs:234-238`; `photocraft/apps/photocraft/src/main.rs:171-176`, `:240`).
- A token and a file together are an error, including a mix of env and flag: `use either a control token or a control token file, not both`, exit code 2 (`photocraft/crates/automation/src/security.rs:146-148`; `photocraft/apps/photocraft/src/main.rs:241-247`).
- Format: exactly 64 hex characters, 256 bits (`photocraft/crates/automation/src/security.rs:25-26`, `:88-93`).
- File (`photocraft/crates/automation/src/security.rs:121-171`; `photocraft/docs/control-protocol.md:18`):
  - the contents are `trim()`-med, so a trailing `\n` is fine;
  - if the file doesn't exist, the app **creates it itself** (`create_dir_all` for the folder, `create_new`, mode `0600`) and writes `<token>\n`;
  - an existing file is reused;
  - invalid contents give `cannot configure control authentication`, exit code 2 (`photocraft/apps/photocraft/src/main.rs:241-247`).
- Without a token and without a file, a new token is generated and **printed to stderr in plain text**: `photocraft: control token: <token>`. With a file, only the path is printed (`photocraft/apps/photocraft/src/main.rs:248-254`).
- The first request on **every** connection must be `{"id":"auth","method":"auth","params":{"token":"<64 hex>"}}`. The response is `{"id":"auth","ok":true,"result":{"authenticated":true}}` (`photocraft/crates/automation/src/security.rs:14-15`, `:104-119`; `photocraft/docs/control-protocol.md:20-24`).
- Without auth, with a wrong token or a wrong method, `{"id":<id or null>,"ok":false,"error":"authentication required"}` arrives and the server closes the connection (`photocraft/apps/photocraft/src/control_server.rs:74-81`).
- The token is sent in **lowercase**: the server lowercases it and compares byte by byte (`photocraft/crates/automation/src/security.rs:96-101`, `:151`, `:158`). The MCP bridge does this itself (`photocraft/crates/automation/src/bridge.rs:58`).

**Automation roots**
- Set with the flags `--automation-read-root <dir>` and `--automation-write-root <dir>` or with the env `PHOTOCRAFT_AUTOMATION_READ_ROOT` and `PHOTOCRAFT_AUTOMATION_WRITE_ROOT`. The env applies only to the desktop app, not to `photocraft-cli mcp`/`serve` (`photocraft/apps/photocraft/src/main.rs:152-153`, `:177-178`; `photocraft/apps/photocraft-cli/src/lib.rs:231-234`; `photocraft/docs/control-protocol.md:281-286`).
- Without roots all file access is **closed** ("fails closed", `photocraft/crates/automation/src/workspace.rs:38-43`).
- A root must exist; otherwise `photocraft: cannot configure automation workspace: …` and exit code 2 (`photocraft/crates/automation/src/workspace.rs:111-122`; `photocraft/apps/photocraft/src/main.rs:255-261`).
- `app.open` reads only under the read root, and `app.save` and `ui.screenshot {path}` write only under the write root (`photocraft/crates/ui-egui/src/control.rs:1129-1131`, `:1254-1257`; `photocraft/crates/ui-egui/src/lib.rs:1381-1384`).
- Paths:
  - accepted are a relative path with `/` or an absolute one that **textually** starts with the root; symlinks are not resolved (`photocraft/crates/automation/src/workspace.rs:118-145`);
  - rejected are empty paths, `\`, `:`, `.`, `..`, empty components, components ending with a dot or a space, and Windows device names (`photocraft/crates/automation/src/workspace.rs:147-185`);
  - the output file's folder must exist (`photocraft/crates/automation/src/workspace.rs:78-80`).
- The command filter is always on with the control channel (`authorize_desktop_engine_command`, `photocraft/apps/photocraft/src/services.rs:341-347`); see Risky actions.

**Isolated profile**
- Env `PHOTOCRAFT_CONFIG_DIR`, no flag. An empty value doesn't count, and a set one takes precedence over portable mode and the system folder (`photocraft/apps/photocraft/src/app_dirs.rs:4-11`, `:64-67`).
- The folder covers `preferences.json` (with the recent files list `fileHandling.recentFiles`, `photocraft/crates/ui-egui/src/lib.rs:1018`), `ui.ron`, `Presets/` (brushes, `actions.json`), `Recovery/` (autosave and recovery), `logs/photocraft.log` and the GPU marker (`photocraft/apps/photocraft/src/services.rs:161-180`; `photocraft/apps/photocraft/src/main.rs:91`, `:204-205`, `:302-305`; `photocraft/docs/control-protocol.md:196-216`).
- The default is `~/Library/Application Support/Photocraft` (`photocraft/apps/photocraft/src/app_dirs.rs:87-88`).

**Format**
- JSON lines with the same `id` in the response (`photocraft/docs/control-protocol.md:26-37`; `photocraft/crates/ui-egui/src/control.rs:133-138`; `photocraft/apps/photocraft/src/control_server.rs:82-99`):
  - request `{"id":1,"method":"ui.inspect","params":{}}`;
  - success `{"id":1,"ok":true,"result":{…}}`;
  - error `{"id":2,"ok":false,"error":"<text>"}`.
- `params` defaults to `{}`.
- There are no numeric codes; an error is just text. Typical messages:
  - `authentication required` (`photocraft/crates/automation/src/security.rs:108`, `:117`);
  - `connection limit reached`, `request exceeds 1048576 bytes` and `bad JSON: …`; for bad JSON the `id` is `null` and the connection stays open (`photocraft/apps/photocraft/src/control_server.rs:34`, `:61-70`, `:101`);
  - ``unknown method `x` `` (`photocraft/crates/ui-egui/src/control.rs:1157`);
  - `timeout: no reply in 60s — …` (`photocraft/crates/ui-egui/src/control.rs:52-57`);
  - `response exceeds 8388608 bytes; operation may have completed` (`photocraft/crates/automation/src/budgets.rs:88`);
  - ``automation command `…` uses ambient filesystem paths and is disabled; …`` (`photocraft/crates/automation/src/workspace.rs:356-358`);
  - `automation path rejected: <reason>: …` (`photocraft/crates/automation/src/workspace.rs:187-189`);
  - `menu command is unavailable while a modal dialog is open` (`photocraft/crates/ui-egui/src/control.rs:361`).

**Connection limits**

| limit | value and consequence | source |
|---|---|---|
| connections | 16; the seventeenth gets `{"id":null,"ok":false,"error":"connection limit reached"}` and is closed | `photocraft/crates/automation/src/security.rs:18-19`; `photocraft/apps/photocraft/src/control_server.rs:29-36` |
| idle connection | **30 s** read/write timeout on the socket, even before auth; then the connection is closed without a message | `photocraft/crates/automation/src/security.rs:22-23`, `:227-231`; `photocraft/apps/photocraft/src/control_server.rs:50`, `:59-60`; `photocraft/docs/control-protocol.md:244`, `:340` |
| response deadline | 60 s. A request still queued after the deadline is refused before execution; work already started is not interrupted; the connection stays open | `photocraft/crates/ui-egui/src/control.rs:46-57`; `photocraft/crates/ui-egui/src/lib.rs:1389-1396`; `photocraft/apps/photocraft/src/control_server.rs:87-95`; `photocraft/docs/control-protocol.md:39` |
| request line | 1 MiB including `\n`. A larger line gets an error and closes the connection, as does invalid UTF-8 | `photocraft/crates/automation/src/security.rs:16-17`, `:41-55`; `photocraft/apps/photocraft/src/control_server.rs:59-70` |
| response | 8 MiB. A larger one becomes an error with the same `id` ("operation may have completed"), and the connection keeps working | `photocraft/crates/automation/src/budgets.rs:13`, `:81-90` |
| other | `ui.click` `count` at most 256; a batch in headless/MCP mode at most 256 steps | `photocraft/docs/control-protocol.md:68`; `photocraft/crates/automation/src/security.rs:20-21` |

**Methods** (desktop; dispatcher: `photocraft/crates/ui-egui/src/control.rs:325-1158`)

| method | group | description | source |
|---|---|---|---|
| `ui.inspect` | read | the whole UI state: `dialogs`, `jobs`, `notices`, `session`, `document`, `kysOffer`… | `photocraft/crates/ui-egui/src/control.rs:398`, `:1162-1230`; `photocraft/docs/control-protocol.md:47` |
| `ui.menu.list` | read | menu tree | `photocraft/crates/ui-egui/src/control.rs:397` |
| `engine.commands` | read | command registry with `enabled` | `photocraft/crates/ui-egui/src/control.rs:376` |
| `ui.screenshot {path?, focus?}` | read | PNG of the main window. Without `path` returns `{base64,mime,width,height}`; `path` must be under the write root; `focus` defaults to `true` and raises the window | `photocraft/crates/ui-egui/src/control.rs:1089-1105`, `:1233-1262` |
| `engine.execute {command\|id, params?, wait?}` | edit | a command programmatically, without dialogs; `id` is an alias | `photocraft/crates/ui-egui/src/control.rs:347-375`; `photocraft/docs/control-protocol.md:45` |
| `ui.menu.invoke {id, params?, wait?}` | edit / UI | like a menu click: may open a dialog and the unsaved-changes prompt | `photocraft/crates/ui-egui/src/control.rs:347-375`; `photocraft/crates/ui-egui/src/menus.rs:145-160` |
| `app.open {path}` | edit | opens a file under the read root → `{path,name,warnings}` | `photocraft/crates/ui-egui/src/control.rs:1106-1144` |
| `app.save {path?, tgaBits?, wait?}` | edit | saves or exports the active document under the write root, format by extension | `photocraft/crates/ui-egui/src/control.rs:1145-1151`; `photocraft/crates/ui-egui/src/lib.rs:1359-1387` |
| `ui.set {…}` | UI | 33 allowed fields; an unknown field is an error | `photocraft/crates/ui-egui/src/control.rs:92-126`, `:399` |
| `ui.dialog.open`, `.set`, `.confirm`, `.apply`, `.cancel` | UI | dialogs | `photocraft/crates/ui-egui/src/control.rs:711`, `:810`, `:821`, `:841`; `photocraft/docs/control-protocol.md:57-64` |
| `ui.window.open {document?}`, `ui.window.close {window}` | UI | additional document windows | `photocraft/crates/ui-egui/src/control.rs:848`, `:856` |
| `ui.pointer`, `ui.click`, `ui.move`, `ui.key`, `ui.type`, `ui.context.choose {id}` | UI | synthetic input | `photocraft/crates/ui-egui/src/control.rs:331`, `:862`, `:1004`, `:1035`, `:1053` |
| `ui.resize`, `ui.focus`, `ui.gpu.simulateLoss` | UI | window, focus, GPU loss test | `photocraft/crates/ui-egui/src/control.rs:1059`, `:1064`, `:1082` |
| `jobs.list`, `jobs.cancel {job?}` | jobs | background jobs. `wait: false` on `engine.execute`, `ui.menu.invoke`, `ui.dialog.confirm` and `app.save` immediately returns `{job, pending: true}` | `photocraft/crates/ui-egui/src/control.rs:263-280`, `:378-396`; `photocraft/docs/control-protocol.md:166` |
| `auth {token}` | other | only as the first request | `photocraft/crates/automation/src/security.rs:14-15` |
| `app.quit` | other | quits the app (see Risky actions) | `photocraft/crates/ui-egui/src/control.rs:1152-1156` |

The desktop app has **no** `methods`, `session.list`, `doc.*` or `batch`; those are methods of the headless server `photocraft-cli serve` (`photocraft/crates/automation/src/rpc.rs:33-48`).

### Document commands

| action | desktop channel | headless `serve` / MCP | source |
|---|---|---|---|
| open | `app.open {path}`; `file.open` and `file.openAs` are refused by the filter | `doc.open {path}` / `doc_open` (the bridge sends `app.open`) | `photocraft/crates/ui-egui/src/control.rs:1106`; `photocraft/crates/automation/src/workspace.rs:217-235`; `photocraft/crates/automation/src/rpc.rs:94-97`; `photocraft/crates/automation/src/server.rs:510-520` |
| new document | `engine.execute {"command":"file.new","params":{width,height,mode,depth,background,backgroundColor,resolution,name}}` → `{document:i}`, without a dialog. `ui.menu.invoke {id:"file.new"}` without params opens a dialog | `doc.new` / `doc_new` | `photocraft/crates/engine/src/commands.rs:342-386`; `photocraft/crates/ui-egui/src/menus.rs:282-286`; `photocraft/crates/automation/src/server.rs:522-544` |
| export | `app.save {path:"x.<ext>"}`, format by extension; the desktop app has no `format` or `quality` | `doc.save {path?,format?,quality?,index?,tiffLayers?,tgaBits?}` / `doc_save`; `doc_export` requires `path`. In bridge mode `format`, `quality`, `tiffLayers` and `index` are an error | `photocraft/crates/automation/src/rpc.rs:99-110`; `photocraft/crates/automation/src/server.rs:546-558`, `:806-855` |
| export formats | `pcraft`, `psd`, `psb`, `ora`, `png`/`apng`, `jpg`/`jpeg`/`jpe`/`jfif`, `tif`/`tiff`, `webp`, `gif`, `bmp`/`dib`, `tga`/`icb`/`vda`/`vst`, `ico`, `pnm`/`pbm`/`pgm`/`ppm`/`pam`/`pfm`, `qoi`, `exr`, `hdr`, `avif`. Not working: `heic`/`heif` ("encoding is not available"), `pdn` (import only) and Affinity | same | `photocraft/crates/io/src/lib.rs:298-333`; `photocraft/crates/codecs/src/format.rs:127-142`; `photocraft/crates/codecs/src/lib.rs:200-209` |
| refused exports | `file.saveACopy`, all `file.export.*` except `file.export.exportPreferences`, `layer.exportAs {path}`, `layer.quickExportAsPng {path}` | — | `photocraft/crates/automation/src/workspace.rs:218-235`, `:289-307` |
| import / place | `file.placeEmbedded {path,scale?,fit?,smartObject?,center?}` and `file.placeLinked {path,scale?,fit?,center?}` exist, but automation **refuses** them, as well as `file.import.*`. A replacement that works through the roots **does not exist** | — | `photocraft/crates/engine/src/file_cmds.rs:1376-1393`; `photocraft/crates/automation/src/workspace.rs:217-235`; `photocraft/docs/control-protocol.md:147` |
| save | `app.save {}` without a path writes only back to its own PSD/PSB/`.pcraft`, otherwise the error ``pass `path`…``. `app.save {path}` works like Save As. `file.save` and `file.saveAs` are refused | `doc.save`: a layered save gives `dirty:false`, a flat export leaves the document modified | `photocraft/crates/ui-egui/src/lib.rs:1360-1365`; `photocraft/docs/control-protocol.md:78`, `:314` |
| close | `engine.execute` with `file.close {document?}`, `file.closeAll {}` or `file.closeOthers {document?}`. Activation: `document.activate {document}` or `ui.menu.invoke {id:"window.document.<i>"}`. `file.revert` is refused | `doc.close {index?}` / `doc_close` (headless only, without saving) | `photocraft/crates/engine/src/commands.rs:387-391`, `:928-936`; `photocraft/crates/engine/src/file_cmds.rs:1330-1339`; `photocraft/crates/automation/src/server.rs:612-618` |
| quit | `app.quit`; `file.exit` is refused by the filter both through `engine.execute` and through `ui.menu.invoke` | — | `photocraft/crates/ui-egui/src/control.rs:363-367`, `:1152-1156`; `photocraft/crates/ui-egui/src/menus.rs:38`, `:305-308` |

### Risky actions

**Quitting**
- `app.quit` quits **without asking** and loses unsaved documents: it sets `allow_close = true`, so `guard_window_close` skips the prompt. It only waits for a save already in progress (`photocraft/crates/ui-egui/src/control.rs:1152-1156`; `photocraft/crates/ui-egui/src/discard_ui.rs:111-136`).
- On macOS it quits through AppKit (`photocraft/apps/photocraft/src/main.rs:440-441`).
- The docs don't mention this (`photocraft/docs/control-protocol.md:79`).

**Closing without saving**
- `engine.execute` with `file.close`, `file.closeAll` or `file.closeOthers` bypasses the prompt: modified documents are closed immediately and their jobs cancelled (`photocraft/crates/ui-egui/src/control.rs:371-373`; `photocraft/crates/engine/src/lib.rs:487-505`).
- The same commands through `ui.menu.invoke` open a modal Save / Don't Save / Cancel prompt and return `ok` with `result: null` (`photocraft/crates/ui-egui/src/menus.rs:12-17`, `:145-153`; `photocraft/crates/ui-egui/src/discard_ui.rs:38-45`, `:66-85`, `:255-290`):
  - the prompt is **not visible** in `ui.inspect.dialogs` and can't be driven through `ui.dialog.*`; on macOS it is answered with the S or D keys via `ui.key`. **Changed by 0.15.1:** it is the `discard` dialog, answered with `ui.dialog.confirm {dialog: "discard", choice}` (§ Since 0.7.0);
  - while the prompt is open, `ui.menu.invoke` returns "menu command is unavailable while a modal dialog is open".

**Writing over an existing file**
- `app.save {path}`, `ui.screenshot {path}` and headless `doc.save` / `doc.render {path}` **silently replace** an existing file, atomically (temporary file, fsync, rename), without asking and without `overwrite` (`photocraft/crates/automation/src/workspace.rs:73-108`; `photocraft/crates/ui-egui/src/lib.rs:1357-1358`; `photocraft/docs/mcp.md:26-27`).
- Exception: headless `file.export.renderVideo` refuses existing names (`photocraft/crates/automation/src/workspace.rs:377-389`).

**Deleting**
- There is **no** command for deleting files.
- Only the files of an interrupted video export and the temporary file after a failed write are deleted (`photocraft/crates/automation/src/workspace.rs:95-97`, `:395-413`).
- Saving or closing a document deletes its autosave in `Recovery/` (`photocraft/apps/photocraft/src/services.rs:241-243`).

**Plug-ins**
- `plugin.install {data:"<base64 wasm>", replace?=true}` is **allowed**: sandboxed WebAssembly, only for that process (`photocraft/crates/engine/src/plugin_cmds.rs:143-163`, `:223-281`; `photocraft/docs/plugins.md` § Using plug-ins).
- `plugin.install {path}` and `plugin.reload` are refused (`photocraft/crates/automation/src/workspace.rs:335-346`).
- `plugin.remove {id}` and `plugin.run` are allowed.

**Permanent changes to the user's profile** (`photocraft/docs/control-protocol.md:113-121`, `:180-184`; `photocraft/crates/automation/src/workspace.rs:319-333`)
- `prefs.set`, except for the whole prefs and the sections `colorSettings`, `scriptEvents`, `historyLog`, `plugIns` and `scratchDisks`, which it refuses.
- `prefs.reset` (without `path` resets everything), `edit.keyboardShortcuts {reset:true}`, `actions.delete` and `document.presets.delete`.
- The user contour library of Layer Style › Contour Editor (0.15+): `layer.layerStyle.contours.delete {name}` deletes a saved contour, and `layer.layerStyle.contours.load {mode:"replace"}` replaces them all with the loaded ones (from a `.shc` `path` or base64 `data`; the default `"append"` only adds). The library is a preset set kept in the preferences document, not a file of its own, and these changes are not in a document's history, so they can't be undone (`photocraft` v0.15.1 `crates/engine/src/contour_lib_cmds.rs:5-7`, `:104-142`; `crates/engine/src/presets/mod.rs:19-20`, `:94-95`, `:249-252`). `layer.layerStyle.contours.new` adds one (an edit), `.list` reads, `.save {path}` writes a `.shc` file (writing over a file, as every save).
- `app.open` adds the file to the recent list (`photocraft/crates/ui-egui/src/control.rs:1119`, `:1138`).

**Blocked by the filter**
- OK/Apply in the Preferences dialog (`photocraft/docs/control-protocol.md:62`) and `image.mode.*` on the desktop (`photocraft/crates/automation/src/workspace.rs:270-276`).
- Synthetic input (`ui.click`, `ui.key`) goes through the same filter (`photocraft/crates/ui-egui/src/menus.rs:145-150`; `photocraft/docs/control-protocol.md:156-158`).

### `photocraft-cli mcp`

**Modes**
- Headless is the default: the engine in-process, without a window. Roots are set **only with the flags** `--automation-read-root` and `--automation-write-root`; the env is not read (`photocraft/apps/photocraft-cli/src/lib.rs:231-234`, `:533-541`; `photocraft/docs/development.md:182`, `:185`).
- Bridge: `--bridge <addr>`.
  - The value is required; there is no default address. The host must be `127.0.0.1`, `localhost`, `[::1]` or `::1`; since the desktop app listens only on IPv4, `127.0.0.1:<port>` is used (`photocraft/apps/photocraft-cli/src/lib.rs:117-120`, `:534-539`; `photocraft/crates/automation/src/bridge.rs:46-54`).
  - The token is given as for the desktop app (`--control-token`, `--control-token-file`, `PHOTOCRAFT_CONTROL_TOKEN`, `PHOTOCRAFT_CONTROL_TOKEN_FILE`). The client never generates a token, so the file must exist (`photocraft/crates/automation/src/security.rs:174-190`).
  - The root flags are accepted in bridge mode but have no effect; the desktop process sets the roots (`photocraft/docs/control-protocol.md:285-286`).
  - Connection (`photocraft/crates/automation/src/bridge.rs:22-31`, `:120-187`):
    - one authenticated connection, reopened after 25 s of inactivity;
    - a 55 s deadline per call and 5 s for connecting and auth;
    - only read tools get one automatic retry; edits are never sent twice.
- **`--connect` does not exist**: `unknown flag --connect for mcp`, exit code 2 (`photocraft/apps/photocraft-cli/src/lib.rs:86-91`, `:101-131`, `:189-192`).
- The transport is stdio (`photocraft/apps/photocraft-cli/src/lib.rs:542-543`).

**Other subcommands**
- `convert`, `info`, `run`, `batch`, `droplet`, `commands`, `serve` and `--version`/`help` (`photocraft/apps/photocraft-cli/src/lib.rs:14-53`, `:69-98`).
- `serve` is a headless JSON-lines server on stdio, or with `--port` on 127.0.0.1 with `auth`.
- Exit codes are 0, 1 and 2 (`photocraft/apps/photocraft-cli/src/lib.rs:161`).

**Tools** (21; `photocraft/crates/automation/src/server.rs:497-776`)

| tool | description / in bridge mode |
|---|---|
| `session_list` | open documents (bridge: `ui.inspect`) |
| `doc_open {path}` | bridge: `app.open` |
| `doc_new {width,height,mode,depth,background,name}` | `file.new` |
| `doc_save {path?,format?,quality?,tiffLayers?,tgaBits?,index?}` | bridge: `app.save`, only `path` and `tgaBits` |
| `doc_export` | like `doc_save`, but `path` is required |
| `doc_inspect {index?}` | `document.inspect` |
| `doc_render_preview`, `render_preview {index?, max_side?}` | PNG; with the bridge a window screenshot, and `index` is an error |
| `doc_select {index}`, `doc_close {index?}` | headless only |
| `command_list {filter?, enabled_only?}` | `engine.commands` |
| `command_run {id, params?, wait?}` | `engine.execute` |
| `command_batch {steps:[{id,params?,wait?}], stop_on_error?}` | at most 256 steps |
| `jobs_list`, `jobs_cancel {job?}` | `jobs.list`, `jobs.cancel` |
| `ui_inspect`, `ui_screenshot {max_side?}`, `ui_pointer`, `ui_menu_invoke {id}`, `ui_set {fields}`, `control_call {method, params?}` | bridge only |

- Resources: `photocraft://document` and `photocraft://commands` (`photocraft/crates/automation/src/server/conventions.rs:7-9`; `photocraft/docs/mcp.md:44-46`).
- "Read-only" are `command_list`, `doc_inspect`, `session_list`, `render_preview`, `doc_render_preview`, `ui_inspect` and `ui_screenshot`. The others, except `doc_new` and `doc_open`, are marked as destructive (`photocraft/crates/automation/src/server/conventions.rs:11-24`).
- An unknown argument gives `-32602` (`photocraft/crates/automation/src/server/conventions.rs:39-47`).

### Releases

- **Installed release, checked 2026-10-24:** [`v0.15.1`](https://github.com/storytold/photocraft/releases/tag/v0.15.1) (2026-10-23) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- macOS: `photocraft-<v>-macos-universal.dmg` and `photocraft-cli-<v>-macos-universal.zip` (`photocraft/docs/releasing.md:51`; the template `photocraft-$VERSION-macos-$ARCH.dmg` / `photocraft-cli-$VERSION-macos-$ARCH.zip` in `photocraft/packaging/macos/package.sh:4-5`, `:43-44`).
- The DMG volume is named `PhotoCraft`, without the version (`photocraft/packaging/macos/package.sh:145`).
- Checksums are in `SHA256SUMS.txt`, in the draft release `PhotoCraft v<version>` with the tag `v<version>` (`photocraft/docs/releasing.md:3-6`, `:24-26`).
- Other platforms: Windows `.msi` and `-portable.zip`; Linux `.AppImage`, `.AppImage.zsync`, `.deb`, `.rpm`, `.tar.gz`, `.flatpak`; riscv64 and FreeBSD `.tar.gz`; `photocraft-web-<v>.zip` (`photocraft/docs/releasing.md:52-58`).
- `<v>` comes from `[workspace.package] version` or from `PHOTOCRAFT_VERSION` (`photocraft/packaging/env.sh:15-29`).
- The final names and `SHA256SUMS.txt` are produced by the external workflow `storytold/craft-common-actions/.github/workflows/release.yml@main`, which is not in this repo (`photocraft/.github/workflows/release.yml:21-28`).

### Notes

**Differences between docs and code** (the code wins)
- `photocraft/docs/control-protocol.md:78` says absolute paths are refused, while the code accepts them under the root (`photocraft/crates/automation/src/workspace.rs:124-145`). `photocraft/docs/control-protocol.md:287-289` and `photocraft/docs/mcp.md:9` say the same.
- The comment `photocraft/crates/ui-egui/src/control.rs:29` requires `app.save {path}`, while the code takes optional `path`, `tgaBits` and `wait` (`:1145-1148`).
- `photocraft/docs/development.md:187-193` leaves out the `render_preview` tool (`photocraft/crates/automation/src/server.rs:599-602`).
- The docs don't say that `app.quit` and `engine.execute file.close*` skip the unsaved-changes prompt.

**For CraftCrew**
- `ui.screenshot {path}` writes only under the write root, which is compared textually (`/tmp` is not the same as `/private/tmp`). It is safer to send relative paths or ask for a screenshot without `path`, which returns base64.
- Always use a token **file** and `PHOTOCRAFT_CONFIG_DIR`:
  - without a file the token ends up on stderr;
  - without isolation `app.open` and `prefs.*` change the user's profile.
- Don't leave `PHOTOCRAFT_CONTROL_TOKEN` in the environment alongside `--control-token-file`; that is exit code 2.
- Check readiness by connecting, because a failed bind doesn't stop the app.
- Requests are processed only while the app is drawing frames. When the screen is asleep or the window is fully covered, they all time out (`photocraft/crates/ui-egui/src/control.rs:52-57`).
- `ui.screenshot` takes focus by default; `focus: false` prevents that.
- There is no single-instance lock; a second instance only sees a busy GPU marker (`photocraft/apps/photocraft/src/gpu_startup.rs:376-396`). Each instance needs its own port and its own settings folder. **Changed by 0.15.1:** on Windows and Linux a plain launch hands its files to a running PhotoCraft, but never with `--control` or `PHOTOCRAFT_CONFIG_DIR` (§ Since 0.7.0); macOS still has no lock.
- With a fresh profile, if Photoshop is installed, an offer to import shortcuts may pop up, visible as `kysOffer` in `ui.inspect` (`photocraft/docs/control-protocol.md:184`).
- `app.open` never shows the Camera Raw dialog (`photocraft/docs/control-protocol.md:419`).
- `PHOTOCRAFT_INLINE_JOBS` with any value, even `0`, disables background jobs (`photocraft/apps/photocraft/src/main.rs:358`).

## LightCraft

Repo `lightcraft` HEAD `76b53778` (2026-10-11), version `0.6.0` (`lightcraft/Cargo.toml:5-6`). The packaging scripts take it from there, and `LIGHTCRAFT_VERSION` can override it (`lightcraft/packaging/env.sh:6`, `:24`). Not installed.

### Since 0.6.0 (refreshed for 0.13.0, 2026-10-24)

Installed on 2026-10-24 (now 0.21.1, see the next part): 0.13.0 (`lightcraft/Cargo.toml@v0.13.0:6`; `/Applications/LightCraft.app`). Releases in between: 0.7.1, 0.8.0, 0.9.1, 0.10.0, 0.11.0, 0.12.0, 0.13.0; from 0.11.0 to 0.13.0 the command list is the same apart from `app.export`'s new `fit` (`lightcraft-cli` 0.11.0 and 0.13.0, headless). The rest of this section describes 0.6.0.

**Control channel**
- **An idle connection is closed after 5 minutes** without incoming bytes (0.12.0+): first one line without `id`, `{"ok": false, "error": "control connection idle read timed out; closing the connection"}`, then the close. The documentation says "Reconnect before sending another request after an idle close" (#2027 for #1952; `IDLE_TIMEOUT` in `lightcraft/apps/lightcraft/src/control_server.rs@v0.13.0:67`, set as the read timeout at `:86`, the line at `:180`, written without `id` at `:225`; `lightcraft/docs/control-protocol.md@v0.13.0:20-28`). CraftCrew sees that line before its next request and reconnects (§ How CraftCrew sends requests).
- A request the app has not picked up while it draws no frame for 5 s is refused (`the app drew no frame for 5 s, …`) and never runs later; at the 60 s deadline a request not yet started is dropped, only a running one may still finish (#1070; `lightcraft/apps/lightcraft/src/control_server.rs@v0.13.0:70-79`, `:114-131`; `lightcraft/docs/control-protocol.md@v0.13.0:12-18`).
- Windows: the connection's socket is no longer cloned, so programs LightCraft launches do not inherit it (#1991, 0.12.0; `lightcraft/apps/lightcraft/src/control_server.rs@v0.13.0:80-84`).
- Profile: `LIGHTCRAFT_CONFIG_DIR` first, then a `portable.txt` / `LightCraft.portable` beside the executable (`LightCraftData`); the library still needs `--library` (#1439, 0.8.0; `lightcraft/crates/engine/src/config.rs@v0.13.0:24-27`, `:50-58`).
- The Import album picker has widget ids: `albumPicker:import-album`, `albumPickerFolder:<id>:import-album`, `albumPickerItem:<id>:import-album`, `albumPickerSearch:import-album`, `importAlbum:none|new`, `field:importAlbumName` (#2425, 0.12.0; `lightcraft/docs/control-protocol.md@v0.13.0:296-310`); `ui.inspect` → `loupe` has `pending` and `failed` (`:80`, `:94`). On macOS `ui.key` does not reach the menu's shortcuts; use `ui.menu.invoke` (`:58-62`).
- Unchanged: the methods (`lightcraft/crates/ui-egui/src/control.rs@v0.13.0:200-471`), 16 connections, a 4 MiB line, no token, no automation roots.

**Document commands**
- `app.export {fit: "dimensions"|"widthHeight"}` (#1861, 0.12.0; `lightcraft/crates/engine/src/export.rs@v0.13.0:949`, `:1143`) and `destinationMode: "sameAsOriginal"` with `subfolder`, which writes into each original's folder (`:179-187`, `:979`).
- `crop.set` refuses a crop smaller than the crop tool allows (it used to export 1×1) (#1968, 0.12.0; `lightcraft/crates/engine/src/cmd/develop.rs@v0.13.0:532-540`).
- New: slideshows (`slideshow.layout`, `.overlays`, `.titles`, `.preview`, `.templates.*`, `slideshow.export {format: pdf|jpeg|video, path}` in the background) (#929, 0.9.1; `lightcraft/docs/control-protocol.md@v0.13.0:99-109`), `print.exportPdf {path}` (#1215); `app.openLibrary` and `app.newLibrary` are refused during an import (#1578).

**Risky actions**
- Unchanged: `app.quit` goes through `quitPrompt` (`lightcraft/crates/ui-egui/src/panels/notices.rs@v0.13.0:46-80`, `:130`, `:144-146`); `app.export` with an exact `path` replaces the file, with `dir` `conflict` applies, an original is never replaced (`lightcraft/crates/engine/src/export.rs@v0.13.0:2301-2332`); every command of the list below exists with its condition. `library.import {mode: "move"}` checks the copy before deleting a source (#1581).
- Not in the list below: `slideshow.export`, `slideshow.templates.export`, `print.exportPdf`, `mask.exportEffects`, `preset.export`, `curve.exportPresets`, `keyword.export` write files with `path`; `merge.hdrBatch` and `library.retrySidecars` write next to originals; `slideshow.templates.delete` deletes a template in the profile; `photo.openOriginalInExternal` opens originals in another app (`lightcraft/crates/ui-egui/src/menus.rs@v0.13.0:219-221`; the 0.13.0 command list).

**`lightcraft-cli mcp`**
- **No blind resend** (#1574, 0.8.0): a request is sent again only if it was never written; after a full write a lost reply is "the outcome is unknown and it was not resent". Before each send the socket is checked and a closed one (also after an idle close) replaced (`lightcraft/crates/mcp/src/backend.rs@v0.13.0:70-96`, `:132-170`; `lightcraft/docs/mcp.md@v0.13.0:25-32`).
- `--connect` also takes a bare port (#1255); `export`, `render_photo` and `screenshot` are marked destructive (#2152, 0.11.0; `lightcraft/crates/mcp/src/tools.rs@v0.13.0:373-389`). `lightcraft-cli denoise-serve` listens on `127.0.0.1:7990` by default, the port the CraftCrew app's control channel uses in development (checked with lightcraft-cli 0.13.0 --help, 2026-10-24).

**Releases**
- `v0.13.0` (2026-10-23) has every package CraftCrew uses; FreeBSD x86_64 only since 0.10.0 ([v0.10.0](https://github.com/storytold/lightcraft/releases/tag/v0.10.0)). The release workflow now calls `storytold/craft-common-actions` (#1980, 0.11.0; `lightcraft/.github/workflows/release.yml@v0.13.0:23-29`); `Info.plist` no longer declares a document type (#1993; `lightcraft/packaging/macos/Info.plist.in@v0.13.0:52-56`).

**Notes**
- The idle close is new against this section's "an idle connection is not closed" (§ Connection limits below, corrected there).

### Since 0.13.0 (refreshed for 0.21.1, 2026-12-08, from the stored lists and `--help`)

Installed now: **0.21.1** (`CFBundleShortVersionString` of `/Applications/LightCraft.app`, read with `plutil` on 2026-12-08; `~/.craftcrew/bin/lightcraft/0.21.1/lightcraft-cli --version` says `lightcraft-cli 0.21.1`). Versions CraftCrew stored in between: 0.14.0, 0.15.0, 0.16.0, 0.17.0, 0.18.0, 0.18.1, 0.19.0, 0.20.0.

Sources of this part, and only these: the command lists CraftCrew stored (table `capabilities` of `~/.craftcrew/craftcrew.db`), the official MCP tool lists stored with them (**tools**), and **help**, the text of `lightcraft-cli --help` of `~/.craftcrew/bin/lightcraft/<version>/`. No list of 0.13.0 is stored; the nearest is **list 0.14.0**, read headless on 2026-10-26. **List 0.20.0** was read headless (2026-11-10) and **list 0.21.1** from the running app (2026-11-25). A claim below is what a command's own parameter text or the help says. The repo and GitHub were not read: the window's launch flags, the connection limits and the release packages are as the part above and the sections below describe them for 0.13.0, not checked again.

**Command list**
- **A headless list and the app's list are not the same kind.** The headless lists hold the engine commands, each with its parameter text: 376 in list 0.14.0, 389 in list 0.20.0. The app's list 0.21.1 has 604 entries: 391 with a parameter text and 213 commands of the window without one (menus, dialogs, panels, views; 70 `view.*`, 47 `app.*`, 25 `dialog.*`, 14 `panel.*`, 14 `file.*`).
- **`app.export` shows that difference:** the headless lists give its parameters (`path | dir`, `ids`, `preset`, `format`, `longEdge | shortEdge | width | height | megapixels | percent`, `fit`, `dontEnlarge`, `ppi`, `quality`, `limitKb`, `colorSpace`, `bitDepth`, `sharpen`, `metadata`, `naming`, `conflict: unique|overwrite|skip`, `watermark`, …), the app's list 0.21.1 lists it as the menu command "Export Now" without parameters. It was not removed: the id is in list 0.21.1, although CraftCrew's stored comparison of 0.21.1 with 0.20.0 (`diff_json`) lists it under `removed`. Its default size is unchanged: "default longEdge 3000; longEdge 0 = full size" (list 0.20.0; the same in the official `export` tool of tools 0.21.1).
- Engine commands added since list 0.14.0 (16): `lensBlur.findSubject`, `lensBlur.brushStroke`, `lensBlur.brushReset` (0.21.1); `keyword.shortcut`, `keyword.setShortcut`, `keyword.toggleShortcut`; `prefs.backgroundPrep`, `prefs.setBackgroundPrep`; `lens.downloadDatabase`, `lens.databaseStatus`, `library.refreshLensProfiles`; `profiles.camera`, `profile.deleteCamera`; `preset.saveRecipe`; `photo.clearLabel`; `app.hotPixelLimit`. None was removed.
- Parameter text changed in 26 commands. For photo work: `library.import` takes `recipe` (develop controls set on every photo the import adds, as one History step "Import adjustments"); `library.importPreview` answers `scanLimited` and `skipped`; `library.filter` takes `flags`; `mask.adjust` takes the lens blur controls (`lens_blur`, `lens_blur_off`, `lens_blur_outside`, `lens_blur_boost`, `lens_blur_transition`); `develop.resetSection` takes `profile`; `profile.import` also takes DNG camera profiles (`.dcp`); `library.importLightroom` and `library.inspectLightroom` also take a Lightroom catalog backup `.zip`; `app.gpu` takes `wait`.

**Document commands**
- Every command id this section's "Document commands" names (30) is in list 0.21.1. Of those in the headless lists, the text of three changed: `app.export` (`tiffCompression` now says "default zip"), `library.import` and `library.importPreview` (above).

**Risky actions** (for the policy; § Risky actions below is not changed here)
- Every command id § Risky actions names is in list 0.21.1 (36; 33 of them in the headless lists). Changed texts: `folder.move` and `folder.rename` are now "refused for the home folder and its Pictures, Desktop and Downloads"; `profile.deleteImported` also takes `dcp:…` ids; `profile.import`, `library.import`, `app.export` as above.
- `app.export`'s `conflict: "overwrite"` writes over an existing file; the default is not named in the text.
- New: `lens.downloadDatabase {}` fetches the lens database from the network into the app's data folder in the background; `profile.deleteCamera {id}` deletes an imported camera profile; `lensBlur.brushReset` removes a brush's strokes.

**`lightcraft-cli`** (help 0.13.0 → help 0.21.1)
- The two help texts differ in two places only: `bench` now also names Canon CRW, and there is a new `bench-cull FOLDER …` (it times culling on a folder's own files; its libraries are made in a new folder under `--work` or the temp folder, "nothing is written next to the photos"). The `mcp` lines are the same: headless by default, `--connect [ADDR]` (default `127.0.0.1:7980`), `--demo`, `--library DIR`, `--compact`.
- Official MCP tools: 393 in tools 0.14.0, 409 in tools 0.21.1. The 17 tools that are not one command each are the same in both (`command_list`, `command_run`, `command_batch`, `doc_inspect`, `render_preview`, `list_commands`, `run_command`, `import`, `query_photos`, `select_photos`, `list_controls`, `get_develop`, `set_develop`, `apply_preset`, `crop`, `render_photo`, `export`); the rest are one `cmd_<command id>` tool per engine command, 16 more than in 0.14.0.

### Package (macOS)

- `.app`: `LightCraft.app` (`lightcraft/packaging/macos/package.sh:42`). The executable is `Contents/MacOS/LightCraft`: `CFBundleExecutable` = `LightCraft` (`lightcraft/packaging/macos/Info.plist.in:13-14`), copied by `lightcraft/packaging/macos/package.sh:104`. `CFBundleName` and `CFBundleDisplayName` are `LightCraft` (`lightcraft/packaging/macos/Info.plist.in:9-12`), and the minimum macOS is 11.0 (`:37-38`).
- Bundle id: `ai.storyteller.lightcraft` (`lightcraft/packaging/macos/Info.plist.in:15-16`).
- `-cli` inside the `.app`: **none** (`lightcraft/packaging/macos/package.sh:100-105`). The CLI is a separate zip (`lightcraft/packaging/macos/package.sh:208-219`); "the `.app` holds only the desktop app" (`lightcraft/docs/mcp.md:93`).
- `lightcraft --version` prints `lightcraft <ver>` (`lightcraft/apps/lightcraft/src/main.rs:734-737`).

### Control channel

**Enabling**
- Flag `--control PORT` or env `LIGHTCRAFT_CONTROL_PORT` (an empty value does not count). The flag takes precedence (`lightcraft/apps/lightcraft/src/main.rs:722`, `:730`).
- **There is no default port**: without the flag and env the server does not start (`lightcraft/apps/lightcraft/src/main.rs:858-861`). The docs use `7980`, and the CLI/MCP client defaults to `127.0.0.1:7980` (`lightcraft/crates/mcp/src/lib.rs:31`).
- Listens only on `127.0.0.1:PORT` (`lightcraft/apps/lightcraft/src/control_server.rs:28`; `lightcraft/docs/control-protocol.md:3-4`).
- A value that is not a port (e.g. `nope`, `70000`) is only logged as a warning, and the channel does not start (`lightcraft/apps/lightcraft/src/main.rs:697-706`, `:1183-1189`).
- If bind fails, the error goes only to the log, and the app runs **without** the channel (`lightcraft/apps/lightcraft/src/control_server.rs:28-34`).

**Token**
- **None**: "The port has no authentication" (`lightcraft/docs/control-protocol.md:21`). There is no check in `lightcraft/apps/lightcraft/src/control_server.rs`.

**Automation roots**
- There is **no** flag or env that limits where it reads and writes. Searched for `automation root`, `read_roots`, `write_roots`, `readRoots`, `allowed_dirs`, `LIGHTCRAFT_ALLOW*`, `LIGHTCRAFT_ROOT*` and all `LIGHTCRAFT_*` variables.
- The only protection is `check_write_target`: it refuses to write over a catalog photo's original and its XMP, and allows everything else (`lightcraft/crates/engine/src/originals.rs:86-95`). It applies to:
  - `ui.screenshot` and `ui.render` (`lightcraft/crates/ui-egui/src/control.rs:405-417`);
  - export (`lightcraft/crates/engine/src/export.rs:2149-2152`);
  - `export.contactSheet` and `export.checkTarget` (`lightcraft/crates/engine/src/cmd/export.rs:151-160`, `:182-191`).
- `LIGHTCRAFT_DEVICE_ROOTS` is **not** an automation root; these are the folders searched for cameras and cards (`lightcraft/crates/engine/src/devices.rs:29-32`).

**Isolated profile**
- `LIGHTCRAFT_CONFIG_DIR=DIR` is the whole settings folder (`lightcraft/docs/control-protocol.md:27-31`; `lightcraft/crates/engine/src/config.rs:21-38`; `lightcraft/apps/lightcraft/src/main.rs:113-120`, `:170-178`, `:689-695`, `:707-712`). It covers:
  - `ui.json`: UI state, settings and remembered libraries;
  - `logs/`, `lightcraft-panics.log` and `gpu-init.marker`;
  - camera profiles and the default model folders.
- An empty value turns off the settings folder (`lightcraft/crates/engine/src/config.rs:36-37`). The default is `~/Library/Application Support/LightCraft` (`:40`).
- **The library (catalog) is separate from the profile.** It is chosen in this order (`lightcraft/apps/lightcraft/src/main.rs:5-7`, `:774-782`; `lightcraft/crates/engine/src/library.rs:61-68`):
  1. `--library DIR`;
  2. the library remembered in `ui.json`, unless `LIGHTCRAFT_LIBRARY` is set;
  3. `LIGHTCRAFT_LIBRARY`;
  4. `~/Pictures/LightCraft Library`.
- The docs therefore ask for **both**: `LIGHTCRAFT_CONFIG_DIR` and `--library DIR` (`lightcraft/docs/control-protocol.md:32-33`).
- A library is a folder with `catalog.snap`, `catalog.log` and `catalog.lock` (`lightcraft/crates/engine/src/library.rs:36`), plus JSON for presets, view and settings (`:70-80`).
- Only one program holds a library at a time (`catalog.lock`; `lightcraft/docs/mcp.md:19-21`; `lightcraft/crates/engine/src/library.rs:296`, `:325`).
- A new library is filled with demo photos, unless `--no-demo` is given or files are passed (`lightcraft/apps/lightcraft/src/main.rs:8`, `:645`, `:732`).
- `--memory` (alias `--demo`) is an in-memory session: it reads the user's `ui.json` and writes nothing (`lightcraft/apps/lightcraft/src/main.rs:9-10`, `:187-188`, `:646`, `:733`).
- `LIGHTCRAFT_NO_PREFS` turns off `ui.json`, logs, the GPU marker and the dialog after a failed start (`lightcraft/apps/lightcraft/src/main.rs:107-120`, `:174-178`, `:689-695`, `:905-909`).
- There is no separate recovery folder; recovery is the catalog journal inside the library itself (`lightcraft/docs/control-protocol.md` § When the library can't be saved).

**Format**
- One JSON line there, one back, in order (`lightcraft/docs/control-protocol.md:3-10`):
  - `→ {"id":1,"method":"engine.execute","params":{"command":"photo.rate","params":{"rating":4}}}`
  - `← {"id":1,"ok":true,"result":null}`
  - ``← {"id":2,"ok":false,"error":"unknown command `nope`"}``
- `id` is arbitrary JSON and is echoed back (default `null`); `params` defaults to `{}` (`lightcraft/apps/lightcraft/src/control_server.rs:98-102`, `:143-146`).
- There are no error codes, only text in `error` (`lightcraft/crates/ui-egui/src/control.rs:46-48`). Typical messages:
  - ``unknown method `x` `` (`lightcraft/crates/ui-egui/src/control.rs:438`);
  - ``missing `command` `` (`lightcraft/crates/ui-egui/src/control.rs:178`);
  - from the engine: ``unknown command `x` ``, ``command `x` is not available right now: …``, ``invalid parameters for `x`: …``, `saved in memory but not written to disk: …; LightCraft will retry` (`lightcraft/crates/engine/src/lib.rs:79-101`).

**Connection limits**
- At most 16 connections. The seventeenth gets `{"ok":false,"error":"too many control connections"}` and is closed (`lightcraft/apps/lightcraft/src/control_server.rs:23-24`, `:43-46`; `lightcraft/docs/control-protocol.md:20`).
- Up to 0.11 an idle connection is **not closed** (no read timeout, `lightcraft/apps/lightcraft/src/control_server.rs:58-66`, `:132-157`). From 0.12 a connection without incoming bytes for **5 min** gets `{"ok": false, "error": "control connection idle read timed out; closing the connection"}` (no `id`) and is closed (`IDLE_TIMEOUT` in `apps/lightcraft/src/control_server.rs`, v0.13.0; its `docs/control-protocol.md`: "Reconnect before sending another request after an idle close"). CraftCrew sees that line before the next request and reconnects (§ How CraftCrew sends requests).
- The response deadline is 60 s, after which `{"ok":false,"error":"timeout"}` arrives (`lightcraft/apps/lightcraft/src/control_server.rs:64`; `lightcraft/docs/control-protocol.md:12`).
  - The request is already queued on the UI thread, so it may still run after the deadline (inferred from `lightcraft/apps/lightcraft/src/control_server.rs:61-64`). **Changed in 0.8.0:** a request not started by the deadline is dropped and never runs (#1070; § Since 0.6.0).
  - Within one connection, requests go strictly one at a time (`lightcraft/apps/lightcraft/src/control_server.rs:132-151`).
- A line is at most 4 MiB; a longer one gets `request line longer than 4194304 bytes; closing the connection` (`lightcraft/apps/lightcraft/src/control_server.rs:20-22`, `:107-127`).
- A line that is not JSON or not an object, an object without a string `method`, and invalid UTF-8 get "… closing the connection" and the connection is closed (`lightcraft/apps/lightcraft/src/control_server.rs:80-103`, `:153-155`; `lightcraft/docs/control-protocol.md:14-21`).
- Requests run on the UI thread between frames (`lightcraft/crates/ui-egui/src/lib.rs:789-812`). Long synchronous commands, such as a large `library.import` or `app.export` without `background`, can exceed 60 s (`lightcraft/crates/ui-egui/src/lib.rs:489-508`; `lightcraft/docs/control-protocol.md:76`).

**Methods** (`lightcraft/crates/ui-egui/src/control.rs`; table in `lightcraft/docs/control-protocol.md:55-80`)

| method | group | description | source (`lightcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | read | all engine and UI commands: id, label, menu, shortcut, params, enabled | `:184` |
| `ui.menu.list`, `ui.menu.tree` | read | menu flat / as a tree | `:185-188` |
| `ui.inspect` | read | state: `loupe`, `export`, `import`, `tasks`, `activity`, `fileDialogs`, `quitPrompt`, `unsaved`, `libraryProblem`, `notices`, `perf`, `memory` | `:81-123`, `:189` |
| `ui.widgets {filter?}` | read | widget id → rect | `:190-195` |
| `ui.render {id?, size?, path?}` | read (with `path` writes a PNG) | photo render → `{width,height}` | `:413-432` |
| `engine.execute` (aliases `ui.menu.invoke` and `command`) `{command \| id, params?}` | edit | any engine or UI command | `:177-183` |
| `ui.set {…}` | edit (UI) | merges partial UI state | `:318-359` |
| `ui.dialog.confirm`, `ui.dialog.cancel` | edit | the open dialog | `:360-380` |
| `ui.clickWidget`, `ui.dragWidget`, `ui.hoverWidget` | UI | egui input on a widget | `:196-221` |
| `ui.move`, `ui.click`, `ui.drag` | UI | pointer in screen points | `:222-243` |
| `ui.pointer {events}` | UI | gesture in normalized image coordinates | `:244-266` |
| `ui.key`, `ui.text`, `ui.clipboard`, `ui.scroll`, `ui.zoom` | UI | keyboard, text, clipboard, scroll, pinch | `:267-317` |
| `ui.resize`, `ui.zoomFactor` | UI | window; interface scale 0.5–3 | `:381-404` |
| `ui.screenshot {path?, headless?}` | UI / async | response after render; falls back to headless after 2 s | `:405-412`; `lightcraft/crates/ui-egui/src/lib.rs:796-808`; `lightcraft/docs/control-protocol.md:35-38`, `:75` |
| `activity.list`, `activity.cancel {id \| all}` (through `engine.execute`) | jobs | background jobs and cancellation | `lightcraft/crates/engine/src/cmd/activity.rs:10`, `:19`; `lightcraft/docs/control-protocol.md:77-78` |
| `app.export {…, background: true}` (through `engine.execute`) | jobs | returns `{background:true,total}` immediately; progress in `ui.inspect` → `export` | `:499-501`; `lightcraft/docs/control-protocol.md:76` |
| `app.quit` | other | quit request; the quit prompt can stop it | `:434-437` |

`ui.settle` exists only in `lightcraft-cli snapshot` (`lightcraft/apps/lightcraft-cli/src/main.rs:822`); the app returns `unknown method`.

### Document commands

LightCraft has no document file; the "document" is the **library** (the catalog folder).

| action | ID and main parameters | source |
|---|---|---|
| open | `app.openLibrary {path?}` (UI command) opens **or creates** a library; without `path` it opens a native dialog. A Lightroom catalog gives `{opened:false, lightroomCatalog, path}` | `lightcraft/crates/ui-egui/src/menus.rs:194`, `:640`; `lightcraft/crates/ui-egui/src/panels/settings.rs:889-940` |
| new document | `app.newLibrary {path?, name?}`; the folder must be empty, without parameters a prompt pops up | `lightcraft/crates/ui-egui/src/menus.rs:193`, `:641`; `lightcraft/crates/ui-egui/src/panels/settings.rs:982-1050` |
| recent libraries | `app.recentLibraries {clear?}`, `app.clearRecentLibraries` | `lightcraft/crates/ui-egui/src/menus.rs:195-196`, `:642-643`; `lightcraft/crates/ui-egui/src/panels/settings.rs:1066-1086` |
| import (direct) | `library.import {paths, mode?: add\|copy\|move, destination?, organize?, rename?, album?, albumName?, preset?, keywords?, dng?, local?, onDeleted?}` | `lightcraft/crates/engine/src/cmd/library.rs:1366-1395` |
| import (preview, adds nothing) | `library.importPreview {paths}` | `lightcraft/crates/engine/src/cmd/library.rs:1349-1364` |
| import through the UI | `file.addPhotos {paths?}` and `file.addFolder {path?}` open a **review dialog**, they do not import right away; `file.addFromDevice {path?}` copies by default | `lightcraft/crates/ui-egui/src/menus.rs:175-178`, `:1292-1310`, `:1463-1496` |
| Lightroom | `library.inspectLightroom {path}` (read only); `library.importLightroom {path, updateExisting?}`; UI `file.importLightroom {path?}` | `lightcraft/crates/engine/src/cmd/library.rs:1331-1347`; `lightcraft/crates/ui-egui/src/menus.rs:177`, `:1312-1328` |
| browse a folder without adding | `library.browse {path, subfolders?}`; `photo.addToLibrary {ids?}` | `lightcraft/crates/engine/src/cmd/browse.rs:219-236` |
| export | `app.export` (UI command) with export parameters, `preset`, `dir` \| `path`, `ids`, `background`. Formats: `jpeg`/`jpg`, `png`, `tiff`/`tif`, `psd`, `webp`, `avif`, `jxl`, `original` (copy + XMP), `dng`. `conflict: unique\|overwrite\|skip`, default `unique`. The default folder is `~/Pictures/LightCraft Exports` | `lightcraft/crates/ui-egui/src/menus.rs:213`, `:1783`; `lightcraft/crates/ui-egui/src/control.rs:443-523`; `lightcraft/crates/engine/src/export.rs:16-46`, `:145-152`, `:699`, `:926` |
| export (other) | `app.exportPrevious`; `dialog.export` (dialog only); `export.contactSheet {path, …}` and `app.contactSheet`; `export.presets`, `export.savePreset`, `export.deletePreset`; `photo.editExternal` (`<name>-Edit.tif` next to the original) | `lightcraft/crates/ui-egui/src/menus.rs:164-166`, `:219`, `:1172-1199`, `:1790-1793`; `lightcraft/crates/engine/src/cmd/export.rs:151-180`; `lightcraft/crates/engine/src/cmd/convert.rs:385-392` |
| save | there is **no** explicit "save": every change is written to the journal (fsync) before the response. `photo.saveMetadataToFile {ids?}` (Cmd+S) writes XMP next to the original; `library.compact` makes a snapshot; `file.backupLibrary` and `file.restoreLibrary` are not available on desktop | `lightcraft/docs/control-protocol.md` § When the library can't be saved; `lightcraft/crates/engine/src/cmd/xmp.rs:78-86`; `lightcraft/crates/engine/src/cmd/library.rs:1447`; `lightcraft/apps/lightcraft/src/main.rs:588-589`; `lightcraft/crates/ui-egui/src/menus.rs:645-650` |
| close | there is **no** separate command; `app.openLibrary` or `app.newLibrary` close the current one | `lightcraft/crates/ui-egui/src/panels/settings.rs:942-972` |
| undo / redo | `edit.undo`, `edit.redo` | `lightcraft/crates/engine/src/cmd/edit.rs:7`, `:11` |
| quit | method and UI command `app.quit` (Cmd+Q) | `lightcraft/crates/ui-egui/src/control.rs:434-437`; `lightcraft/crates/ui-egui/src/menus.rs:184`, `:1329-1332` |

### Risky actions

**Quit**
- `app.quit` goes through `may_close` (`lightcraft/crates/ui-egui/src/panels/notices.rs:20-57`).
- If a cancellable job is running or there are unwritten changes, a `quitPrompt` appears with the buttons `button:quitAnyway`, `button:quitCancel` and `button:quitRetry` (`lightcraft/crates/ui-egui/src/panels/notices.rs:104`, `:116-120`).
- `ok: true` arrives before the actual quit.

**Close without saving**
- `button:quitAnyway` in the unwritten-changes prompt loses those changes (`lightcraft/crates/ui-egui/src/panels/notices.rs:129-133`).
- `button:libraryTemporary` ("Continue Without Saving") writes nothing (`lightcraft/docs/control-protocol.md` § When the library can't be opened).
- `--memory` saves nothing.

**Writing over an existing file**
- `app.export` with an exact `path` (one photo) replaces an existing file **without asking** (`lightcraft/crates/engine/src/export.rs:1734-1737`, `:2121-2122`).
- With `dir`, `conflict` applies: `unique` (adds `-2`, `-3` …, default), `overwrite` or `skip` (`lightcraft/crates/engine/src/export.rs:2124-2146`).
- A catalog original and its XMP are never overwritten (`lightcraft/crates/engine/src/export.rs:2149-2152`).
- `ui.screenshot` and `ui.render` with `path` overwrite anything except originals (`lightcraft/crates/ui-egui/src/control.rs:405-431`).
- `export.contactSheet` "replaces an existing output, never an original" (`lightcraft/crates/engine/src/cmd/export.rs:151`).
- `photo.saveMetadataToFile` merges into an existing XMP; an unreadable XMP is first saved as a backup (`lightcraft/crates/engine/src/cmd/xmp.rs:80-86`).
- `photo.rename`, `photo.moveToFolder` and `folder.*` never overwrite.

**Deleting from disk**
- There is **no** command that deletes photos from disk:
  - `photo.delete` moves to Recently Deleted (`lightcraft/crates/engine/src/cmd/library.rs:756`);
  - `photo.deletePermanently` and `library.emptyRecentlyDeleted` delete only from the catalog ("files on disk stay", `lightcraft/crates/engine/src/cmd/library.rs:767-791`);
  - `library.removeFolder`: "no file is touched" (`lightcraft/crates/engine/src/cmd/library.rs:407-412`).
- These do change the disk:
  - `library.import {mode:"move"}` deletes the source files and their XMP after a verified copy (`lightcraft/crates/engine/src/cmd/library.rs:1372`);
  - `photo.moveToFolder`, `folder.move`, `folder.rename` and `folder.create` (`lightcraft/crates/engine/src/cmd/browse.rs:166-217`);
  - `photo.rename` (`lightcraft/crates/engine/src/cmd/manage.rs:163-175`);
  - `photo.convertToDng` and `photo.duplicate` (`lightcraft/crates/engine/src/cmd/convert.rs:112-119`, `:367-375`);
  - `denoise.clear` (`lightcraft/crates/engine/src/cmd/denoise.rs:658`);
  - `faces.models.remove` and `denoise.models.remove` (`lightcraft/crates/engine/src/cmd/face_models.rs:523`; `lightcraft/crates/engine/src/cmd/denoise.rs:642`);
  - `profile.deleteImported` deletes the LUT file (`lightcraft/crates/engine/src/cmd/lut_profiles.rs:152-160`).
- Only the catalog is changed by `album.delete` (`lightcraft/crates/engine/src/cmd/library.rs:1015`), `history.clear` (`lightcraft/crates/engine/src/cmd/develop.rs:1078`) and `keyword.purgeUnused` (`lightcraft/crates/engine/src/cmd/keywords.rs:400`).

**Plug-ins**
- There is **no** plug-in system; searching for "plugin" across `crates`, `apps` and `docs` finds nothing.
- The closest thing is model downloads:
  - `faces.models.install` and `faces.models.download {…, acknowledged:true}` (`lightcraft/crates/engine/src/cmd/face_models.rs:518-519`);
  - `denoise.models.install` and `denoise.models.download` (`lightcraft/crates/engine/src/cmd/denoise.rs:637-638`);
  - `segment.model.download`, about 3.4 GB (`lightcraft/crates/engine/src/cmd/masks.rs:448`).
- And importing presets and profiles: `preset.import` (`lightcraft/crates/engine/src/cmd/preset_files.rs:82`) and `profile.import` (`lightcraft/crates/engine/src/cmd/lut_profiles.rs:144`).

**Other**
- `photo.editInPhotoCraft` and `photo.editInExternal` render a copy next to the original and **launch another app** (`open -a <app>`). The `app` parameter can be any app (`lightcraft/crates/ui-egui/src/menus.rs:167-168`, `:1920-1965`; `lightcraft/apps/lightcraft/src/editors.rs:45-48`).
- `addToPhotos: true` and `export.addToPhotos` import into the user's Apple Photos library (`lightcraft/docs/mcp.md:272-287`).
- `library.xmpPreferences {autoWrite}` and `library.toggleAutoWriteXmp` turn on automatic XMP writing next to originals (`lightcraft/crates/engine/src/cmd/xmp.rs:93-110`).
- `library.autoImport {folder, copy}` turns on folder watching (`lightcraft/crates/engine/src/cmd/library.rs:1220-1244`).
- `ui.key {key:"delete"}` is mapped to Backspace (`lightcraft/crates/ui-egui/src/control.rs:143`), which is the shortcut for `photo.delete`.

### `lightcraft-cli mcp`

**Modes**
- Headless is the default: `lightcraft-cli mcp [--demo] [--library DIR] [--compact] [FILES/FOLDERS…]`. Without `--library` the session is in memory and does **not** open the default library (`lightcraft/apps/lightcraft-cli/src/main.rs:341-361`; `lightcraft/crates/mcp/src/headless.rs:36-41`; `lightcraft/docs/mcp.md:11-24`).
- `--connect [ADDR]` (default `127.0.0.1:7980`) or `--connect=ADDR` (`lightcraft/apps/lightcraft-cli/src/main.rs:305-315`; `lightcraft/crates/mcp/src/lib.rs:31`):
  - `FILES`, `--demo` and `--library` are then an error (`lightcraft/apps/lightcraft-cli/src/main.rs:327-329`);
  - if the app is not running, the server still starts and connects on the first call (`lightcraft/apps/lightcraft-cli/src/main.rs:330-339`).
- `--headless` brings back headless mode; it is not documented (`lightcraft/apps/lightcraft-cli/src/main.rs:316`).
- `--bridge` **does not exist**.
- Transport is stdio, MCP `2025-06-18` (also accepts `2025-03-26` and `2024-11-05`) (`lightcraft/crates/mcp/src/server.rs:16-18`). Logs go to stderr (`lightcraft/docs/mcp.md:26`).
- Connect has an 800 ms connect deadline and a 90 s read deadline, with **one retry** on a new connection (`lightcraft/crates/mcp/src/backend.rs:53-57`, `:91-100`). **Changed in 0.8.0:** only a request never written is sent again (#1574; § Since 0.6.0).

**Other subcommands** (`lightcraft/apps/lightcraft-cli/src/main.rs:28-112`, `:157-176`)
- `run`: a command chain with `--demo`, `--library`, `--import`, `--connect`, `--script` and `--keep-going`.
- `render`, `snapshot` (headless UI), `merge`, `synth-merge`, `denoise-serve`, `commands`, `controls`, `calibrate` and `--version`.

**Tools** (`lightcraft/crates/mcp/src/tools.rs`; `lightcraft/docs/mcp.md:121-197`)

| tool | description | source (`lightcraft/crates/mcp/src/tools.rs`) |
|---|---|---|
| `command_list`, `command_run`, `command_batch` | catalog, run, batch (`stop_on_error` defaults to true) | `:82`, `:92`, `:99` |
| `doc_inspect`, `render_preview` | library state and counts; image without changing the selection | `:109`, `:116` |
| `list_commands`, `run_command` | older equivalents | `:127`, `:134` |
| `import` | `paths`, `album`, `mode`, `destination`, `organize`, `onDeleted`, `rename` | `:141` |
| `query_photos`, `select_photos` | list and selection | `:156`, `:168` |
| `list_controls`, `get_develop`, `set_develop`, `apply_preset`, `crop` | develop | `:175`, `:182`, `:189`, `:201`, `:208` |
| `render_photo`, `export` | image; export with all options | `:215`, `:227` |
| `ui_inspect`, `ui_screenshot`, `screenshot`, `inspect_ui`, `set_ui`, `list_widgets`, `click`, `press_key`, `type_text`, `clipboard`, `pointer_gesture` | only with `--connect`: UI | `:272-322` |
| `cmd_<id with . replaced by _>` | one tool for each command in the registry; missing with `--compact` | `:14`, `:337-339`; `lightcraft/docs/mcp.md:189-197` |

Resources: `lightcraft://document`, `lightcraft://commands`, `lightcraft://library`, `lightcraft://photos`, `lightcraft://photo/active`, `lightcraft://develop/active` and `lightcraft://controls` (`lightcraft/crates/mcp/src/server.rs:35-41`).

### Releases

- **Installed release, checked 2026-10-24:** [`v0.13.0`](https://github.com/storytold/lightcraft/releases/tag/v0.13.0) (2026-10-23) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- `lightcraft-<ver>-macos-universal.dmg` (`lightcraft/packaging/macos/package.sh:4`, `:43`; `lightcraft/README.md:481`).
- `lightcraft-cli-<ver>-macos-universal.zip` with the folder `lightcraft-cli-<ver>-macos-universal/lightcraft-cli` (`ditto --keepParent`; `lightcraft/packaging/macos/package.sh:5`, `:44`, `:209-219`; `lightcraft/README.md:482`).
- `SHA256SUMS.txt` (`lightcraft/.github/workflows/release.yml:461-464`).
- The tag is `v<ver>`, the title `LightCraft v<ver>`, the release is a draft (`lightcraft/.github/workflows/release.yml:468-485`; `lightcraft/docs/releasing.md:16-18`). **Changed in 0.11.0:** the workflow calls `craft-common-actions` (#1980).
- Other platforms: MSI and zip for Windows; AppImage, `.zsync`, deb, rpm, tar.gz and flatpak for Linux; `lightcraft-<ver>-freebsd-x86_64.tar.gz` and `lightcraft-web-<ver>.zip` (`lightcraft/docs/releasing.md:25-46`).

### Notes

**Dialogs and import**
- Commands without `path`/`paths` open a **native dialog** and return `null` right away; the command runs again when the dialog closes. Pending dialogs show in `ui.inspect` → `fileDialogs` (`lightcraft/crates/ui-egui/src/pick.rs:1-11`, `:93-118`). So paths should always be sent.
- For an actual import use `library.import`; `file.addPhotos` only opens the review dialog (`lightcraft/crates/ui-egui/src/menus.rs:1292-1310`).

**Library isolation**
- With a fresh `LIGHTCRAFT_CONFIG_DIR` but without `--library`, `~/Pictures/LightCraft Library` opens, which may be the **user's real library**. So always pass `--library` and `--no-demo` (`lightcraft/docs/control-protocol.md:32-33`; `lightcraft/apps/lightcraft/src/main.rs:774-782`).
- If the user's instance holds the same library, the second one shows `libraryProblem` (`lightcraft/docs/control-protocol.md` § When the library can't be opened).

**Ports and input**
- The repo's agent guide: each agent takes its own port in the range 18000–19999 (never 7980) and never sends OS-level synthetic input (`lightcraft/AGENTS.md:100-102`, `:113`).
- Double execution is possible: MCP connect repeats a request after a read error (`lightcraft/crates/mcp/src/backend.rs:91-100`), and a request may also run after the 60 s deadline has passed. **Changed in 0.8.0:** neither any more (#1574, #1070; § Since 0.6.0).

**Differences between docs and code** (the code wins)
- The `command` alias and the `id` key instead of `command` are not documented (`lightcraft/crates/ui-egui/src/control.rs:177-178`).
- `ui.screenshot` without `path` returns only `{width,height}` (`lightcraft/crates/ui-egui/src/control.rs:520-525`), while the docs say `{path,width,height}` (`lightcraft/docs/control-protocol.md:75`).
- `lightcraft/docs/mcp.md:93` says `macos-<arch>`, but CI builds only `universal` (`lightcraft/.github/workflows/release.yml:105`).

**Info.plist**
- `lightcraft/packaging/macos/Info.plist.in:52-75` exports the type `ai.storyteller.lightcraft.document` with the extension `pcraft` and MIME `application/x-lightcraft`, even though LightCraft has no document file of its own. The extension is the same as PhotoCraft's. **Removed in 0.11.0** (#1993).

**Other apps and logs**
- `photo.editInPhotoCraft` launches PhotoCraft (`open -a PhotoCraft`), so it **touches another ArtCraft app** (`lightcraft/apps/lightcraft/src/editors.rs:45-48`; `lightcraft/crates/ui-egui/src/state.rs:307`).
- The log is `<config>/logs/lightcraft.log`, with `.1` and `.2` for previous runs (`lightcraft/apps/lightcraft/src/main.rs:658-661`; `lightcraft/README.md:386-388`).

## DesignCraft

Repo `designcraft` HEAD `835edae` (2026-10-11), version `0.6.0` (`designcraft/Cargo.toml:6-7`). Not installed.

### Since 0.6.0 (refreshed for 0.12.0, 2026-10-24)

Installed on 2026-10-24 (now 0.22.0, see the next part): 0.12.0 (`designcraft/Cargo.toml@v0.12.0:7`; `/Applications/DesignCraft.app`). Releases in between: 0.7.1, 0.8.0, 0.9.0, 0.10.0, 0.11.0, 0.12.0. The rest of this section describes 0.6.0.

**Control channel**
- `designcraft/apps/designcraft/src/control_server.rs` is the same at `v0.12.0`: 16 connections, **no idle close**, a 60 s deadline (the request may still run), a 4 MiB line. It still clones the socket (`:59`), which on Windows lets launched programs inherit the connection; LightCraft fixed that in #1991 (that DesignCraft is affected is an inference, not tested).
- **Unknown parameter keys are errors** (`unknown parameter …`) for `engine.execute`, `ui.menu.invoke` with `params`, and `command` (#803, 0.9.0; `designcraft/crates/ui-egui/src/control.rs@v0.12.0:159-167`; `designcraft/docs/control-protocol.md@v0.12.0:35`).
- New methods `ui.ime {preedit?, active?, commit?}` and `ui.paste {text}` (`designcraft/crates/ui-egui/src/control.rs@v0.12.0:235`, `:300`); `ui.click`/`ui.drag` take at most 10,003 pending events, `count` 1–255 (#859; `:125-139`).
- Profile: `DESIGNCRAFT_CONFIG_DIR` first, then a `portable.txt` beside the executable or `DesignCraft.app` (`DesignCraftData`) (#580, 0.9.0; `designcraft/apps/designcraft/src/profile.rs@v0.12.0:6-48`). Recovery is per run: a locked subfolder per process; a new start takes over the folders of runs that ended (#506; `designcraft/crates/engine/src/recovery.rs@v0.12.0:9-16`).
- New in 0.12.0: a macOS Language submenu (`app.language {lang}`), and the menu's key equivalents follow custom shortcuts (#1540, #1541; `designcraft/apps/designcraft/src/native_menu.rs@v0.12.0:94-95`).

**Document commands**
- 0.11.0 → 0.12.0: six new commands, none removed — `guide.moveBy`, `guide.select`, `guide.selectAll`, `guide.deselect`, `view.lockColumnGuides` and `layout.moveColumnGuide` (#1445, #1174, #1176; `designcraft/crates/engine/src/cmd/guides.rs@v0.12.0:39-41`, `:70-73`, `:101-119`; `designcraft/crates/engine/src/cmd/layout.rs@v0.12.0:434`); `guide.add` selects the new guides, `guide.delete {}` deletes the selected ones, `edit.clear` also deletes selected guides (`designcraft-cli` 0.11.0 and 0.12.0, headless).
- Importing InDesign shortcuts is the UI command `window.importShortcuts {path | text}` (#1296; `designcraft/crates/ui-egui/src/menus.rs@v0.12.0:88-93`, `:1714-1723`); `file.exportPptx` and `layout.parents.delete` are new since 0.6.0.

**Risky actions**
- **The UI command `app.quit` (Cmd+Q) now asks** about each unsaved document; **the method `app.quit` still does not ask**, but on exit every open document is written to Recovery and comes back at the next start with the same profile (#545, #617, #623; `designcraft/crates/ui-egui/src/control.rs@v0.12.0:443-448`; `designcraft/crates/ui-egui/src/menus.rs@v0.12.0:1079-1082`; `designcraft/apps/designcraft/src/main.rs@v0.12.0:117-135`).
- Unchanged: `engine.execute file.close` never asks (`designcraft/crates/engine/src/cmd/file.rs@v0.12.0:88-92`); saves and exports write over a file without asking, now atomically through the engine's `io` module (#485, #614; `designcraft/crates/engine/src/io.rs@v0.12.0:107-117`); every command of the list below exists with its condition.
- Not in the list below: `window.importShortcuts` and `app.language` change the profile; `file.recovery.open` removes the recovery entries it read (`designcraft/crates/engine/src/cmd/file.rs@v0.12.0:76-80`).

**`designcraft-cli mcp`**
- **Automation roots, headless only**: `--automation-read-root DIR` / `--automation-write-root DIR` confine the whole process; a root left out grants nothing; with `--connect` they are an error (#604, 0.9.0; `designcraft/apps/designcraft-cli/src/main.rs@v0.12.0:173-215`; `designcraft/docs/mcp.md@v0.12.0:87-160`). The app itself still has none.
- No resend after a failure ("operation may have completed; inspect state before retrying"); a closed socket is found with `peek` before sending (#514, #607; `designcraft/crates/mcp/src/backend.rs@v0.12.0:64-82`, `:99-113`). An unknown tool argument or command parameter is `-32602` (`designcraft/crates/mcp/src/server.rs@v0.12.0:17`, `:180-190`). 26 tools (`ime` new); `render_page` and `screenshot` are no longer read-only (#813).

**Releases**
- `v0.12.0` (2026-10-22) has every package CraftCrew uses; FreeBSD x86_64 only since 0.11.0 ([v0.11.0](https://github.com/storytold/designcraft/releases/tag/v0.11.0)). The document type's extension is now `designcraft`, not `pcraft` (`designcraft/packaging/macos/Info.plist.in@v0.12.0:96-98`).

### Since 0.12.0 (refreshed for 0.22.0, 2026-12-08, from the stored lists and `--help`)

Installed now: **0.22.0** (`CFBundleShortVersionString` of `/Applications/DesignCraft.app`, read with `plutil` on 2026-12-08). Versions CraftCrew stored in between: 0.13.0, 0.14.0, 0.15.2, 0.16.0, 0.17.0, 0.17.1, 0.17.2, 0.18.0, 0.19.0, 0.20.1. The newest `designcraft-cli` under `~/.craftcrew/bin/designcraft/` is **0.20.1** (`designcraft-cli --version`: `designcraft-cli 0.20.1`); there is none of 0.22.0, and no MCP tool list of 0.22.0 is stored.

Sources of this part, and only these: **list 0.12.0** and **list 0.22.0** are the app's `engine.commands` as CraftCrew stored them (table `capabilities` of `~/.craftcrew/craftcrew.db`; both read from the running app, on 2026-10-24 and 2026-12-01), **tools** the official MCP tool lists stored with 0.12.0 and 0.20.1, and **help** the text of `designcraft-cli --help` of `~/.craftcrew/bin/designcraft/<version>/` (0.12.0 and 0.20.1). A claim below is what a command's own parameter text or the help says. The repo and GitHub were not read: the window's launch flags, the connection limits and the release packages are as the part above and the sections below describe them for 0.12.0, not checked again.

**Command list** (list 0.12.0 → list 0.22.0)
- 693 → 768 commands: 75 added, none removed, the parameter text of 97 changed. Every command of both lists has a parameter text. 23 of the 75 came after 0.20.1 (list 0.20.1 has 745).
- **Exports of several layouts and formats in one call:** `file.exportBatch {job?: {layouts?, combine?, fileName?, versions: [{name, format: pdf|png|jpeg, bleed?, marks?, standard?, spreads?, compressImages?, ppi?, quality?}], folders?}, preset?, dir?, dryRun?, date?}` → `{files, warnings}`; `file.exportPresets {}` lists the presets and the ready-made versions; `file.saveExportPreset {name, job}` ("a saved preset of that name is replaced, built-in names are refused"); `file.deleteExportPreset {name}`. The window's command for the dialog is `app.exportBatch`.
- **Placing many images** (the `place.*` commands and `edit.pasteImage` are not yet in list 0.20.1): `place.contactSheet {columns?: 3, rows?: 4, gutter?: 6, margin?: 36}` places all loaded images on new pages; `place.grid {spread?, rect, columns?, rows?, gutter?}` places the queued images in row order; `place.skip`, `place.cycle {dir}`, `place.cancel`; `file.place` has `append` (queue an image after those loaded) and `embed`; `edit.pasteImage {base64, name?, spread?, at?}`.
- Also added: `file.info` / `file.info.get` (title, author, description, keywords, copyright); `file.idmlLosses`; `ink.separations {page?, dpi?, inkLimit?, standard?}`; `layout.alternate.duplicate` / `.delete` / `.options`, `layout.parents.duplicate`, `layout.parentPageSize`, `layout.selectParentPage`; `links.unembed`, `links.relinkFiles`, `links.progress`; `layer.duplicate`; `list.bullets`, `list.numbers`; `variables.convertToText`, `variables.convertAllToText`; `document.epubSplit`; `story.options`; `note.*` 4; `table.*` 3; `window.*` 9 (workspaces, panels, shortcut sets), `app.*` 13 (dialogs), `view.*` 6, `ui.dock`.
- `object.qrCode` is in both lists with the same text: `{type?: url|text|sms|email|vcard (default url), content, …, color?, rect?, spread?}` → `{id, content}`.

**Document commands**
- The 39 commands this section's "Document commands" names are in list 0.22.0; the text of 13 changed.
- `file.save`, `file.saveAs` and `file.saveACopy` write **IDML when the path ends in `.idml`** (images embedded; "refused when IDML can't keep some of the document, see file.idmlLosses, unless allowLoss") and answer `warnings`; `file.saveACopy` has `embedLinks`. `prefs.set` has `saveFormat: designcraft|idml` ("Save documents as").
- `file.exportPdf`: `standard` also takes `"x1a"` (PDF/X-1a:2003, flattened, only CMYK, gray and spot color); new `created` (a fixed creation date, for reproducible files); `pages` are 1-based positions, "which ui.render and app.export take as page 0". `file.exportIdml` answers `warnings` for images written as links. `file.exportEpub` and `app.exportEpub` changed too.
- `file.package {pdf}` takes `true` or the options of `file.exportPdf` and answers `warnings`. `file.open` answers `warningItems` for IDML and InDesign files. `file.new` has `binding: leftToRight|rightToLeft`. `font.list` also answers each face's embedding rights (`fsType`, `restrictedLicence`, `bitmapOnly`, `noSubsetting`, `editable`, `previewPrint`).

**Risky actions** (for the policy; § Risky actions below is not changed here)
- The 19 commands of § Risky actions are in list 0.22.0; the text of eight changed: the three saves and `file.package` (above), `file.print` (`layouts`, `separateJobs`, the PDF settings of `file.exportPdf`), `file.recovery.save` (`background`), `links.embed` (fails when the file is missing or has changed), `prefs.set`.
- New commands that delete or replace: `layout.alternate.delete {layout}` ("delete the layout's pages and their objects; the last layout cannot be deleted"), `file.deleteExportPreset`, `file.saveExportPreset` (replaces a saved preset of that name), `window.workspace.delete`.
- New commands that write files: `file.exportBatch {dir}` (its text does not say what happens to a file that is already there; `dryRun: true` lists the files without writing), `links.unembed {asset, dir?}` (the embedded graphic becomes a file in `dir`; "an existing one with the same bytes is reused").

**`designcraft-cli`** (help 0.12.0 → help 0.20.1)
- `mcp`: `[--connect PORT] [--sample] [--automation-read-root DIR]... [--automation-write-root DIR]...`: each root may now be given more than once (help 0.12.0 showed each without `...`), "a kind left out grants none of its access", and the roots still conflict with `--connect` ("a running app is not confined by them"). Still no `--bridge` or `--headless`.
- New subcommands: `validate-pdf FILE.pdf [--standard x4|x1a]` (the built-in PDF/X checks) and `thumbnail FILE.designcraft OUT.png [SIZE]` (the saved first-page preview). The others are as in help 0.12.0: `run`, `commands`, `describe`, `script`, `app`, `perf`, `bench`, `links`.
- Official MCP tools: 26 in tools 0.12.0 and 26 in tools 0.20.1, the same names.

### Package (macOS)

- `.app`: `DesignCraft.app`. The executable is `Contents/MacOS/DesignCraft`: `CFBundleExecutable` = `DesignCraft` (`designcraft/packaging/macos/Info.plist.in:13-14`), into which the `designcraft` binary is copied (`designcraft/packaging/macos/package.sh:42`, `:102-104`). `CFBundleName` and `CFBundleDisplayName` are `DesignCraft` (`designcraft/packaging/macos/Info.plist.in:9-12`).
- `CFBundleShortVersionString` and `CFBundleVersion` hold only X.Y.Z. The full version (with `-rc`) is in `DesignCraftVersion`, and the commit in `DesignCraftBuildCommit` (`designcraft/packaging/macos/Info.plist.in:23-30`; `designcraft/packaging/macos/package.sh:40`, `:108-110`).
- Bundle id: `ai.storyteller.designcraft` (`designcraft/packaging/macos/Info.plist.in:15-16`; the same `APP_ID` in `designcraft/apps/designcraft/src/main.rs:195`).
- `-cli` inside the `.app`: **none**, the CLI is a separate zip (`designcraft/packaging/macos/package.sh:104`, `:154-163`; `designcraft/docs/mcp.md:35`).
- Versions: `designcraft --version` prints `designcraft <ver>` (`designcraft/apps/designcraft/src/main.rs:230-233`). `designcraft-cli --version`, `-V` and `version` print `designcraft-cli <ver>` (`designcraft/apps/designcraft-cli/src/main.rs:64-67`).

### Control channel

**Enabling**
- Flag `--control <port>` or env `DESIGNCRAFT_CONTROL_PORT`. The flag is read after the env, so it takes precedence (`designcraft/apps/designcraft/src/main.rs:222`, `:228`).
- A value that is not a u16 is logged as a warning, and the channel stays off (`designcraft/apps/designcraft/src/main.rs:207-216`, test `:336-338`).
- **There is no default port**: without the flag and env the channel does not start (`designcraft/apps/designcraft/src/main.rs:306-309`).
  - `7979` is only a convention from the docs (`designcraft/AGENTS.md:33-34`; `designcraft/docs/agents.md:10`; `designcraft/docs/mcp.md:17`) and the default value of the CLI subcommand `app` (`designcraft/apps/designcraft-cli/src/main.rs:406`).
  - The constant `DEFAULT_PORT: u16 = 7979` exists, but is not used anywhere (`designcraft/crates/mcp/src/lib.rs:28-29`).
  - That is **the same port as VectorCraft's** MCP client (`vectorcraft/crates/mcp/src/lib.rs:33`).
- Listens only on `127.0.0.1:<port>` (`designcraft/apps/designcraft/src/control_server.rs:28`). On success it writes `designcraft: control server listening on 127.0.0.1:<port>` to stderr (`:35`).
- If bind fails (e.g. VectorCraft holds the port), it writes `designcraft: control server failed to bind …` to stderr, and the app runs **without** the channel (`designcraft/apps/designcraft/src/control_server.rs:28-33`).
- Other arguments: `--sample` (opens a sample), `--version` and positional files. **Every unknown argument, including an unknown `--flag`, is treated as a file path** (`designcraft/apps/designcraft/src/main.rs:229`, `:234`, `:310-317`).

**Token**
- **None**: "The port has no authentication, so only enable it while you use it." (`designcraft/docs/control-protocol.md:24-25`). There is no check in the code either (`designcraft/apps/designcraft/src/control_server.rs:58-66`).

**Automation roots**
- There is **no** flag or env for read/write roots. `git grep -i "automation|read_root|write_root|allowed_root|sandbox"` across `crates/` and `apps/` finds nothing relevant, and the parser recognizes only `--control`, `--sample` and `--version` (`designcraft/apps/designcraft/src/main.rs:226-236`).
- Commands read and write arbitrary paths directly through `std::fs` (`designcraft/crates/engine/src/cmd/file.rs:165`, `:250`; `designcraft/crates/engine/src/cmd/export.rs:47`).
- The only checks:
  - `file.package` refuses an output folder redirected by a symlink (`designcraft/crates/engine/src/cmd/package.rs:40-62`);
  - the recovery folder is validated (`designcraft/crates/engine/src/recovery.rs:39-43`).

**Isolated profile**
- `DESIGNCRAFT_CONFIG_DIR=<dir>`: settings (`ui.json`, `prefs.json`, `gpu.json`, `logs/`) go to `<dir>`, and recovery to `<dir>/Recovery` (`designcraft/apps/designcraft/src/profile.rs:10-14`, `:24-33`; `designcraft/apps/designcraft/src/main.rs:76-78`, `:91`, `:239-240`, `:263`, `:294`; `designcraft/docs/control-protocol.md:6-9`).
- An empty value turns off both the profile and recovery (`designcraft/apps/designcraft/src/profile.rs:12-13`, `:30`, test `:58-61`).
- The default is `~/Library/Application Support/DesignCraft`, and recovery `…/DesignCraft/Recovery` (`designcraft/apps/designcraft/src/profile.rs:16`; `designcraft/crates/engine/src/recovery.rs:23-27`).
- `DESIGNCRAFT_NO_PREFS` turns off only `ui.json`, `prefs.json` and `gpu.json`; recovery and the log stay (`designcraft/apps/designcraft/src/main.rs:71-74`, `:80-82`, `:99-102`, `:239`, `:263`).
- **On start the app opens unsaved documents from the Recovery folder by itself** (`designcraft/apps/designcraft/src/main.rs:293-303`).
- Other variables: `DESIGNCRAFT_NO_NATIVE_MENU` (`designcraft/apps/designcraft/src/main.rs:47`) and `WGPU_BACKEND` (`:9-10`).

**Format**
- JSON lines, one request and one response per line (`designcraft/docs/control-protocol.md:3-4`).
- A request is an object with a string field `method`. `id` (default `null`) is returned unchanged, `params` defaults to `{}`, empty lines are skipped (`designcraft/apps/designcraft/src/control_server.rs:80-103`, `:143-146`).
- Example (`designcraft/docs/control-protocol.md:27-30`):
  ```
  {"id": 1, "method": "engine.execute", "params": {"command": "frame.create", "params": {"rect": [36, 36, 300, 200], "content": "text"}}}
  {"id": 1, "ok": true, "result": {"id": 10, "story": 11}}
  ```
- An error is `{"id":…, "ok": false, "error": "<text>"}`, without codes (`designcraft/crates/ui-egui/src/control.rs:53-55`).
- A line that is not a request (not JSON, an array or a number, no string `method`, invalid UTF-8, longer than 4 MiB) gets `{"ok": false, "error": "… closing the connection"}` without `id` and **the connection is closed** (`designcraft/docs/control-protocol.md:17-23`; `designcraft/apps/designcraft/src/control_server.rs:80-97`, `:122-124`, `:153-155`).
- An unknown method returns ``unknown method `x` ``, and the connection stays open (`designcraft/crates/ui-egui/src/control.rs:359`).

**Connection limits**
- At most 16 connections. The seventeenth gets `{"ok": false, "error": "too many control connections"}` and is closed (`designcraft/apps/designcraft/src/control_server.rs:23-24`, `:43-47`; `designcraft/docs/control-protocol.md:23-24`).
- Idle connections are **not closed** and each takes one of the 16 slots (`designcraft/apps/designcraft/src/control_server.rs:58-66`; test `:270-271`).
- The response deadline is 60 s, after which `{"ok": false, "error": "timeout"}` arrives (`designcraft/apps/designcraft/src/control_server.rs:64`). The request stays queued and the UI thread may run it later (`:61-64`; `designcraft/crates/ui-egui/src/lib.rs:996-1011`).
- `ui.screenshot` also has an 8 s deadline, after which it returns `no frame was presented (screen locked or window hidden); use ui.render` (`designcraft/crates/ui-egui/src/lib.rs:1003-1008`, `:1054-1058`).
- A line is at most 4 MiB (`MAX_LINE`); a longer one gets an error and closes the connection (`designcraft/apps/designcraft/src/control_server.rs:20-22`, `:107-127`).
- All requests from all connections go through one channel to the UI thread and run one at a time. On one connection it is always: request, then response (`designcraft/apps/designcraft/src/control_server.rs:60-64`, `:132-157`; `designcraft/crates/ui-egui/src/lib.rs:786`, `:996-1011`).

**Methods** (routing: `designcraft/crates/ui-egui/src/control.rs:103-360`; list also in `designcraft/docs/control-protocol.md:32-49`)

| method | group | description | source (`designcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | read | all engine and UI commands (id, label, menu, shortcut, params, enabled; UI ones have `"ui": true`) | `:63-69`, `:119` |
| `document.inspect` | read | pages, spreads, objects, stories (overset), styles, swatches, selection | `:120` |
| `ui.inspect` | read | tool, UI state, view, `canvasRect`, `documents[{title,dirty}]`, `activeDocument`, dialog, perf | `:71-85`, `:121` |
| `ui.menu.list`, `ui.tool.list` | read | menu tree, tool groups | `:122`, `:124` |
| `ui.render {path?, page?, scale?, bleed?}` | read | page PNG without a window (without `path` returns base64); `page` starts at 0 | `:326-351`, `:380-389` |
| `engine.execute`, `ui.menu.invoke`, `command` `{command\|id, params}` | edit | any engine or UI command; `command` is an undocumented alias. `ui.menu.invoke` **without** `params` acts like a menu choice (opens a dialog) | `:107-118` |
| `ui.pointer {events[], mods?}` | edit | the active tool (down/drag/up/move/doubleclick), returns the selection | `:125-157` |
| `ui.text {text}` | edit | `text.insert` at the given caret or typing into the focused field | `:219-233` |
| `app.open {path}` | edit | `file.open` | `:352` |
| `app.save {path?}` | edit | `file.save` | `:353` |
| `app.export {path?, page?, scale?}` | edit | PNG/JPEG through `app.exportPng` (`scale` defaults to 2.0); without `path` opens the system dialog | `:354`; `designcraft/crates/ui-egui/src/menus.rs:1492-1520` |
| `ui.tool.select {tool}` | UI | tool choice | `:123` |
| `ui.key {key, shift?, alt?, cmd?, ctrl?, text?}` | UI | synthetic key | `:158-175` |
| `ui.move`, `ui.click`, `ui.drag` | UI | egui pointer in screen points (`button`, `count`, `steps` up to 10,000) | `:176-218` |
| `ui.set {…}` | UI | brightness, panel, rulers, guides, frameEdges, baselineGrid, textThreads, screenMode, zoom, page (from 1), fit, status, controlBar, closePanel, dockExpanded | `:234-287` |
| `ui.dialog.open {id, fields?}`, `.set {field, value}`, `.confirm`, `.cancel` | UI | dialogs | `:288-308` |
| `ui.resize {width, height}`, `ui.focus` | UI | window | `:309-318` |
| `ui.screenshot {path?, focus?=true}` | UI | PNG of the whole window; **focuses the window by default** | `:319-325` |
| — | jobs | **none**; everything is synchronous, only the screenshot waits for the next frame | `:103-360` |
| `app.quit` | other | `ViewportCommand::Close`, without asking | `:355-358` |

### Document commands (through `engine.execute {command, params}`; UI commands `app.*` work only in the running app)

| action | ID and main parameters | source |
|---|---|---|
| new document | `file.new {preset?, width?, height?, pages?, facingPages?, columns?, gutter?, margins?, bleed?, title?}`; `file.newSample {}`, `file.presets {}` | `designcraft/crates/engine/src/cmd/file.rs:15-19` |
| open | `file.open {path}` (`.designcraft` or `.idml`) → `{index, documentFonts, warnings}`; `file.openBytes {name, base64}`; `file.openIdml {path\|base64, name?}` | `designcraft/crates/engine/src/cmd/file.rs:20-23`; `designcraft/crates/engine/src/cmd/interchange.rs:15-17` |
| save | `file.save {path?}` (without `path` for a never-saved document it is an error); `file.saveAs {path}`; `file.saveACopy {path}` | `designcraft/crates/engine/src/cmd/file.rs:24-32`, `:234-260` |
| close | `file.close {index?}`; `file.activate {index}`; `document.list` → `[{index,title,dirty,active}]` | `designcraft/crates/engine/src/cmd/file.rs:53-61`; `designcraft/crates/engine/src/cmd/inspect.rs:14-16` |
| PDF export | `file.exportPdf {path?, pages?, spreads?, bleed?, marks?, standard?: none\|x4\|a2b, flatten?, tagged?, …}`; without `path` returns base64 | `designcraft/crates/engine/src/cmd/export.rs:11-13` |
| EPUB export | `file.exportEpub` and `file.exportFixedEpub` `{path?, title?, author?, language?, cover?}` | `designcraft/crates/engine/src/cmd/export.rs:14-21` |
| HTML and text export | `file.exportHtml {path?, …}`; `file.exportText {path?, format?: txt\|rtf\|tagged}` | `designcraft/crates/engine/src/cmd/export.rs:25-30` |
| booklet PDF export | `file.printBooklet {path?, type?}` | `designcraft/crates/engine/src/cmd/export.rs:22-24` |
| IDML and XML export | `file.exportIdml {path?, embedImages?}`; `file.exportXml {path?}` | `designcraft/crates/engine/src/cmd/interchange.rs:12-14`; `designcraft/crates/engine/src/cmd/xml.rs:303` |
| PNG/JPEG export | method `app.export {path, page?, scale?}`; UI `app.exportPng` | `designcraft/crates/ui-egui/src/control.rs:354`; `designcraft/crates/ui-egui/src/menus.rs:18`, `:1492` |
| export (UI) | `app.exportPdf`, `app.exportIdml`, `app.exportEpub`, `app.exportInteractivePdf`, `app.exportFixedEpub`, `app.exportHtml`, `app.exportXml`, `app.exportText` `{path?}`; without `path` they open a dialog | `designcraft/crates/ui-egui/src/menus.rs:19-30`, `:52-53`, `:779-796` |
| package, book | `file.package {dir, idml?, pdf?, instructions?}`; `book.exportPdf {path?}` | `designcraft/crates/engine/src/cmd/package.rs:195-203`; `designcraft/crates/engine/src/cmd/book.rs:195` |
| import / place | `file.place {path?\|base64?, name?, frame?, spread?, x?, y?, width?, pdfPage?, autoflow?, styleMap?, …}` for images, PDF, docx/rtf/txt/md, xlsx, IDML and `.designcraft` | `designcraft/crates/engine/src/cmd/file.rs:98-106` |
| import (other) | `place.load` and `place.drop`, `snippet.place`, `file.importXml {path\|text}`, `data.source.select`, `library.place` | `designcraft/crates/engine/src/cmd/file.rs:79-97`; `designcraft/crates/engine/src/cmd/xml.rs:370-377`; `designcraft/crates/engine/src/cmd/datamerge/mod.rs:31-37`; `designcraft/crates/engine/src/cmd/library.rs:95` |
| quit | method `app.quit`. An engine command for quitting **does not exist**; the macOS menu has the system Quit item | `designcraft/crates/ui-egui/src/control.rs:355-358`; `designcraft/apps/designcraft/src/native_menu.rs:53` |

### Risky actions

**Quit**
- `app.quit` closes the window **without asking** about unsaved documents:
  - `close_requested` handling exists only for the second window (`designcraft/crates/ui-egui/src/lib.rs:975`);
  - `on_exit` only saves settings (`designcraft/apps/designcraft/src/main.rs:62-68`).
- Everything after the last write to Recovery is lost. Writes happen every `recovery_minutes`: default 0.5 min, at least 5 s (`designcraft/crates/engine/src/lib.rs:242`; `designcraft/crates/ui-egui/src/lib.rs:771-779`). What was written comes back on the next start. **Changed by 0.12.0:** an orderly exit writes every open document to Recovery, and the UI command `app.quit` (Cmd+Q) asks (#617, #545; § Since 0.6.0).

**Close without saving**
- `engine.execute file.close` **never asks** and deletes the document's recovery copy (`designcraft/crates/ui-egui/src/menus.rs:1817-1819`: "Scripts and agents use `file.close`, which never asks"; `designcraft/crates/engine/src/lib.rs:372-384`).
- An out-of-range index returns success, and nothing happens.
- `ui.menu.invoke {command:"file.close"}` without `params` opens the `closeDocument` dialog with a `discard` field (`designcraft/crates/ui-egui/src/menus.rs:1820-1838`; `designcraft/crates/ui-egui/src/dialogs.rs:2078-2095`).

**Writing over an existing file**
- `file.save`, `file.saveAs`, `file.saveACopy` and all `file.export*` write through `std::fs::write`: they overwrite without asking, and there is no `overwrite` parameter (`designcraft/crates/engine/src/cmd/file.rs:30`, `:250`; `designcraft/crates/engine/src/cmd/export.rs:47`, `:62`, `:94`, `:163`; `designcraft/crates/engine/src/cmd/xml.rs:303-311`).
- `file.package` overwrites existing files, but refuses redirected folders (`designcraft/crates/engine/src/cmd/package.rs:40-70`).

**Deleting**
- No command deletes user files; only recovery entries are deleted on save and close (`designcraft/crates/engine/src/recovery.rs:39-47`).

**Plug-ins**
- **None**; `git grep -i "plug-?in"` across `crates` and `apps` finds nothing.

**Other destructive actions**
- `file.revert` cannot be undone (`designcraft/crates/engine/src/cmd/file.rs:33`).
- `book.paginate` and `book.syncStyles` overwrite the book's document files (`designcraft/crates/engine/src/cmd/book.rs:151-193`).
- `links.copyTo` writes files and relinks links (`designcraft/crates/engine/src/cmd/package.rs:204-212`). `links.relink`, `links.relinkFolder` and `links.embed` change links (`designcraft/crates/engine/src/cmd/links.rs:21-55`).
- `file.recovery.save`, `file.recovery.open` and `file.recovery.list {dir?}` accept an arbitrary folder (`designcraft/crates/engine/src/cmd/file.rs:34-45`).
- `file.print` **really prints**; there is `dryRun` (`designcraft/crates/engine/src/cmd/print.rs:15-23`).
- `help.*` open the browser (`designcraft/crates/ui-egui/src/menus.rs:161-166`).
- `script.run {text}` runs a sequence of commands (`designcraft/crates/engine/src/cmd/scripts.rs:28-37`).
- `prefs.set` is written permanently to `prefs.json` on exit (`designcraft/crates/engine/src/cmd/prefs.rs:47`; `designcraft/apps/designcraft/src/main.rs:99-111`).

### `designcraft-cli mcp`

**Modes**
- Headless is the default: an in-process engine with an empty Letter document; `--sample` opens a sample (`designcraft/apps/designcraft-cli/src/main.rs:139`, `:151-157`; `designcraft/crates/mcp/src/headless.rs:88-95`).
- `--connect PORT|HOST:PORT`; a bare port is completed to `127.0.0.1:PORT`. There is **no** default address, the value is required (`designcraft/apps/designcraft-cli/src/main.rs:138`, `:143-150`; `designcraft/crates/mcp/src/lib.rs:31-34`).
- **`--bridge` and `--headless` do not exist**; an unknown option is an error (`designcraft/apps/designcraft-cli/src/main.rs:136-141`).
- Connection:
  - 800 ms deadline for connecting and 90 s for reading (`designcraft/crates/mcp/src/backend.rs:39-56`);
  - a failed call is **not retried** ("operation may have completed; inspect state before retrying"), and the next call reconnects (`designcraft/crates/mcp/src/backend.rs:57-61`, `:79-86`; `designcraft/docs/mcp.md:53-55`).
- Headless supports only some methods (`designcraft/crates/mcp/src/headless.rs:233-252`):
  - `engine.execute`, `ui.menu.invoke` and `command`; `engine.commands` and `document.inspect`;
  - `ui.tool.*`, `ui.pointer`, `ui.key`, `ui.text`, `ui.render`;
  - `app.open`, `app.save` and `app.export`, while `app.quit` is a no-op.

  UI commands (`app.*`, `view.*`, `window.*`) report an error (`designcraft/crates/mcp/src/headless.rs:97-104`; `designcraft/docs/mcp.md:51`).
- The protocol is JSON-RPC 2.0 over stdio, versions `2025-06-18`, `2025-03-26` and `2024-11-05` (`designcraft/crates/mcp/src/server.rs:11-19`, `:29-30`, `:154-168`):
  - error codes: -32700, -32600, -32601, -32602, -32603 and -32002;
  - resources: `designcraft://document` and `designcraft://commands`.

**Other subcommands** (`designcraft/apps/designcraft-cli/src/main.rs:3-17`, `:61-106`, `:403-431`)
- `run` (headless build and export), `commands [FILTER]`, `describe ID`.
- `script [FILE|-] [--in|--sample] [--connect PORT] [--save] [--export] [--keep-going]`.
- `app [--port|--connect PORT] COMMAND [JSON]` (port defaults to 7979) and `app --method METHOD [JSON]`.
- `perf`, `bench`, `validate-pdf`, `links` and `--help`.

**Tools** (definitions: `designcraft/crates/mcp/src/tools.rs:83-391`; routing: `:523-605`; descriptions: `designcraft/docs/mcp.md:72-94`)

| tool | description / channel method | read only | source (`designcraft/crates/mcp/src/tools.rs`) |
|---|---|---|---|
| `list_commands` | `engine.commands` + `filter`/`enabledOnly` | yes | `:89`, `:526-530` |
| `execute` | `{command, params}` through `engine.execute` | no | `:104`, `:531-535` |
| `batch` | `commands[]` or `script`, references `$N.path`, stops at the first error | no | `:115`, `:536` |
| `inspect_document` | `document.inspect` | yes | `:138`, `:537` |
| `get_story`, `set_story_text` | `story.get`, `story.setText` | yes / no | `:147`, `:156`, `:538-544` |
| `new_document` | `file.new` or `file.newSample` | no | `:164`, `:545-552` |
| `open_document` | method `app.open` | no | `:187`, `:553` |
| `save_document` | `file.save {path?}` | no | `:194`, `:554` |
| `place_image` | `file.place` | no | `:201`, `:555-560` |
| `render_page` | `ui.render` → image | yes | `:222`, `:561` |
| `export_png` | method `app.export` (`path` required) | no | `:238`, `:562-565` |
| `screenshot` | `ui.screenshot` into a temporary file (only `--connect`) | yes | `:248`, `:487-501` |
| `select_tool`, `pointer`, `key`, `type_text` | `ui.tool.select`, `ui.pointer`, `ui.key`, `ui.text` | no | `:256`, `:264`, `:291`, `:306`, `:567-573` |
| `click`, `drag` | `ui.click`, `ui.drag` (only `--connect`) | no | `:314`, `:332`, `:574-578` |
| `menu_list`, `ui_inspect`, `ui_set` | `ui.menu.list`, `ui.inspect`, `ui.set` (only `--connect`) | yes / yes / no | `:347`, `:354`, `:361`, `:579-590` |
| `dialog_set`, `dialog_confirm`, `dialog_cancel` | `ui.dialog.*` (only `--connect`) | no | `:382`, `:388`, `:389`, `:591-602` |

### Releases

- **Installed release, checked 2026-10-24:** [`v0.12.0`](https://github.com/storytold/designcraft/releases/tag/v0.12.0) (2026-10-22) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- macOS: `designcraft-<ver>-macos-universal.dmg` and `designcraft-cli-<ver>-macos-universal.zip` (`designcraft/README.md:201-206`; template `designcraft-$VERSION-macos-$ARCH.dmg` / `designcraft-cli-$VERSION-macos-$ARCH.zip` in `designcraft/packaging/macos/package.sh:4-5`, `:43-44`).
- The DMG has `DesignCraft.app` and a shortcut to `Applications`; the volume is named `DesignCraft` (`designcraft/packaging/macos/package.sh:132-142`).
- The zip contains the folder `designcraft-cli-<ver>-macos-<arch>/` with `designcraft-cli`, the README and licenses (`designcraft/packaging/macos/package.sh:156-163`).
- Checksums are in `SHA256SUMS.txt` (`designcraft/README.md:197`).
- Other platforms: Windows `.msi` and `-portable.zip`; Linux `.AppImage`, `.flatpak`, `.deb`, `.rpm`, `.tar.gz` and `linux-riscv64.tar.gz`; `freebsd-x86_64.tar.gz`; `designcraft-web-<ver>.zip` (`designcraft/README.md:199-237`).
- A release is triggered by a push to the `release` branch or manually. The workflow calls the external `storytold/craft-common-actions/.github/workflows/release.yml@main` (`app-name: designcraft`), so upload and checksums are not in this repo (`designcraft/.github/workflows/release.yml:3-11`, `:23-28`).

### Notes

**Port conflict with VectorCraft**
- Both apps use 7979 by convention. When the port is taken, DesignCraft keeps running without the channel and reports it only on stderr (`designcraft/apps/designcraft/src/control_server.rs:28-33`).
- CraftCrew therefore assigns different ports and checks the connection after start.

**Dialogs block the UI thread, so all requests time out after 60 s.** Dialogs are opened by:
- `file.place` without `path`/`base64` (`designcraft/crates/engine/src/cmd/file.rs:272-274` → `designcraft/crates/ui-egui/src/lib.rs:608-611` → `designcraft/apps/designcraft/src/main.rs:180-186`);
- the method `app.export` without `path` (`designcraft/crates/ui-egui/src/menus.rs:1508-1513`);
- the UI command `app.save` for a document that was never saved (`designcraft/crates/ui-egui/src/menus.rs:759-770`);
- all `app.*Dialog` commands.

So `path` should always be sent. The method `app.save` (`designcraft/crates/ui-egui/src/control.rs:353`) is not the same as the UI command `app.save` (`designcraft/crates/ui-egui/src/menus.rs:13`): the method without `path` returns the error ``missing `path` (document has never been saved)`` (`designcraft/crates/engine/src/cmd/file.rs:236-239`).

**Other things for CraftCrew**
- `ui.screenshot` steals focus unless `"focus": false` is sent (`designcraft/crates/ui-egui/src/control.rs:320-322`).
- Before quitting or closing, check `document.list` or `ui.inspect` → `documents[].dirty`.
- The log is `<config>/logs/designcraft.log`, and the previous run stays in `designcraft.1.log` (`designcraft/README.md:128-134`; `designcraft/apps/designcraft/src/main.rs:239-245`).

**Differences between docs and code** (the code wins)
- `space` is `"screen"|"canvas"` in the docs (`designcraft/docs/control-protocol.md:40`), but in the code anything other than `"screen"` is spread space (`designcraft/crates/ui-egui/src/control.rs:9`, `:141-148`).
- `ui.set` in the code also accepts `status`, `controlBar`, `closePanel` and `dockExpanded` (`designcraft/crates/ui-egui/src/control.rs:242-285`). The comment at `:15` mentions `dockTab?` and `outline?`, which the code does not handle.
- The `app.*` methods have no parameters in the docs (`designcraft/docs/control-protocol.md:49`). The `command` alias and the `ctrl`/`text` parameters for `ui.key` are not documented.
- `ui.render` and `app.export` count pages from 0, and `ui.set page` from 1 (`designcraft/crates/ui-egui/src/control.rs:271-273`, `:380-389`).
- `designcraft/apps/designcraft/src/control_server.rs:2` says `designcraft mcp --connect`; the correct form is `designcraft-cli mcp --connect`.

**Extension in the package**
- Info.plist declares a document type with the extension **`pcraft`** (`designcraft/packaging/macos/Info.plist.in:48-70`), the same as PhotoCraft (`photocraft/packaging/macos/Info.plist.in:66`). The same goes for Windows (`designcraft/packaging/windows/designcraft.wxs:7`). **Changed by 0.12.0:** the extension is `designcraft` (`designcraft/packaging/macos/Info.plist.in@v0.12.0:96-98`).
- The real format is `.designcraft` (`designcraft/apps/designcraft/src/main.rs:171-173`; `designcraft/crates/ui-egui/src/lib.rs:1066`).

## EffectCraft

Repo `effectcraft` HEAD `0b2d85b8` (2026-10-12), version `0.8.0` (`effectcraft/Cargo.toml:6-7`; the only source of the version: `effectcraft/packaging/env.sh:15-24`). Not installed.

### Since 0.8.0 (refreshed for 0.16.0, 2026-10-24)

Installed now: 0.16.0 (`/Applications/EffectCraft.app`). Releases in between: 0.9.2, 0.10.0, 0.11.1, 0.13.0, 0.14.0, 0.15.0, 0.16.0; from 0.14.0 to 0.16.0 only documentation, CI and SonarCloud fixes went in, and the command lists and the 27 MCP tools are the same ([v0.15.0](https://github.com/storytold/effectcraft/releases/tag/v0.15.0), [v0.16.0](https://github.com/storytold/effectcraft/releases/tag/v0.16.0); `effectcraft-cli` 0.14.0 and 0.16.0, 2026-10-24). The rest of this section describes 0.8.0.

**Control channel**
- **Strict arguments since 0.10.0**: an unknown option, a missing, bad or `0` port in `--control`, or a bad `EFFECTCRAFT_CONTROL_PORT` (read only without `--control`) prints `effectcraft: …` and exits 1 before any window; `--control=PORT` and `--` are new, `-psn_*` is ignored (#1005; `effectcraft/apps/effectcraft/src/main.rs@v0.16.0:78-123`, `:152-157`; `effectcraft/docs/control-protocol.md@v0.16.0:9-10`).
- Every start writes `<config>/Logs/effectcraft.log` (the two runs before are kept); a failed bind goes there and to stderr (#923, 0.9.2; `effectcraft/apps/effectcraft/src/main.rs@v0.16.0:141-165`; `effectcraft/apps/effectcraft/src/control_server.rs@v0.16.0:27-33`).
- Profile: `EFFECTCRAFT_CONFIG_DIR` first, then a `portable.txt` / `EffectCraft.portable` beside the executable (`EffectCraftData`), then the platform folder (#1009; `effectcraft/crates/host/src/app_dirs.rs@v0.16.0:5-21`, `:58-60`). The Effects & Presets folder is outside it: `EC_PRESETS_DIR`, else `~/Documents/EffectCraft/Presets` from `HOME` (`effectcraft/docs/agents.md@v0.16.0:719-726`).
- `ui.set {viewer: {res}}` now writes the composition's resolution into the project (it becomes modified) and refuses an unknown value (`effectcraft/crates/ui-egui/src/control.rs@v0.16.0:231-240`).
- Unchanged: the methods and their dispatcher (`effectcraft/crates/ui-egui/src/control.rs@v0.16.0:176-466`), 16 connections, a 4 MiB line, no idle timeout, a 60 s deadline (`effectcraft/apps/effectcraft/src/control_server.rs@v0.16.0:21-23`, `:42`, `:63`).

**Document commands**
- New `file.importProject {path}` merges another `.ecproj` into the open project (#1104, 0.10.0).

**Risky actions**
- Unchanged: `app.quit {force: true}` (`effectcraft/crates/ui-egui/src/control.rs@v0.16.0:458-465`); every command of the list below exists in 0.16.0 with its condition (`templates.saveAs` `overwrite` true by default, `effectcraft/crates/engine/src/templates.rs@v0.16.0:820-822`).
- Not in the list below: `comp.savePreset` (replaces a preset of the same name) and `comp.deletePreset` write `prefs.json`, and `mcp`'s roots do not count that as a write (`effectcraft/crates/engine/src/commands/comp_more.rs@v0.16.0:172-221`; `effectcraft/crates/automation/src/confine.rs@v0.16.0:159`).
- `file.executeFile`: `confirmed: true` is ignored when a running script sends it (#1351, 0.11.1); `templates.delete` confirms only in the UI, the channel deletes at once (#1019, 0.10.0).

**`effectcraft-cli mcp`**
- **`--bridge` sends again only reads** (`engine.commands`, `ui.menu.list`, `ui.inspect`, `ui.elements`, `ui.viewer.*`, …); any other request whose reply is lost comes back as "outcome is unknown … inspect the app before retrying" (#1333, 0.11.1; `effectcraft/crates/automation/src/bridge.rs@v0.16.0:52-100`; `effectcraft/docs/agents.md@v0.16.0:46-49`).
- Flags as before: `--autosave`, `--bridge PORT`, the root flags, no `--connect` (checked with effectcraft-cli 0.16.0 --help, 2026-10-24).

**Releases**
- `v0.16.0` (2026-10-23) has every package CraftCrew uses; FreeBSD x86_64 only since 0.13.0 ([v0.13.0](https://github.com/storytold/effectcraft/releases/tag/v0.13.0)).

### Since 0.16.0 (refreshed for 0.25.1, 2026-12-08)

Installed now: 0.25.1 (`CFBundleShortVersionString` of `/Applications/EffectCraft.app`, read with `plutil`; `~/.craftcrew/bin/effectcraft/current` → `0.25.1`). Releases in between: 0.17.0 (2026-10-25), 0.18.0, 0.19.0, 0.20.0, 0.21.0, 0.21.1, 0.22.0, 0.23.0, 0.23.1, 0.24.0, 0.24.1 and 0.25.1 (2026-11-23 21:25 UTC, `f5ce0dc5`); the latest official release is 0.26.0 (2026-11-29), not installed. Read on 2026-12-08 without launching the app: the documentation at the tag from GitHub (`effectcraft/docs/…@v0.25.1`), the release notes (`https://api.github.com/repos/storytold/effectcraft/releases`), and the CLIs CraftCrew keeps in `~/.craftcrew/bin/effectcraft/<version>/`, run headless with `EFFECTCRAFT_CONFIG_DIR` in a temporary folder: `effectcraft-cli commands` of 0.9.2, 0.16.0 and 0.25.1 (compared by command id and by parameter text) and `mcp` `tools/list` of 0.16.0 and 0.25.1.

**Control channel**
- An app started with a control port does not wait for a person: the window opens without taking keyboard focus and the app skips crash recovery, the Home screen (unless `--home`) and the update check at start (`effectcraft/docs/control-protocol.md@v0.25.1:12-14`).
- **Waiting for a render:** `engine.execute` of `renderQueue.render` with `wait: true` (its default) keeps the window responsive while the reply waits (PR #3306, [v0.23.0](https://github.com/storytold/effectcraft/releases/tag/v0.23.0)). During that wait only `ui.inspect`, `ui.elements`, the command and menu listings, resize, focus and the commands `renderQueue.list`, `renderQueue.stop`, `editor.state`, `app.capabilities`, `command.list`, `scriptui.list` and `scriptui.get` are answered; other requests get an error, and they need another connection, since one connection answers in order. **The channel's 60 s request timeout still applies to a long render** (`effectcraft/docs/control-protocol.md@v0.25.1:63-81`).
- `jobs.list` lists the Progress panel's jobs, such as the footage check that runs in the background after a project is opened (`effectcraft/docs/control-protocol.md@v0.25.1:56-58`; `effectcraft/docs/agents.md@v0.25.1:192-196`).

**Document commands**
- 731 commands in 0.16.0, 766 in 0.25.1, none removed (681 in 0.9.2). New groups: `library.*` (8, the plug-in library: `library.list`, `library.refresh`, `library.preview`, `library.install`, `library.update`, `library.uninstall`, `library.missing`, `library.loadInstalled`), `journal.export` (the commands since the project was opened, as a replay script) and `timeline.revealMask`; `objectMatte.*` (5) came between 0.9.2 and 0.16.0 (the three command lists).
- Other new commands: `file.importAep` and `file.exportAep` (After Effects projects, with `dryRun` and `allowLosses`), `camera.exportBlender`, `comp.scale`, `comp.deleteAllMarkers`, `layer.unprecompose`, `layer.replaceSource`, `layer.quickSetAnchor`, `mask.setRoundness`, `keys.setMuted`, `effect.helpers.list` / `.load` / `.scan`, `effect.plugins.install`, `effect.pickCryptomatte`, `effect.cryptomatteAt`, `file.checkOutput {path}` (whether an export may be written there), `help.exportRepro`, `file.runStartupScripts`, `file.runShutdownScripts`, `scriptui.fileDialogs`, `scriptui.fileDialog`, `scriptui.resize`, `text.deleteSurrounding`, `path.toggleClosed` (the command lists of 0.16.0 and 0.25.1).
- The parameters of 51 commands changed. For an agent: `renderQueue.add` (+ `tga`, `exrCompression`, `exrBitDepth`), `comp.saveFrameAs` (+ `transparent`, default true), `file.exportTimeline` (+ `background`: it then runs as a job, `jobs.list` / `jobs.wait`), `file.import` (+ `newComp`), `layer.addItem` (+ `in`, `out`), `layer.newText` and `layer.setText` (+ `lineJoin`; a text layer's name follows its text until it is renamed) (the same lists).

**Long operations (jobs)**
- 33 commands take `wait`: `renderQueue.render`, `file.exportTimeline`, `file.import`, `footage.check`, `file.relinkFootage`, the trackers (`track.analyze`, `track.mask`, `track.warpStabilizer`, `warp.analyze`, `track.camera`, `camera.analyze`, `camera.deletePoints`), Roto Brush and Object Matte (`roto.propagate`, `roto.freeze`, `objectMatte.propagate`, `objectMatte.freeze`), `layer.sceneEditDetection`, content-aware fill (`contentFill.generate`, `layer.newContentAwareFill`), the model commands (`roto.model.*`, `face.model.*`) and the plug-in library (the command list of 0.25.1). In the app these run in the background unless `wait: true` (`effectcraft/docs/agents.md@v0.25.1:423`, `:463`, `:561-562`); `renderQueue.render` is the exception, its `wait` defaults to true.
- **Rendering without waiting:** `renderQueue.render {"wait": false}` returns the ids being rendered at once; `renderQueue.list` gives each item's status and `renderQueue.stop` stops it (`effectcraft/docs/mcp.md@v0.25.1:96-100`). While a render runs, every way of starting a second one is refused; other commands run and change the project but not the running render, which works on a snapshot taken at its start (`:78-87`). A stopped render removes exactly the files it opened; finished items stay (`:89-94`). CraftCrew sends `wait: false` for `renderQueue.render` itself and follows the queue, so `app_execute` answers when nothing renders any more and every file is complete, for up to `[hub] job_minutes` (60); an agent sends no `wait` (§ How CraftCrew sends requests › Long jobs).
- Progress of the other jobs: `jobs.list`, `jobs.wait` and `jobs.cancel {job?: render|track|maskTrack|warp|camera|roto|task:<n>|all}` (the command list of 0.25.1), and per feature `track.status`, `warp.status`, `camera.solveStatus`, `roto.status`, `objectMatte.status` (`effectcraft/docs/agents.md@v0.25.1:452`, `:493`, `:523`, `:570`).
- A confined `renderQueue.add` without `output` needs a saved project (#2479, PR #2636, [v0.19.0](https://github.com/storytold/effectcraft/releases/tag/v0.19.0)); the Render Queue picks the faster of the GPU and CPU renderers (PR #3336, [v0.23.1](https://github.com/storytold/effectcraft/releases/tag/v0.23.1)).

**Risky actions**
- New, and not in the list below: `library.install`, `library.update` and `library.preview` download a plug-in release and load its code, `library.refresh {catalog}` fetches a URL, `effect.plugins.install {path | folder}` copies a `.wasm` plug-in that is loaded on every start, `effect.helpers.load` and `effect.helpers.scan` start helper programs, and `file.runStartupScripts` / `file.runShutdownScripts` run the scripts in the Scripts folders (the command list of 0.25.1). `file.exportAep` writes a file.

**`effectcraft-cli mcp`**
- The 27 tools are the same in 0.16.0 and 0.25.1 (`tools/list` of both, headless); `list_commands` and `list_effects` take `compact: true` (#2020, PR #2344, 0.19.0).
- Headless, `renderQueue.render` runs as a background job while the server keeps reading requests; `params._meta.progressToken` opts into `notifications/progress` (at most ten a second), and `notifications/cancelled` stops it at the next batch of frames (`effectcraft/docs/mcp.md@v0.25.1:69-76`, `:89-94`). Bridge calls, `wait: false` and batches report no progress (`:96-97`).
- After a broken connection the bridge sends again only read-only queries; timeouts and malformed replies are never sent again (`effectcraft/docs/agents.md@v0.25.1:50-53`).

**Releases**
- [`v0.25.1`](https://github.com/storytold/effectcraft/releases/tag/v0.25.1) has `effectcraft-0.25.1-macos-universal.dmg`, `effectcraft-cli-0.25.1-macos-universal.zip` and `SHA256SUMS.txt` among its 50 files (the releases API, 2026-12-08).

### Package (macOS)

- `.app`: `EffectCraft.app` (`effectcraft/packaging/macos/package.sh:42`, `:130`). The executable is `Contents/MacOS/EffectCraft`: `CFBundleExecutable` = `EffectCraft` (`effectcraft/packaging/macos/Info.plist.in:13-14`), into which the cargo binary `effectcraft` is copied (`effectcraft/packaging/macos/package.sh:103-104`). `CFBundleName` and `CFBundleDisplayName` are `EffectCraft` (`effectcraft/packaging/macos/Info.plist.in:9-12`).
- Bundle id: `ai.storyteller.effectcraft` (`effectcraft/packaging/macos/Info.plist.in:15-16`). The document is `ai.storyteller.effectcraft.document`, with the extensions `ecproj` and `ecprojx` (`effectcraft/packaging/macos/Info.plist.in:60-85`).
- `-cli` in the `.app`: **none**, only the desktop binary goes into the `.app` (`effectcraft/packaging/macos/package.sh:102-104`). The CLI is a separate zip (`effectcraft/packaging/macos/package.sh:157-166`; `effectcraft/docs/agents.md:54`: "the `.app` holds only the desktop app").

### Control channel

**Enabling**
- Flag `--control <port>` or env `EFFECTCRAFT_CONTROL_PORT`; the flag takes precedence (`effectcraft/apps/effectcraft/src/main.rs:8-9`, `:75-80`, `:95`; `effectcraft/docs/control-protocol.md:5-7`).
- A port that can't be parsed silently disables the channel (`--control abc` → `None`, `effectcraft/apps/effectcraft/src/main.rs:76`, `:80`). **Changed in 0.10.0:** it stops the app with exit 1 (#1005; § Since 0.8.0).
- **There is no default port**: `control_port: Option<u16>`, `Default` is `None` (`effectcraft/apps/effectcraft/src/main.rs:63-71`). `9877` appears only in examples (`effectcraft/docs/control-protocol.md:6`; `effectcraft/.mcp.json`).
- Listens only on `127.0.0.1:<port>` (`effectcraft/apps/effectcraft/src/control_server.rs:27`; `effectcraft/docs/control-protocol.md:9`).
- If the bind fails, the app runs **without** the channel and reports it only on stderr (`effectcraft/apps/effectcraft/src/control_server.rs:28-33`).
- With `--control` the app doesn't take focus, disables App Nap, doesn't offer crash recovery, doesn't show the Home screen and doesn't show the lost-GPU dialog (`effectcraft/apps/effectcraft/src/main.rs:115-116`, `:177`, `:192`, `:219`, `:259-262`, `:382-408`).

**Token**
- **None**: "The port has no authentication, so only enable it while you use it." (`effectcraft/docs/control-protocol.md:22-23`). There is no token check in `effectcraft/apps/effectcraft/src/control_server.rs`.

**Automation roots**
- The desktop app and the control channel **don't have them**; the parser only knows `--control`, `--demo`, `--empty`, `--home` and `--version` (`effectcraft/apps/effectcraft/src/main.rs:78-86`).
- They exist only in `effectcraft-cli mcp`: `--automation-read-root DIR` and `--automation-write-root DIR`, both repeatable (`effectcraft/apps/effectcraft-cli/src/main.rs:120-122`, `:609-613`; `effectcraft/docs/mcp.md` § Confining file access).
- Rules:
  - reading only under a read or write root, writing only under a write root; without a write root nothing is written;
  - paths must be absolute and without `..`, symlinks are resolved (`effectcraft/crates/automation/src/confine.rs:111-133`);
  - the roots must exist (`canonicalize`, `effectcraft/crates/automation/src/confine.rs:104-109`).
- What is checked:
  - named parameters with a path (`effectcraft/crates/automation/src/confine.rs:46-87`);
  - every other absolute path in the parameters (`effectcraft/crates/automation/src/confine.rs:181-186`);
  - the implicit writes of `file.save`, `file.incrementAndSave`, `renderQueue.render`, `render.preRender` (`effectcraft/crates/automation/src/confine.rs:90`, `:191-193`);
  - `renderQueue.*` and `prefs.set`, which are treated as writes (`effectcraft/crates/automation/src/confine.rs:159`).
- While roots are set, the following are refused:
  - the commands `script.run`, `file.runScript`, `file.installScript`, `file.installScriptUIPanel`, `file.uninstallScript`, `file.executeFile`, `file.revealInFinder`, `layer.openSource`, `help.revealLogFile`, `file.autoSave` (`effectcraft/crates/automation/src/confine.rs:32-43`);
  - the MCP tools `control`, `ui_click`, `ui_drag`, `ui_key`, `ui_type`, `ui_set`, `script_ui` (`effectcraft/crates/automation/src/tools.rs:105-118`).
- The check runs only in the CLI process's `Backend::exec` (`effectcraft/crates/automation/src/backend.rs:62-76`); **a raw TCP client bypasses it**.

**Isolated profile**
- Env `EFFECTCRAFT_CONFIG_DIR` changes the whole config folder. The default is `~/Library/Application Support/EffectCraft` (`effectcraft/crates/host/src/lib.rs:98-113`; `effectcraft/docs/agents.md:79`). There is no flag for it (`effectcraft/apps/effectcraft/src/main.rs:78-86`).
- The folder contains:
  - `prefs.json` (`effectcraft/docs/preferences.md:12-17`), `workspaces.json` (`effectcraft/docs/control-protocol.md:73-77`), `window.json` (`effectcraft/apps/effectcraft/src/window.rs:3`, `:10`);
  - `session.lock` for recovery, which isn't written with `--control` (`effectcraft/docs/preferences.md:213-215`; `effectcraft/apps/effectcraft/src/main.rs:177`), and `launch-pending` (`effectcraft/docs/preferences.md:41`);
  - `Plug-ins/`, which is loaded at launch (`effectcraft/apps/effectcraft/src/main.rs:165-171`), and `models/` (`effectcraft/crates/host/src/lib.rs:84`);
  - `Scripts/`, `Scripts/ScriptUI Panels/` and `script_settings.json` (`effectcraft/docs/plugins.md:15`, `:19`, `:22`);
  - `EffectCraft Auto-Save` for unnamed projects and `…/MCP/` for `mcp --autosave` (`effectcraft/docs/preferences.md:210`, `:219-223`; `effectcraft/docs/agents.md:75-79`).

**Format**
- TCP, one JSON object per line in both directions; responses on one connection arrive in order (`effectcraft/docs/control-protocol.md:9-13`).
- Request: `{"id":1,"method":"engine.execute","params":{"command":"comp.new","params":{"name":"A"}}}` (`effectcraft/docs/control-protocol.md:28`). `id` is echoed back (default `null`), `params` defaults to `{}` (`effectcraft/apps/effectcraft/src/control_server.rs:97`).
- Success: `{"id":1,"ok":true,"result":…}`; error: `{"id":1,"ok":false,"error":"message"}`. The error is just text, without numeric codes (`effectcraft/docs/control-protocol.md:13`; `effectcraft/crates/ui-egui/src/control.rs:141-146`).
- Special errors:
  - unknown method: ``"unknown method `x`"`` (`effectcraft/crates/ui-egui/src/control.rs:446`);
  - timeout: `{"ok":false,"error":"timeout"}` (`effectcraft/apps/effectcraft/src/control_server.rs:63`);
  - a line that isn't a request (not JSON, not an object, no `method`, bad UTF-8): one response **without `id`** with "…; closing the connection", then the connection is closed (`effectcraft/apps/effectcraft/src/control_server.rs:79-98`, `:149-150`).

**Connection limits**
- At most 16 concurrent connections. The next one gets `{"ok":false,"error":"too many control connections"}` and is closed immediately (`effectcraft/apps/effectcraft/src/control_server.rs:22-23`, `:42-46`).
- A line is at most 4 MiB; a longer one gives an error and closes the connection (`effectcraft/apps/effectcraft/src/control_server.rs:19-21`, `:117-118`).
- An idle connection is **not closed** (no read timeout; `effectcraft/apps/effectcraft/src/control_server.rs:57-65`, test `:265-266`). So 16 forgotten connections block the channel.
- The response deadline is 60 s, but the request isn't cancelled (`effectcraft/apps/effectcraft/src/control_server.rs:63`; `effectcraft/docs/control-protocol.md:16`).
- Elements that don't exist yet are retried for up to 3 s (`effectcraft/crates/ui-egui/src/lib.rs:1431`, `:1439-1445`).
- Screenshot:
  - waits 0.35 s and has a 4 s deadline (`effectcraft/crates/ui-egui/src/lib.rs:50`, `:1461-1463`);
  - when the window is covered or minimized, it returns an error immediately (`effectcraft/crates/ui-egui/src/lib.rs:1455-1457`).

**Methods** (dispatcher: `effectcraft/crates/ui-egui/src/control.rs:167-447`)

| method | group | description | source |
|---|---|---|---|
| `engine.commands` `{filter?, enabledOnly?}` | read | command catalog | `effectcraft/crates/ui-egui/src/control.rs:190`; `effectcraft/docs/control-protocol.md:38` |
| `ui.menu.list` | read | menu tree with enabled state | `effectcraft/crates/ui-egui/src/control.rs:194` |
| `ui.inspect` | read | UI state, `keyboardFocus`, `windowFocused`, `workspaceStorageError` | `effectcraft/crates/ui-egui/src/control.rs:195`; `effectcraft/docs/control-protocol.md:56` |
| `ui.elements` `{prefix?}` | read | `[{id,label,rect}]` | `effectcraft/crates/ui-egui/src/control.rs:196` |
| `ui.viewer.locate`, `ui.viewer.hit`, `ui.timeline.locate` | read | coordinate conversion | `effectcraft/crates/ui-egui/src/control.rs:381-406` |
| `ui.screenshot` `{path?, panel?, id?}` | read (writes PNG) | screenshot of the window, a panel or an element | `effectcraft/crates/ui-egui/src/control.rs:419-425` |
| `render.frame` `{comp?, time?, max_side?, path?, base64?, transparent?}` | read (writes PNG) | renders a frame | `effectcraft/crates/ui-egui/src/control.rs:426`, `:450-470` |
| `engine.execute` `{command, params?}` | edit | any engine command, like headless, without dialogs | `effectcraft/crates/ui-egui/src/control.rs:171-189`; `effectcraft/docs/control-protocol.md:35` |
| `ui.menu.invoke` `{id, params?}` | edit / UI | like a menu click, may open a dialog | `effectcraft/crates/ui-egui/src/control.rs:171-181`; `effectcraft/docs/control-protocol.md:36` |
| `ui.set` | UI | tool, workspace, theme, viewer, timeline… | `effectcraft/crates/ui-egui/src/control.rs:200` |
| `ui.panel.show`, `ui.panel.close` `{panel}` | UI | panels | `effectcraft/crates/ui-egui/src/control.rs:295` |
| `ui.click`, `ui.move`, `ui.drag`, `ui.scroll`, `ui.key`, `ui.type` | UI | synthetic input; the response arrives after processing | `effectcraft/crates/ui-egui/src/control.rs:304-380`; `effectcraft/docs/control-protocol.md:91-98` |
| `ui.playback` `{action: play\|stop\|toggle\|status}` | UI / read | playback | `effectcraft/crates/ui-egui/src/control.rs:407-418` |
| `ui.resize`, `ui.focus` | UI | window size, taking focus | `effectcraft/crates/ui-egui/src/control.rs:427-437` |
| — | jobs | **no** dedicated methods; goes through `engine.execute`: `jobs.list`, `jobs.wait`, `renderQueue.render {wait?}`, `renderQueue.list`, `renderQueue.stop`, `footage.check {wait?}` | `effectcraft/crates/engine/src/commands/panels_cmds.rs:230-232`; `effectcraft/crates/engine/src/commands/render_queue.rs:1048-1050`; `effectcraft/crates/engine/src/commands/file_more.rs:972-980` |
| `app.quit` `{force?}` | other | quits the app | `effectcraft/crates/ui-egui/src/control.rs:438-445` |

### Document commands

| action | ID and main parameters | source |
|---|---|---|
| open | `file.open {path}` (`.ecproj` JSON or `.ecprojx` XML) → `{path, savedBy, repaired}`; `file.openRecent {index?\|path?}`; `file.openDemoProject {}` | `effectcraft/crates/engine/src/commands/file.rs:712`, `:40-72`, `:711`; `effectcraft/crates/engine/src/commands/settings.rs:219-220` |
| new document | `file.newProject {}` (may load a template from settings); `file.newFromTemplate` (opens Home → Templates); `comp.new {name?, width?, height?, frameRate?, duration?, background?, …}` | `effectcraft/crates/engine/src/commands/file.rs:710`, `:15-27`; `effectcraft/crates/engine/src/templates.rs:935`; `effectcraft/crates/engine/src/commands/comp.rs:282-288` |
| import | `file.import {paths, sequence?, frameRate?, importAs?, addToComp?, …}`, `file.importMultiple {paths}`, `file.importPlaceholder`, `file.importSolid`, `file.importLottie {path}`, `file.importTimeline {path, format?}`, `file.replaceFootage {path}` | `effectcraft/crates/engine/src/commands/file.rs:717-725`; `effectcraft/crates/engine/src/commands/file_more.rs:938-949`, `:1036`; `effectcraft/crates/engine/src/commands/lottie.rs:65`; `effectcraft/crates/engine/src/commands/timeline.rs:210` |
| save | `file.save {path?}`; `file.saveAs {path}` (a `.ecprojx`/`.xml` path gives XML); `file.incrementAndSave {}`; `file.saveCopy {path}`; `file.saveCopyAsXml {path}`; `file.revert {}` | `effectcraft/crates/engine/src/commands/file.rs:713-716`, `:96-133`; `effectcraft/crates/engine/src/commands/file_more.rs:937`; `effectcraft/crates/engine/src/commands/app_more.rs:590` |
| export (render) | `renderQueue.add {comp?, format, output?, skipExisting?, …}` with the formats `h264`, `hevc`, `av1`, `prores`, `uncompressed`, `webm`, `png`, `jpeg`, `tiff`, `exr`, `gif`, `wav`, `aiff`, then `renderQueue.render {wait?}` (default `true`). Also: `renderQueue.list`, `renderQueue.stop`, `renderQueue.setOutput {path}`, `renderQueue.setOutputModule`, `render.addOutputModule`, `render.preRender {output?}`, `render.saveCurrentPreview {path}` | `effectcraft/crates/engine/src/commands/render_queue.rs:997-1050` |
| export (other) | `comp.saveFrameAs {path}` (PNG), `comp.saveFrameAsPsd {path}`, `comp.saveFrameAsExr {path}`, `file.exportLottie {comp?, path}`, `file.exportTimeline {comp?, path, format?, prerender?}`, `essential.exportTemplate {path}`, `file.collectFiles {folder}` | `effectcraft/crates/engine/src/commands/comp_more.rs:172`; `effectcraft/crates/engine/src/commands/frame_export.rs:222`, `:231`; `effectcraft/crates/engine/src/commands/lottie.rs:57`; `effectcraft/crates/engine/src/commands/timeline.rs:219`; `effectcraft/crates/automation/src/confine.rs:84`; `effectcraft/crates/engine/src/commands/file_more.rs:959` |
| close | `file.closeProject {}` (replaces it with an empty project); `file.close {comp?}` and `comp.close {comp?}` close only the composition | `effectcraft/crates/engine/src/commands/file_more.rs:74-77`, `:935-936`; `effectcraft/crates/engine/src/commands/comp.rs:302` |
| quit | control method `app.quit {force?}`; menu command `app.quit` (Cmd+Q) | `effectcraft/crates/ui-egui/src/control.rs:438-445`; `effectcraft/crates/engine/src/commands/frontend.rs:35` |

### Risky actions

**Quitting**
- `app.quit {"force": true}` quits the app without asking and loses unsaved work (`effectcraft/crates/ui-egui/src/control.rs:439-443`; `effectcraft/docs/control-protocol.md:63`).
- Without `force`, and with changes, a Save / Don't Save / Cancel dialog opens (`dialog.unsaved.save`, `dialog.unsaved.dontSave`, `dialog.unsaved.cancel`).
- `ok` arrives **immediately**, before the window closes (`effectcraft/crates/ui-egui/src/control.rs:443-444`).

**Closing without saving**
- Through `engine.execute` the commands `file.open`, `file.newProject`, `file.closeProject`, `file.revert` and `file.openDemoProject` **never ask**: a modified project is silently discarded (`effectcraft/docs/agents.md:296-300`; `effectcraft/crates/ui-egui/src/panels/unsaved.rs:5`; `effectcraft/crates/engine/src/commands/file_more.rs:74-77`).
- The same holds for the MCP tool `open_project` (`effectcraft/docs/agents.md:86-87`).
- Through `ui.menu.invoke` the same commands ask.

**Writing over an existing file**
- `file.save`, `file.saveAs` and `file.saveCopy` write without a check and have no `overwrite` (`effectcraft/crates/engine/src/commands/file.rs:104-122`; `effectcraft/crates/engine/src/commands/file_more.rs:79-82`). The write is atomic: a temporary file, then a rename (`effectcraft/docs/preferences.md:211-212`).
- Render outputs aren't checked either; `skipExisting` only skips existing frames of a sequence (`effectcraft/crates/engine/src/commands/render_queue.rs:1002`; `effectcraft/crates/export/src/lib.rs:267`).
- `renderQueue.setOutput {item?|index?, module?, path}` names the file a later `renderQueue.render` writes (0.25.1 `engine.commands`); the policy checks its `path` like a save. `renderQueue.add`, `render.addOutputModule` and `render.preRender` name it in `output`, which is always checked.
- `file.incrementAndSave` finds a free name by itself (`effectcraft/crates/engine/src/commands/file.rs:124-128`).
- `templates.saveAs` has `overwrite`, default `true` (`effectcraft/crates/engine/src/templates.rs:820-822`, `:930`).

**Deleting**
- `roto.model.remove {id}` and `face.model.remove {id}` delete the model file (`effectcraft/crates/engine/src/models.rs:395`, `:432`, `:461`).
- `file.uninstallScript {name}` (`effectcraft/crates/engine/src/commands/scripts.rs:357`).
- `templates.delete {id}` (`effectcraft/crates/engine/src/templates.rs:934`) and `renderQueue.deleteTemplate` (`effectcraft/crates/engine/src/commands/render_queue.rs:1061`).
- `edit.purge` with a `what` value that touches the disk (`effectcraft/crates/engine/src/commands/edit.rs:877`).
- A cancelled render deletes partial outputs (`effectcraft/docs/mcp.md:76-78`).

**Installing plug-ins and code**
- `effect.plugins.load {path|folder}` loads WASM (`effectcraft/crates/engine/src/commands/effect.rs:508-516`). `<config>/Plug-ins` is loaded automatically at launch (`effectcraft/apps/effectcraft/src/main.rs:166-170`).
- `file.installScript` and `file.installScriptUIPanel` copy into `Scripts/` (`effectcraft/crates/engine/src/commands/scripts.rs:339-356`).
- `roto.model.install`, `roto.model.download`, `face.model.install` and `face.model.download`; download uses the system `curl` (`effectcraft/crates/engine/src/models.rs:414-457`).

**Other**
- Running code:
  - `file.runScript` and `script.run` (`effectcraft/crates/engine/src/commands/file_more.rs:990-1000`);
  - `file.executeFile {path, confirmed?}`, which requires permission in settings and a confirmation (`effectcraft/crates/engine/src/commands/app_more.rs:182-200`, `:592`).
- `prefs.set` and `prefs.reset` permanently change `prefs.json` (`effectcraft/docs/preferences.md:22-28`).
- `renderQueue.render` with the default `wait: true` **blocks the UI thread** until the render finishes (`effectcraft/crates/engine/src/render_queue.rs:510-512`):
  - after 60 s the channel returns `timeout`, and the render continues;
  - CraftCrew therefore always sends it with `"wait": false` and follows `renderQueue.list` (§ Long jobs);
  - it may trigger an auto-save (`effectcraft/crates/engine/src/commands/render_queue.rs:671-680`).

### `effectcraft-cli mcp`

**Modes**
- Headless is the default, with an **empty** project (`effectcraft/apps/effectcraft-cli/src/main.rs:29`, `:608`). `--demo`, `--project F.ecproj`, `--empty` or `--gpu` can be added (`effectcraft/apps/effectcraft-cli/src/main.rs:324-361`; `effectcraft/docs/agents.md:38-42`).
- `--bridge PORT` or `--bridge host:port`, loopback only (`127.0.0.1`, `localhost`, `[::1]`; `effectcraft/crates/automation/src/bridge.rs:22-28`). There is no default address; `.mcp.json` uses `9877`.
- `--bridge` together with `--project` or `--demo` is a usage error (`effectcraft/apps/effectcraft-cli/src/main.rs:325-329`).
- `--autosave` works only headless (`effectcraft/apps/effectcraft-cli/src/main.rs:605-607`, `:615-619`).
- `--automation-read-root` and `--automation-write-root` (`effectcraft/apps/effectcraft-cli/src/main.rs:609-613`).
- **No** `--connect`; `git grep -- --connect` finds only `curl --connect-timeout`.
- The transport is JSON-RPC over stdio, versions `2025-06-18`, `2025-03-26` and `2024-11-05` (`effectcraft/crates/automation/src/server.rs:14`).
- The bridge client has a 5 s connect deadline and a 65 s read deadline, and one retry only if the connection is dead (`effectcraft/crates/automation/src/bridge.rs:13`, `:43-45`, `:54-97`). **Changed in 0.11.1:** only reads are sent again (#1333; § Since 0.8.0).

**Other subcommands**
- `info`, `commands`, `exec`, `run`, `props`, `get`, `set`, `render-frame`, `render` (including `--queue` and `--template`), `script`, `bench` and `--version` (`effectcraft/apps/effectcraft-cli/src/main.rs:92-124`, `:268`).
- The exit code is 1 for an error and 2 for a usage error (`effectcraft/docs/agents.md:596-597`).

**Tools**
- Definitions are in `effectcraft/crates/automation/src/tools.rs:544-975`.
- Bridge-only tools are hidden in headless mode (`effectcraft/crates/automation/src/tools.rs:101-104`, `:113-115`).
- Resources: `effectcraft://document` and `effectcraft://commands` (`effectcraft/crates/automation/src/server.rs:224-237`).

| tool | description | source (`effectcraft/crates/automation/src/tools.rs`) |
|---|---|---|
| `list_commands`, `command_list` | command catalog | `:544`, `:913` |
| `describe_command` | one command with its JSON schema | `:560` |
| `execute_command`, `command_run` | running a command | `:572`, `:929` |
| `batch` (atomic), `command_batch` (step by step) | several commands | `:897`, `:961` |
| `run_script` | AE-style JS script | `:588` |
| `get_project`, `get_comp`, `get_layer`, `get_property`, `get_state`, `doc_inspect` | reading | `:603-634`, `:721`, `:973` |
| `set_property`, `add_keyframe`, `add_effect` | edits | `:646-682` |
| `list_effects`, `list_fonts` | catalogs | `:698`, `:705` |
| `render_frame` (writes a file with `path`), `render_preview` | PNG of a frame | `:728`, `:944` |
| `open_project {path\|demo\|new}`, `save_project {path?}` | opening (`file.open`, `file.openDemoProject`, `file.newProject`) and saving (`file.saveAs`, `file.save`) | `:747`, `:756`, `:411-431` |
| `undo`, `redo`, `history` | history | `:763-777` |
| `script_ui` | ScriptUI windows | `:784` |
| `screenshot`, `ui_inspect`, `ui_elements`, `ui_click`, `ui_drag`, `ui_key`, `ui_type`, `ui_set`, `control` | only with `--bridge`: the live window | `:802-890` |

### Releases

- **Installed release, checked 2026-10-24:** [`v0.16.0`](https://github.com/storytold/effectcraft/releases/tag/v0.16.0) (2026-10-23) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- macOS: `effectcraft-<v>-macos-universal.dmg` and `effectcraft-cli-<v>-macos-universal.zip` (`effectcraft/docs/releasing.md:55`; `effectcraft/packaging/macos/package.sh:4-5`, `:43-44`). For 0.8.0 these are `effectcraft-0.8.0-macos-universal.dmg` and `effectcraft-cli-0.8.0-macos-universal.zip`.
- The DMG has the volume `EffectCraft` with `EffectCraft.app` and a shortcut to `/Applications` (`effectcraft/packaging/macos/package.sh:130-131`, `:145`).
- The zip contains the folder `effectcraft-cli-<v>-macos-<arch>/` with `effectcraft-cli` and README/LICENSE (`effectcraft/packaging/macos/package.sh:159-166`).
- Checksums are in `SHA256SUMS.txt` (`effectcraft/docs/releasing.md:30-31`). It is made by the shared workflow `storytold/craft-common-actions/.github/workflows/release.yml@main`, which isn't in this repo (`effectcraft/.github/workflows/release.yml:23`).
- Other platforms (`.msi`, `-portable.zip`, `.AppImage`, `.deb`, `.rpm`, `.tar.gz`, `.flatpak`, `.zsync`, `effectcraft-web-<v>.zip`): `effectcraft/docs/releasing.md:56-65`.
- The release is a draft `EffectCraft v<v>` with the tag `v<v>` (`effectcraft/docs/releasing.md:6`, `:29`).

### Notes

**Differences between the docs and the code** (the code wins)
- The docs say requests are retried for "a few frames" (`effectcraft/docs/control-protocol.md:15-16`), while the code retries for up to 3 s (`effectcraft/crates/ui-egui/src/lib.rs:1431`, `:1440`).
- `render.frame` also accepts the undocumented `transparent`, `seconds` and `maxSide` (`effectcraft/crates/ui-egui/src/control.rs:459-461`).
- `engine.execute` and `ui.menu.invoke` accept both `command` and `id` (`effectcraft/crates/ui-egui/src/control.rs:172`).
- An unknown `ui.playback` action works as toggle (`effectcraft/crates/ui-egui/src/control.rs:409-414`).
- The USAGE for `mcp` lists only `--autosave | --bridge` (`effectcraft/apps/effectcraft-cli/src/main.rs:119`), but `--demo`, `--project`, `--empty` and `--gpu` work too (`:608`, `:324-361`).
- `EFFECTCRAFT_CONFIG_DIR` is described only in `effectcraft/docs/agents.md:79`.

**Launching**
- Unknown arguments are treated as files to import (`effectcraft/apps/effectcraft/src/main.rs:85`, `:186-191`). **Changed in 0.10.0:** an unknown option stops the app; only non-option arguments (or those after `--`) are files (#1005).
- `--version` prints `effectcraft <ver>` (`effectcraft/apps/effectcraft/src/main.rs:95-97`).
- A failed bind is reported only on stderr, so CraftCrew has to check itself that the port is open.

**Confining files**
- The control channel has neither a token nor automation roots. CraftCrew has to confine paths itself or go through `effectcraft-cli mcp --bridge … --automation-*-root`.

**Background work**
- The desktop auto-save writes an `EffectCraft Auto-Save` folder next to the user's project (`effectcraft/docs/preferences.md:207-210`).
- After `file.open` the desktop runs `footage.check` in the background, which shows up in `jobs.list` (`effectcraft/apps/effectcraft/src/main.rs:161`; `effectcraft/docs/agents.md:185-186`).

**Screenshots and dialogs**
- `ui.screenshot` doesn't work while the window is covered or minimized, and `ui.focus` takes focus away from the user. For composition pixels `render.frame` is better.
- `ui.menu.invoke` may open a native file dialog (sheet), which waits for the user (`effectcraft/apps/effectcraft/src/main.rs:251-255`; `effectcraft/docs/control-protocol.md:36`).

**Long renders**
- Use `renderQueue.render {"wait": false}` and track them with `renderQueue.list` and `renderQueue.stop` (`effectcraft/docs/mcp.md:82-85`). On the control channel CraftCrew does that itself for `app_execute` and for a transfer (§ Long jobs); through the official tools (`effectcraft__…`, `app_tool`) the agent does it, and `app_wait {app: "effectcraft"}` follows the queue.

## FilmCraft

Repo `filmcraft` HEAD `0800a8b0` (2026-10-11), version `0.6.0` (`filmcraft/Cargo.toml:7`; the only place for the version according to `filmcraft/docs/releasing.md:13-14`). Not installed.

### Since 0.6.0 (refreshed for 0.12.0, 2026-10-24)

Installed now: 0.12.0 (`/Applications/FilmCraft.app`; `filmcraft --version` prints `filmcraft 0.12.0`, `filmcraft/apps/filmcraft/src/main.rs@v0.12.0:90-93`). Releases in between: 0.7.2, 0.8.0, 0.9.0, 0.10.0, 0.11.0, 0.12.0; from 0.10.0 to 0.12.0 the command lists and the 17 MCP tools are the same. The rest of this section describes 0.6.0.

**Control channel**
- `filmcraft/crates/ui-egui/src/control.rs` and `filmcraft/apps/filmcraft/src/control_server.rs` are the same at `v0.12.0` as at the HEAD this section was written from, so its methods and limits hold (16 connections, a 4 MiB line, no idle timeout, a 60 s deadline).
- New launch flag `--graphics default|dx12|software` (`filmcraft/apps/filmcraft/src/args.rs@v0.12.0:21-23`, `:92-95`); a bad port, an unknown option or a bad env value still exit 2 (`:84`, `:113`). `--control-input-only` now lets the menu's Quit through (#2006; `filmcraft/crates/ui-egui/src/lib.rs@v0.12.0:1847-1851`). The session log is `<data dir>/Logs/filmcraft.log` (`filmcraft/apps/filmcraft/src/main.rs@v0.12.0:20`, `:99-110`).
- `engine.commands` lists the engine's commands only, so the UI command `app.quit` is not in it, although `engine.execute {command: "app.quit"}` works (`filmcraft/crates/ui-egui/src/control.rs@v0.12.0:103-114`; the 0.12.0 command list).

**Document commands**
- `file.exportMedia` without `wait` returns `{job, path, poll: "jobs.list", cancel: "jobs.cancel"}`; jobs carry `offlineMedia` (#2125, 0.10.0; `filmcraft/docs/agents.md@v0.12.0:113-128`); FLAC audio and EXR compression are new formats (#613, #879). New `file.closeAllOtherProjects` (always "only one project is open") and `labels.exportPreset`/`importPreset`/`deletePreset` (#1035, 0.7.2; `filmcraft/crates/engine/src/settings.rs@v0.12.0:1823-1848`).

**Risky actions**
- **Cmd-Q asks to save** since 0.11.0: the macOS menu's Quit sends the `app.quit` command (prompt `quit.save` / `quit.dontSave` / `quit.cancel`) instead of the system's `terminate:` (#2006; `filmcraft/apps/filmcraft/src/native_menu.rs@v0.12.0:22-28`, `:66-70`; [v0.11.0](https://github.com/storytold/filmcraft/releases/tag/v0.11.0)). Before, Cmd-Q quit without asking.
- **The method `app.quit` and the command `app.quit` are unchanged**: the method quits without asking (`filmcraft/crates/ui-egui/src/control.rs@v0.12.0:463-468`); the command closes, and a changed project asks first (`filmcraft/crates/ui-egui/src/panels/keyboard.rs@v0.12.0:132`, `:216-219`; `filmcraft/crates/ui-egui/src/panels/clip_dialogs.rs@v0.12.0:112-119`). Not verified: a quit through `osascript … quit` (an Apple Event) probably still skips the prompt, because #2006 replaced only the menu item.
- The conditions of the list below hold at 0.12.0: `file.closeProject`/`file.closeAllProjects`/`file.newProjectFromTemplate` refuse a changed project without `force` (`filmcraft/crates/engine/src/clip_ops.rs@v0.12.0:824-827`; `filmcraft/crates/engine/src/project_tools.rs@v0.12.0:89`, `:674-675`); `file.import {replace: true}` (`filmcraft/crates/engine/src/commands.rs@v0.12.0:1341-1344`); `media.makeOffline {deleteFiles: true}` (`filmcraft/crates/engine/src/relink.rs@v0.12.0:555-568`); `file.projectManager {overwrite}` (`filmcraft/crates/engine/src/project_manager.rs@v0.12.0:197-198`); `file.exportFrame {path}` writes over (`filmcraft/crates/engine/src/keyboard.rs@v0.12.0:627-638`). AAF/OMF import with embedded audio no longer writes over files (#2023, 0.11.0). `labels.deletePreset` deletes a saved preset and `labels.exportPreset {path}` writes a file; neither is in the list below.

**`filmcraft-cli mcp`**
- `--bridge` opens one connection per request in flight and keeps up to 4 idle, so parallel calls take several of the app's 16 (#1548, 0.8.0; `filmcraft/crates/automation/src/bridge.rs@v0.12.0:1-27`). Any failed call, also an edit and also after the 90 s timeout, is sent once more on a new connection, so a command can run twice (`:79-116`).
- In the CLI's own `exec`/`run` (headless), `file.exportMedia` waits for the file unless the params say `"wait": false` (#2388, 0.11.0; `filmcraft/apps/filmcraft-cli/src/main.rs@v0.12.0:72-74`, `:174-191`); bridge mode is unchanged. `export`/`render` exit 1 when offline media drew placeholders, unless `--allow-offline` (#1121; `:556-565`). An invalid `--bridge` address exits 2 (#975).
- Without `--data-dir`, the headless CLI reads the export presets of the user's real data folder (`filmcraft/apps/filmcraft-cli/src/main.rs@v0.12.0:161-163`).

**Releases**
- `v0.12.0` (2026-10-23) has every package CraftCrew uses; FreeBSD x86_64 only since 0.10.0 ([v0.10.0](https://github.com/storytold/filmcraft/releases/tag/v0.10.0)).

### Since 0.12.0 (refreshed for 0.20.1, 2026-12-08)

Installed now: 0.20.1 (`CFBundleShortVersionString` of `/Applications/FilmCraft.app`, read with `plutil`; `~/.craftcrew/bin/filmcraft/current` → `0.20.1`). Releases in between: 0.13.0 (2026-10-25), 0.14.0, 0.15.0, 0.16.0, 0.17.0, 0.17.1, 0.18.0, 0.19.0, 0.20.0 and 0.20.1 (2026-11-12 00:26 UTC, `cedf0c9b`); the latest official release is 0.21.1 (2026-12-07), not installed. Read on 2026-12-08 without launching the app: the documentation at the tag from GitHub (`filmcraft/docs/…@v0.20.1`), the release notes (`https://api.github.com/repos/storytold/filmcraft/releases`), and the CLIs CraftCrew keeps in `~/.craftcrew/bin/filmcraft/<version>/`, run headless with `FILMCRAFT_CONFIG_DIR` in a temporary folder: `filmcraft-cli commands` of 0.7.2, 0.12.0 and 0.20.1 (compared by command id and by parameter text) and `mcp` `tools/list` of 0.12.0 and 0.20.1.

**Control channel**
- **A token is required since 0.13.0** (PR #2764, [v0.13.0](https://github.com/storytold/filmcraft/releases/tag/v0.13.0); `filmcraft/docs/control-protocol.md@v0.20.1:4-19`); how CraftCrew gives it: § How CraftCrew launches and quits apps › Launching.
- **Limits changed:** a socket read or write that makes no progress for two minutes closes the connection without a reply (reconnect before the next request), and waiting for a reply from the UI has its own 60 s limit (`filmcraft/docs/control-protocol.md@v0.20.1:21-24`). The "no idle timeout" above holds only up to 0.12.0.
- A control server that is not serving now says why (#3436, PR #3535, [v0.15.0](https://github.com/storytold/filmcraft/releases/tag/v0.15.0)).

**Document commands**
- 701 commands in 0.12.0, 718 in 0.20.1, none removed (700 in 0.7.2). New: the group `colors.*` (`colors.addCustom`, `colors.removeCustom`, `colors.updateCustom`), `timeline.delete {clips?, clip?, ripple?}` (PR #3631, 0.15.0), `captions.duplicate`, `markers.delete`, `lumetri.exportCube {clip?, path, size}`, `sequence.setWorkArea`, `sequence.setWorkAreaIn`, `sequence.setWorkAreaOut`, `sequence.workAreaBar`, `sequence.duplicateFrames`, `sequence.showDuplicateFrameMarkers`, `graphics.moveLayers`, `history.clear`, `history.deleteRedoable`, `presets.scan` (the command lists of 0.12.0 and 0.20.1).
- The parameters of 50 commands changed. For an agent: `file.exportMedia` (+ `mp3`, `h264Profile`, `h264IntraOnly`), `clip.speedDuration` (+ `maintainPitch`), `timeline.place` (+ `matchSequence`; `sourceIn` and `duration` also as `frame`, `seconds` or `timecode`), `timeline.trim` and `timeline.rateStretch` (+ `linked`), `timeline.move` (+ `captions`), `edit.rippleDelete` and `edit.clear` (+ `clips` / `clip`: they work without a selection), `sequence.applyVideoTransition` and `sequence.applyAudioTransition` (+ `align`), `captions.import` (+ `language`), `captions.setStyle` (+ `fontStyle`, default `SemiBold`: § Fonts' "captions always draw SemiBold" is now only the default), `markers.edit` (by `marker` id, + `kind: comment|chapter|segmentation|webLink|flashCue`), the `file.new*` item commands (+ `bin`) (the same lists).
- **The groups for editing existing footage** are in the list since 0.7.2 and are mostly not named in this section: `transcript.*` (14: `generate`, `inspect`, `search`, `select`, `extract`, `lift`, `removePauses`, `removeFillers`, `createCaptions`, `models`, `downloadModel`…), `essentialSound.*` (9: `setType`, `set`, `autoMatch`, `generateDucking`…), `captions.*` (23), `markers.*` (33, with `markers.addChapter` and `markers.exportCsv`), `lumetri.*` (8), `media.*` (17: `media.createProxies`, `media.status`, `media.colorInfo`, `media.relink`…), `mixer.*` (20), `tts.*` (7), `scopes.read`, `clip.sceneEditDetection`, `export.*` (19), `jobs.*` (2) (the command list of 0.20.1; counts by id prefix).

**Long operations (jobs)**
- 16 commands take `wait`: `file.exportMedia`, `export.quick`, `export.queue.add`, `export.queue.start`, `export.queue.cancel`, `export.queue.retry`, `sequence.renderInToOut`, `sequence.renderEffectsInToOut`, `sequence.renderSelection`, `sequence.renderAudio`, `media.createProxies`, `clip.sceneEditDetection`, `masks.track`, `file.projectManager`, `tts.render`, `tts.downloadVoices`; where the list states a default it is `false` (the command list of 0.20.1).
- Without `wait`, `file.exportMedia` answers at once with `{job, path, poll: "jobs.list", cancel: "jobs.cancel"}`. `jobs.list {}` gives every job's `progress`, `etaSeconds` (`null` until a second of progress is measured and once it is done), `finished`, `result` and `offlineMedia`; `jobs.cancel {job}` stops it and deletes the partial output. `export.queue.list` lists the Export Queue only, not direct exports (#1544) (`filmcraft/docs/agents.md@v0.20.1:122-146`).
- An image sequence never writes the path it is given (`a.png` becomes `a000.png`…): the result names the first still as `path` and adds `lastPath` and `basePath` (`filmcraft/docs/agents.md@v0.20.1:147-152`). `file.exportMedia`, `export.quick`, `export.resolve` and `export.queue.add` also return `warnings` (an In/Out range of one frame suggests `range: "entire"`, #3364) (`:153-159`).
- Background export jobs read their own copy of each file, so playback goes on (PR #3723, [v0.16.0](https://github.com/storytold/filmcraft/releases/tag/v0.16.0)).
- **What CraftCrew does with it:** the hub starts `file.exportMedia`, `export.quick`, `export.queue.add`, `media.createProxies`, `clip.sceneEditDetection` and `tts.render` with `wait: false` itself and follows the job through `jobs.list`, so `app_execute` answers when the job has ended and the file is complete, for up to `[hub] job_minutes` (60); an agent sends no `wait` at all (§ How CraftCrew sends requests › Long jobs; `crates/core/src/runner.rs`, `APP_NOTES`). The other commands that take `wait` (`export.queue.start`, the `sequence.render*` commands, `masks.track`, `file.projectManager`, `tts.downloadVoices`) answer at once with their job, and `app_wait` follows it. **Not tried with the app:** `wait: true` over the control channel; the 60 s limit for a UI reply suggests it is safe only for a short export, and the hub never sends it for the six commands above (it replaces a caller's `true`).

**`filmcraft-cli mcp`**
- The 17 tools are the same in 0.12.0 and 0.20.1 (`command_list`, `command_run`, `command_batch`, `doc_inspect`, `render_preview`, `project_inspect`, `sequence_inspect`, `media_import`, `render_frame`, and the `ui_*` tools; `tools/list` of both, headless).
- Headless, `command_run` of `file.exportMedia` with `wait: true` blocks until the file is written while other requests are answered; with `_meta.progressToken` it sends `notifications/progress {progress: <frames done>, total, message}` at most every 100 ms, and `notifications/cancelled` stops the encode and deletes the partial output (`filmcraft/docs/agents.md@v0.20.1:124-143`).

**Releases**
- [`v0.20.1`](https://github.com/storytold/filmcraft/releases/tag/v0.20.1) has `filmcraft-0.20.1-macos-universal.dmg`, `filmcraft-cli-0.20.1-macos-universal.zip` and `SHA256SUMS.txt` among its 50 files (the releases API, 2026-12-08).

### Package (macOS)

- `.app`: `FilmCraft.app` (`filmcraft/packaging/macos/package.sh:42`). The executable is `Contents/MacOS/FilmCraft`: `CFBundleExecutable` = `FilmCraft` (`filmcraft/packaging/macos/Info.plist.in:13-14`), into which the binary `filmcraft` is copied (`filmcraft/packaging/macos/package.sh:104`). `CFBundleName` and `CFBundleDisplayName` are `FilmCraft` (`filmcraft/packaging/macos/Info.plist.in:9-12`).
- Bundle id: `ai.storyteller.filmcraft` (`filmcraft/packaging/macos/Info.plist.in:15-16`; the same `APP_ID` in `filmcraft/apps/filmcraft/src/main.rs:49`). The project is UTI `ai.storyteller.filmcraft.project`, extension `fcproj` (`filmcraft/packaging/macos/Info.plist.in:57`, `:70`).
- `-cli` in the `.app`: **none**, the CLI is a separate zip (`filmcraft/docs/agents.md:48`; `filmcraft/packaging/macos/package.sh:154-163`).
- `filmcraft --version` prints `filmcraft 0.6.0` (`filmcraft/apps/filmcraft/src/main.rs:89-91`), and there is also `filmcraft-cli --version` (`filmcraft/apps/filmcraft-cli/src/main.rs:264-266`).

### Control channel

**Enabling**
- Flag `--control <port>` or env `FILMCRAFT_CONTROL_PORT` (`filmcraft/apps/filmcraft/src/args.rs:8-9`, `:59-62`, `:83-87`).
- The flag takes precedence, and an empty env doesn't count (`filmcraft/apps/filmcraft/src/args.rs:44-45`, `:150-158`).
- **There is no default port**: without the flag and env the server doesn't start (`filmcraft/apps/filmcraft/src/args.rs:155-156`). `9876` is only an example in the docs (`filmcraft/docs/control-protocol.md:4`).
- Listens only on `127.0.0.1:<port>` (`filmcraft/apps/filmcraft/src/control_server.rs:27`).
- A port that isn't a number, an unknown option or a bad env ends with an error and exit code 2 (`filmcraft/apps/filmcraft/src/args.rs:47-50`, `:73`, `:86`; `filmcraft/apps/filmcraft/src/main.rs:93-96`).
- If the bind fails (e.g. the port is taken), the app writes that to stderr and runs **without** the channel (`filmcraft/apps/filmcraft/src/control_server.rs:27-33`).
- `--control-input-only` accepts widget input only from the channel; it requires `--control` (`filmcraft/apps/filmcraft/src/args.rs:10-11`, `:88-90`; `filmcraft/docs/control-protocol.md:67-72`).
- With `--control` the window opens without activation and doesn't take keyboard focus, and App Nap is disabled (`filmcraft/apps/filmcraft/src/main.rs:112`, `:131-132`, `:136`, `:368-380`; `filmcraft/docs/control-protocol.md:5-7`, `:54-58`).

**Token**
- **Up to 0.12: none**: "The port has no authentication" (`filmcraft/docs/control-protocol.md:16-17`). There is no check in the code either (`filmcraft/apps/filmcraft/src/control_server.rs:71-79`).
- **Since 0.13.0 required** (checked for 0.15.0, 2026-11-01; installed 0.15.0):
  - only from the env `FILMCRAFT_CONTROL_TOKEN`, 64 hex characters; no flag, no file. Without a valid one the app runs but the listener stays closed and the status bar says why (`The control server is disabled: FILMCRAFT_CONTROL_TOKEN must contain 64 random hex characters`) (`filmcraft/docs/control-protocol.md@v0.15.0:5-19`; `filmcraft/apps/filmcraft/src/control_server.rs@v0.15.0:66-79`);
  - **every** request carries a top-level `"token"` (`{"id", "token", "method", "params"}`); there is no `auth` request. It is compared byte by byte, so in the same letter case. A missing or wrong one gets `{"ok": false, "error": "control authentication failed; closing the connection"}` (no `id`) and the connection closes, before anything runs (`control_server.rs@v0.15.0:177-201`);
  - `filmcraft-cli mcp --bridge` reads the same env and puts it in each request (`filmcraft/crates/automation/src/bridge.rs@v0.15.0:33-41`, `:91`);
  - an `[apps.filmcraft] token_file` does not reach the app by itself: CraftCrew reads the file and passes its value in the env (§ Launching).

**Automation roots**
- **None**, neither for the channel nor for MCP: "there are no folder-confinement flags such as `--automation-read-root`, so the server can read and write wherever the user can" (`filmcraft/docs/agents.md:17-19`).
- Such a flag in `mcp` gives a usage error (`filmcraft/apps/filmcraft-cli/src/main.rs:467-469`; test `filmcraft/apps/filmcraft-cli/src/args.rs:163`). The desktop app doesn't know it (`filmcraft/apps/filmcraft/src/args.rs:4-20`).
- Paths in commands aren't confined, and `~/` is expanded (`filmcraft/crates/engine/src/export_tools.rs:376-380`).

**Isolated profile**
- `--data-dir <dir>` or env `FILMCRAFT_DATA_DIR` (`filmcraft/apps/filmcraft/src/args.rs:16-17`, `:68`; `filmcraft/apps/filmcraft/src/main.rs:14-16`).
- Order: flag, env, `portable.txt` next to the executable, then `~/Library/Application Support/FilmCraft` (`filmcraft/apps/filmcraft/src/main.rs:98`, `:151`; `filmcraft/crates/engine/src/autosave.rs:494-509`; `filmcraft/docs/project-files.md:161-166`).
- The folder contains:
  - `preferences.json`, shortcuts, effect and export presets (`filmcraft/crates/engine/src/lib.rs:539-547`);
  - `Auto-Save/` for unsaved projects and the `Recovery/` journal (`filmcraft/docs/project-files.md:127-129`, `:140-143`);
  - `Logs/filmcraft.log` and crash logs (`filmcraft/apps/filmcraft/src/main.rs:20-21`, `:98`, `:115-117`);
  - `workspaces.json` (`filmcraft/crates/ui-egui/src/dock.rs:182-183`) and the default `Media Cache` (`filmcraft/docs/project-files.md:229`).
- **The flag alone doesn't cover the speech and TTS models**: `models_dir()` reads the env, not `--data-dir` (`filmcraft/crates/engine/src/transcript.rs:34`; `filmcraft/crates/engine/src/narration.rs:453`). For full isolation use the env.
- The auto-save of a saved project goes into `Auto-Save` next to the project (`filmcraft/docs/project-files.md:127-128`).
- Recovery is turned on and off with `--recover` and `--no-recover` (`filmcraft/apps/filmcraft/src/args.rs:14-15`).

**Format**
- One JSON object per line with a string field `method`. `id` and `params` are optional, empty lines are skipped (`filmcraft/docs/control-protocol.md:9-11`; `filmcraft/apps/filmcraft/src/control_server.rs:93-112`).
- Example (`filmcraft/docs/control-protocol.md:19-22`):
  ```json
  {"id": 1, "method": "engine.execute", "params": {"command": "sequence.addEdit", "params": {"seconds": 3}}}
  {"id": 1, "ok": true, "result": {"cuts": 2}}
  ```
- An error is `{"id":…,"ok":false,"error":"<text>"}`, without numeric codes (`filmcraft/crates/ui-egui/src/control.rs:60-65`; `filmcraft/docs/agents.md:148`).
- Error texts:
  - from the engine: ``unknown command `x` ``, ``command `x` is not available right now: …``, ``invalid parameters for `x`: …``, `no active sequence` (`filmcraft/crates/engine/src/lib.rs:80-94`);
  - unknown method: ``unknown method `m` `` (`filmcraft/crates/ui-egui/src/control.rs:469`).
- A line that isn't a request (not JSON, an array, an object without `method`, invalid UTF-8, HTTP) gets the error "… closing the connection" and **the connection is closed** (`filmcraft/apps/filmcraft/src/control_server.rs:93-110`, `:141-165`; `filmcraft/docs/control-protocol.md:9-15`).

**Connection limits**
- At most 16 concurrent connections. The seventeenth gets `{"ok":false,"error":"too many control connections"}` without `id` and is closed (`filmcraft/apps/filmcraft/src/control_server.rs:23`, `:42-45`).
- Idle connections are **not closed**; there's no read timeout, and a test says "Idle connections are accepted in order and held open" (`filmcraft/apps/filmcraft/src/control_server.rs:71-79`, `:279-280`).
- The response deadline is 60 s, after which `{"ok":false,"error":"timeout"}` arrives (`filmcraft/apps/filmcraft/src/control_server.rs:77`). The request has already been handed to the UI thread and may still run later.
- A line is at most 4 MiB; a longer one gives an error and closes the connection (`filmcraft/apps/filmcraft/src/control_server.rs:19-21`, `:131-133`).
- An element that doesn't exist yet is retried for up to 3 s (`filmcraft/crates/ui-egui/src/lib.rs:1480`, `:1488-1495`).
- `ui.screenshot` returns an error after 10 s without a rendered frame (`filmcraft/crates/ui-egui/src/lib.rs:236-239`, `:1500-1502`; `filmcraft/docs/control-protocol.md:40`).
- Responses arrive in the order the requests arrived (`filmcraft/apps/filmcraft/src/control_server.rs:141-160`).

**Methods** (dispatcher: `filmcraft/crates/ui-egui/src/control.rs:102-470`; table: `filmcraft/docs/control-protocol.md:26-43`)

| method | group | description | source (`filmcraft/crates/ui-egui/src/control.rs`) |
|---|---|---|---|
| `engine.commands` | read | command registry | `:111-114` |
| `ui.menu.list` | read | menu tree with enabled state | `:115` |
| `ui.inspect` | read | UI state (tool, workspace, playback, `dialog`, `input`, selection…) | `:116`, `:490-517` |
| `ui.elements {prefix?}` | read | elements: id, label, rect | `:118-125` |
| `ui.timeline.hit {x,y,modifiers?}`, `ui.timeline.locate {clip,edge?}` | read | hit test and clip position | `:402-415` |
| `perf.stats` | read | performance counters | `:117` |
| `engine.execute`, `ui.menu.invoke` `{command\|id, params}` | edit | any engine or UI command | `:103-110` |
| `ui.set {…}` | UI | tool, workspace, mode, theme, timeline, monitors, dialogs, export, panels… | `:126-305` |
| `ui.panel.show`, `ui.panel.close {panel}` | UI | panels | `:306-316` |
| `ui.click`, `ui.move {id\|x,y,button?,count?,modifiers?}` | UI | synthetic pointer | `:317-340` |
| `ui.drag {from,to,steps?,modifiers?}` | UI | dragging | `:341-360` |
| `ui.scroll {id\|x,y,dx,dy}` | UI | scroll wheel | `:361-384` |
| `ui.key {key}`, `ui.type {text}` | UI | keyboard | `:385-401` |
| `ui.playback {action: play\|stop\|toggle, speed?}` | UI | playback | `:416-423` |
| `ui.screenshot {path?,panel?}` | UI | PNG; without `path` it goes to `$TMPDIR/filmcraft-screenshot.png` | `:424-430`, `:545` |
| `ui.resize {width,height}`, `ui.focus {}\|{id}` | UI | window size, focus | `:431-462` |
| — | jobs | **no** dedicated methods; through `engine.execute`: `jobs.list`, `jobs.cancel {job}`, `file.exportMedia {…,wait}`, `export.queue.*` | `filmcraft/crates/engine/src/commands.rs:1292-1299`; `filmcraft/crates/engine/src/export_tools.rs:1082-1097` |
| `app.quit {}` | other | quits without asking | `:463-468` |

### Document commands (through `engine.execute`)

| action | ID and main parameters | source |
|---|---|---|
| open | `file.open {"path"}` (Cmd+O) → `{path, schemaVersion, migrated, missingMedia}` | `filmcraft/crates/engine/src/commands.rs:1200-1203`, `:3878-3897` |
| new document | `file.newProject {"name"}`; `file.openDemoProject {}`; `file.newProjectFromTemplate {"template":name\|path, "name"?}` (the code also checks `force`) | `filmcraft/crates/engine/src/commands.rs:844-872`; `filmcraft/crates/engine/src/project_tools.rs:94`, `:662-673` |
| new sequence | `file.newSequence {"name","width"=1920,"height"=1080,"fps"=23.976,"sampleRate","video"=3,"audio"=3,…}`; `file.newSequenceFromClip {"items"?}`; `file.newBin {"name","parent"?}` | `filmcraft/crates/engine/src/commands.rs:873-946`; `filmcraft/crates/engine/src/clip_ops.rs:61` |
| import | `file.import {"paths":[…],"bin"?,"imageSequence"?,"replace"?}` (Cmd+I); `file.importImageSequence {"path","bin"?}`; `file.importFromMediaBrowser {"paths"?}`; `file.importAaf {"path"}`; `captions.import {"path","name"?}` | `filmcraft/crates/engine/src/commands.rs:1017-1129`, `:1177`; `filmcraft/crates/engine/src/project_tools.rs:95-123`; `filmcraft/crates/engine/src/captions.rs:491` |
| place | `timeline.place` (`track`/`audioTrack`) | `filmcraft/docs/agents.md:164-168` |
| export (media) | `file.exportMedia {"path","preset"?,"settings"?,"format","range":"entire\|inOut\|workArea\|custom","startSeconds","endSeconds","wait"=false,…}` → `{job, path}`. Formats: `h264`, `hevc`, `prores`, `dnxhr`, `apv`, `mjpeg`, `mxf-op1a`, `mxf-opatom`, `png`, `tiff`, `bmp`, `jpg`, `tga`, `dpx`, `exr`, `gif`, `wav`, `aiff`, `aac` | `filmcraft/crates/engine/src/commands.rs:1283-1291` |
| export (queue, quick) | `export.queue.add {…,"path","start"?,"wait"?}`; `export.queue.start`, `stop`, `cancel`, `retry`, `remove`, `move`, `clear`, `list`; `export.quick {"preset"?,"path"?}` | `filmcraft/crates/engine/src/export_tools.rs:1080-1097` |
| export (frame) | `file.exportFrame {"path"?,"format":"png\|jpeg\|tiff\|bmp","depth"?,"target"?,"time"?}` | `filmcraft/crates/engine/src/keyboard.rs:798-805` |
| export (interchange) | `file.exportInterchange {"format":"edl\|xml\|fcpxml\|otio\|aaf\|omf","path"}`; `file.exportEdl`, `file.exportFcp7Xml`, `file.exportFcpxml`, `file.exportOtio` `{path}`; `file.exportAaf {path,…}`; `file.exportOmf {path,…}`; `file.exportAle {path}`; `file.exportSelectionProject {path}`; `captions.export {path,format?}`; `markers.exportCsv {path}`; `file.exportGraphicsTemplate`; `file.projectManager {destination,mode,…,overwrite=false}` | `filmcraft/crates/engine/src/commands.rs:1130-1176`, `:2049-2057`; `filmcraft/crates/engine/src/project_tools.rs:124-133`; `filmcraft/crates/engine/src/captions.rs:498-506`; `filmcraft/crates/engine/src/graphic_templates.rs:1154`; `filmcraft/crates/engine/src/project_manager.rs:361` |
| save | `file.save {"path"?}` (Cmd+S); `file.saveAs {"path"}` (takes over the path); `file.saveCopy {"path"}`; `file.saveAll {}`; `file.saveAsTemplate {"name"?,"path"?}` | `filmcraft/crates/engine/src/commands.rs:1178-1189`; `filmcraft/crates/engine/src/clip_ops.rs:81`; `filmcraft/crates/engine/src/project_tools.rs:92` |
| close | `file.closeProject {"force"?}`; `file.closeAllProjects {"force"?}`; `file.close {"item"?}` and `sequence.close` close a **sequence** | `filmcraft/crates/engine/src/clip_ops.rs:80`, `:824-839`; `filmcraft/crates/engine/src/project_tools.rs:87-91` |
| quit | method `app.quit` (without asking); command `app.quit` (Cmd+Q, asks if there are changes; Cmd-Q goes through it only since 0.11.0, #2006) | `filmcraft/crates/ui-egui/src/control.rs:463-468`; `filmcraft/crates/ui-egui/src/panels/keyboard.rs:132`, `:216-219` |
| recovery | `file.recoveryList`, `file.recover {"id"?}`, `file.discardRecovery {"id"?,"all"?}`, `file.autoSaveNow` | `filmcraft/crates/engine/src/commands.rs:1204-1234`; `filmcraft/docs/project-files.md:185-195` |

### Risky actions

**Quitting**
- The control **method** `app.quit` quits without asking. Unsaved work stays in the recovery journal marked `cleanExit` (`filmcraft/crates/ui-egui/src/control.rs:463-468`; `filmcraft/docs/project-files.md:157-159`).
- The **command** `app.quit` through `engine.execute` sends Close. When there are changes, it opens a Save / Don't Save / Cancel dialog with the ids `quit.save`, `quit.dontSave` and `quit.cancel` (`filmcraft/crates/ui-egui/src/panels/keyboard.rs:216-219`; `filmcraft/crates/ui-egui/src/panels/clip_dialogs.rs:61`, `:110-118`, `:540-560`; `filmcraft/docs/control-protocol.md:41`).

**Closing without saving**
- `file.closeProject {"force": true}` and `file.closeAllProjects {"force": true}` discard changes. Without `force` they return the error "the project has unsaved changes…" (`filmcraft/crates/engine/src/clip_ops.rs:824-827`; `filmcraft/crates/engine/src/project_tools.rs:88`).
- **Without any check** the project is replaced by `file.open`, `file.newProject`, `file.openDemoProject`, `file.import {"replace": true}` and `file.revert` with non-empty parameters (`filmcraft/crates/engine/src/commands.rs:844-872`, `:1026-1029`, `:1190-1203`). The UI checks for changes only for revert, closeProject and quit (`filmcraft/crates/ui-egui/src/menus.rs:512`; `filmcraft/crates/ui-egui/src/panels/clip_dialogs.rs:95`, `:112`).
- `file.newProjectFromTemplate` with changes refuses without `force` (`filmcraft/crates/engine/src/project_tools.rs:671-673`).

**Writing over an existing file**
- `file.save` and `file.saveAs` write atomically and **don't ask** (`filmcraft/crates/engine/src/commands.rs:3814-3845`; `filmcraft/docs/project-files.md:88-99`). The first save over an older schema makes a copy `<name> (schema vN backup).fcproj` (`filmcraft/crates/engine/src/commands.rs:3826-3835`).
- `file.exportMedia` has no `overwrite` and doesn't check whether the file exists (`filmcraft/crates/engine/src/export_tools.rs:393-408`):
  - an extension that doesn't match the format gets a new one (`out.mp4` in APV becomes `out.mp4.mov`, `filmcraft/crates/engine/src/export_tools.rs:360-374`);
  - a path to a folder gives `<folder>/<sequence name>.<ext>` (`filmcraft/crates/engine/src/export_tools.rs:396`).
- `file.exportFrame` without `path` picks a free name `<name>.StillNNN.<ext>`, and with `path` it overwrites (`filmcraft/crates/engine/src/keyboard.rs:620-631`).
- `export.queue.add {…, path}` and `export.quick {preset?, path?}` write media as `file.exportMedia` does, with no check whether the file exists (0.20.1 `engine.commands`: `export.queue.add {…settings params, "path": str|dir?, "start"?, "wait"?}`, `export.quick {"preset"?, "path"?, "wait"?}`; `filmcraft/crates/engine/src/export_tools.rs:1080-1097`). The policy treats both as writing over a file and checks `path`; without one (where `export.quick` then writes is not documented) the call stays risky.
- Writing only with a path (0.20.1 `engine.commands`): `graphics.template.thumbnail {path?}` and `lumetri.presetThumbnails {path?}` write a PNG there (else they return it), `tts.preview {path?}` writes the audio there, `clip.extractAudio {dir?}` writes the extracted audio files into `dir`.
- The only `overwrite` parameters:
  - `file.projectManager`, default `false`; otherwise the error "already exists" (`filmcraft/crates/engine/src/project_manager.rs:197-198`);
  - `export.presets.save`, default `true` (`filmcraft/crates/engine/src/export_tools.rs:1070`).

**Deleting**
- `media.makeOffline {"deleteFiles": true}` deletes media files (`filmcraft/crates/engine/src/relink.rs:702-706`; `filmcraft/docs/project-files.md:260-262`).
- The following also delete:
  - `mediaCache.clean {"all"?}` (`filmcraft/crates/engine/src/settings.rs:1562`);
  - `file.discardRecovery` (`filmcraft/crates/engine/src/commands.rs:1205-1225`);
  - a cancelled export deletes the partial output (`filmcraft/docs/agents.md:120-122`);
  - `presets.delete` (`filmcraft/crates/engine/src/presets.rs:422`) and `export.presets.delete` (`filmcraft/crates/engine/src/export_tools.rs:1075`);
  - `graphics.template.remove` (`filmcraft/crates/engine/src/graphic_templates.rs:1163`) and `lut.remove` (`filmcraft/crates/engine/src/color.rs:59`);
  - `transcript.delete` (`filmcraft/crates/engine/src/transcript.rs:456`) and `prefs.reset` (`filmcraft/crates/engine/src/commands.rs:1271`).

**Plug-ins**
- **None**, the settings say "No plugins are installed" (`filmcraft/crates/engine/src/settings.rs:1076-1082`; `filmcraft/docs/project-files.md:232`).
- Related actions:
  - `graphics.template.install {"path": ….fcgt}` (`filmcraft/crates/engine/src/graphic_templates.rs:1155-1161`);
  - the downloads `transcript.downloadModel` and `tts.downloadVoices` (`filmcraft/crates/engine/src/transcript.rs:460`; `filmcraft/crates/engine/src/narration.rs:531`).

**Other**
- Commands with empty parameters open dialogs in the running app (see Notes).

### `filmcraft-cli mcp`

**Modes** (`filmcraft/apps/filmcraft-cli/src/main.rs:466-480`; `filmcraft/docs/agents.md:10-19`)
- Headless is the default: `mcp`, `mcp --demo` or `mcp --project p.fcproj`, with an optional `--data-dir`, which in the CLI affects only export presets (`filmcraft/apps/filmcraft-cli/src/main.rs:154-157`).
- Bridge: `mcp --bridge 127.0.0.1:<port>`.
- **`--connect` doesn't exist**; other options give a usage error and exit code 2 (`filmcraft/apps/filmcraft-cli/src/main.rs:467-469`).
- There is no default address. The address must be loopback: `127.0.0.1`, `localhost`, `[::1]` or `::1` (`filmcraft/crates/automation/src/bridge.rs:25-31`). `.mcp.json` uses `127.0.0.1:9876` (`filmcraft/.mcp.json:3-6`).
- Bridge client: a 5 s connect deadline and a 90 s read deadline, one reconnect attempt (`filmcraft/crates/automation/src/bridge.rs:72-110`). **In 0.12.0:** one connection per request in flight, and any failed call (edits too) is sent once more (§ Since 0.6.0).
- An export with `wait: true` runs as a job and is polled every 250 ms (`filmcraft/crates/automation/src/bridge.rs:13-14`, `:41-67`).

**Other subcommands** (`filmcraft/apps/filmcraft-cli/src/main.rs:63-117`)
- `exec <id> [k=v…|'{json}']`, `run <script.jsonl|->` (with `--keep-going`), `commands [filter] [--json]`, `describe <id>`, `inspect [project|sequence]`, `import <file>…`.
- `export <out> [--preset|--format|--range|--start --end|--settings|--scale|--quality|--no-audio|--queue|--gpu-rendering]` and `export --list-presets`.
- `render --seconds S --out f.png`, `probe`, `bench-decode`, `help` and `--version`.
- Global options: `--project`, `--demo`, `--save`, `--save-as`, `--bridge`, `--data-dir`, `--compact`.
- Exit codes: 0 for success, 1 for a failed command, 2 for a usage error.

**Tools** (`filmcraft/crates/automation/src/server.rs:304-549`; `filmcraft/docs/agents.md:57-77`)

| tool | mode | description | annotation |
|---|---|---|---|
| `command_list {filter?,enabled_only?}` | both | all commands | readOnly |
| `command_run {id,params?}` | both | runs a command; an export with `wait` sends progress and can be cancelled | destructive |
| `command_batch {steps,stop_on_error?}` | both | several commands in order | destructive |
| `doc_inspect` | both | project and active sequence | readOnly |
| `render_preview`, `render_frame {seconds?,max_side?}` | both | PNG of a frame; with bridge a snapshot of the Program monitor | readOnly |
| `project_inspect`, `sequence_inspect` | both | project tree, sequence | readOnly |
| `media_import {paths,bin?,image_sequence?}` | both | import (`file.import`) | not destructive |
| `ui_inspect`, `ui_elements {prefix?}`, `ui_screenshot {panel?,max_side?}` | bridge | UI state, elements, screenshot | readOnly |
| `ui_click`, `ui_drag`, `ui_key`, `ui_type` | bridge | synthetic input | destructive |
| `ui_control {method,params?}` | bridge | any channel method | destructive |

- Resources: `filmcraft://document` and `filmcraft://commands` (`filmcraft/crates/automation/src/server.rs:589-591`, `:632-671`).
- An unknown argument gives JSON-RPC `-32602`, and a line that isn't JSON `-32700` (`filmcraft/crates/automation/src/server.rs:234`, `:609-616`; `filmcraft/docs/agents.md:93-99`).
- `ui_*` tools in headless mode return an error with instructions (`filmcraft/crates/automation/src/server.rs:294-300`).

### Releases

- **Installed release, checked 2026-10-24:** [`v0.12.0`](https://github.com/storytold/filmcraft/releases/tag/v0.12.0) (2026-10-23) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- `filmcraft-<v>-macos-universal.dmg`, `filmcraft-cli-<v>-macos-universal.zip` and `SHA256SUMS.txt` (`filmcraft/docs/releasing.md:26`, `:47`, `:166-167`; `filmcraft/README.md:349-353`; templates in `filmcraft/packaging/macos/package.sh:4-5`, `:43-44`).
- The zip contains the folder `filmcraft-cli-<v>-macos-universal/` with `filmcraft-cli`, the README and licenses (`filmcraft/packaging/macos/package.sh:156-163`; `filmcraft/packaging/env.sh:49-55`).
- The DMG volume is named `FilmCraft`, without a version (`filmcraft/packaging/macos/package.sh:142`).
- Other platforms: `filmcraft-<v>-windows-*.msi` and `-portable.zip`, `filmcraft-<v>-linux-*.{AppImage,deb,rpm,tar.gz,flatpak}` and `filmcraft-web-<v>.zip` (`filmcraft/docs/releasing.md:45-57`).
- `filmcraft/.github/workflows/release.yml:23` only calls the external `storytold/craft-common-actions/.github/workflows/release.yml@main`. So the asset names can't be verified in this repo; they are listed according to `releasing.md` and `package.sh`.

### Notes

**Empty parameters open dialogs.** `engine.execute` goes through `menus::invoke` (`filmcraft/crates/ui-egui/src/control.rs:103-106`), so a command without parameters starts the UI flow:
- `file.open`, `file.import`, `file.saveAs`, `file.saveCopy` and `file.save` without a path open a **synchronous native dialog**. It blocks the UI thread, and the response may time out after 60 s (`filmcraft/crates/ui-egui/src/menus.rs:548-559`; `filmcraft/apps/filmcraft/src/main.rs:206-265`).
- `file.newSequence {}`, `file.revert {}` (with changes), `file.recover {}` and `file.closeProject {}` (with changes) open an egui dialog (`filmcraft/crates/ui-egui/src/menus.rs:493`, `:512`, `:529`; `filmcraft/crates/ui-egui/src/panels/clip_dialogs.rs:95-108`).
- `file.exportMedia` without `path` only switches to Export mode (`filmcraft/crates/ui-egui/src/menus.rs:438-441`).
- So always send explicit parameters. Headless (CLI, MCP) has no dialogs.

**Start**
- Without a project it opens the demo or whatever the At Startup setting says (`filmcraft/apps/filmcraft/src/main.rs:7-8`, `:160-181`; `filmcraft/apps/filmcraft/src/args.rs:52`). For a clean start use `--empty`.
- `.fcproj` arguments go to `file.open`, and other files to `file.import` (`filmcraft/apps/filmcraft/src/main.rs:160-185`).
- The recovery dialog at startup may cover the UI. Avoid it with `--no-recover` or an empty `FILMCRAFT_DATA_DIR`; an open dialog shows up in `ui.inspect` → `dialog` (`filmcraft/apps/filmcraft/src/args.rs:14-15`; `filmcraft/crates/ui-egui/src/control.rs:515`).
- A failed bind doesn't change the exit code (`filmcraft/apps/filmcraft/src/control_server.rs:27-33`). Readiness is checked by connecting and calling `ui.inspect`.

**Differences between the docs and the code** (the code wins)
- `ui.menu.invoke` is `{command, params}` in the docs and `{id}` in the doc comment; the code accepts both (`filmcraft/docs/control-protocol.md:28`; `filmcraft/crates/ui-egui/src/control.rs:7`, `:104`).
- `mcp --bridge` with `--project` or `--demo` **silently ignores** them, while the other subcommands refuse them (`filmcraft/apps/filmcraft-cli/src/main.rs:148-150`, `:470-471`).
- `file.newProjectFromTemplate` has no `force` in its description, but checks it (`filmcraft/crates/engine/src/project_tools.rs:94`, `:671`).

**Other**
- Headless CLI/MCP doesn't run auto-save and doesn't read `preferences.json` (`filmcraft/apps/filmcraft-cli/src/main.rs:153-165`; `filmcraft/crates/engine/src/lib.rs:536-552`).
- Time is in ticks, 254 016 000 000 per second. Commands also accept `seconds`, `frame` or `timecode` (`filmcraft/docs/control-protocol.md:171`).

## FigCraft

Repo `storytold/figcraft` HEAD `833f0d2` (2026-10-14, "Release 0.6.0"), version `0.6.0`; the latest release is `v0.6.0` (2026-10-14). Interface design: frames, auto layout, components and variants, vector networks, styles, variables, prototypes, Dev Mode (https://getartcraft.com/apps/figcraft). Not installed. Read from a shallow clone of the public repo, outside `~/Desktop/experiments/`.

### Since 0.6.0 (refreshed for 0.10.0, 2026-10-24)

Installed on 2026-10-24 (now 0.19.0, see the next part): 0.10.0 (`figcraft/Cargo.toml@v0.10.0:9`; `/Applications/FigCraft.app`). Releases in between: 0.7.0, 0.8.0, 0.9.0, 0.10.0; 0.9.0 → 0.10.0 changed only security, CI and the README, and the command lists are the same ([v0.10.0](https://github.com/storytold/figcraft/releases/tag/v0.10.0); compared with `figcraft-cli commands --json` of both, 2026-10-24). The rest of this section describes 0.6.0.

**Control channel**
- **Automation roots since 0.7.0**: `--automation-read-root DIR` / `--automation-write-root DIR` (each may repeat, `=` works, flags only, no env) confine the window **and** the channel; a refusal is `automation path rejected: …`. Not covered: files named on the command line, documents opened from Finder, and the app's own folders (#746, #883; `figcraft/apps/figcraft/src/args.rs@v0.10.0:1-21`, `:66-75`; `figcraft/apps/figcraft/src/main.rs@v0.10.0:138-147`; `figcraft/docs/control-protocol.md@v0.10.0:60-84`). A root that is not an existing folder exits 2.
- **An unknown `--option` stops the app** (`FigCraft: unknown option …`, exit 2) since 0.8.0 (#844; `figcraft/apps/figcraft/src/main.rs@v0.10.0:131-136`); `--control=PORT` works (#848; `figcraft/apps/figcraft/src/args.rs@v0.10.0:66`, `:74-75`). CraftCrew passes FigCraft only `--control` (`crates/craft/src/manage.rs`).
- Still **no environment variable for the profile**: settings, `Recovery/` and `Plugins/` are in `Application Support/FigCraft` under `HOME` (macOS), `%APPDATA%\FigCraft` (Windows) or `$XDG_CONFIG_HOME/FigCraft` (`figcraft/apps/figcraft/src/services.rs@v0.10.0:25-33`); on macOS only another `HOME` isolates it.
- A line that is not JSON gets `{"id": null, "ok": false, "error": "bad JSON: …"}` and then **the connection is closed** (#589, 0.7.0; `figcraft/apps/figcraft/src/control_server.rs@v0.10.0:114-120`); invalid UTF-8 closes it without a word, an overlong line after `message too large` (`:76-80`).
- `ui.screenshot {path?}` and `ui.render {path?}` without `path` return a base64 PNG and write nothing (`figcraft/docs/control-protocol.md@v0.10.0:305-316`); while the window is minimised or hidden, `ui.screenshot`, `ui.input` and `window.new` fail at once (`:39-48`; #313, #332, #751).
- Limits as before: 8 connections, 8 queued requests, 60 s without reading or writing, a 32 MiB line (`figcraft/apps/figcraft/src/control_server.rs@v0.10.0:15-18`); the ninth connection is dropped without an error line (`:51-54`).

**Document commands**
- 552 commands in 0.6.0, 569 in 0.10.0, none removed; new ones include `pref.autoSave`, `pref.startOnHome`, `text.loadFont`, `file.moveTab`, `collab.removePerson` (compared with `figcraft-cli commands --json` 0.6.0 and 0.10.0, 2026-10-24). `file.save`/`file.saveAs` with a `.fig` path write an experimental export copy.

**Risky actions**
- Unchanged: `app.quit` closes every window without asking (`figcraft/crates/ui-egui/src/control.rs@v0.10.0:689-693`); `file.close` refuses a changed document without `force: true` (`figcraft/crates/engine/src/cmd/file.rs@v0.10.0:1393-1395`); the save and export commands write only with `path`/`dir`.
- **`plugin.wasm`** (listed before in § Risky actions) is not a command of 0.6.0 or 0.10.0 (`figcraft-cli commands --filter plugin`, 2026-10-24); it is no longer listed.
- Added to the lists below on 2026-10-24: `widget.insert {plugin}` and `plugin.event` run plug-in code; `collab.removePerson` disconnects a peer; `pref.autoSave {on}` makes documents with a path save themselves; `pref.publishServer {url}` changes where sharing goes; `variable.export`, `codeConnect.export`, `component.playground` with `path` write files (the 0.10.0 command list; `figcraft/docs/mcp.md@v0.10.0:434-435`, `:1192-1196`).

**`figcraft-cli mcp`**
- `mcp [--attach PORT] [--automation-read-root DIR]… [--automation-write-root DIR]…`; `--attach` together with roots is a usage error (checked with figcraft-cli 0.10.0 --help, 2026-10-24; `figcraft/apps/figcraft-cli/src/main.rs@v0.10.0:165-178`). Attached, a call is never sent again after a transport failure, and a connection the app closed while idle is replaced before the next write (`figcraft/docs/mcp.md@v0.10.0:22-27`).

**Releases**
- `v0.10.0` (2026-10-22) has every package CraftCrew uses, plus `figcraft-server-<v>-linux-{x86_64,aarch64}.tar.gz`; FreeBSD x86_64 only since 0.9.0 ([v0.9.0](https://github.com/storytold/figcraft/releases/tag/v0.9.0)).

### Since 0.10.0 (refreshed for 0.18.1, 2026-12-08, from the stored lists and `--help`; 0.19.0 is installed)

Installed now: **0.19.0** (`CFBundleShortVersionString` of `/Applications/FigCraft.app`, read with `plutil` on 2026-12-08). **CraftCrew has no command list of 0.19.0 yet** (no row for it in `capabilities`) and no `figcraft-cli` of it; the newest of both is **0.18.1** (`~/.craftcrew/bin/figcraft/0.18.1/figcraft-cli --version`: `figcraft-cli 0.18.1`), so this part describes 0.18.1. Versions CraftCrew stored in between: 0.11.2, 0.12.1, 0.13.1, 0.14.0, 0.15.0, 0.15.1, 0.16.0, 0.17.0.

Sources of this part, and only these: **list 0.10.0** and **list 0.18.1** are the app's `engine.commands` as CraftCrew stored them (table `capabilities` of `~/.craftcrew/craftcrew.db`; both read from the running app, on 2026-10-24 and 2026-11-13), **tools** the official MCP tool lists stored with them, and **help** the text of `figcraft-cli --help` and `figcraft-cli mcp --help` of `~/.craftcrew/bin/figcraft/<version>/`. A claim below is what a command's own parameter text or the help says. The repo and GitHub were not read: the window's launch flags, the connection limits and the release packages are as the part above and the sections below describe them for 0.10.0, not checked again.

**Command list** (list 0.10.0 → list 0.18.1)
- 569 → 645 commands: 76 added, none removed, the parameter text of 100 changed, three labels changed (`view.devMode` is now "Developer Mode"). Every command of both lists has a parameter text.
- Added: `board.*` 23 and `tool.*` 9 for boards (`file.newBoard {name?}`: "sticky notes, shapes with text, connectors, marker and stamps on a light page"; `board.sticky`, `board.shape`, `board.connector`, `board.mindMap`, `board.table`, `board.template`, `board.templates`, `board.vote`, `board.timer`, …); `text.*` 7 (`text.fit`, `text.wrapStyle`, `text.direction*`, `text.openLink`); `image.replace`, `image.crop`; `font.download`, `font.downloads`; `file.fontReport`, `file.markSaved`; `node.find`; `data.fill`; `selection.createColorStyle`, `selection.bindColorVariable`, `selection.detachColor`; `fill.copy` / `.paste`, `stroke.copy` / `.paste`, `effect.copy` / `.paste`; `devMode.addMeasurement`, `.removeMeasurement`, `.measurements`; `widget.*` 3; `vector.fillRule`, `vector.reverseLoop`; `variable.extendCollection`; `library.check`; `layout.removeAll`; `pref.*` 4; `view.minimize`; `proto.linkNotice`; `comment.prompt`; `collab.reconnect`.
- For layouts and series: `data.fill {id, rows: [{<layer name>: text | {text?, fill?, visible?, fit?}, name?}]}` repeats a frame once per row (up to 500 rows); `text.fit {ids?, maxLines?, minSize?, orphans?}` sizes text to its box (it needs a fixed width); `image.replace {ids?, target?, index?, data | path}` puts another image into a paint "keeping its fill mode, crop, position and adjustments"; `node.find {root?, name?, type?, text?, component?, limit?}`; `file.fontReport {}` lists the fonts text layers use and which families are available, without changing anything; `text.missingFonts` also answers `source`, the font store source `font.download` would use.

**Document commands**
- The 13 engine commands this section's "Document commands" names are in list 0.18.1; the text of nine changed.
- `file.export`: `format` also takes `xml` (an Android Vector Drawable) and `penpot` (the whole file as a Penpot 2.x archive); new `contentsOnly`, `includeBoundingBox`, `svgOutlineText`, `svgSimplifyStroke`, `svgIdAttribute`, `vdCompat`. `export.add` and `export.update` take `colorProfile: sameAsFile|srgb|displayP3` and `quality` (JPG, 1–100, default 90). `file.exportLayers` has `zip` (without `dir`: one base64 zip) and `colorProfile` / `vdCompat` for every file.
- `file.save` has **`overwrite`**: "replace what another app wrote to the file since it was opened or saved: without it that save is refused". `file.saveAs` has `data: true` (no path: the file comes back as base64); `file.markSaved {}` then clears the unsaved state. `file.open` has `reload` and answers `stale: true` when the file changed on disk; it and `file.import` also read `.penpot` and `.sketch` (Sketch 48 or newer, best effort). `file.placeImage` has `width`, `height`, `parent`, `name`, `target`, `mode`.

**Risky actions** (for the policy; § Risky actions below is not changed here)
- The 30 commands of § Risky actions are in list 0.18.1; the text of nine changed: `file.save`, `file.saveAs`, `file.export`, `file.exportLayers`, `file.exportSvg` (above), `variable.export`, `component.playground`, `collab.share` (`access` is now `edit` (default) | `comment` | `view`; new `key`) and `collab.join`.
- New: `font.download {family}` "downloads a missing font family from the font store (Google Fonts, Noto: pinned, checksum-verified files installed into the Craft apps' shared font folder)"; it is "refused while the user has downloading turned off (only the user turns it on, in Text ▸ Missing fonts)". `text.openLink {}` hands the link at the caret to the UI to open ("only a web or mail link opens"). `layout.removeAll {ids?}` takes the auto layout off frames and every frame nested in them; `devMode.removeMeasurement`.

**`figcraft-cli`** (help 0.10.0 → help 0.18.1)
- `--help` now prints a list of subcommands with their own help (help 0.10.0 printed one text): `info`, `export`, `convert`, `render`, `run`, `commands`, `mcp`, `plugin`, `perf` as before, and new **`connect`** ("Publish a code repository's component mappings (code connect) to a design file"). `--no-system-fonts` is an option of every subcommand, as before.
- `mcp` (`figcraft-cli mcp --help` of 0.18.1): `--attach <PORT>` ("a bare port means 127.0.0.1:PORT. Refuses the automation roots"), `--automation-read-root <DIR>` and `--automation-write-root <DIR>` (each repeatable; the folder must exist), `--no-system-fonts`, and **`--timeout <SECONDS>`**: "How long the attached app may take over each request, in seconds (1–600; default 60)", which help 0.10.0 did not list. Still no `--connect` or `--bridge`.
- Files: help 0.18.1 also names `.penpot` (Penpot 2.x) and `.sketch` (Sketch 48 or newer, best effort); `convert` also writes `.penpot`.
- Official MCP tools: 18 → 19 (tools 0.10.0 → tools 0.18.1); the new one is `wait_for_changes {after?, limit?, timeoutMs?, topics?}`, which waits for new comment events in the attached app (headless it returns at once). No tool was removed.

### Package (macOS)

- `.app`: `FigCraft.app`; `CFBundleExecutable` = `FigCraft`, `CFBundleName` = `FigCraft` (`figcraft/packaging/macos/Info.plist.in`).
- Bundle id: `ai.storyteller.figcraft`; the CLI is signed as `ai.storyteller.figcraft-cli` (`figcraft/docs/releasing.md:20`).
- `-cli` in the `.app`: **none** on macOS; `figcraft-cli` is a separate zip with the folder `figcraft-cli-<v>-macos-universal/` (`figcraft/packaging/macos/package.sh:44`, `:167-174`).
- `figcraft --version` prints `FigCraft 0.6.0` (with the commit in CI builds) (`figcraft/apps/figcraft/src/main.rs:100-107`).

### Control channel

- Flag `--control <port>` or env `FIGCRAFT_CONTROL_PORT`; the flag wins (`figcraft/apps/figcraft/src/args.rs:52`; `figcraft/apps/figcraft/src/main.rs:109`).
- **No default port**; `7979` in the documentation, **the same as VectorCraft**, so CraftCrew uses `7982` (`figcraft/docs/control-protocol.md:6-8`).
- Listens only on `127.0.0.1:<port>`; newline-delimited JSON `{id, method, params}` → `{id, ok, result|error}` like the others (`figcraft/docs/control-protocol.md:10-17`).
- A bad port is ignored (no channel); unknown `--` options are ignored; other arguments are files to open or `figcraft://` invite links (`figcraft/apps/figcraft/src/args.rs:48-63`). **Changed in 0.8.0:** an unknown option stops the app (#844; § Since 0.6.0).
- **No token**, **no automation roots**: the channel reads and writes wherever the user can. **Changed in 0.7.0:** `--automation-read-root` / `--automation-write-root` confine the window and the channel (§ Since 0.6.0).
- **Settings**: no env for an isolated profile; they live in `~/Library/Application Support/FigCraft` (`figcraft/apps/figcraft/src/services.rs:26`).
- **Windows**: every method takes an optional `window` (from `window.list`, `0` the main one); without it the request goes to the window last in front (`figcraft/docs/control-protocol.md` › Windows).
- **Limits**: at most 8 connections (more are closed at once), at most 8 requests queued (`"control request queue is full"`), a line up to 32 MiB, 60 s without reading or writing closes the connection, 60 s for the UI to answer (`figcraft/docs/control-protocol.md:20-38`). CraftCrew reconnects after an idle pause (`closes_idle`).
- Programmatic `engine.execute` never opens dialogs: dialog requests are dropped (`figcraft/docs/control-protocol.md` › `engine.execute`).

### Document commands (through `engine.execute`)

| action | ID and main parameters | source |
|---|---|---|
| new document | `file.new {"name"?}` → `{index}` (a new tab) | `figcraft/crates/engine/src/cmd/file.rs:16-28` |
| open | `file.open {"path"}`: `.figcraft`, FigCraft or REST API JSON, `.fig` (best effort), `.svg`, images | `figcraft/crates/engine/src/cmd/file.rs:29-35` |
| import / place | `file.import {"path" \| "data"+"name", "x"?, "y"?, "center"?}`: SVG becomes an editable frame, an image an image layer, a design file adds its pages; `file.placeImage {"path"\|"data", "x"?, "y"?}` | `figcraft/crates/engine/src/cmd/file.rs:73-80` |
| export | `file.export {"ids"?, "format"?: png\|jpg\|svg\|pdf\|webp\|fig, "scale"?\|"size"?, "path"?}`: the selection, else the page; without `path` it returns base64 `data`; `file.exportSvg`, `file.exportFramesPdf {path?, page?}`, `file.exportLayers {ids?, dir?}` | `figcraft/crates/engine/src/cmd/file.rs:45-72`, `:840-875` |
| save | `file.save {"path"?}` (programmatic saves need a path the first time); `file.saveAs {"path"}` | `figcraft/crates/engine/src/cmd/file.rs:43-44` |
| close | `file.close {"index"?, "force"?}` (`force` drops unsaved changes) | `figcraft/crates/engine/src/cmd/file.rs:81` |
| quit | method `app.quit`: every window, **without asking** | `figcraft/docs/control-protocol.md` › `app.quit` |

Besides `engine.*`: `document.inspect`, `node.get`, `ui.inspect`, `ui.pointer`, `ui.key`, `ui.type`, `ui.input`, `ui.menu.invoke`, `ui.set`, `ui.screenshot {path}`, `ui.render {path, scale?, ids?}` (no window needed), `window.new`/`list`/`focus`. More than 400 commands; `engine.commands` lists them.

### Risky actions

- **Quitting**: the method `app.quit` closes every window without asking; CraftCrew quits FigCraft through macOS, whose quit closes the windows the usual way (a window with unsaved changes asks).
- **Closing without saving**: `file.close {force:true}`; `file.revert`.
- **Writing over a file**: `file.save {path}`, `file.saveAs`, `file.export {path}`, `file.exportSvg {path}`, `file.exportFramesPdf {path}`, `file.exportLayers {dir}`; without a path these return base64 and write nothing. Also `variable.export {path}`, `codeConnect.export {path}` and `component.playground {path}` (a PNG), which without `path` return the data (the 0.10.0 command list).
- **Plug-ins and code**: `plugin.import`, `plugin.run`, `plugins.runLast`, `plugin.directory.install`; `plugin.remove` deletes one. Also `widget.insert {plugin}` (the plug-in draws the widget) and `plugin.event` (calls the plug-in back) (the 0.10.0 command list). (`plugin.wasm`, listed here before, is not a command of 0.6.0 or 0.10.0.)
- **Reaching outside**: live sessions and servers: `collab.host`, `collab.share`, `collab.publish`, `collab.join`, `library.publishToServer`, `plugin.directory.publish`, `plugin.directory.unpublish`, and `collab.removePerson {client}`, which disconnects a person and bans their address for the session (`figcraft/docs/mcp.md@v0.10.0:1192-1196`).
- **Settings**: `collab.registerLinks` (registers `figcraft://` links with the system), `app.preferences`, `pref.autoSave {on}` (files with a path then save themselves after each change; `figcraft/docs/mcp.md@v0.10.0:434-435`) and `pref.publishServer {url}` (where online sharing goes).

### `figcraft-cli mcp`

- Headless by default (`figcraft-cli mcp`): an in-process engine with one untitled document, CPU rendering. `--attach <port|host:port>` drives the running app through its channel (`figcraft/docs/mcp.md:17-20`; `figcraft/apps/figcraft-cli/src/main.rs:135-140`, `:208-216`). **No** `--connect` or `--bridge`.
- Attached calls are never replayed after a transport failure; the next call reconnects (`figcraft/docs/mcp.md:22-27`).
- `--no-system-fonts` / `FIGCRAFT_NO_SYSTEM_FONTS=1` for renders that come out the same everywhere.

### Releases

- **Installed release, checked 2026-10-24:** [`v0.10.0`](https://github.com/storytold/figcraft/releases/tag/v0.10.0) (2026-10-22) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- `figcraft-<v>-macos-universal.dmg`, `figcraft-cli-<v>-macos-universal.zip` and `SHA256SUMS.txt` (`figcraft/docs/releasing.md:75`). Other platforms: Windows `.msi` and `-portable.zip`, Linux AppImage/deb/rpm/flatpak/tar.gz, FreeBSD, `figcraft-web-<v>.zip`, `figcraft-server-<v>-linux-*.tar.gz`.

## SoundCraft

Repo `storytold/soundcraft` HEAD `f3a1948` (2026-10-15), release `v0.7.0` (2026-10-14). A digital audio workstation (a clean-room take on Pro Tools): multitrack editing, a mixer with plug-ins, sends and automation, MIDI with a piano roll, recording, a video track, bouncing with loudness. **Pre-alpha**: record, edit, mix and bounce work end to end (`soundcraft/README.md` › Status). Not installed. Read from a shallow clone of the public repo.

### Since 0.7.0 (refreshed for 0.12.1, 2026-10-24)

Installed now: 0.12.1 (`soundcraft/Cargo.toml@v0.12.1:7`; `/Applications/SoundCraft.app`). Releases in between: 0.8.0, 0.10.0, 0.11.0, 0.12.1; from 0.11.0 to 0.12.1 the command lists and the 17 MCP tools are the same. The rest of this section describes 0.7.0.

**Control channel**
- `docs/control-protocol.md` changed only by one sentence on portable mode: a `portable.txt` beside the executable puts the profile in `SoundCraftData/`, and `SOUNDCRAFT_CONFIG_DIR` wins over it (#479, 0.10.0; `soundcraft/apps/soundcraft/src/config.rs@v0.12.1:18-47`; `soundcraft/docs/control-protocol.md@v0.12.1:15-20`).
- Limits (not in § Connection limits before): 16 connections, the 17th gets `too many control connections` and is closed; no idle timeout; a 90 s reply deadline, then `timeout` (the request is not cancelled); a line up to 64 MiB of base64 plus 1 MiB (for `mix.insert_state`) (`soundcraft/apps/soundcraft/src/control_server.rs@v0.12.1:16-24`, `:58-61`, `:97-138`, `:126`). A line that is not JSON gets an error without `id` and the connection stays open (`:132`).
- **The method `app.quit` does not ask** and drops unsaved changes, without keeping an autosave; quitting through the window or macOS asks (`soundcraft/crates/ui-egui/src/control.rs@v0.12.1:235-237`; `soundcraft/apps/soundcraft/src/main.rs@v0.12.1:59-62`; `soundcraft/crates/ui-egui/src/lib.rs@v0.12.1:716-725`). `session.close`, `session.new`, `session.open` and `session.revert` through `engine.execute` do not ask either (`soundcraft/crates/engine/src/cmd/file.rs@v0.12.1:11-17`, `:52-53`).
- Unknown `--options` are ignored; `--control=PORT` is not understood (`soundcraft/apps/soundcraft/src/main.rs@v0.12.1:217-228`).

**Document commands**
- 478 commands in 0.7.0, 480 in 0.12.1 (`track.group_modify`, `clip.remove_sync_point` new), none removed (`soundcraft-cli commands` 0.7.0 and 0.12.1, 2026-10-24).
- **`mix.send` refuses a bus that does not exist** (`no bus named "X"`; names match without case) since 0.12.1; before, it created the bus (#829; `soundcraft/crates/engine/src/cmd/mix.rs@v0.12.1:442-447`).

**Risky actions**
- `session.save_template` (and `file.export_selected_tracks_as_session`) also refuse an existing file without `replace: true` (`soundcraft/crates/engine/src/io.rs@v0.12.1:1107-1114`); `file.print_score` and `file.send_to_sibelius` write files (to the temp folder without `path`) (`soundcraft/crates/engine/src/cmd/file.rs@v0.12.1:146-151`).
- Hosted plug-in code can also come from `track.load_preset {path}`, a session or session data that names hosted plug-ins, and `mix.insert_state` (the 0.12.1 command list); an inserted plug-in opens its window (#530, 0.10.0).
- `mix.record_arm` / `mix.input_monitor` without `value` toggle (`soundcraft/crates/engine/src/cmd/mix.rs@v0.12.1:43-62`, `:209-216`).

**`soundcraft-cli mcp`**
- Each root flag at most once (`--automation-read-root given twice`, exit 1); the roots confine the whole process (`soundcraft/apps/soundcraft-cli/src/main.rs@v0.12.1:408-443`; checked with soundcraft-cli 0.12.1, 2026-10-24). `batch` takes at most 1000 commands (#497); with `--connect` a command that may have run is not sent again (#512). `soundcraft-cli app` defaults to port 7979 (`:362`).

**Releases**
- `v0.12.1` (2026-10-22) has every package CraftCrew uses; FreeBSD x86_64 only since 0.11.0 ([v0.11.0](https://github.com/storytold/soundcraft/releases/tag/v0.11.0)).

### Since 0.12.1 (refreshed for 0.20.1, 2026-12-08)

Installed now: 0.20.1 (`CFBundleShortVersionString` of `/Applications/SoundCraft.app`, read with `plutil`; `~/.craftcrew/bin/soundcraft/current` → `0.20.1`). Releases in between: 0.13.1 (2026-10-25), 0.14.0, 0.15.0, 0.16.0, 0.17.0, 0.17.1, 0.18.0, 0.19.0, 0.20.0 and 0.20.1 (2026-11-12 00:57 UTC, `a52bbdcc`); the latest official release is 0.21.0 (2026-11-29), not installed. Read on 2026-12-08 without launching the app: the documentation at the tag from GitHub (`soundcraft/docs/…@v0.20.1`), the release notes (`https://api.github.com/repos/storytold/soundcraft/releases`), and the CLIs CraftCrew keeps in `~/.craftcrew/bin/soundcraft/<version>/`, run headless with `SOUNDCRAFT_CONFIG_DIR` in a temporary folder: `soundcraft-cli commands` of 0.7.0, 0.12.1 and 0.20.1 (compared by command id and by parameter text) and `mcp` `tools/list` of 0.12.1 and 0.20.1.

**Control channel**
- `--control 0` picks a free port and prints it as `SOUNDCRAFT_CONTROL_PORT=…` (`soundcraft/docs/control-protocol.md@v0.20.1:9`).
- `SOUNDCRAFT_CONFIG_DIR`: a value that is not empty is the whole settings folder (UI preferences, `Autosave`, `Presets`, `logs`), also in portable mode; an **empty** value turns the settings folder off instead of falling back to the personal profile (`soundcraft/docs/control-protocol.md@v0.20.1:15-19`).
- `--no-audio` turns the output player off, not recording: a run must still never arm a track, monitor an input or record (`:21-24`).
- `ui.screenshot` answers once per request and fails with `screenshot stale` when the window's geometry keeps changing past its 8 s deadline (`:57`); scripted input queues at most 4096 events, then fails with `synthetic input queue full` (`:60`).

**Document commands**
- 480 commands in 0.12.1, 483 in 0.20.1, none removed (478 in 0.7.0). New: `clip.auto_rename`, `edit.strip_silence_preview` (the ranges `edit.strip_silence` would keep with the same settings; it changes nothing) and `view.zoom_toggle_cancel` (`soundcraft-cli commands` of 0.12.1 and 0.20.1).
- For work on a video's sound: `file.import_video {path, at?}` adds a Video track clip for the picture (H.264, ProRes, Motion JPEG) and puts the movie's audio on a new track; `video.list`, `video.offset {at}` and `video.online` handle it; `edit.strip_silence {threshold_db?: -48, min_length_ms?: 50, pad_before_ms?: 5, pad_after_ms?: 20, mode?: strip|extract|separate}` removes silence (the command list of 0.20.1).

**Long operations**
- **No command takes `wait` and there is no job list** (the command list of 0.20.1: no `jobs.*`, no `wait` in any parameter text). `file.bounce_mix` and `file.bounce_stems` answer when the files are written; `bounce_mix` returns the peak in dBFS and the integrated LUFS (`soundcraft/docs/mcp.md@v0.20.1:105`). A bounce that takes longer than the channel's 90 s reply deadline (above) therefore ends in `timeout` on the channel while it goes on: the file is what to wait for. CraftCrew does that itself: the hub waits 95 s for the reply of `file.bounce_mix`, `file.bounce_stems` and `track.bounce`, and after a `timeout` follows the file at `path` until it stops growing (the answer is then `{path, bytes, followed}`, without the peak and the loudness), for up to `[hub] job_minutes`; `app_wait` with the `path` follows it further (§ Long jobs).
- Bounce changes: the CLI's `--bounce` without a range bounces the whole session (PR #760) and bounces take a `dither` option, also for stems (#522, PR #551) ([v0.13.1](https://github.com/storytold/soundcraft/releases/tag/v0.13.1)); a mix bounce is about 20 % faster with the same bytes (PR #1144, 0.14.0); WAV bounces carry their timecode position (BWF `bext` TimeReference, PR #1300, 0.18.0); a stem format that is not supported is refused (PR #1364, 0.20.0).

**`soundcraft-cli mcp`**
- The 17 tools are the same in 0.12.1 and 0.20.1 (`tools/list` of both, headless); `batch` takes up to 1000 commands and a larger one is refused before anything runs (`soundcraft/docs/mcp.md@v0.20.1`, § Tools).

**Releases**
- [`v0.20.1`](https://github.com/storytold/soundcraft/releases/tag/v0.20.1) has `soundcraft-0.20.1-macos-universal.dmg`, `soundcraft-cli-0.20.1-macos-universal.zip` and `SHA256SUMS.txt` among its 50 files (the releases API, 2026-12-08).

### Package (macOS)

- `SoundCraft.app`, executable `SoundCraft`, bundle id `ai.storyteller.soundcraft` (`soundcraft/packaging/macos/Info.plist.in:13-16`); `soundcraft-cli` is a separate zip.
- Settings, `Autosave/`, `Presets/` and `logs/` live in `~/Library/Application Support/SoundCraft/`; `SOUNDCRAFT_CONFIG_DIR` replaces that folder completely (an empty value disables it), `SOUNDCRAFT_NO_PREFS` reads and writes none (`soundcraft/docs/control-protocol.md` › Isolated automation profiles).
- `--demo` opens the demo song (synthesised, no third-party samples); `--no-audio` opens no output device (for UI automation).

### Control channel

- `--control <port>` or `SOUNDCRAFT_CONTROL_PORT`; `0` picks a free port and prints `SOUNDCRAFT_CONTROL_PORT=…`. Loopback only, no token. NDJSON `{id, method, params}` → `{id, ok, result|error}`.
- Methods: `engine.execute` (alias `command`; never opens a dialog, empty params use the selection), `engine.commands {filter?}`, `engine.parity`, `session.inspect {detail?: summary|full}`, `ui.inspect`, `ui.set`, `ui.menu.list`, `ui.menu.invoke`, `ui.click`, `ui.drag`, `ui.scroll`, `ui.zoom`, `ui.move`, `ui.key`, `ui.text`, `ui.screenshot {path?}`, `app.quit`.
- Positions: samples, `{"seconds": x}` or `"bars_beats:5|1|000"`, `"min_secs:0:12.500"`, `"timecode:00:00:10:00"`; tracks by id or name.
- An automated run must never arm a track, turn on input monitoring or record (the microphone).

### Document commands (through `engine.execute`)

| action | ID and main parameters |
|---|---|
| new | `session.new {name?, sample_rate?: 48000, bit_depth?: 24, template?: blank\|demo}` |
| open | `session.open {path}` (`.scraft`, audio in `Audio Files/`) |
| save | `session.save {path?, replace?: false}` (refuses another existing file without `replace`), `session.save_as`, `session.save_copy`, `session.save_template` |
| import | `file.import_audio {path\|paths, track?, at?, new_tracks?}` (WAV, AIFF, FLAC, MP3, OGG, AAC/M4A, ALAC, CAF), `file.import_midi`, `file.import_video` (H.264, ProRes, MJPEG) |
| export | `file.bounce_mix {path, format?: wav\|aiff\|flac, bit_depth?: 16\|24\|32f, start?, end?, source?, normalize?, dither?}` → peak, true peak, integrated LUFS; `file.bounce_stems {dir, …}`; `file.export_midi`, `file.export_clips` |
| make music | `track.new`, `mix.instrument {track, plugin, params}` (`subtractive_synth`, `drum_synth`, `sampler`), `mix.instrument_param`, `mix.sampler_load`, `midi.new_clip`, `midi.note_add`, `midi.notes`, `mix.insert` (EQ, compressor, reverb, delay, maximizer…), `mix.volume`, `mix.pan`, `mix.send`, tempo and markers |

### Instruments

- `subtractive_synth`: 16 voices, two oscillators (sine, square, saw, triangle, white and pink noise), resonant low-pass with its own ADSR, amp ADSR, glide (`soundcraft/crates/dsp/src/plugins/synth.rs:71-91`).
- `drum_synth`: a synthesised kit on a General-MIDI-style map — 35/36 kick, 37/39 clap, 38/40 snare, 42/44 closed hat, 46 open hat, 41/43/45/47/48/50 toms, 49/57 crash, 51/59 ride; tune and decay per drum (`soundcraft/crates/dsp/src/plugins/drums.rs:1-27`).
- `sampler`: plays any WAV, AIFF, FLAC, MP3 or OGG across the keyboard — the user's own sounds.
- **No loops or sample packs** ship with it. CLAP, VST3 and Audio Units plug-ins on the Mac load too.

### Risky actions

- **Microphone:** `mix.record_arm` and `mix.input_monitor` (unless `value: false`) and `transport.record` turn the microphone on or record from it: always an approval (dangerous mode apart).
- **Quitting and dropping changes:** `app.quit`, `session.close`, `session.revert`.
- **Writing files:** `file.bounce_mix`, `file.bounce_stems`, `file.export_*`, `track.save_preset`, `track.bounce`, `session.save_template`; `session.save`, `session.save_as` and `session.save_copy` only with `replace: true` (otherwise they refuse another existing session).
- **Native code:** a hosted plug-in (`clap:`, `vst3:`, `au:` ids) in `mix.insert` or `mix.instrument`; the built-in ones are ordinary edits.
- CraftCrew's transfers without AI: new `session.new {name}`, open `session.open {path}`, export `file.bounce_mix {path, format: wav|aiff|flac, bit_depth: 24}` (the whole mix), import `file.import_audio {path}` (a new track), save as `session.save_as {path}` (`.scraft`).

### `soundcraft-cli mcp`

- Headless by default (`mcp`, `mcp --demo`), confined with `--automation-read-root` / `--automation-write-root`; `--connect <port|host:port>` drives the running app (the roots are refused with it) (`soundcraft/docs/mcp.md`).
- Tools: `list_commands`, `execute`, `batch`, `inspect_session`, `new_session`, `open_session`, `save_session`, `import_audio`, `bounce_mix`, `parity`, and with `--connect` also `screenshot`, `ui_inspect`, `ui_set`, `menu_invoke`, `click`, `drag`, `key`.

### Releases

- **Installed release, checked 2026-10-24:** [`v0.12.1`](https://github.com/storytold/soundcraft/releases/tag/v0.12.1) (2026-10-22) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux `x86_64`/`aarch64`/`riscv64` tar.gz and the Windows MSI and portable zip; no FreeBSD aarch64 (dropped from the releases of 2026-10-21 and 2026-10-22 on, storytold/craft-common-actions#39; § How CraftCrew checks official releases).
- `soundcraft-<v>-macos-universal.dmg`, `soundcraft-cli-<v>-macos-universal.zip`, `SHA256SUMS.txt`; Windows `.msi`/portable, Linux AppImage/deb/rpm/Flatpak/tar.gz, FreeBSD, `soundcraft-web-<v>.zip` (`soundcraft/README.md` › Downloads).

## DeckCraft

Repo `storytold/deckcraft`, release `v0.16.0` = `a3e2254d` (2026-11-06), read from a shallow clone at the tag and checked with `deckcraft-cli` 0.16.0 headless (`HOME` in a scratch folder; 2026-11-07). Presentations and slide shows, a clean-room PowerPoint: themes, layouts, shapes, pictures, tables, charts, SmartArt, transitions, animations; opens and saves `.pptx`; **alpha** (`deckcraft/README.md@v0.16.0`). Not installed; the app was not launched.

### Package (macOS)

- `DeckCraft.app` → `Contents/MacOS/DeckCraft`, bundle id `ai.storyteller.deckcraft`; `deckcraft-cli` is a separate zip (`deckcraft/packaging/macos/Info.plist.in@v0.16.0:13-16`; `deckcraft/packaging/macos/package.sh@v0.16.0:5`, `:170-181`).
- **No profile variable:** settings (`ui.json`, `prefs.json`, `logs/`), `Recovery/` and `Dictionaries/user.dic` are in `~/Library/Application Support/DeckCraft`; only another `HOME` isolates them (the catalog's `DECKCRAFT_CONFIG_DIR` is read by nothing, as FigCraft's). `DECKCRAFT_NO_PREFS`, `DECKCRAFT_NO_RECOVERY` (no AutoRecover) and `DECKCRAFT_NO_AUDIO` (silent media) help automation (`deckcraft/apps/deckcraft/src/main.rs@v0.16.0:84`, `:98`, `:139-141`, `:299-306`).
- At start it checks for updates over the network and reopens AutoRecover files unless `DECKCRAFT_NO_RECOVERY` is set (`main.rs@v0.16.0:297-306`).

### Control channel

- `--control PORT` (only as two arguments) or `DECKCRAFT_CONTROL_PORT`; no token, no automation roots. **Every unknown argument is opened as a file**, so `--control=7984` gives no channel (`main.rs@v0.16.0:175-193`). CraftCrew uses port **7984**: the documentation's 7979 is VectorCraft's and the README's 7990 is CraftCrew's own control port.
- Methods (`deckcraft/crates/ui-egui/src/control.rs@v0.16.0:140-377`): `engine.execute` = `ui.menu.invoke` = `command` (`{command | id, params}`), `engine.commands` (331 engine + 52 UI commands, the UI ones `"ui": true`), `document.inspect`, `ui.inspect` (`documents[{title, dirty, path}]`), `ui.pointer`, `ui.key`, `ui.text`, `ui.ime`, `ui.tool.select`, `ui.move`/`ui.click`/`ui.drag`, `ui.set`, `ui.dialog.open`/`close`, `ui.screenshot {path?}` (no `focus`; base64 without a path), `ui.render {slide?, scale?, path?}`, `ui.resize`, `ui.focus`, `show.start`/`show.end`, `app.open`, `app.save`, `app.export`, `app.quit {save?}`. Coordinates are slide points (16:9 = 960 × 540).
- Unknown keys in a command's `params` are ignored (checked with `deckcraft-cli run --cmd 'slide.new={"title":"x","bogusKey":1}'`).
- A line that is not a request gets one error without `id` and the connection is closed; idle connections are closed after 10 minutes (`deckcraft/apps/deckcraft/src/control_server.rs@v0.16.0:178-204`, `:245`).

### Document commands (through `engine.execute`)

| action | ID and main parameters |
|---|---|
| new | `file.new {theme?, template?, size?: [w, h] pt, blank?}` (a new tab) |
| open | `file.open {path}` → `{document, slides, missingFonts, damagedMedia, lostSlides}`: `.deckcraft`, `.pptx`/`.potx`/`.ppsx`; `.txt`/`.md`/`.rtf` as an untitled outline |
| save | `file.save {path?, format?: deckcraft\|pptx}`, `file.saveAs {path}`, `file.saveTemplate {path}`; the format follows the extension, anything unknown is `.deckcraft`. **Without `path` a native Save panel opens and blocks the channel until the 60 s timeout** |
| export | `file.export {path, format?: pdf\|pptx\|png\|jpeg\|gif\|outline\|rtf\|deckcraft, …}`; images: `slide?`, `all?` (`<name>1.png`, `<name>2.png`…), `scale?`, `transparentBackground?`; PDF: `layout?: slides\|notes\|handouts`, `perPage?`, `paper?`, `dpi?`, `slides?`; GIF: `width?`, `secondsPerSlide?`. **No DOCX, XLSX, SVG or video** |
| insert | `insert.picture {path\|data}` (PNG, JPEG, GIF, WebP, BMP, TIFF, SVG), `insert.video` / `insert.audio {path}`, `slide.reuse {path, slides?}` (slides of another deck), `slide.fromOutline {text}`, `insert.chart`, `insert.table`, `insert.textBox` |
| CraftCrew's transfers | new `file.new {size}` + `file.properties {title}`; open `file.open`; export `file.export {path, format}` (pdf, pptx, png/jpeg of every slide, gif, deckcraft); import by extension `insert.picture` / `insert.video` / `insert.audio` / `slide.reuse`; save as `file.saveAs` (`.deckcraft`) |

### Risky actions

- **Quitting:** the method `app.quit` drops unsaved changes and never asks; quitting through macOS asks (`Quit::Os`; `deckcraft/crates/ui-egui/src/control.rs@v0.16.0:367-375`).
- **Discarding:** `file.close` (no prompt), `file.revert`.
- **Writing over files** (no `overwrite` flag; atomic temp file and rename, `deckcraft/crates/engine/src/io.rs@v0.16.0:33-63`): `file.save {path}`, `file.saveAs`, `file.saveTemplate`, `file.export`, `file.recovery.save`, `app.save`, `app.export`, `ui.screenshot`/`ui.render {path}`. `file.save` with a `.pdf`/`.gif`/`.txt` path moves the deck's own path to that file.
- **Deleting files:** `file.recovery.discard` (AutoRecover files).
- **Code:** no plug-ins or scripts; `shape.action {action: "program"}` only stores a PowerPoint action that the show never runs. `font.add` loads an untrusted font file.
- **Reaching outside:** `app.print` writes a PDF and opens it in the system viewer; `app.checkUpdates`; a link clicked in a running show (`show.start` + `ui.click`/`ui.key`) opens the browser.
- **Settings:** `app.preferences`, `view.gridOptions`, `text.autocorrect`, `app.qat`, `review.addToDictionary`.
- **Dialogs that block the channel:** `file.save`/`saveAs` without a path and every `app.*Dialog` command.

### `deckcraft-cli mcp`

- `deckcraft-cli mcp [--connect PORT|HOST:PORT] [--sample] [--automation-read-root DIR]… [--automation-write-root DIR]…`; headless by default (an engine with no deck: `new_presentation` or `open_presentation` first). Roots with `--connect` are an error; `--connect` fails at once when nothing listens (`deckcraft/apps/deckcraft-cli/src/main.rs@v0.16.0:690-718`; `deckcraft/docs/mcp.md@v0.16.0:10-70`).
- 25 tools, the same headless and connected: `list_commands`, `run_command`, `batch`, `new_presentation`, `open_presentation`, `save_presentation`, `export`, `render_slide`, `insert_picture`, `set_text`, `add_text_box`, … (checked with `tools/list`, 2026-11-07).
- The headless list is the `list_commands` tool: a JSON array of 331 commands (`deckcraft-cli commands` has no `--json`).

### Releases

- `v0.16.0` (2026-11-06) has the macOS DMG and CLI zip, `SHA256SUMS.txt` (+ `.asc`), the Linux `x86_64`/`aarch64`/`riscv64` tar.gz, the Windows `x64`/`x86`/`arm64` MSI and portable zip, FreeBSD and `deckcraft-web-0.16.0.zip` (`api.github.com/repos/storytold/deckcraft/releases`, 2026-11-07).

### Notes

- `docs/control-protocol.md@v0.16.0:35` lists `slide.actions` as a method; it is an engine command.
- Not checked in a running app: the window's 52 extra UI commands, macOS's quit dialog, how much AutoRecover keeps after `app.quit`.

## GridCraft

Repo `storytold/gridcraft`, release `v0.17.0` = `a6a6a49a` (2026-11-06), read from a shallow clone at the tag and checked with `gridcraft-cli` 0.17.0 headless (`HOME` in a scratch folder; 2026-11-07). Spreadsheets, a clean-room Excel: 500+ functions, dynamic arrays, tables, charts, PivotTables, Solver, macros; xlsx/csv/ods/xlsb (`gridcraft/README.md@v0.17.0:98-105`). Not installed; the app was not launched.

### Package (macOS)

- `GridCraft.app` → `Contents/MacOS/GridCraft`, bundle id `ai.storyteller.gridcraft`; `gridcraft-cli` is a separate zip (`gridcraft/packaging/macos/Info.plist.in@v0.17.0:37-40`; `gridcraft/packaging/macos/package.sh@v0.17.0:172-179`).
- **No profile variable:** settings (`ui.json`) and `logs/` are in `~/Library/Application Support/GridCraft`; only another `HOME` moves them. `GRIDCRAFT_NO_PREFS` reads and writes no preferences (`gridcraft/apps/gridcraft/src/main.rs@v0.17.0:80-97`, `:298-312`).
- A background update check runs at every start; no variable turns it off (`main.rs@v0.17.0:320`).

### Control channel

- `--control <port>` / `GRIDCRAFT_CONTROL_PORT`. **Every other argument is opened as a file** (`--control=PORT` too) (`main.rs@v0.17.0:270-296`). CraftCrew uses **7985** (the documentation's 7979 is VectorCraft's).
- **Token, always:** the first line of every connection is `{"id":…,"method":"auth","params":{"token":…}}` → `{"authenticated": true}`; anything else, a wrong token, no line within 10 s or a first line over 4 KiB gets `{"ok":false,"error":"authentication required"}` without `id`, and the connection closes. The token comes only from `GRIDCRAFT_CONTROL_TOKEN` (at least 16 characters; then no file is written) or `--control-token`; otherwise the app writes its own to `$XDG_RUNTIME_DIR/gridcraft/` or `~/.cache/gridcraft/control-<port>.token`. **There is no token-file flag**, so CraftCrew gives its token in the environment, to the app and to `gridcraft-cli` (`TokenStyle::AuthFirstEnv`; `gridcraft/apps/gridcraft/src/control_server.rs@v0.17.0:57-73`, `:113-126`; `gridcraft/crates/mcp/src/control_auth.rs@v0.17.0:15-21`, `:56-140`).
- Methods (`gridcraft/crates/ui-egui/src/control.rs@v0.17.0:246-505`): `auth`, `engine.execute` (= `command` = `ui.menu.invoke`, the same path, not a menu click; `window?`, `doc?`), `engine.commands {search?}` (+ 18 UI-only commands), `engine.journal`, `document.inspect`, `sheet.read`, `cell.get`, `selection.stats`, `window.list` (`dirty` per window), `ui.inspect` (`documents[{title, dirty}]`), `ui.ribbon`, `ui.set`, `ui.dialog*`, `ui.object.select`, `ui.edit.*`, `ui.key`, `ui.text`, `ui.click`/`move`/`drag`, `ui.cell.click`/`drag`, `ui.resize`, `ui.focus`, `ui.screenshot {path?}` (no `focus`; works on a hidden window), `app.open {path}`, `app.save {path?}`, `app.quit`, and any command id as a method.
- Unknown keys in a command's `params` are ignored (checked: `home.bold {"range":"A1:B1","bogus":1}` ran).

### Document commands (through `engine.execute`)

| action | ID and main parameters |
|---|---|
| new | `file.new {sample?: budget\|sales\|grades}` (a new workbook window) |
| open | `file.open {path}` or `{name, base64}` (+ `password?`): xlsx, xlsm, xls, xlsb and ods (data only), csv, tsv, txt, json, html |
| save | `file.save {path?}` (xlsx; csv/tsv/json/html/pdf by extension; only xlsx and json become the document's file), `file.saveAs {path}`. **Without a path the system's Save panel opens and blocks the channel** |
| export | `file.exportPdf {path?, sheets?: active\|all, range?, fitToPage?}` (follows Page Setup), `file.exportCsv {path, sheet?, values?}`, `file.exportHtml {path}`, `file.print {path?}` (a PDF). **No PNG/JPEG/SVG of a sheet or a chart** |
| import | `insert.picture {path, at?, width?, height?}` (PNG, JPEG), `data.getData {path}` (CSV/TSV/JSON → a table on a new sheet), `data.fromTextCsv` |
| CraftCrew's transfers | new `file.new`; open `file.open`; export `file.exportPdf {sheets: "all"}`, `file.exportCsv`, `file.exportHtml`, `file.saveAs` (tsv, json, xlsx); import `insert.picture` (PNG, JPEG) or `data.getData` (CSV, TSV, JSON); save as `file.saveAs` (`.xlsx`) |

### Risky actions

- **Quitting:** the method `app.quit` loses unsaved work without a recovery copy; macOS's quit asks (`Quit::MethodIfClean`).
- **Discarding:** `file.close {force: true}`, `window.close {force: true}` (without `force` a changed workbook answers `{closed: false, dirty: true}` and the Save Changes dialog opens in the window) (`gridcraft/crates/engine/src/cmd/file.rs@v0.17.0:166-182`).
- **Writing over files:** no `overwrite` flag anywhere; every write replaces the file (atomic temp file and rename, `gridcraft/crates/engine/src/io.rs@v0.17.0:937-970`): `file.save {path}`, `file.saveAs`, `file.exportPdf`, `file.exportCsv`, `file.exportHtml`, `file.print {path}`, `app.save {path}`, `ui.screenshot {path}`. A second `file.saveAs` over a workbook replaced it (checked).
- **Deleting files:** no command. Inside the book: `home.deleteSheet`, `home.deleteRows`/`Columns`, `formulas.calculationOptions {precisionAsDisplayed: true}` (rounds every constant for good) are edits.
- **Macros and scripts:** `macro.run`, `macro.debug`, `control.press`, `automate.runScript`, `automate.trustScripts` — declarative command lists in a file sandbox (file steps need the macro's `permissions` and `approve: true`); VBA in `.xlsm` is kept and never run; Python cells never run in this build (`gridcraft/docs/macros.md@v0.17.0:5-11`, `:109-123`, `:372`).
- **Reaching outside:** `ui.printSubmit` sends a PDF to a real printer without a dialog; `app.checkForUpdates`; `link.open` with http/https/mailto is refused unless the user clicks (`gridcraft/crates/engine/src/links.rs@v0.17.0:20-28`).
- **Passwords:** `review.protectSheet`, `review.protectWorkbook`, `file.open {password}`.

### `gridcraft-cli mcp`

- `gridcraft-cli mcp [--connect PORT|HOST:PORT] [--in FILE | --sample NAME]`; **no roots and no file sandbox headless**: a headless session reads and writes wherever the user can, so CraftCrew's policy checks the paths itself.
- `--connect` needs the app running and the token at start (`GRIDCRAFT_CONTROL_TOKEN`), has a 30 s socket timeout, and **retries a failed call once on a new connection**: a slow command may run twice (`gridcraft/crates/mcp/src/backend.rs@v0.17.0:20-46`, `:112-125`).
- 22 tools: `execute_command`, `list_commands`, `inspect_workbook`, `read_range`, `write_range`, `set_cell`, `get_cell`, `evaluate_formula`, `format_range`, `insert_chart`, `create_table`, `sort_range`, `filter`, `open_workbook`, `save_workbook`, `new_workbook`, `undo`, `redo`, `screenshot` (connected only), `list_functions`, `list_windows`, `select` (`gridcraft/docs/mcp.md@v0.17.0:40-59`; checked with `tools/list`).
- Headless list: tool `list_commands` → 385 commands (`gridcraft-cli commands --json` gives the same ids).

### Releases

- `v0.17.0` (2026-11-06) has the macOS DMG and CLI zip, `SHA256SUMS.txt` (+ `.asc`), the Linux `x86_64`/`aarch64`/`riscv64` tar.gz, the Windows `x64`/`x86`/`arm64` MSI and portable zip, FreeBSD and `gridcraft-web-0.17.0.zip` (`api.github.com/repos/storytold/gridcraft/releases`, 2026-11-07).

### Notes

- Charts: `insert.chart {range, type, title?}` makes them in the workbook, but nothing exports one as an image; for a deck or a document, make the chart there from the same numbers.
- Not checked in a running app: the window's 18 UI-only commands and macOS's quit dialog.

## WordCraft

Repo `storytold/wordcraft`, release `v0.16.0` = `02a802cb` (2026-11-06), read from a shallow clone at the tag and checked with `wordcraft-cli` 0.16.0 headless (`HOME` and `WORDCRAFT_PROFILE_DIR` in a scratch folder; 2026-11-07). A word processor, a clean-room Word: ribbon, styles, tables, track changes, references, mail merge; reads and writes `.docx` (`wordcraft/README.md@v0.16.0:16-23`). Not installed; the app was not launched.

### Package (macOS)

- `WordCraft.app` → `Contents/MacOS/WordCraft`, bundle id `ai.storyteller.wordcraft`; `wordcraft-cli` is a separate zip (`wordcraft/packaging/macos/Info.plist.in@v0.16.0:13-16`; `wordcraft/packaging/macos/package.sh@v0.16.0:223-230`).
- `WORDCRAFT_PROFILE_DIR` holds the whole profile: `ui.json`, logs, the control key files, `recovery/`, user `fonts/`, `Templates/`, the user dictionary; default `~/Library/Application Support/WordCraft`. `WORDCRAFT_NO_PREFS` reads and writes no preferences (the key file is still written); `WORDCRAFT_REGION=en-US` fixes paper and units. The suite font store and the macOS dictionaries folder are outside the profile (`wordcraft/crates/control-key/src/lib.rs@v0.16.0:10-14`; `wordcraft/apps/wordcraft/src/main.rs@v0.16.0:203-249`, `:580-597`).

### Control channel

- `--control <port>` / `WORDCRAFT_CONTROL_PORT`; a missing or bad port exits with 2. **An unknown argument is opened as a file** (`--control=PORT` too) (`main.rs@v0.16.0:455-491`). CraftCrew uses **7986** (the documentation's 7981 is DesignCraft's here).
- **The key:** on every start the app writes a new 256-bit key to `<profile>/control-key.local-<port>` (0600, removed when the window closes) and wants it as a top-level `"key"` in every request, or once per connection as `{"method": "auth", "key": …}`; a missing or wrong key gets `unauthorized` and the connection closes. CraftCrew reads that file for the port it started the app on (`TokenStyle::AppFile`, field `key`) (`wordcraft/docs/control-protocol.md@v0.16.0:17-51`; `wordcraft/apps/wordcraft/src/control_server.rs@v0.16.0:39-99`, `:205-236`).
- Methods (`wordcraft/crates/ui-egui/src/control/handler.rs@v0.16.0:226-414`): `auth`, `engine.execute` (= `command`; `doc?`), `engine.commands {search?}` (`[{id, label, location, shortcut, params, enabled}]`, `location` with ` › `), `document.inspect`, `ui.inspect` (`documents[{id, title, path, dirty, active}]`), `ui.click`, `ui.clickText`, `ui.move`, `ui.drag`, `ui.press`/`ui.release`, `ui.wheel`, `ui.key`, `ui.text`, `ui.screenshot {path?}` (no `focus`; base64 `png` without a path), `ui.render {path?, page?, scale?}`, `ui.parity`, `ui.resize`, `ui.focus`, `app.quit {force?}`; any other name runs as a command id.
- `file.new` and `file.open` open another document in its own window; `ui.*` act on the active one.
- Unknown keys in a command's `params` are ignored (checked: `format.bold {"nonsense": 1}` ran).

### Document commands (through `engine.execute`)

| action | ID and main parameters |
|---|---|
| new | `file.new {template?: blank\|sample\|letter\|resume\|report}` (a new window), `file.newFromTemplate {path}` |
| open | `file.open {path, password?}`: docx, docm, dotx, doc (read only), Word XML, rtf, odt, html, mht, md, tex, txt |
| save | `file.save {path?}` (**without `path` on an untitled document the Save As dialog opens**), `file.saveAs {path}` — native `.docx`; md/txt/html/tex/pdf/png are copies (the document keeps its path) |
| export | `file.exportPdf {path}`, `file.printPdf {path, pagesPerSheet?, pages?, …}`, `file.exportPng {path, page?, scale?}`, `file.saveAs` to odt/rtf/html/md/tex/txt. **No EPUB, PPTX, XLSX, SVG or JPEG** |
| import | `insert.picture {path\|data, width?, alt?}` (PNG, JPEG, GIF, WebP, BMP, TIFF, WMF, EMF; **no SVG**), `insert.textFromFile {path}`, `insert.chart`, `insert.table` |
| CraftCrew's transfers | new `file.new {template: "blank"}`; open `file.open`; export `file.exportPdf`, `file.exportPng {page: 1}`, `file.saveAs` (docx, odt, rtf, html, md, txt); import `insert.picture` or `insert.textFromFile` (text files); save as `file.saveAs` (`.docx`) |

### Risky actions

- **Quitting:** `app.quit {force: true}` drops every unsaved document; without `force` the method refuses while one is unsaved (`Quit::MethodIfClean`: the method only when nothing is changed, else macOS's quit, which asks for each document) (`handler.rs@v0.16.0:123-134`, `:395-403`).
- **Discarding:** `file.close {force: true}`, `file.closeDocument {force: true}`.
- **Writing over files:** no `overwrite`/`replace` flag; saves replace atomically: `file.save {path}`, `file.saveAs`, `file.saveTemplate`, `file.exportPdf`, `file.exportPng`, `file.printPdf` (checked: a second `save_document` overwrote silently) (`wordcraft/crates/engine/src/io.rs@v0.16.0:817-848`).
- **Files on disk:** `file.rename {name}` renames the document's file; `font.remove` deletes a user font.
- **Code:** no plug-ins; `tools.macros` / `tools.recordMacro` are recorded command lists. `font.add {path|data}` installs a font for good.
- **Reaching outside:** `proof.installPack` (downloads a dictionary, only when the person allowed downloads), `ui.checkForUpdates`, `ui.printSubmit`; the app checks for updates at start.
- **Settings:** `file.options`, `file.setAuthor`, `review.language`, `tools.autocorrect`, `tools.customizeKeyboard`.

### `wordcraft-cli mcp`

- `wordcraft-cli mcp [--connect HOST:PORT | --author NAME] [--automation-read-root DIR] [--automation-write-root DIR]`; headless by default (one blank document); roots or `--author` with `--connect` are errors. `--connect` wants the host (`--connect 7981` exits 1) and reads the key from `WORDCRAFT_CONTROL_KEY` or the profile's key file, so it needs the app's `WORDCRAFT_PROFILE_DIR` (`wordcraft/apps/wordcraft-cli/src/main.rs@v0.16.0:603-640`; `wordcraft/crates/mcp/src/backend.rs@v0.16.0:45-62`).
- After a transport failure the bridge sends the request once more on a new connection (`backend.rs@v0.16.0:200-260`).
- 17 tools, headless and connected: `list_commands`, `execute`, `batch`, `new_document`, `open_document`, `save_document`, `type_text`, … (checked with `tools/list`). Headless list: `wordcraft-cli commands --json` or tool `list_commands` → 656 commands.

### Releases

- `v0.16.0` (2026-11-06) has the macOS DMG and CLI zip, `SHA256SUMS.txt` (+ `.asc`), the Linux `x86_64`/`aarch64`/`riscv64` tar.gz, the Windows `x64`/`x86`/`arm64` MSI and portable zip, FreeBSD and `wordcraft-web-0.16.0.zip` (`api.github.com/repos/storytold/wordcraft/releases`, 2026-11-07).

### Notes

- The running app's `engine.commands` is the 656 headless commands plus 4 print commands; most window-only `ui.*` commands are not listed, so a comparison of versions does not see them.
- Not checked in a running app: the key flow, the quit refusal, whether the update check at start shows a window.

## PdfCraft

Repo `storytold/pdfcraft` (formerly PrintCraft, renamed 2026-10-07), release `v0.19.0` = `8c572792` (2026-11-06), read from a shallow clone at the tag and checked with `pdfcraft-cli` 0.19.0 headless (`HOME` in a scratch folder; 2026-11-07). The PDF workbench: read, organize, combine, split, secure, comment, fill and author forms, redact, sign, OCR, export (`pdfcraft/README.md@v0.19.0:18-20`). Not installed; the app was not launched.

**CraftCrew uses PdfCraft only headless** (`CraftApp::works_headless`, `docs/ARCHITECTURE.md` › Apps used only headless): on the window's channel only `ui.open {path}` takes a path, and Save As, export and combine open the system's file panel, which no request can fill (`pdfcraft/crates/ui-egui/src/editing/save.rs@v0.19.0:56-67`; `pdfcraft/crates/ui-egui/src/commands.rs@v0.19.0:189-252`). Every task's agent gets a session of `pdfcraft-cli mcp` held to the task folder; the user opens the finished PDF.

### Package (macOS)

- `PdfCraft.app` → `Contents/MacOS/PdfCraft`, bundle id `ai.storyteller.pdfcraft`; `pdfcraft-cli` is a separate zip (`pdfcraft/packaging/macos/package.sh@v0.19.0:42`, `:154`). On first launch the app moves PrintCraft's old folders (`pdfcraft/apps/pdfcraft/src/main.rs@v0.19.0:86-137`).
- No profile variable: settings, recovery and logs follow `HOME` (a `portable.txt` beside the executable gives `PdfCraftData/`).
- The CLI zip has no OCR models: `ocr_status` reports OCR unavailable unless `PDFCRAFT_MODELS` points at the app's models.

### The window's channel (not used by CraftCrew)

- `--control <file>`: the app binds a random loopback port and writes `{port, token, pid}` (0600) to the file; if it cannot, it does not start. **JSON-RPC 2.0** (`{"jsonrpc":"2.0","id","method","params"}` → `result` or `error {code, message}`), `auth {token}` first, 30 s reply deadline (`main.rs@v0.19.0:19-22`, `:495-561`; `pdfcraft/crates/ui-egui/src/app/control/transport.rs@v0.19.0:216-298`).
- Methods: `auth`, `ui.state`, `ui.inspect`, `ui.click`, `ui.focus`, `ui.resize`, `ui.quit` (asks), `ui.move`, `ui.drag`, `ui.type`, `ui.key`, `ui.command {id}` (as the menu would: dialogs and file panels), `ui.commands`, `ui.panel`, `ui.dock.reset`, `ui.set` (also persistent preferences), `ui.open {path}`, `ui.screenshot` (`pdfcraft/crates/ui-egui/src/app/control/requests.rs@v0.19.0:9-92`).
- An unknown `--option` swallows the next argument as its value (`pdfcraft/apps/pdfcraft/src/startup.rs@v0.19.0:42-45`).

### Document work (headless tools; registry ids for `command_run`)

| action | tool (registry id) |
|---|---|
| new | `doc_create {from: blank\|images\|text, …}` (`create.multiple` for several) |
| open | `doc_open {path, password?}` (`file.open`) |
| save | `doc_save {doc, path?}` (`file.save`): without a path it rewrites the source in place; **any existing file at `path` is replaced, whatever its extension** |
| combine and pages | `doc_combine {paths, out?}` (`page.combine`: PDF + PNG/JPEG/TIFF/GIF/BMP/JPEG 2000 + text), `page_insert_file {doc, path, at}` (`page.insert`), `page_delete`, `page_rotate`, `page_extract`, `doc_split` |
| export | `doc_export_images {doc, folder, format: png\|jpeg\|tiff, dpi, pages?}` (`export.image`), `doc_export_office {doc, path}` → docx, pptx (a slide per page), html, rtf, md (`export.docx`, …; **xlsx refused**), `doc_export_text`, `doc_export_all_images`, `page_render` / `render_preview` (PNG) |
| place | `page_add_image {doc, page, path, rect?}` (`edit.image`), `page_add_text` (standard fonts only, see Fonts) |
| check | `doc_inspect`, `doc_check`/`audit`, `ocr_status`, `fonts` |
| CraftCrew's transfers | none through the window: `transfer` to or from PdfCraft is refused; the agent exports a PDF from the other app into the task folder and opens it with `doc_open` (or saves with `doc_save` and opens it in the other app) |

Only 73 of the 216 registry commands have a headless tool; one without (`file.save_as`) answers `command "file.save_as" has no headless tool; see command_list` (`pdfcraft/crates/automation/src/conventions.rs@v0.19.0:11-24`).

### Risky actions

- **Writing over files** (no `overwrite` flag; atomic temp file and rename over the target, `pdfcraft/crates/automation/src/paths.rs@v0.19.0:151-185`): `doc_save {path}` (`file.save`), every `doc_export_*` (`export.*`), `doc_combine {out}` (`page.combine`), `measure_export` (`measure.export`), `doc_print {path}`, `sign_document {out}`, `doc_reduce`, `doc_optimize`, `doc_split`, `page_extract`. `doc_batch` and `doc_create_multiple {mode: "separate"}` refuse existing files.
- **Content removed for good once saved:** `redact_apply` (`redact.apply`), `doc_remove_hidden` (`protect.remove_hidden`, `redact.sanitize`), `doc_flatten`, `doc_unprotect` (`protect.remove`), deleting pages, fields, comments, links, bookmarks, attachments.
- **Discarding:** `doc_close {discard_changes: true}` (`file.close`); without it an unsaved document is refused.
- **Deleting files:** none; sources are never deleted (`pdfcraft/docs/cli-batch.md@v0.19.0:45-47`).
- **Code:** `js_run` (`tools.js_console`, sandboxed Acrobat JavaScript), `js_set_document_script` (`tools.document_js`: runs when the PDF opens), `form_set_script`, `form_set_actions`, `action_run` (Action Wizard sequences); no plug-ins.
- **Reaching outside:** `doc_print {printer}` and `print.dialog`; `sign_document` / `sign_keychain_ids` with the system keychain (`sign.digital`); `sign_trust` changes the trusted certificates; `help.check_updates`; the window checks for updates at start.
- **Passwords:** `doc_protect` (`protect.password`), `doc_open {password}`.

### `pdfcraft-cli mcp`

- `pdfcraft-cli mcp [--root DIR] [--compact] [--automation-read-root DIR] [--automation-write-root DIR]`: JSON lines on stdio, opens no port, **headless only** — no `--connect`, `--bridge` or `--attach` (`pdfcraft/docs/mcp.md@v0.19.0:3-9`). A path outside a root is refused (`automation path rejected: outside the write root …`).
- 195 tools (190 task tools + `command_list`, `command_run`, `command_batch`, `doc_inspect`, `render_preview`); unknown argument keys are `-32602`; in `command_run` unknown param keys are dropped with a warning (checked with `tools/list`).
- Headless list: tool `command_list` → `{"commands": [{id, label, menu (a string or null), shortcut, enabled, tool, params}]}`, 216 commands (`pdfcraft/crates/automation/src/pages.rs@v0.19.0:290-320`).

### Releases

- `v0.19.0` (2026-11-06) has the macOS DMG and CLI zip, `SHA256SUMS.txt` (+ `.asc`), the Linux `x86_64`/`aarch64`/`riscv64` tar.gz (and a separate `pdfcraft-cli` tar.gz), the Windows MSI and portable zips, FreeBSD (`api.github.com/repos/storytold/pdfcraft/releases`, 2026-11-07).

### Notes

- `docs/architecture.md@v0.19.0:89-91` still says 184 commands / 141 tools.
- Not checked in a running app: the window's channel, macOS's quit with unsaved edits.

## CADCraft

Repo `storytold/cadcraft`, release `v0.18.0` = `32238e83` (2026-11-06), read from a shallow clone at the tag and checked with `cadcraft-cli` 0.18.0 headless (`HOME` and `CADCRAFT_CONFIG_DIR` in a scratch folder; 2026-11-07). 2D CAD and drafting with AutoCAD-style commands, aliases and a command line; reads and writes DXF and DWG; runs AutoLISP and `.scr` scripts. Not installed; the app was not launched.

### Package (macOS)

- `CADCraft.app` (“CAD” in capitals) → `Contents/MacOS/CADCraft`, bundle id `ai.storyteller.cadcraft`; `cadcraft-cli` is a separate zip (`cadcraft/packaging/macos/Info.plist.in@v0.18.0:13-16`; `cadcraft/packaging/macos/package.sh@v0.18.0:173-180`).
- `CADCRAFT_CONFIG_DIR` is the settings folder (workspace, logs, autosave, plotters, LISP `support/`); empty means none, which also turns off autosave and the update check. The window state and Options are kept under the app id and follow only `HOME` (`cadcraft/apps/cadcraft/src/env.rs@v0.18.0:11-30`, `:69-73`; `cadcraft/apps/cadcraft/src/main.rs@v0.18.0:132-136`, `:376-387`).

### Control channel

- `--control PORT` / `CADCRAFT_CONTROL_PORT`; an unknown or repeated option or a bad port exits with 2 (`cadcraft/apps/cadcraft/src/launch_args.rs@v0.18.0:1-103`). CraftCrew uses **7983** (the documentation's 7979 is VectorCraft's).
- **The token:** on every start the app makes a 256-bit token and writes it (0600) to `cadcraft-control-<port>.token` in `$XDG_RUNTIME_DIR`, else `~/.cache`; no variable sets it. Every request carries it as a top-level `token`; a missing or wrong one gets `unauthorized: missing or invalid control token` **with the request's `id`** and `state: not-run`, and the connection closes. CraftCrew reads the file for its port (`TokenStyle::AppFile`) and treats that refusal as "not sent" (`cadcraft/crates/mcp/src/control_token.rs@v0.18.0:14-36`, `:61-66`; `cadcraft/apps/cadcraft/src/control_server.rs@v0.18.0:62-75`, `:295-306`).
- Methods (`cadcraft/crates/ui-egui/src/control.rs@v0.18.0:196-530`): `cmdline.input`, `cmdline.script`, `cmdline.key`, `cmdline.state`, `engine.execute` (= `command`; never a dialog), `engine.commands` (+ 59 UI commands), `drawing.inspect` (= `document.inspect`), `ui.inspect` (`session.documents[{…, dirty}]`, `closePrompt`), `ui.elements`, `ui.menu.list`/`invoke`, `ui.pointer`, `ui.click`/`move`/`drag`, `ui.key`/`text`, `ui.set`, `ui.resize`, `ui.focus`, `ui.screenshot {path?}` (no `focus`), `ui.render {path?, width?, height?, background?, plot_style?}`, `app.open`, `app.save`, `app.quit`, `control.methods`, `ping`.
- Unknown keys in a command's `params` are ignored (checked: `circle {…, "bogus": 1}` ran).

### Document commands (through `engine.execute`)

| action | ID and main parameters |
|---|---|
| new | `new {metric?, template?}` (alias `qnew`) — **imperial unless `metric: true`**; a new tab |
| open | `open {path}` or `{data, name}`: DXF, DWG, SVG/SVGZ (a new tab) |
| save | `qsave {path?}` (a path the first time), `saveas {path, version?, binary?}` — `.dxf` (R2018 ASCII by default), `.dwg`, `.dwt` |
| export | `export {path?, format?: dxf\|dwg\|svg\|png\|pdf}` (PNG is model space at 2400 × 1600), `exportpdf {path?, layout?, paper?, landscape?, fit?, scale?, …}`, `plot {device: "CADCraft PDF"\|"CADCraft PNG"\|"CADCraft SVG"}` (no physical printer), `publish`, `pdfbook`; sized PNG: `ui.render {width, height, background: "white"}`. **No JPEG** |
| import | `import {path}` (DXF/DWG objects merged), `insert {name, file, at}` (a block), `xattach` (a live xref), `imageattach {path}` (a linked PNG/JPEG/BMP/TIFF) |
| CraftCrew's transfers | new `new {metric: true}`; open `open`; export `exportpdf {paper: "A4", fit: true}` or `export {format}` (svg, png, dxf, dwg); import `import` (DXF, DWG) or `imageattach` (images); save as `saveas` (`.dxf`) |

### Risky actions

- **Quitting:** the method `app.quit` drops unsaved drawings; `engine.execute {"command": "ui.quit"}` and macOS's quit ask (`Quit::Command("ui.quit")`).
- **Discarding:** `close` and `closeall` from a request do not ask (checked: `closeall` dropped a changed drawing); `bclose {save: false}`, `refclose {option: "discard"}`; `laydel` deletes layers and their objects.
- **Writing over files** (no `overwrite` flag, silent): `qsave`, `saveas` (keeps `<file>.bak`), `export`, `exportpdf`, `plot`, `publish`, `pdfbook`, `wblock`, `layout.saveas`, `tableexport`, `dataextraction`, `ui.render`/`ui.screenshot {path}` (`cadcraft/crates/engine/src/cmd/file.rs@v0.18.0:620-642`).
- **Deleting files:** `drawingrecovery {action: "discard"}` (an autosave file); `plottermanager`/`stylesmanager {action: "delete"}` (settings files; not checked).
- **Code:** `lisp {code}`, `appload`, `script`, `cmdline.script`, `reinit` — AutoLISP's `open`/`write-line` read and write any file, and `acad.lsp`/`acaddoc.lsp` in `<config>/support` run at start (`cadcraft/docs/autolisp.md@v0.18.0:8-42`, `:73-74`). No native plug-ins.
- **Reaching outside:** `ui.updates.check` (and the update check at start when there is a settings folder); `xattach`/`imageattach` keep links to outside files.
- **Settings:** `options`, `setvar`, `ui.set`, `ui.theme`, `ui.language`, `ui.saveformat`, `ui.saveversion`, `plottermanager`, `stylesmanager`, `aliasedit`.
- **No automation roots** anywhere: CraftCrew's policy is what checks the paths (`docs/APPS.md` › How the permission policy looks at parameters).

### `cadcraft-cli mcp`

- `cadcraft-cli mcp [--connect HOST:PORT] [--lazy] [--launch]` (+ `--config-dir`, `--fontalt`, `--fontfallback`); an unknown argument exits 2; headless by default (one untitled imperial drawing); a bare port after `--connect` is a usage error; an unreachable `--connect` fails at start (`cadcraft/docs/mcp.md@v0.18.0:16-27`).
- 12 tools headless — `command_line`, `script`, `execute`, `list_commands`, `inspect_drawing`, `query_entities`, `render`, `find_text`, `new_drawing`, `open`, `save`, `cancel` — and with `--connect` also `screenshot`, `ui_inspect`, `ui_click` (`cadcraft/crates/mcp/src/tools.rs@v0.18.0:11-44`, `:137-141`).
- Headless list: tool `list_commands` = `cadcraft-cli commands` (a JSON array, no `--json`): 457 commands.

### Releases

- `v0.18.0` (2026-11-06) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux tar.gz, the Windows MSI and portable zip (`api.github.com/repos/storytold/cadcraft/releases`, 2026-11-07).

### Notes

- `docs/control-protocol.md@v0.18.0:5` says a bare `--control` keeps the variable's port; the parser makes it a usage error (`launch_args.rs@v0.18.0:98`).
- Not checked in a running app: the 59 UI commands, the close prompt, what `plottermanager`/`stylesmanager` `delete` removes.

## SolidCraft

**A community app**: published by Tangency Labs at `github.com/tangency-labs/solidcraft` (not storytold; `storytold/solidcraft` is 404, the old `bherbruck/solidcraft` redirects), listed in ArtCraft Launcher's suite as a community app (`storytold/craft-launcher` `crates/core/src/catalog.rs`). Release `v0.30.1` (2026-11-02), read from a shallow clone at the tag and checked with the installed `/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli` 0.30.1 headless (`HOME` and the profile folders in a scratch folder; the app was not launched; 2026-11-07). Parametric 3D CAD: constrained sketches, a feature timeline (extrude, revolve, sweep, loft, fillet, shell, holes, threads, patterns), parameters, assemblies with joints and motion studies, sheet metal, STEP/IGES/mesh I/O and a product render workspace; "early but usable for simple parts" (`solidcraft/docs/capabilities.md@v0.30.1:5-73`).

### Package (macOS)

- `SolidCraft.app` → `Contents/MacOS/SolidCraft`, bundle id **`io.tangencylabs.solidcraft`** (earlier `ai.storyteller.solidcraft`, before 0.8 `ai.storyteller.solvecraft`; CraftCrew accepts those as the same app, `catalog::former_bundle_ids`). Signed by its own developer (Developer ID `G5QA5U5X2S`), not ArtCraft's team.
- **The CLI is in the bundle** (`Contents/MacOS/solidcraft-cli`, the app's version) and also in `solidcraft-cli-<v>-macos-universal.zip` (with a `solvecraft-cli` alias); CraftCrew uses the bundled one first (`CatalogEntry::cli_in_bundle`) (`solidcraft/packaging/macos/package.sh@v0.30.1:159-174`).
- `SOLIDCRAFT_SETTINGS_DIR` (absolute, else the app refuses to start), `SOLIDCRAFT_RECOVERY_DIR`, `SOLIDCRAFT_CONTROL_DIR`, `SOLIDCRAFT_CRASH_DIR`; `SOLIDCRAFT_UPDATE_CHECK=0` and `SOLIDCRAFT_MANAGED_BY=CraftCrew` are set when CraftCrew starts it (`launch_env`). The data folder (`plugins/`, agent chat, `ai-apps-connected.json`) follows `HOME` (`solidcraft/apps/solidcraft/src/startup.rs@v0.30.1:18-42`).
- **Side effects:** even with `--control`, the macOS app symlinks `solidcraft-cli` into `/opt/homebrew/bin` or `/usr/local/bin` when that folder is writable; without `--control` it also adds itself to the user's AI client configs and starts its agent chat — CraftCrew always starts it with `--control` (`solidcraft/apps/solidcraft/src/main.rs@v0.30.1:198-213`; `solidcraft/crates/ui-egui/src/cli_link.rs@v0.30.1:1-46`).

### Control channel

- `--control PORT` / `SOLIDCRAFT_CONTROL_PORT` (falls back to `SOLVECRAFT_CONTROL_PORT`); without either it listens anyway on 27878–27893 when the preference `agent_control` is on. **Any unknown argument is opened as a file** (`--control=PORT` too). CraftCrew uses **7989** (the documentation's 7878 is PhotoCraft's) (`main.rs@v0.30.1:904-941`; `solidcraft/crates/engine/src/control_auth.rs@v0.30.1:18-41`).
- **Token, always:** `SOLIDCRAFT_CONTROL_TOKEN` (≥ 32 characters) or a random one per launch, written to `<control dir>/<port>.token`; the first request of each connection carries a top-level `token` (CraftCrew sends it in every request: `TokenStyle::EveryRequest`); a bad one gets `unauthorized: …` without `id` and the connection closes; 5 s to send it (`control_auth.rs@v0.30.1:12`, `:121-138`; `solidcraft/apps/solidcraft/src/control_server.rs@v0.30.1:25-28`, `:603-617`).
- Methods: `control.pending`, `control.running`, `control.capabilities`, `control.subscribe`; `engine.execute {command, params, param_check?, allow_paths?}` (= `command`; never a dialog), `engine.batch` (≤ 10000, rollback by default), `engine.commands`; `ui.inspect`, `ui.set`, `ui.view`, `ui.camera`, `ui.click`/`move`/`drag`/`scroll`, `ui.key`, `ui.text`, `ui.menu`, `ui.screenshot {path?}` (no `focus`; never raises the window), `ui.render`, `ui.documents`, `ui.window`, `app.quit {force?}` (`solidcraft/crates/ui-egui/src/control.rs@v0.30.1:601-1331`).
- A request with `allow_paths: [dirs]` may touch only those folders; without it the channel is unrestricted (`solidcraft/docs/control-protocol.md@v0.30.1:169-178`).

### Document commands (through `engine.execute`)

| action | ID and main parameters |
|---|---|
| new | `file.new {name?}` — **replaces the active design** (no prompt) |
| open | `doc.open {path, up?, names?, read_only?}`: `.sc`; DXF/SVG → a new design with a sketch; STEP, IGES, FCStd, 3DM, 3MF, STL, OBJ, glTF → a new design with the file as a component |
| save | `file.save {path?, overwrite?}` (`.sc`; a `.step`/`.stl` name is refused: export it), `file.save_as {path}` (**replaces silently, keeping `<file>.bak`**) |
| export | `file.export {path, format?: stl\|stla\|obj\|step\|3mf\|3mf-tagged\|urdf\|json, bodies?, quality?}` (+ `file.export_step`/`_stl`/`_3mf`/`_obj`); 2D: `sketch.export_dxf`, `file.export_view_dxf`, `sheet.export_dxf`; pictures: `render.start` → `render.status` → `render.export {path, overwrite?}`, MCP `screenshot`, `ui.render`; animation: `motion.export_animation` (GIF). **No PDF or SVG** |
| insert | `file.insert_step {path}` (STEP, IGES, FCStd, 3DM), `file.insert_mesh {path}` (3MF, STL, OBJ, PLY, glTF), `sketch.insert_svg {path, at?, scale?}`, `sketch.insert_dxf` |
| CraftCrew's transfers | new `file.new {name}`; open `doc.open`; export `file.export {format}` (stl, step, 3mf, obj); import `file.insert_step` / `file.insert_mesh` / `sketch.insert_svg` by extension; save as `file.save_as` (`.sc`) |

### Risky actions

- **Quitting:** `app.quit {force: true}`; without `force` it asks (`Quit::Method`).
- **Discarding:** `ui.documents {action: "close", force: true}`, `ui.documents {answer: "dont_save"}` (keeps no recovery copy), `file.new` (replaces the active design), `doc.recover {discard: true}`, `edit.restore_checkpoint`.
- **Writing over files:** `file.save_as` (keeps `.bak`), `file.save {path}` / `{overwrite: true}`, every `file.export*`, `file.save_mesh`, `sketch.export_dxf`, `file.export_view_dxf`, `sheet.export_dxf`, `parameters.export`, `motion.export_animation`; `render.export` and `library.export` refuse an existing file unless `overwrite`.
- **Deleting files:** `doc.recovery_discard`, `diagnostics.crash_reports.clear`.
- **Reaching outside:** `file.open_in_easyprint {consent: true}` **uploads the model to Printables**; `file.send_to_slicer` and `file.save_mesh {slicer}` **open another program**; `ui.agent_chat` starts AI agents (`claude`, `codex`) or calls an AI service — always an approval, never something an agent does on its own.
- **Code:** no plug-in runs in 0.30.1 (Preferences › Plugins only lists them); `engine.script` runs command lists.
- **Settings:** `ui.prefs` (incl. `agent_control`, `connect_ai_apps`, `check_updates`), `ui.shortcut`, `settings.profile.save`/`apply`/`import`/`rename`, `settings.profile.delete`.

### `solidcraft-cli mcp`

- `solidcraft-cli mcp [--headless] [--in FILE] [--connect 127.0.0.1:PORT [--token T]] [--allow-path DIR]… [--allow-any-path] [--param-check off|warn|strict]`. **Without `--headless` it bridges to the app named in `control/current.port`**, so CraftCrew's headless sessions pass `--headless --allow-path <task folder>`; `--connect` wants `HOST:PORT` (`solidcraft/apps/solidcraft-cli/src/main.rs@v0.30.1:703-770`).
- Headless file scope: design folders under home, the recovery folder, a private scratch folder and the `--allow-path` folders; anything else is refused (`outside the folders this agent may use …`, checked).
- 21 tools, the same headless and bridged: `list_commands`, `describe_command`, `execute`, `batch`, `inspect_design`, `measure`, `body_topology`, `set_parameter`, `check_parameters`, `screenshot`, `compare_picture`, `export`, `crash_reports`, `running`, `pending`, `undo`, `redo`, `new_design`, `open`, `save`, `skill_reference` (checked with `tools/list`). Its instructions tell agents to read `skill_reference {"skill": "solidcraft-modeling"}` first and to check every stage with `measure`.
- Headless list: tool `list_commands` → 570 commands.

### Releases

- `api.github.com/repos/tangency-labs/solidcraft/releases/latest` gives `v0.30.1` (the `v0.40.0-rc.*` releases are prereleases and skipped). Stable release names are `v<v>` without the app's name. v0.30.1 has 49 assets: `SHA256SUMS.txt` (no `.asc`), the macOS DMG (also unversioned) and CLI zip, Linux `x86_64`/`aarch64` tar.gz (no riscv64), Windows `x64`/`x86`/`arm64` MSI and portable zip (not signed on Windows) (checked 2026-11-07).

### Notes

- CraftCrew reads its releases from `{owner}` = `tangency-labs` (`CatalogEntry::owner`, `docs/APPS.md` › How CraftCrew checks official releases).
- Not checked in a running app: the quit prompt, `file.new` replacing the active tab, the 5 s token window.

## TextureCraft

Repo `storytold/texturecraft`, release `v0.4.0` = `16e9d215` (2026-11-06), read from a shallow clone at the tag and checked with `texturecraft-cli` 0.4.0 headless (`HOME` in a scratch folder; 2026-11-07). Installed here: `/Applications/TextureCraft.app` 0.4.0 (the same commit; read with `plutil`, not launched). 3D texture painting, Substance-Painter-style: paint every PBR channel on a mesh, layers with masks, filters, generators and smart materials, bake mesh maps, a path-traced Rendering mode, export texture sets with engine presets and the mesh as OBJ/GLB/USD (`texturecraft/docs/features.md@v0.4.0:5-115`).

### Package (macOS)

- `TextureCraft.app` → `Contents/MacOS/TextureCraft`, bundle id `ai.storyteller.texturecraft`; `texturecraft-cli` is a separate zip.
- No profile variable: `TEXTURECRAFT_NO_PREFS` keeps the UI settings out, but the data folder (autosaves, libraries, presets, templates) is `~/Documents/TextureCraft`; only another `HOME` isolates it.

### Control channel

- **Only the flag** `--control <port>`: there is no environment variable, so the app cannot get a channel when it is opened from the Dock (`CatalogEntry::port_env: None`, `craftcrew apps always-on` refuses). An unknown option exits with 2. CraftCrew uses **7987** (the documentation's 7878 is PhotoCraft's).
- **Token:** `auth {token}` is the first request of every connection, within 10 s and one try; the token comes from `TEXTURECRAFT_CONTROL_TOKEN`, else the app writes a fresh one to `$TMPDIR/texturecraft-control-<port>.token`. CraftCrew gives its own in the environment (`TokenStyle::AuthFirstEnv`).
- **The `command.run` dialect** (`Dialect::CommandRun`, `docs/APPS.md` › Common protocol): `command.run {id, params}` and `command.list {filter?}` instead of `engine.*`; the other methods are `auth`, `ping`, `session.inspect` (`modified`, mesh, texture sets, layers, …), `ui.inspect`, `ui.menu.list`, `ui.menu.invoke {id}` (a click: may open a file dialog or the unsaved prompt), `ui.set`, `viewport.screenshot {view?}`, `ui.screenshot` (no params; `{width, height, png}`), `ui.resize`, `debug.*`. No `app.quit`/`open`/`save`/`export` (`texturecraft/docs/control-protocol.md@v0.4.0:67-106`; `texturecraft/crates/ui-egui/src/control.rs@v0.4.0:75-157`).
- Unknown keys in a command's `params` are ignored (checked: `layer.add.fill {"color": "#336699", "bogus": 1}`).
- Idle connections are closed after 10 minutes; a bake over the channel runs synchronously with a 120 s deadline (CraftCrew waits 125 s).

### Document commands (through `command.run`)

| action | ID and main parameters |
|---|---|
| new | `project.new {mesh?: material_ball\|sphere\|cube\|…, resolution?, name?, template?}`; from a mesh file `file.new {mesh: <path>, resolution?}` — both replace the session |
| open | `file.open {path}` (`.tcraft` or a mesh: glb, gltf, fbx, dae, usd, abc, obj, ply, stl) — replaces the session **without asking** |
| save | `file.save {path?}`, `file.saveAs {path}`, `file.saveCopy {path}` (`.tcraft`, one file with mesh, layers, maps and images) |
| export | `file.exportTextures {dir, preset?, format?: png\|jpg\|tga\|tif\|bmp\|webp\|exr\|hdr, bitDepth?, size?, normalFormat?, materialX?}` (a folder of maps), `file.exportMesh {path, format?: obj\|glb\|usda\|usdc\|usdz}` (textured); no image command: pictures come from `viewport.screenshot` or headless `viewport_render` |
| import | `resource.import {path}` (png, jpg, tga, tif, bmp, webp, exr, hdr) then `layer.add.image` / `layer.add.decal` / `tool.stencil`; `material.load {path}` (`.tcmat`, `.mcmat`, `.mcraft`) |
| CraftCrew's transfers | new `project.new`; open `file.open`; export `file.exportMesh {format}` (glb, usdz, obj, usda, usdc) or `file.exportTextures {dir, format}` (png, tga, exr); import `resource.import`; save as `file.saveAs` (`.tcraft`) |

Through `texturecraft-cli mcp`'s `command_run`, every `file.*` command with a path is refused (`… with host paths is disabled for automation`): headless, the workspace tools (`project_open`, `project_save`, `mesh_import`, `textures_export`, `mesh_export`) take paths **relative to the roots, with forward slashes**; absolute paths are refused (`texturecraft/crates/automation/src/workspace.rs@v0.4.0:129-149`).

### Risky actions

- **Quitting:** no method; the menu item `ui.quit` (`ui.menu.invoke {"id": "ui.quit"}`) asks when the project changed (`Quit::Menu("ui.quit")`).
- **Discarding without a question** (`command.run` skips the window's `ask_to_save`, `texturecraft/crates/ui-egui/src/menus.rs@v0.4.0:136-141`): `file.close`, `file.open`, `file.new`, `project.new`, `project.sample`; `session.inspect` → `modified` says whether there is unsaved work.
- **Writing over files** (no `overwrite` flag, atomic replace): `file.save`, `file.saveAs`, `file.saveCopy`, `file.exportTextures`, `file.exportMesh` (with its `.mtl` and maps), `material.save`, `material.link.saveSource`, `brush.preset.save`; in the data folder `project.template.save`, `export.preset.save`.
- **Deleting files:** `export.preset.remove` (the user preset's JSON).
- **Another program:** `material.link.set`, `material.link.preset`, `material.link.cook` and `material.load` of a `.mcraft` run `materialcraft-cli run …` (`$MATERIALCRAFT_CLI`, beside the executable or on `PATH`) (`texturecraft/crates/engine/src/link_cmds.rs@v0.4.0:207-262`).
- **Reaching outside:** the help menu items open the browser.
- **Dialogs:** file dialogs through `ui.menu.invoke` stall the channel until a person closes them; only commands with paths are used.

### `texturecraft-cli mcp`

- `mcp [--bridge <port>] [--token <token>] [--read-root <dir>] [--write-root <dir>]` (`--automation-*` aliases; one value each). Headless by default (the material ball at 1024); without roots no file access. `--bridge <port>` forwards to the app (path tools refused there); a dropped connection is retried once, so a command may be sent twice (`texturecraft/apps/texturecraft-cli/src/main.rs@v0.4.0:41-99`; `texturecraft/crates/automation/src/bridge.rs@v0.4.0:54-77`).
- 22 tools: `bake`, `bake_mesh_add`, `command_batch`, `command_list`, `command_run`, `material_load`, `material_save`, `mesh_export`, `mesh_import`, `mesh_reimport`, `paint_stroke`, `project_new`, `project_open`, `project_save`, `resource_import`, `session_inspect`, `textures_export`, `ui_inspect`, `ui_menu_invoke`, `ui_screenshot`, `viewport_render`, `viewport_screenshot` (checked with `tools/list`).
- Headless list: tool `command_list` → 172 commands (`texturecraft-cli commands` prints only a table).

### Releases

- `v0.4.0` (2026-11-06) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux tar.gz and the Windows MSI and portable zip (`api.github.com/repos/storytold/texturecraft/releases`, 2026-11-07).

### Notes

- Not checked in a running app: the channel itself and screenshots of a minimized window.

## MaterialCraft

Repo `storytold/materialcraft`, release `v0.2.0` = `a1bbd4a8` (2026-11-06), read from a shallow clone at the tag and checked with `materialcraft-cli` 0.2.0 headless (`HOME` in a scratch folder; 2026-11-07). A node-based procedural material designer (Substance-Designer-style): packages of graphs whose output nodes carry a usage (base color, normal, roughness, metallic, height, AO), cooked into PBR maps. Not installed; the app was not launched.

### Package (macOS)

- `MaterialCraft.app` → `Contents/MacOS/MaterialCraft`, bundle id `ai.storyteller.materialcraft`; `materialcraft-cli` is a separate zip.
- No profile variable: `MATERIALCRAFT_NO_PREFS=1` keeps the preferences out; autosave goes to `~/Documents/MaterialCraft/autosave` and "Send to TextureCraft" writes to `~/Documents/TextureCraft/library`; only another `HOME` isolates them.

### Control channel

- **Only the flag** `--control <port>`, as two arguments (`--control=PORT` is refused); no environment variable, so no channel from the Dock. An unknown option exits with 2. CraftCrew uses **7988** (the README's 7878 is PhotoCraft's).
- **Token:** `auth {token}` first on every connection; the token from `MATERIALCRAFT_CONTROL_TOKEN`, else the app writes `$TMPDIR/materialcraft-control-<port>.token` (owner-only). CraftCrew gives its own to the app and to `materialcraft-cli` (`TokenStyle::AuthFirstEnv`).
- **The `command.run` dialect** (`Dialect::CommandRun`): `command.run {id, params}`, `command.list {filter?}`, `ping`, `session.inspect`, `ui.inspect`, `ui.menu.list`, `ui.menu.invoke`, `ui.set`, `ui.input`, `view.screenshot {view: "3d"|"2d"}`, `ui.screenshot` (no params, base64), `ui.resize`. No `engine.*`, no `app.*` methods (`materialcraft/docs/control-protocol.md@v0.2.0`).
- Unknown keys in a command's `params` are ignored. Idle connections are closed after 600 s (10 s before `auth`); the reply deadline is 120 s.

### Document commands (through `command.run`)

| action | ID and main parameters |
|---|---|
| new | `file.newPackage {name?}` (replaces the session, **no prompt**), then `file.new {name?, kind?: material\|function, template?: empty\|pbr\|atomics, size?}` (adds a graph) |
| open | `file.open {path}` (`.sbs`, or a `.mcmat`'s source) — replaces the session **without asking**; `path` comes back null when the content needs Save As |
| save | `file.save {path?}`, `file.saveAs {path}` (`.sbs`; atomic; **overwrites silently**) |
| export | `file.export {dir, format?: png\|jpg\|tga\|tif\|bmp\|webp\|exr\|hdr, pattern?, depth?, size?, graph?}` → one file per connected output (`$(graph)_$(identifier)`); `file.exportMaterial {path, graph?, size?}` → a portable `.mcmat` (maps + `material.json` + source); no render to a file on the channel (headless `view_render`, or `materialcraft-cli render`) |
| import | `file.importBitmap {path, name?}` (PNG, JPEG, TGA, TIFF, BMP, WEBP, EXR, HDR and **SVG**, ≤ 8192 px) then `graph.node.add {def: "bitmap", params: {resource}}` |
| CraftCrew's transfers | new `file.newPackage` + `file.new {template: "pbr"}`; open `file.open`; export `file.export {dir, format}` (png, jpg, tga, exr) or `file.exportMaterial` (`.mcmat`, which TextureCraft's `material.load` takes); import `file.importBitmap`; save as `file.saveAs` (`.sbs`) |

Headless, through `materialcraft-cli mcp`, every `file.*` command with a path is refused by `command_run`; the workspace tools `graph_new`, `package_open`, `package_save`, `outputs_export`, `material_export`, `bitmap_import`, `view_render` take **paths relative to the roots** (absolute, `..` and backslashes refused) (`materialcraft/crates/automation/src/workspace.rs@v0.2.0:92-144`; checked end to end: `graph_new pbr` → `package_save` → `outputs_export` (6 PNGs) → `material_export` → `view_render`).

### Risky actions

- **Quitting:** no method; the menu item `ui.quit` (`ui.menu.invoke {"id": "ui.quit"}`) asks when modified (`Quit::Menu("ui.quit")`).
- **Discarding without a question** (engine commands never ask): `file.newPackage`, `file.open`; `graph.delete` removes a graph (undoable).
- **Writing over files** (no `overwrite` flag): `file.save`/`file.saveAs`, `file.export` (every output), `file.exportMaterial`; `file.sendToTextureCraft` writes `~/Documents/TextureCraft/library/<graph>.mcmat`, outside any chosen folder.
- **Reading files:** `file.open`, `file.importBitmap`, `graph.input.bind {path}`, `view.3d.loadMesh {path}`.
- **Settings:** `ui.set {prefs}`, `graph.preset.save`, `graph.preset.delete`.
- **Reaching outside:** the help menu opens the browser; `file.sendToTextureCraft` hands a file to another app.
- **Dialogs:** `ui.menu.invoke` of `file.open`, `file.save`, `file.saveAs`, `file.exportMaterial`, `file.importBitmap` opens a native dialog that blocks the channel (`materialcraft/crates/ui-egui/src/windows.rs@v0.2.0:520-560`).

### `materialcraft-cli mcp`

- `mcp [--bridge <port>] [--token <t>] [--read-root <dir>] [--write-root <dir>]`; headless without roots means **no file access**. `--bridge` takes **a bare port** (`--bridge 127.0.0.1:<port>` fails); bridged, every file tool answers "works in headless mode only", so CraftCrew's own transfers use the raw channel. The bridge retries once after a transport failure (`materialcraft/crates/automation/src/bridge.rs@v0.2.0:35-75`).
- 20 tools: `session_inspect`, `command_list`, `command_run`, `command_batch`, `library_list`, `graph_new`, `node_add`, `node_connect`, `node_param`; headless only `package_open`, `package_save`, `bitmap_import`, `outputs_export`, `material_export`, `view_render`; bridged only `view_screenshot`, `ui_screenshot`, `ui_inspect`, `ui_menu_invoke`, `ui_input` (checked with `tools/list`).
- Headless list: tool `command_list` → 86 commands (`materialcraft-cli commands` prints the same JSON; `--json` is an error).

### Releases

- `v0.2.0` (2026-11-06) has the macOS DMG and CLI zip, `SHA256SUMS.txt`, the Linux tar.gz and the Windows MSI and portable zip (`api.github.com/repos/storytold/materialcraft/releases`, 2026-11-07).

### Notes

- With TextureCraft: export a `.mcmat` (`file.exportMaterial`) and load it there with `material.load`, or the maps folder for any other renderer.
- Not checked in a running app: the channel, the in-window quit dialog, `osascript quit`.

## AniCraft

Repo `storytold/anicraft`. Installed here: **0.2.1** (`/Applications/AniCraft.app`, with `anicraft-cli` in the bundle); the latest release is `v0.3.0` (2026-11-28). Read on GitHub at the tags `v0.2.1` and `v0.3.0` on 2026-12-08 (`docs/mcp.md`, `crates/cli/src/{lib,mcp}.rs`, `crates/engine/src/{lib,confirm,cmds_file,cmds_plugin,cmds_recovery,cmds_recent,publish}.rs`), and `anicraft-cli --help` of the installed 0.2.1. A 2D animation studio in the manner of Flash: a timeline with layers, keyframes and tweens, symbols, sounds; exports GIF, video, PNG frames, sprite sheets, SVG, Lottie and an HTML canvas page. **The app was not launched, and no command of the real CLI was run** (only `--help`).

**CraftCrew uses AniCraft only headless** (`CraftApp::works_headless`, `docs/ARCHITECTURE.md` › Apps used only headless): 0.2 has no control channel at all, and `anicraft-cli mcp` is the app's whole engine. Every task's agent gets a session of `anicraft-cli mcp`; the window is never started, restarted or asked for anything. 0.3 adds a channel (`anicraft --control <port>`, `anicraft-cli mcp --bridge <port>`: the same five tools on the open window); CraftCrew does not use it yet.

### Package (macOS)

- `AniCraft.app` → `Contents/MacOS/AniCraft`, bundle id `ai.storyteller.anicraft`. `Contents/MacOS/anicraft-cli` is in the bundle (`cli_in_bundle` in the catalog), so the CLI is always the app's version and there is nothing to install beside it; the release also has `anicraft-cli-<v>-macos-universal.zip`.
- No profile variable: preferences, plug-ins and recovery follow `HOME`.

### `anicraft-cli mcp`

- `anicraft-cli mcp [file|--sample]`: JSON lines on stdio, opens no port. Without a file it starts with a new, empty document: that is how CraftCrew starts it (the agent opens a file with `file.open`).
- **Arguments by version** (`crates/daemon/src/official.rs` › `headless_args_at`):
  - 0.2: `mcp`. It has no roots: "Commands read and write files with your permissions, at the paths the assistant gives" (`anicraft/docs/mcp.md@v0.2.1`). An unknown `--key value` is taken and ignored (`anicraft/crates/cli/src/lib.rs@v0.2.1:46-61`). What keeps a 0.2 session in place is CraftCrew's policy on paths (§ How the permission policy looks at parameters): reading is not fenced.
  - from 0.3: `mcp --automation-read-root <workspace> --automation-write-root <task folder>`. `mcp` "does not start without both of these (it prints why and exits with code 2)"; reads only inside the read root, writes only inside the write root (`anicraft/docs/mcp.md@v0.3.0`).
- `--plugins <folder>` is never passed, and the session runs with an empty `ANICRAFT_PLUGINS` (an empty value is "none", `anicraft/crates/cli/src/lib.rs@v0.2.1:88`): no plug-in code runs unless a call the user approved loads one. The session's working folder is the task folder, so a relative path lands there.
- **Five tools** (`anicraft/crates/cli/src/mcp.rs@v0.2.1:31-92`), the same in 0.3:

| tool | arguments | in CraftCrew |
|---|---|---|
| `anicraft_commands` | `{filter?}` (words in the id or label) → a JSON list of `{id, label, menu, shortcut, params, mutates}` | the command list (`app_commands`, `craftcrew app anicraft commands`); read after install like every app's |
| `anicraft_run` | `{command, params?}` → `{result, revision, frame, scene}` | `app_execute`; decided as the command it runs |
| `anicraft_run_script` | `{steps: [{command, params?}]}`; stops at the first error (`{failed_step, error, done}`), the steps before it stay done | decided step by step, like a batch |
| `anicraft_document` | `{}` → stage, scenes, layers and keyframes, library, the current scene, frame, layer and selection | `app_inspect` |
| `anicraft_render` | `{frame? (0-based), scale? (default 0.5, up to 4)}` → a PNG picture and a caption | `app_screenshot` (the picture is saved into the task's `screenshots/`) |

- Frames in params are 0-based (the CLI's own `--frame` flags are 1-based). Every edit is undone with `edit.undo`.
- `macro.run {steps: [{cmd, params}]}` (0.3) runs saved commands as one undo step: its steps are decided like a batch's (`cmd` is read as the id).

### Document work (ids for `anicraft_run`)

| action | command |
|---|---|
| new | `file.new {width?, height?, fps?}`, `file.new_sample` |
| open | `file.open {path}` |
| save | `file.save {path?, confirm?}`, `file.save_as {path, confirm?}` |
| export | `file.export_png {path, frame?, scale?}`, `file.export_gif {path, from?, to?, scale?, loop?}`, `file.export_video {path (.mp4 or .webm), …}` (needs ffmpeg), `file.export_png_sequence {dir, …}`, `file.export_sprite_sheet`, `file.export_svg`, `file.export_lottie`, `file.export_html`, `file.export_audio`, `file.publish {formats?}` (the formats of the publish settings, beside the document) |
| place | `file.import {path}` (`.svg`, `.png`, `.jpg`; a `.wav`, `.ogg` or `.mp3` goes onto a new layer at the playhead) |
| draw and animate | `draw.rect`, `draw.ellipse`, `draw.star`, `draw.line`, `timeline.insert_keyframe`, `timeline.create_tween`, `timeline.create_motion_tween`, `timeline.create_shape_tween`, … (`anicraft_commands` lists them) |
| check | `doc.info`, `anicraft_document`, `anicraft_render` |
| CraftCrew's transfers | none: `transfer` to or from AniCraft is refused; the agent exports a picture from the other app into the task folder and imports it with `file.import`, or exports from AniCraft and opens the file in the other app |

### Risky actions

AniCraft asks by itself (its ADR 0004): a command that would lose work or replace a file is refused until its params carry `confirm: true`, and the server's instructions tell the assistant to ask the person first. CraftCrew makes that asking real (`crates/core/src/policy.rs`, § How the permission policy looks at parameters):

- **`confirm: true` on files, plug-ins and settings** (ids beginning `file.`, `plugin.`, `publish.`, `prefs.`, `macro.`) is risky wherever the path is: asked about in Standard, refused in Auto.
- **Writing over files:** `file.save`, `file.save_as`, every export (`file.export_*`), `file.publish`, `file.autosave {dir}`. Without `confirm` a new file in the task's folders is a change; an existing file outside the workspace is risky (the app would refuse it anyway).
- **Discarding:** `file.new`, `file.new_sample`, `file.open`, `file.open_recent`, `file.recover` are risky only with `confirm: true` (without it the app refuses to drop unsaved changes).
- **Deleting files:** `file.discard_recovery` (an autosaved document, for good), `plugin.remove` (the plug-in's file in the plug-ins folder).
- **Code:** `plugin.install` (a `.wasm` plug-in, copied into the plug-ins folder), `plugin.reload {folder?}`, `plugin.run`; in 0.2 any command with an `ffmpeg` param runs that program (0.3 refuses the param over `mcp`).
- **The user's settings:** `prefs.recent_clear`, `prefs.recent_remove`.
- **A confirmed edit of the session's own document** (`layer.delete`, `scene.delete`, `timeline.clear_keyframe`, `library.delete`, … with `confirm: true`) is a change: `edit.undo` brings it back, and nothing on disk changes until a save.

### Releases

- `v0.3.0` (2026-11-28) has the macOS DMG and the CLI zip, `SHA256SUMS.txt` (+ `.asc`), Linux `x86_64`/`aarch64`/`riscv64` (tar.gz, AppImage, deb, rpm, flatpak, pkg.tar.zst), the Windows MSI and portable zips for x64 and arm64, FreeBSD (`api.github.com/repos/storytold/anicraft/releases/latest`, 2026-12-08).

### Notes

- Not checked against the real CLI: everything above is from the sources and `--help`. `anicraft-cli` 0.3.0 was not downloaded or run; that `mcp` of 0.3 refuses to start without the roots is from its `docs/mcp.md`.
- Not used yet: the window's channel of 0.3 (`--control`, `--bridge`), `render-seq` and `gif` of the CLI itself (the commands `file.export_png_sequence` and `file.export_gif` do the same in a session).

## Verification

- The repos were only read with tools that don't change files (`cat`, `sed -n`, `grep`, `git grep`, `git log`, `git ls-files`). In no repo was `cargo` or a build run, no branches were made and no file was changed.
- The installed apps in `/Applications` were only read (`plutil -p … Info.plist`, `ls Contents/MacOS`) and were not launched.
- `git -C ~/Desktop/experiments/<app> status --porcelain` is empty for all six repos before and after writing the document (vectorcraft, photocraft, lightcraft, designcraft, effectcraft, filmcraft).
- **Refresh of 2026-10-24:** the local repos were at most read (to compare with the tags) and not changed (`git status --porcelain` still empty, HEADs as in the table at the top). The new state came from GitHub: files at the tags through `raw.githubusercontent.com` and source archives from `codeload.github.com`, release notes and asset lists through `api.github.com/repos/storytold/<app>/releases`. Only the installed `<app>-cli` ran (`--help`, `commands`, headless `mcp` `tools/list` and the command list), with `HOME` and the profile variables in a scratch folder and VectorCraft with `--headless`; no app was launched.
- **The newer apps, 2026-11-07** (DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft, MaterialCraft):
  - **Sources.** Each repo was read only from a shallow clone at its release tag (`git clone --depth 1 --branch v<version> https://github.com/<owner>/<app>`) in a scratch folder, deleted afterwards. Release notes and asset lists came from `api.github.com/repos/<owner>/<app>/releases`. No `cargo` or build ran in a clone, and nothing was pushed or branched. The local `~/Desktop/experiments/` checkouts were not used: they are no longer on this machine.
  - **CLIs.** Only the official `<app>-cli` ran, headless (`--help`, `commands`, `mcp` `tools/list` and the command-list tool), with `HOME` and the profile variables in a scratch folder. Every CLI came from its release zip, except SolidCraft's, which is in `/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli`. SolidCraft always ran with `--headless`, so it never looked for a running app.
  - **No app was launched.** Of these apps, only SolidCraft 0.30.1 and TextureCraft 0.4.0 are installed here, in `/Applications`. Both were only read (`plutil -extract CFBundleShortVersionString`, `ls Contents/MacOS`). The other six are not installed, and nothing was installed into `/Applications`.
  - **Through CraftCrew.** `craftcrew app solidcraft commands --headless` read SolidCraft's list with CraftCrew's own probe (`crates/daemon/src/probe.rs`): 570 commands and 21 official tools. For TextureCraft, `craftcrew install-cli texturecraft --yes` installed the release's CLI zip into a scratch `CRAFTCREW_HOME`, and `craftcrew app texturecraft commands --headless` read 172 commands and 22 tools. Both runs used a scratch `HOME` and are recorded in `docs/SMOKE.md` (2026-11-07). The counts match the ones above.
  - **Still to check.** The running apps (channel, token, transfers, the quit prompt) are listed as manual steps in `docs/SMOKE.md` › The newer apps (by hand, not run yet).
