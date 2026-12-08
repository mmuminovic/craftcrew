# Skills

How-tos that agents get in their working folder, as [Claude Code skills](https://code.claude.com/docs/en/skills):
CraftCrew copies each one into the task's or session's folder before the agent starts, where that
agent looks for skills by itself: `.claude/skills/<name>/` for Claude Code, `.agents/skills/<name>/`
for Codex and Gemini. Each agent picks a skill by its `description`.

- One folder per skill, named like the skill: `skills/<name>/SKILL.md`, plus any reference files
  it points to with a relative path (`reference.md`).
- `SKILL.md` starts with YAML frontmatter: `name` (lowercase letters, digits and hyphens, at most
  64 characters, the folder's name) and `description` (at most 1024 characters: what it does and
  **when to use it**). A built-in one is at most 300 characters on one line and says first what
  the skill is for ("For a promo, teaser, ad, reel … - …"): the agent reads every description it
  is given before it opens a skill, and a task's descriptions together stay under 6,000
  characters. It is plain YAML: no `: ` (colon and space) and no ` #` in it, which a YAML parser
  takes for a map and a comment (Codex and Claude Code read the frontmatter with one); write
  ` - ` or a full sentence instead. Tests keep the length, the first words and the YAML. In a
  user's skill, a description written as a folded or block scalar (`description: >`, `|`), in
  quotes or going on over indented lines is read as one line. Only keys at the left edge count:
  a `description` under `metadata:` is not the skill's.
- English, short and operational: when to use it, the steps, a quality checklist, how to name the
  files, what to say in the summary.
- **No scripts and no other programs** (ffmpeg, ImageMagick, Python…): a skill carries no script,
  and an agent never runs a program itself. Agents work in the
  ArtCraft apps only through the CraftCrew MCP tools (`apps_list`, `app_commands`,
  `app_execute`, `app_inspect`, `app_screenshot`, `app_ui`, `app_call`, `app_tools`, `app_tool`,
  `app_wait`, `transfer`, `workspace_info`, `render_html`, which renders an HTML or SVG file of the
  session into a PNG, the narrator's `narrate` and `narration_voices`, `fetch_file`, which saves a
  reference, stock picture, sound or font found on the web into the references folder with its
  source and license, and `image_info`, which reads what image files are: pixel size, format,
  color mode, bits, ppi, color profile, alpha and bytes, in every permission mode) and the apps'
  official `<app>__…` tools (only the main ones are in the tool list; `app_tools` names all of an
  app's, and `app_tool {app, tool, arguments}` calls any of them). A voice-over is spoken by
  CraftCrew's narrator (skill `voice-over`); a skill
  never names a speech service, a program or a key.
- **Media programs run only through the hub's media tools.** Work on media files themselves
  (inspecting a file, looking at a video's frames, cutting, joining, captions, sound and loudness,
  delivery exports) is done with `media_tools` (the list, and one tool's arguments and examples)
  and `media_run {tool, arguments}`: FFmpeg behind checked tools, with the task's permission mode
  and folders. Work that may take more than a few minutes (a long render or export) is started
  with `background: true` and waited for with `media_job {id}`; it is stopped when the task ends. A skill names these tools and their arguments, never an `ffmpeg` command line.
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
- **Its apps:** a line in `APPS` there (`("promo-video", &[CraftApp::EffectCraft,
  CraftApp::FilmCraft])`) names the apps the skill's work is done in. A task whose session chose
  no skills gets the ones that share an app with it; a skill with no apps (`&[]`: strategy,
  typography, review) comes when the message's words fit its name and description, or when a
  chosen skill names it. Every built-in skill has its line (a test).
- **Companions:** a skill that relies on another names it in backticks (`typography`) in its
  text: an agent given the one gets the ones it names most, unless `[skills] disabled` names
  them or they are for apps the task may not use. A test fails when "the skill `x`" is no skill.
  A line in `COMPANIONS` there is for a companion the skill must get whether its text names it
  or not, and it comes before the ones that are only named: `typography` with every skill that
  puts text on a piece, `copywriting` with the ones that write the words of theirs,
  `motion-direction` with the video skills, `captions` with the editing skills. At most five in
  a line (as many as come with a skill a session chose; `ai-commercial` has five).
- `NOTICE.md` (the licences of adapted material) is listed as a file of every skill that says
  "NOTICE.md next to this file"; a working folder holds it once.

After adding or changing skills, templates or recipes that name app commands, run `craftcrew
skills check` on a machine with the apps installed: it reports every name that is not a command
of the installed versions, with file and line (write a command as a code span that starts with
its id, and name its app right beside it: "FilmCraft `timeline.place`").

Your own skills go in `~/.craftcrew/skills/<name>/SKILL.md`; one named like a built-in replaces
it. `[skills] disabled` in `config.toml` lists the ones agents are given only when a session or a
template names them.

Skills kept for other agents (`[skills] sources`, e.g. `~/.claude/skills`) are listed by
`craftcrew skills list --all` as `<source>:<name>`. A session may choose the ones that are only
text (`.md`, `.json`, `.csv`, `.txt`); its copy has CraftCrew's frontmatter (`name`,
`description`), without `allowed-tools` and `hooks`. One with scripts is listed as "needs
programs" and is not given. `craftcrew skills import <id>` copies a text one into
`~/.craftcrew/skills`. The sources are only read.

- At most 64 text files of 1 MiB each; a file that is not text (an image, a font) is left out,
  and so is anything whose name starts with a dot.
- Links: the skill's folder may be a link to a skill kept elsewhere. A link inside a skill is
  followed when it points to a file or folder of the same skill, once (links inside a linked
  folder are left out); the agent gets a copy, not the link. A link that leaves the skill's
  folder, or leads nowhere, makes the whole skill be left out.
- A folder that is left out is named with the reason by `craftcrew skills list` (on stderr) and
  `skills.problems`, like `templates.problems` for templates.
