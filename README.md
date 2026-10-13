# CraftCrew

CraftCrew is a local Rust program from which you drive the official ArtCraft apps
(VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft) installed from
DMGs. You write a prompt, and Claude Code and Codex, through your monthly subscription (never
the API), work directly in the apps through their control channel and MCP: they run commands,
take screenshots, transfer files from one app to another and run recipes across several
apps. The ArtCraft apps' code is never changed. The interfaces are the desktop app
`craftcrew-app`, the CLI `craftcrew` and the background process `craftcrew daemon`; the architecture and hard
rules are in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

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
cargo xtask ci                 # fmt --check, clippy -D warnings, tests, layer check
cargo xtask layers             # layer check only (who may depend on egui/eframe)
cargo run -p craftcrew -- --help     # CLI from the working tree
cargo install --path apps/craftcrew  # global `craftcrew` in ~/.cargo/bin
```

`cargo xtask ci` must pass before the work is done. Tests don't use the subscription and
don't touch the real apps (see `AGENTS.md`).
