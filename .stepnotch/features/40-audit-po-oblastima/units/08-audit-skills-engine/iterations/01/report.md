---
schema_version: 1
iteration: 1
intent: initial
summary: "Skills, templates and recipes are well built for knowledge-only advertising work, but the engine cannot load, check or run a skill with scripts, cannot import the user's Claude skills, and the content says in 90+ places that CraftCrew cannot generate, zip or run a program"
created_at: 2026-12-07T23:55:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Decide the script path: the `skill_run` hub tool proposed here (same for all three agents and all four modes) or the agents' own shells"
  - "Measure on a real run how many of the 34 skill descriptions Claude Code keeps in its listing (needs one `claude` run, which the audit may not spend)"
  - "Check the 141 app command ids the skills name against the installed apps' own command lists (the apps may not be started in an audit)"
  - "Reproduce the install race of parallel lanes in one session folder with a test (cargo was not run)"
---

## Summary

The area is in good shape for what it was built for: 34 built-in skills (the brief says 36; `skills/` holds 34 folders plus
`README.md` and `NOTICE.md`), 218 prompt templates in 12 categories and 10 recipes, all consistent in voice, with real tests
behind them. The engine, however, is a **text-only, knowledge-only** mechanism: a skill is a list of `(path, String)` pairs,
at most 64 files of 1 MiB, written without the executable bit, and nothing in CraftCrew can run a program for an agent. The
user's `ffmpeg-skill` (93 files, 68 Python files) is refused by today's loader with "more than 64 files", and 57 of the
user's 254 Claude skills would be refused for reasons Claude Code itself does not have (44 for a multi-line `description`).
There is no import of the user's skills: only `~/.craftcrew/skills`, or the all-or-nothing `isolate_skills = false`, which
works for Claude only and also lets in the user's settings, `CLAUDE.md` and plugins. By default every agent gets all 34
skills; their descriptions add up to 18,001 characters, above Claude Code's documented listing budget (1 % of the context
window), so Claude Code drops descriptions and matching gets worse exactly as more skills are added. The content is all
advertising: no skill, template or recipe for plain photo editing or video editing, and eight skills, 84 templates, the
template note in `templates.rs` and two tests state that "CraftCrew makes no picture or video from a prompt". The recipe
engine is a sound DAG with variables, `foreach` and approvals, but has no step that runs a local tool, no condition and no
loop over files. A concrete format for skills with scripts and for importing the user's skills is under "Gaps toward the goal".

## What works well

- **Ownership by marker**: `install_in` replaces and removes only folders with `.craftcrew-managed`; a skill the user put in
  the folder stays (`crates/core/src/skills.rs:505-541`, test `:598-623`). Path escape is refused (`safe_relative`, `:491-495`).
- **One source per fact**: sizes and safe zones live only in `social-formats`, fonts in `typography`, loudness is −14 LUFS /
  −1 dBTP in all 10 places it appears in the skills and in all 96 places in the templates (grep below). Keep that rule.
- **Templates need no code**: `crates/core/build.rs` lists `templates/**.md`; a test compares the compiled list with the disk
  (`templates.rs:412-414`) and enforces shape, fields, phases, English and "nothing fixed" (`:465-566`).
- **The prompt stays the user's words**: a template is a note under the message plus a file in `work/templates/`, with its
  skills only for that message (`daemon/src/templates.rs:87-102`).
- **Recipes**: unknown keys are errors with line and column, cycles are refused, `resume` reruns only what did not finish, a
  waiting approval holds the run, a headless step takes no app window (`daemon/src/recipes.rs:506-653`).
- **Skill bodies are within Claude Code's advice**: the longest `SKILL.md` is 268 lines (`promo-video`), under the documented
  500; reference material is in separate files.

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| SKL-01 | high | gap | `crates/core/src/skills.rs:35-36, 343, 468-480, 536` | A skill is text only: `files: Vec<(String, String)>`, at most 64 files of 1 MiB, non-UTF-8 files dropped without a word (`:477-480`), written with `std::fs::write` (no executable bit). `scan_user_skills.py ~/.agents/skills` → `('ffmpeg-skill', 'more than 64 files', 93 files, 3592686 B, 68 scripts, 68 executable)`. | Files as bytes with their mode, limits per skill kind (knowledge / tool), a manifest that lists what a skill carries (format below). | M |
| SKL-02 | high | gap | `crates/agents/src/permissions.rs:14-22, 111`; `crates/core/src/hub.rs:218-260`; `skills/README.md:15`; `skills/craftcrew-basics/SKILL.md:8-9`; `crates/core/src/prompts/agent.md:3-5`; `docs/ARCHITECTURE.md:642-643` | No way to run a script the same way for the three agents: Claude in `standard` has `--disallowedTools Bash`, headless `agy` denies `run_command`, Codex always has its sandboxed shell. The hub has 12 tools, none runs a program, and four texts forbid "other programs". | A hub tool `skill_run` decided by the policy like `app_execute`; rewrite the four texts (proposal below). | L |
| SKL-03 | high | gap | `crates/daemon/src/runner.rs:707`; `crates/agents/src/claude.rs:95-97`; `crates/core/src/config.rs:39-41` | The user's skills cannot be imported or chosen per session. The only sources are `~/.craftcrew/skills` and `isolate_skills = false`, which is Claude-only, all-or-nothing and also loads the user's settings, `CLAUDE.md`, hooks and plugins. On this Mac: 254 in `~/.claude/skills` (17 of them symlinks into `~/.agents/skills`), 19 in `~/.agents/skills`, 368 in 7 plugins. | Sources, discovery, ids, link-install (proposal below). | L |
| SKL-04 | high | bug | `crates/core/src/skills.rs:347-371` (`:367`), `:447`, `:468-474` | The loader refuses skills Claude Code accepts. `scan_user_skills.py ~/.claude/skills` → `197 ok, 44 multi-line description, 10 more than 64 files, 1 description > 1024, 1 a file > 1 MiB, 1 no SKILL.md`. The parser reads one line per key, so `description: >` is an error instead of a folded text. | Read YAML block and folded scalars; cut a long description for the listing instead of refusing (Claude Code cuts at 1,536). | S |
| SKL-05 | medium | bug | `crates/core/src/skills.rs:427-432` | "A user's skill named like a built-in replaces it" has no namespace. `comm` of the two name lists → `ad-creative promo-video`: importing `~/.claude/skills` would silently replace two built-ins with generic ones that know nothing of the apps. | Ids with a source (`builtin:`, `mine:`, `claude:`, `agents:`, `plugin:<p>/`); only `~/.craftcrew/skills` may replace a built-in. | S |
| SKL-06 | high | perf | `crates/daemon/src/runner.rs:719`; `skills/*/SKILL.md` frontmatter | With no session choice every agent gets all 34 skills. Sum of the descriptions: `18001` characters (avg 529, max 868 `ai-commercial`). Claude Code's docs: "The budget scales at 1% of the model's context window … drops descriptions starting with the skills you invoke least" (code.claude.com/docs/en/skills › Skill descriptions are cut short), about 8,000 characters on a 200k model. Codex gets the same 18k in its instructions. Each task folder gets 127 files, 1,024 KiB (`du -sk ~/CraftCrew/tasks/3d6zzg/.claude/skills`), `NOTICE.md` (16,153 B) 17 times. | Give the skills the task's apps and template need plus a core set; descriptions ≤ 300 characters with the trigger first; set `SLASH_COMMAND_TOOL_CHAR_BUDGET` for Claude. | M |
| SKL-07 | medium | bug | `crates/core/src/skills.rs:281-307`; `crates/daemon/src/templates.rs:87-102` | `COMPANIONS` is a hand list that only knows `typography` (and two more for `ai-commercial`). `xref.py` → `total referenced-but-not-companion links: 159`: `social-formats` is named by 21 skills and `craftcrew-basics` by 20, neither ever comes along when a session narrows its choice. A template's skills are added after `with_companions`, so they bring none. | Build companions from the references (a test fails on a reference that is not one), mark `craftcrew-basics` as core, run `with_companions` after the template's skills. | S |
| SKL-08 | medium | security | `crates/agents/src/permissions.rs:24-26`; `crates/core/src/skills.rs:536` | `Skill` is allowed in every mode because "a skill only adds instructions", but `SKILL.md` is copied verbatim and Claude Code honors `allowed-tools` and `hooks` in a skill's frontmatter. `grep -l "^allowed-tools:" ~/.claude/skills/*/SKILL.md` → 17, ten of them with unrestricted `Bash` and `Write`. Already true for `~/.craftcrew/skills`; becomes the norm with imports. | Write CraftCrew's own frontmatter (`name`, `description` only) into the installed copy; show what a skill asked for in the UI. | S |
| SKL-09 | medium | bug | `crates/core/src/skills.rs:509-515, 522-538`; `crates/daemon/src/crew.rs:486`; `crates/daemon/src/sessions.rs:824` | Every task start deletes and rewrites every skill folder (`remove_dir_all`, then file by file) in a folder that parallel lanes of one session share, so a running agent can meet a missing or half-written skill. The marker is written last (`:538`): a copy that fails midway leaves a folder without it, which is then "the user's own" and is never refreshed or removed. Read from the code, not reproduced. | Write to a sibling temp folder and rename; skip when a content hash in the marker matches; marker first. | S |
| SKL-10 | medium | ux | `crates/daemon/src/runner.rs:726-737`; `crates/daemon/src/methods.rs:740-742`; `crates/core/src/skills.rs:425, 461-467` | A user's skill that is left out is only a line in the log: `skills.list` throws `problems` away and there is no `skills.problems` (templates have one). Symlinks inside a skill and binary files vanish silently; a dot folder (`.trash`) is reported as a broken skill. | `skills.problems`, shown in Settings › Skills and `craftcrew skills list`; skip dot folders; say what was dropped. | S |
| SKL-11 | medium | bug | `skills/craftcrew-basics/SKILL.md:29, 32`; `skills/delivery-handoff/SKILL.md:20`; `skills/storyboard/SKILL.md:172` | The core skill names native formats that do not exist: VectorCraft `.vcraft`, DesignCraft `.dcraft`. `docs/APPS.md:815` "becomes `.vectorcraft`", `:1847` "The real format is `.designcraft`"; `campaign-pack` and 7 print templates say `.vectorcraft`. | Fix the three files; add the native formats to a test table shared with `docs/APPS.md`. | S |
| SKL-12 | medium | debt | `skills/campaign-pack/SKILL.md`; `skills/delivery-handoff/SKILL.md` | Two skills package finished work with overlapping triggers ("package, deliver, hand off") and contradicting rules: `deliverables/<platform>/` + `source/` and names without a version, against `01_source … 04_preview` and names ending `_v<N>`. `campaign-pack`'s checklist covers fonts only (3 items, 9 steps). | One skill `delivery` with a campaign variant in a reference file; the other name kept as a redirect for one release. | S |
| SKL-13 | high | gap | `crates/core/src/templates.rs:341-346, 428-448, 561`; `templates/README.md` › AI generators and the apps; `skills/{ai-commercial:8-10, product-scenes:9, video-prompts:8, ugc-video:12-13, ad-creative:137-138, storyboard:99, graphic-design:88, promo-video:178}`; `skills/delivery-handoff/SKILL.md:35-36` | "CraftCrew cannot" is written into content and code: no picture or video from a prompt (8 skills, `grep -l "^generator: true" -r templates` → 84 templates, the agent's note, two tests that enforce it), no zip ("no tool for it"), no other program. Each line becomes false the day the capability exists, and the tests will then fail for the right behaviour. | Make it a capability the daemon reports (`generation: none | images | images+video`, `tools: [zip, ffmpeg]`) and let the note and the skills branch on it; one place per statement. | M |
| SKL-14 | high | gap | `skills/`, `templates/`, `recipes/` | Nothing for the two editing goals. Photo: only `product-photo` (products) — no retouch, background removal, restore, composite, batch. Video: only ad formats (`promo-video`, `ugc-video`, `broll-cutaways`) — no cut, captions, reframe, colour, audio clean-up, export. All 12 template categories are advertising; none of the 10 recipes edits a video or a folder of photos. | Skills `photo-edit`, `video-edit`, `image-generation`, `video-generation`; two template categories; four recipes (task 6). | L |
| SKL-15 | medium | gap | `crates/recipes/src/model.rs:36-60, 94-105`; `crates/recipes/src/resolve.rs:185-189`; `crates/daemon/src/recipes.rs:799-816` | The recipe engine has four step kinds (agent, app, transfer, summary): no step runs a local tool, no condition, no loop over files. `foreach` over text splits at commas **and whitespace**, so `foreach = "{{steps.x.files}}"` breaks every path with a space. An agent step cannot name skills, a template, a model, an effort or material folders (`model: None, effort: None, folders: Vec::new()`). Variables are untyped strings, so the window cannot offer a file picker. | `kind = "tool"`, `when`, `foreach` over a glob or lines, typed variables, `skills`/`template`/`model` on an agent step (task 7). | L |
| SKL-16 | low | debt | `crates/core/src/skills.rs:39-277, 717-739`; `crates/recipes/src/catalog.rs:8-19`; `crates/core/build.rs` | Three ways to compile content in: skills and recipes by hand lists, templates by `build.rs`; `WITH_PHASES` is a fourth hand list. No test compares `skills/` on disk with `BUILTIN` (in sync today: my script found no file missing either way), so a new reference file can be forgotten silently. | List skills and recipes in `build.rs` too; derive `WITH_PHASES` from the files. | S |
| SKL-17 | low | debt | `crates/core/src/skills.rs:826-831`; `skills/product-photo/reference.md:3` | The test checks only `app_*` tool names. `cmds.py` → `skills: 242 dotted ids, 141 not found verbatim in docs/APPS.md`. The skills were checked against "LightCraft 0.14 and PhotoCraft 0.16"; `~/.craftcrew/cache/downloads` has `lightcraft-0.21.1`, `photocraft-0.23.1`. The skills do tell the agent to check with `app_commands`, which limits the harm. | `craftcrew skills check`: every command id a skill names against the installed versions' own lists (the daemon has them). | M |
| SKL-18 | low | bug | `crates/core/src/skills.rs:352-359` | The frontmatter is read line by line with `key.trim()`, so an indented `description:` under `metadata:` replaces the real one; `compatibility`, `license`, `allowed-tools` are ignored. No skill on this Mac hits it (`nested name/description keys: 0`). | Only top-level keys (no leading space); keep `compatibility` and `license` for the UI. | S |
| SKL-19 | low | docs | `docs/ARCHITECTURE.md:325-328, 342-343`; `crates/recipes/src/model.rs:148`; `recipes/schema.json:102-108`; `crates/core/src/prompts/agent.md:22` | Docs drift: the Recipes section omits `{{item}}`, `{{workspace}}`, `foreach` over values, `headless`, `input`, `fail_message`; `agent` is documented as "claude or codex" while the schema's enum has `gemini`; Gemini is told its skills are in `.claude/skills` although its own copies are in `.agents/skills`. | Update the three texts with the next engine change. | S |
| SKL-20 | low | perf | `crates/daemon/src/runner.rs:707, 728`; `crates/daemon/src/sessions.rs:413`; `crates/daemon/src/templates.rs:76`; `crates/core/src/templates.rs:246-253` | `skills::load` reads every file of every user skill and `templates::find` every user template on each call, several times per task, with no cache. Harmless today (no user skills here); `~/.claude/skills` is 196,518,539 bytes. | Index frontmatter only, cached by path and mtime; read bodies on install. | S |

Commands behind the numbers (all read-only; the scripts are in
`/private/tmp/claude-501/s/181451958278/scratchpad/skills-engine/`): `python3 -I scan_user_skills.py <dir>` mirrors
`parse_frontmatter`, `read_user_skill` and `collect_files`; `python3 -I xref.py skills crates/core/src/skills.rs`;
`python3 -I cmds.py -v`; `grep -rnE "LUFS|dBTP" skills`; `claude --help`, `codex exec --help`, `agy --help` (versions
2.1.339, 0.171.0, 1.5.25).

## Gaps toward the goal

1. **Editing with real tools.** Image and video editing need ffmpeg-class tools for what the apps do slowly or not at all
   (probe, lossless cut, loudness, batch resize, zip). The engine cannot carry, check or run them (SKL-01, SKL-02).
2. **AI creation.** The content is written around a tool "the user brings"; the engine has no notion of what the current
   agent can generate. Skills need an `agents` field and the daemon a capability report (SKL-13).
3. **The user's own library.** 254 + 19 + 368 skills exist on this Mac and none can be used per session (SKL-03..05, SKL-08).
4. **Scale.** Listing budget, copies per task folder and the flat check-box list all assume about 30 skills (SKL-06, SKL-20).
5. **Media flows.** Recipes cannot loop over a folder of files, branch, or call a tool (SKL-15).

### Proposed format: a skill with scripts and dependencies

A sidecar **`skill.toml`** beside `SKILL.md`, not new frontmatter keys: the workspace already has `toml` and no YAML crate,
an upstream `SKILL.md` stays byte-identical, and for an imported skill the same file can live outside it as an overlay
(`~/.craftcrew/skill-overlays/<id>.toml`). The spec's own `compatibility:` line is shown as text.

    schema = 1
    kind = "tool"                      # "knowledge" (default: Markdown only, today's rules) | "tool" (carries scripts)
    agents = ["claude", "codex", "gemini"]   # who may get it; default all
    apps = []                          # apps it works in, for choosing skills by task; [] = no app needed

    [[requires]]                       # checked before the agent starts, by `skills.check` and by `doctor`
    program = "ffmpeg"
    version = ">=6.1"                  # first x.y[.z] in the output of `probe`
    probe = ["-version"]               # default ["--version"]
    install = { brew = "ffmpeg-full", apt = "ffmpeg", winget = "Gyan.FFmpeg" }   # a hint; installing asks the user
    [[requires]]
    program = "python3"
    version = ">=3.10"

    [run]                              # what the hub's `skill_run` may start; nothing else of the skill is runnable
    interpreter = "python3"            # "python3" | "node" | "bash" | "" (the file itself)
    scripts = ["scripts/*.py"]         # globs in the skill; a name starting with "_" is private
    read_only = ["probe.py", "check.py", "report.py", "loudness.py", "scenes.py"]   # allowed in `read`
    timeout_s = 1800
    network = false
    env = { PYTHONDONTWRITEBYTECODE = "1" }

- **Loader**: files as bytes with their mode; `knowledge` keeps 64 files / 1 MiB, `tool` gets 512 files / 32 MiB in total;
  a `tool` skill without `skill.toml`, or with a script outside `[run].scripts`, is listed with a problem and given as
  knowledge only.
- **Check before a run** (`runner::execute`, between `selected_skills` and `install`): each `requires` is looked up on the
  login shell's `PATH` (as `craftcrew_agents::install::shell_path` already does: `ffmpeg` here is in the keg-only
  `/opt/homebrew/opt/ffmpeg-full/bin`, which a daemon started from the window does not have) and in the usual folders. The
  result goes into the skill's line of `## Skills` and the head of the installed `SKILL.md` ("ffmpeg 9.1 found" or
  "MISSING ffmpeg ≥ 6.1: say so, do not try to install it"), into `skills.list` and `doctor`. A task never fails on it.
- **How a script runs**: one hub tool, `skill_run {skill, script, args[], stdin?}` → `{exit_code, stdout, stderr, files}`
  (output capped at 64 KiB each, the files it wrote recorded as `file_written`). The daemon starts
  `<interpreter> <skill source>/<script> <args>` in the task's folder with the agents' scrubbed environment
  (`craftcrew_agents::env`, so no API key reaches a script). The installed `SKILL.md` gets a short section "In CraftCrew
  run these scripts with the `skill_run` tool, not a shell". It is the same call for the three agents because it travels
  the way `app_execute` does (Claude: the `mcp__craftcrew` rule; `agy`: `mcp(craftcrew/*)`; Codex: its MCP server).

| Mode | script in `read_only` | other declared script | anything not declared |
|---|---|---|---|
| `read` | allowed | refused | refused |
| `standard` | allowed | allowed when every path argument is in `~/CraftCrew` or a material folder and no existing file is written over; otherwise the user approves | refused |
| `auto` | allowed | allowed inside `~/CraftCrew`; refused outside | refused |
| `dangerous` | allowed | allowed | the agent's own shell, as today |

- **Trust**: a `tool` skill that is not built in runs nothing until the user said yes once (`skills.trust {id, hash}`, the
  hash of its files with `sha2`; a changed skill asks again; written to the audit log). Hard rule 4.
- **The rule in `skills/README.md`** becomes: "A skill is knowledge by default. Scripts need a `skill.toml` that names the
  programs and the scripts, and run only through `skill_run`. A skill never names a paid API, a key or a service (hard
  rule 2)." The test then checks: non-Markdown files only in a `tool` skill, every script matched by `[run].scripts`, every
  `requires` with an `install` hint, no `*_API_KEY` or `api.` host in any file.

### Proposed format: importing the user's skills

- **Sources**, off by default, in `config.toml`: `[skills] sources = ["claude", "agents", "plugins"]`
  (`~/.claude/skills`, `~/.agents/skills`, `~/.claude/plugins/installed_plugins.json` → `<installPath>/skills/*`).
- **Discovery** (`skills::discover`): reads only the first 8 KiB of each `SKILL.md`, canonicalizes the folder (the 17
  symlinks from `~/.claude/skills` into `~/.agents/skills` are one skill each), counts files, bytes and scripts, and keeps
  `allowed-tools` / `compatibility` for display. Cached by path and mtime.
- **Ids**: `builtin:<n>`, `mine:<n>`, `claude:<n>`, `agents:<n>`, `plugin:<plugin>/<n>`. A bare name still means the
  built-in (or `mine:`). `sessions.skills_json`, `--skills` and a template's `skills:` take ids.
- **Never on by default**: an imported skill is available, chosen per session (or named by a template or a recipe step).
- **Nothing is copied into the repo or duplicated on disk**: the working folder gets a wrapper,
  `<work>/.claude/skills/<name>/` = `.craftcrew-managed` + CraftCrew's own `SKILL.md` (frontmatter `name` and
  `description` only, the body unchanged, the `skill_run` section added) + one symlink per other top-level entry to the
  source (`scripts → ~/.agents/skills/ffmpeg-skill/scripts`). Claude Code documents symlinked skill entries; the marker
  stays in CraftCrew's folder, so today's clean-up rules hold. Windows without symlink rights: a copy.
- **IPC**: `skills.list` gains `id`, `source`, `path`, `kind`, `bytes`, `scripts`, `requires[] {program, wanted, found, ok}`,
  `trusted`, `asked_tools`; new `skills.sources` (get/set, with counts), `skills.problems`, `skills.check {id}`,
  `skills.trust {id, hash}`. `SessionSummary.skills` keeps its shape (ids instead of names; a bare name still reads).
- **UI**: Settings › Skills in three groups (Built-in, Mine, Imported with a switch and a count per source), a search box,
  badges ("scripts", "needs ffmpeg ✓/✗", "not trusted"), the problems list. The session's picker gets the same search and a
  source filter, and a line when the chosen descriptions exceed the listing budget.

## Proposed tasks

1. **Skill loader v2 and the manifest** — *Why*: SKL-01, 04, 05, 10, 16, 18; everything else builds on it. *What*: files as
   bytes with mode; `skill.toml` (schema above) parsed with `toml`; limits per kind; block and folded scalars; ids with a
   source; `skills.problems`; `build.rs` lists `skills/**` and `recipes/*.toml`. *Files*: `crates/core/src/skills.rs`,
   `crates/core/build.rs`, `crates/recipes/src/catalog.rs`, `crates/proto/src/ipc.rs`, `crates/daemon/src/{runner,methods}.rs`,
   `apps/craftcrew/src/session_cmd.rs`, `skills/README.md`. *Accept*: a fixture shaped like `ffmpeg-skill` (93 files, scripts,
   a 2 MiB file) loads as `tool` with modes kept; a folded `description` parses; a new file under `skills/<n>/` ships with no
   code; `skills.problems` names a broken folder; `cargo xtask ci`. *Size*: M. *Deps*: none. *Parallel with*: 5, 7.
2. **`skill_run`: programs for agents, by the policy** — *Why*: SKL-02; the precondition for `ffmpeg-skill` under all three
   agents. *What*: the hub tool, the mode table above in `policy.rs`, the dependency check before a run and in `doctor`,
   trust by hash, the audit line, the rule rewritten in the four texts. *Files*: `crates/core/src/{hub,policy}.rs`, new
   `crates/core/src/skill_run.rs`, `crates/daemon/src/{hub,runner,doctor,methods}.rs`, `crates/core/src/prompts/agent.md`,
   `skills/README.md`, `skills/craftcrew-basics/SKILL.md`, `docs/ARCHITECTURE.md`, `crates/testkit` (a fake tool skill).
   *Accept*: with `fake-agent`, a script of a fixture skill runs in `standard` and writes into the task folder; the same call
   is refused in `read` unless listed `read_only`, asks in `standard` when it would write over a file, and is refused for an
   undeclared script in every mode but `dangerous`; a missing program gives `missing_tool` with the hint and the task still
   ends; no API key in the script's environment. *Size*: L. *Deps*: 1. *Parallel with*: 3 (other files), 5.
3. **Import the user's Claude, agents and plugin skills** — *Why*: SKL-03, 05, 08, 20. *What*: sources in the config,
   `discover`, the wrapper install with CraftCrew's frontmatter, per-session choice by id, the IPC above; the window's part
   (groups, search, badges) is a separate UI unit. *Files*: `crates/core/src/{skills,config}.rs`,
   `crates/daemon/src/{runner,sessions,methods}.rs`, `crates/proto/src/ipc.rs`, `crates/ui-egui/src/{settings_screen,sessions_screen}.rs`.
   *Accept*: with a temp home holding the three source layouts, `skills.list` shows each once (a symlinked pair once), none
   enabled by default; a session that chooses `claude:x` gets a wrapper whose `SKILL.md` has no `allowed-tools` and whose
   `scripts` is a link; removing the choice removes the wrapper and leaves the source untouched; a clash with a built-in
   keeps both. *Size*: L. *Deps*: 1. *Parallel with*: 2.
4. **The right skills by default** — *Why*: SKL-06, 07. *What*: without a session choice give the core skills plus those
   whose `apps` meet the task's apps and the template's; companions computed from the references; descriptions rewritten to
   ≤ 300 characters, trigger first; `SLASH_COMMAND_TOOL_CHAR_BUDGET` in Claude's environment; `NOTICE.md` once per folder.
   *Files*: `crates/daemon/src/{runner,templates}.rs`, `crates/core/src/skills.rs`, `crates/agents/src/env.rs`, every
   `skills/*/SKILL.md` frontmatter. *Accept*: a FilmCraft-only task gets fewer than 12 skills and always `craftcrew-basics`;
   a test fails when a skill names another that is not its companion; the sum of the descriptions given to any one task is
   under 6,000 characters. *Size*: M. *Deps*: 1 (same file). *Parallel with*: 6.
5. **Content repairs** — *Why*: SKL-11, 12, 19. *What*: the native formats in three skills; `campaign-pack` and
   `delivery-handoff` merged; the Recipes section, the schema text and `agent.md` line 22 corrected. *Files*:
   `skills/{craftcrew-basics,delivery-handoff,storyboard,campaign-pack}/`, `crates/core/src/skills.rs` (lists),
   `templates/12-campaigns/*` (skill name), `docs/ARCHITECTURE.md`, `docs/GUIDE.md`, `crates/recipes/src/model.rs`.
   *Accept*: no `.vcraft` or `.dcraft` anywhere; one packaging skill; `cargo xtask recipe-schema` output committed.
   *Size*: S. *Deps*: none. *Parallel with*: all.
6. **Editing and generation content** — *Why*: SKL-13, 14. *What*: skills `photo-edit`, `video-edit` (FilmCraft first,
   `skill_run` for probe, cut, loudness and export checks), `image-generation`, `video-generation` (what each agent can make,
   by the capability report); template categories `13-photo-editing` and `14-video-editing`; the `generator` note and its two
   tests made to depend on the capability; zip through a tool. *Files*: `skills/`, `templates/`, `templates/README.md`,
   `crates/core/src/templates.rs`, `skills/delivery-handoff`. *Accept*: each new skill passes the built-in test; at least 8
   templates per new category pass the shape test; with generation reported, a `generator` template's note no longer says
   "makes no picture". *Size*: L. *Deps*: 2, and the generation area's decision. *Parallel with*: 7.
7. **Recipes for media flows** — *Why*: SKL-15. *What*: `kind = "tool"` (a `skill_run` call), `when = "{{…}} != ''"`,
   `foreach = { files = "<glob>" }` and splitting `{{steps.x.files}}` by line only, typed variables (`file`, `folder`,
   `choice`), `skills`, `template`, `model`, `effort`, `folders` on an agent step; recipes `video-to-shorts`,
   `batch-photo-edit`, `captions-and-loudness`, `folder-to-contact-sheet`. *Files*: `crates/recipes/src/*`,
   `recipes/schema.json`, `crates/daemon/src/recipes.rs`, `recipes/`, `crates/ui-egui` (variable inputs). *Accept*: a recipe
   over a folder with a file named `My clip 1.mp4` runs one instance per file; a `when` that is false skips the step and its
   dependents as "skipped"; the dry run shows the tool command. *Size*: L. *Deps*: 2 for the tool step. *Parallel with*: 3, 6.
8. **Safe install in a shared folder** — *Why*: SKL-09. *What*: temp folder and rename, a content hash in the marker to skip
   an unchanged skill, marker first. *Files*: `crates/core/src/skills.rs`. *Accept*: a test with two threads installing into
   one folder while a third reads every `SKILL.md` never sees a missing file; an unchanged skill's files keep their mtime.
   *Size*: S. *Deps*: after 1 (same file). *Parallel with*: 2, 5.
9. **`craftcrew skills check`** — *Why*: SKL-17. *What*: every app command id a skill, template or recipe names, against the
   installed versions' command lists; a report per skill. *Files*: `apps/craftcrew/src/`, `crates/daemon/src/commands.rs`,
   `crates/core/src/skills.rs`. *Accept*: on `fake-craft` a skill naming an unknown command is reported with file and line.
   *Size*: M. *Deps*: none. *Parallel with*: all.

## Not verified

- **How many descriptions Claude Code really drops** with 34 skills: the 1 % rule is from the docs; measuring it needs a
  `claude` run (`--debug` prints the warning), which the audit may not spend.
- **Whether `allowed-tools` in a project skill pre-approves `Bash` in `read` (plan) and `auto`** under CraftCrew's flags;
  in `standard` the explicit `--disallowedTools Bash` should win. Not run for the same reason.
- **The install race (SKL-09)** and every other code finding were read, not executed: `cargo` was not run.
- **The 141 command ids** not found in `docs/APPS.md` may all exist in the installed apps; the apps may not be started and
  `~/.craftcrew/craftcrew.db` could not be opened read-only from the sandbox. `~/Desktop/experiments` does not exist here.
- **Codex's and `agy`'s native skill folders**: `codex --help` and `agy --help` name no skills option; whether Codex 0.171
  loads `.agents/skills` by itself (which would make the `## Skills` index redundant) was not checked.
- **`{{steps.<id>.files}}` for an agent step** lists only the top level of the task folder plus `file_written` events
  (`daemon/src/recipes.rs:930-950`); whether agents of a plain task write into sub-folders was not traced.
- **Symlinks on Windows and Linux bundles** for the wrapper install; only macOS was looked at.
- I did not read all 470 KB of skill text or 1.49 MB of templates line by line: every `SKILL.md` frontmatter, the cross
  references, the "cannot" statements, formats, loudness, safe zones and dates were checked by search, and
  `craftcrew-basics`, `campaign-pack`, `delivery-handoff` and one template per sampled category were read in full.
