# Skills

How-tos that agents get in their working folder, as [Claude Code skills](https://code.claude.com/docs/en/skills):
CraftCrew copies each one to `<task or session folder>/.claude/skills/<name>/` before the agent
starts. Claude Code picks a skill by its `description`; Codex gets the list (name, description,
path to `SKILL.md`) in its instructions and reads the file itself.

- One folder per skill, named like the skill: `skills/<name>/SKILL.md`, plus any reference files
  it points to with a relative path (`reference.md`).
- `SKILL.md` starts with YAML frontmatter: `name` (lowercase letters, digits and hyphens, at most
  64 characters, the folder's name) and `description` (at most 1024 characters: what it does and
  **when to use it**), each on one line.
- English, short and operational: when to use it, the steps, a quality checklist, how to name the
  files, what to say in the summary.
- **No scripts and no other programs** (ffmpeg, ImageMagick, Python…): a skill carries no script,
  and an agent never runs a program itself. Agents work in the
  ArtCraft apps only through the CraftCrew MCP tools (`apps_list`, `app_commands`,
  `app_execute`, `app_inspect`, `app_screenshot`, `app_ui`, `app_call`, `transfer`,
  `workspace_info`, the narrator's `narrate` and `narration_voices`, and `fetch_file`, which
  saves a reference, stock picture, sound or font found on the web into the references folder
  with its source and license) and the apps' official `<app>__…` tools. A voice-over is spoken by CraftCrew's narrator (skill `voice-over`); a skill
  never names a speech service, a program or a key.
- **Media programs run only through the hub's media tools.** Work on media files themselves
  (inspecting a file, looking at a video's frames, cutting, joining, captions, sound and loudness,
  delivery exports) is done with `media_tools` (the list, and one tool's arguments and examples)
  and `media_run {tool, arguments}`: FFmpeg behind checked tools, with the task's permission mode
  and folders. A skill names these tools and their arguments, never an `ffmpeg` command line.
- Material and questions: a skill names what user material would make its result much better and
  what to do without it; the shared rules (the quick quiz, free references from the web, licenses)
  are in `craftcrew-basics` › Material, references and quick questions, and the agent's
  instructions say when a message may ask.
- **Phases:** a skill that makes a bigger result (a video, a brand kit, a deck, a set of screens)
  has a `## Phases` section after its `## Plan` or `## Steps` and before its checklist: a table
  with the header `| Phase | Deliverable | The user reviews | Done when |` and 3–6 rows. `Phase`
  is a short kebab-case id; `The user reviews` is what the user looks at (a contact sheet, a
  half-resolution preview, a PNG per slide…). The first phase is always the brief or plan, with
  no work in the apps (or only a little); the last is the finals and the delivery. Video skills
  hand over a cheap preview before the expensive finals. When a session works in phases, the
  agent builds `plan.md` from this table.
- App commands are examples from `docs/APPS.md`: the skill tells the agent to check them with
  `app_commands` for the installed version first.
- Every built-in skill is listed in `crates/core/src/skills.rs` (`BUILTIN`); a test checks its
  frontmatter, that it names only CraftCrew tools that exist, and its `## Phases` table.
- A skill that relies on another names it in `COMPANIONS` there (every visual skill brings
  `typography`): an agent given the one gets the other too, unless `[skills] disabled` names it.

Your own skills go in `~/.craftcrew/skills/<name>/SKILL.md`; one named like a built-in replaces
it. `[skills] disabled` in `config.toml` lists the ones agents do not get.
