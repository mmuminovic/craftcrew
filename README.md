<p align="center">
  <img src="assets/icon.png" width="160" alt="CraftCrew icon: six colored app dots around a central hub">
</p>

<h1 align="center">CraftCrew</h1>

CraftCrew is a local Rust program from which you drive the official ArtCraft apps
(VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft, FigCraft, SoundCraft, DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft, MaterialCraft, AniCraft) installed from
DMGs. You write a prompt, and Claude Code, Codex and Gemini (Google's Antigravity CLI, `agy`),
through your monthly subscription (never the API), work directly in the apps through their
control channel and MCP: they run commands,
take screenshots, transfer files from one app to another and run recipes across several
apps. The ArtCraft apps' code is never changed. The interfaces are the desktop app
`craftcrew-app`, the CLI `craftcrew` and the background process `craftcrew daemon`; the architecture and hard
rules are in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

**Narrator:** for voice-overs the agents write, CraftCrew speaks the text itself and saves a WAV
with subtitles in the task's folder — free through Microsoft Edge TTS, or with ElevenLabs voices
using your own API key, added in Settings › Narrator (or `craftcrew tts key set`) and never shown to
the agents. Pick the voice in Settings, per session in the Sessions screen, or from the CLI
(`craftcrew tts`).

## Install

### Download (Mac)

**[⬇ Download CraftCrew for Mac (.dmg)](https://github.com/mmuminovic/craftcrew/releases/latest/download/CraftCrew-macos-universal.dmg)**
— one app for Apple silicon and Intel, macOS 13 or newer.
([.zip](https://github.com/mmuminovic/craftcrew/releases/latest/download/CraftCrew-macos-universal.zip) ·
[SHA256](https://github.com/mmuminovic/craftcrew/releases/latest/download/SHA256SUMS.txt) ·
[all releases](https://github.com/mmuminovic/craftcrew/releases))

Open the `.dmg` and drag **CraftCrew** onto **Applications**.

The app is signed with an Apple Developer ID and notarized by Apple (`scripts/build-macos.sh` does
both by default), so it opens like any other app. A build made without them (`--no-sign`,
`--no-notarize`) is blocked the first time ("Apple could not verify “CraftCrew”…"). Click **Done**,
then either open **System Settings → Privacy & Security** and click **Open Anyway** next to the
CraftCrew message, or run once:

```sh
xattr -dr com.apple.quarantine /Applications/CraftCrew.app
```

(The Terminal install below is not affected.) For the `craftcrew` command in Terminal (and MCP),
link it once:

```sh
mkdir -p ~/.local/bin && ln -sf /Applications/CraftCrew.app/Contents/MacOS/craftcrew ~/.local/bin/craftcrew
```

### Or install from Terminal

```sh
curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/main/install.sh | sh
```

It builds CraftCrew from source (installing Rust with rustup first if needed, after asking), puts
**CraftCrew.app** in `/Applications` (or `~/Applications`) and the `craftcrew` command in
`~/.local/bin`. Run it again to update. Options go after `sh -s --`:

```sh
curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/main/install.sh | sh -s -- --mcp      # also add it to Claude Code
curl -fsSL https://raw.githubusercontent.com/mmuminovic/craftcrew/main/install.sh | sh -s -- --uninstall
```

(`--ref <branch|tag>`, `--app-dir`, `--bin-dir`, `--yes`; see `install.sh --help`.) Then sign in the
agents with your subscription — `claude auth login`, `codex login`, and for Gemini run `agy` once
and sign in with your Google account — and run `craftcrew doctor`.

**How to use it:** [`docs/GUIDE.md`](docs/GUIDE.md) — what it is for, the desktop app, the CLI,
recipes, material folders, MCP, settings and troubleshooting.

## Use it from Claude Code or Claude Desktop (MCP)

`craftcrew mcp` is CraftCrew as an MCP server: your own Claude hands work to CraftCrew and follows
it, while CraftCrew's agents do the work in the apps. With `craftcrew` on your PATH
(`cargo install --path apps/craftcrew`):

```sh
claude mcp add craftcrew -- craftcrew mcp
```

For Claude Desktop, add to `claude_desktop_config.json`:
`"craftcrew": {"command": "/Users/<you>/.cargo/bin/craftcrew", "args": ["mcp"]}`.

Tools: `apps_status`, `run_task` (prompt, apps, folders with the material, agent, permission),
`task_status` (can wait), `task_result` (final text, files, last screenshot as an image),
`continue_task`, `cancel_task`, `list_tasks`, `list_recipes`, `run_recipe`, `recipe_status`,
`transfer`, `list_approvals`, `decide_approval`.

## Development

```sh
cargo xtask ci                 # fmt --check, layers, no-api, clippy -D warnings, tests
cargo xtask ci -p <crate>      # the same, with clippy and tests of one crate only
cargo xtask layers             # layer check only (who may depend on egui/eframe)
cargo run -p craftcrew -- --help     # CLI from the working tree
cargo install --path apps/craftcrew  # global `craftcrew` in ~/.cargo/bin
cargo xtask bundle                   # target/release/CraftCrew.app (with its icon and the CLI)
scripts/build-macos.sh               # dist/: universal CraftCrew.app as .zip and .dmg, SHA256SUMS.txt
scripts/build-windows-linux.sh       # dist/: CraftCrew-windows-x64.zip and CraftCrew-linux-x64.tar.gz
```

`cargo xtask ci` must pass before the work is done. Tests don't use the subscription and
don't touch the real apps (see `AGENTS.md`).

## Icon

The icon was drawn in VectorCraft itself, through its control channel: six dots in the colors of
the six ArtCraft apps on an orbit around a central hub — the crew CraftCrew conducts. Source:
[`assets/icon.svg`](assets/icon.svg); exports: `assets/icon.png` (1024 px), `assets/icon-256.png`
(the window icon), `assets/CraftCrew.icns` (the `.app` bundle) and `assets/CraftCrew.ico` (the
Windows `.exe`, 16–256 px).

The disk image opens as a Finder window with the app, an arrow and **Applications** over
[`assets/dmg-background.svg`](assets/dmg-background.svg) (exported at 1x and 2x into
`assets/dmg-background.tiff` with `tiffutil -cathidpicheck`); `cargo xtask bundle --dist` has
Finder lay it out, so the first build asks to let the terminal control Finder.

## License

[MIT](LICENSE): anyone may use, copy, change, share and sell CraftCrew, for any purpose, as long as
the copyright notice stays with it. The ArtCraft apps, Claude Code, Codex and Google's Antigravity
CLI (Gemini) are separate products with their own terms.
