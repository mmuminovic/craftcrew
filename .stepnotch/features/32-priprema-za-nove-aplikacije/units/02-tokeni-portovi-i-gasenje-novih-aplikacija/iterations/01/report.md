---
schema_version: 1
iteration: 1
intent: initial
summary: TokenStyle AuthFirstEnv and AppFile, optional port_env, McpAddr, launch_env, Quit::Command(id)/Menu(id), fake-craft FAKE_AUTH
created_at: '2026-11-07T15:30:00.000Z'
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "No app uses AuthFirstEnv, AppFile, McpAddr::Port, launch_env or Quit::Menu yet; each new app's unit sets them (GridCraft, CADCraft, WordCraft, TextureCraft, MaterialCraft, SolidCraft)."
  - "AppToken folders are written for macOS (HOME and env variables); WordCraft on Linux/Windows uses other folders, to be added with its entry if needed."
---

**Catalog** (`crates/craft/src/catalog.rs`)
- `TokenStyle`: `AuthFirst` (PhotoCraft, unchanged), new `AuthFirstEnv` (CraftCrew's token in `token_env`, `auth`
  first), `EveryRequest` (FilmCraft), new `AppFile(AppToken)`: the app writes its own token, and
  `AppToken { field, dirs: &[TokenDir::Env | TokenDir::Home], name with {port} }` says where. Helpers `auth_first`,
  `request_field`, `craftcrew_makes`, `from_env`.
- `port_env: Option<&str>`, `mcp_addr: McpAddr::{HostPort, Port}` (`of(port)`), `launch_env`.
- `Quit::Command(&str)` (FilmCraft is now `Command("app.quit")`) and `Quit::Menu(&str)`.

**Where it is used**
- `probe::Auth::Every { token, field }`, `Auth::with_style`, `request_with` (any field); `is_auth_failure` also
  knows `unauthorized…` and `authentication required`; a refusal that keeps our `id` counts.
- `ControlClient`: the style comes from the catalog, `with_token_style` for tests; auth-first for both auth-first
  styles; the token in the style's field; a token refusal with our `id` is `NotSent` ("token refused: …").
- `ScanConfig::token_file_at` / `token_at(app, port)`: for `AppFile` the app's own file for that port (unless
  `apps.<app>.token_file` is configured); scan, quit and launch use the port the app really listens on.
- `manage::start`: `ensure_token` only for tokens CraftCrew makes; `--control-token-file` only for `AuthFirst`;
  the token in `token_env` for `from_env` styles; `launch_env` set; `wait_for_channel` re-reads an app-made token
  on every try. `always_on` refuses an app without `port_env` (`ManageError::NoPortEnv`) and sets the token env for
  every `from_env` style. `quit_request` builds method/command/menu quits (tested).
- `daemon/src/official.rs`: `mcp_args` uses `mcp_addr`; `mcp_envs` gives the token to the CLI for every `from_env`
  style. `apps.new_token` refuses for an app that makes its own token.
- `headless_args` in `official.rs` is still an exhaustive match per app, so each new app decides its headless
  flags there (e.g. SolidCraft `--headless`).

**fake-craft**: `FAKE_AUTH` = `first-env:<VAR>`, `every:<field>:<VAR>`, `app-file:<field>:<path>[:keeps-id]`
(the fake writes its token once it listens); `FakeCraftConfig::auth(SpawnAuth::…)`; requests are logged with the
token under the field it came in.

**Tests**: `crates/craft/tests/tokens.rs` (4: auth-first from env; app-written token in `key`, found through
`AppToken::path`; refusal keeping the id → `NotSent`; every request from env), `catalog::an_apps_own_token_file`,
`manage` quit requests, `fake_craft::fake_auth_specs`. `docs/APPS.md` › How CraftCrew launches and quits apps has
a new part on what the catalog can say. `cargo xtask ci`: all checks passed.
