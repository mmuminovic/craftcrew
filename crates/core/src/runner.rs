//! The task queue's rules (the daemon runs them, `craftcrew_daemon::runner`): what a prompt turns
//! into ([`enqueue`]), which waiting task may start now ([`pick`]) and what the agent is told
//! ([`instructions`]).
//!
//! - `per_app`: one task (and agent) per app, working at the same time; `single`: one task, one
//!   agent with all the apps.
//! - At most `concurrency.global` tasks run, at most `concurrency.claude` / `.codex` / `.gemini` of
//!   one agent, and at most `concurrency.per_app` in one app (an app's window and document are
//!   shared): a task whose app is busy waits.
//! - An agent that hit its usage limit starts nothing until the limit resets; its `Limited` tasks
//!   then go on by themselves, the other agent's tasks meanwhile run as usual.
//! - A task keeps the model and effort it was given (one value, or one per agent for "Both"); when
//!   it starts, [`agent_choice`] fills in `[agents.<agent>]` for what it did not choose, so a
//!   change of the config holds for tasks already queued.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use craftcrew_proto::ipc::AgentValue;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TaskKind, TaskState};
use rusqlite::Connection;

use crate::config::{Concurrency, Config};
use crate::db::{DbError, now_ms};
use crate::permissions::resolve_permission;
use crate::repo::{NewTask, Task, insert_task, set_task_options};

/// The agent's instructions, filled in by [`instructions`].
pub const AGENT_PROMPT: &str = include_str!("prompts/agent.md");
/// The coordinator of a session with an agent per app (`craftcrew_daemon::crew`): it plans a
/// message for several apps and writes its answer; `{apps}`, `{app_ids}`, `{folder}`, `{results}`
/// (each app's version folder for the message, `photocraft/v3`) and `{max_steps}` are filled in.
pub const COORDINATOR_PROMPT: &str = include_str!("prompts/coordinator.md");

/// The prompt that resumes a task stopped by the usage limit (or the daemon going down).
/// The instructions of the agent that plans work in phases (`sessions.send {plan_first}`).
pub const PLANNER_PROMPT: &str = include_str!("prompts/planner.md");
/// The prompt of one phase of work in phases (`craftcrew_daemon::phases`).
pub const PHASE_PROMPT: &str = include_str!("prompts/phase.md");
pub const RESUME_PROMPT: &str = "Continue the task where you left off. At the end write a short summary.";

/// What a prompt is to become.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSpec {
    pub mode: RunMode,
    pub apps: Vec<CraftApp>,
    pub agent: AgentKind,
    pub prompt: String,
    /// Chosen for this run (`--permissions`, …); `None`: each app's default, then the global one.
    pub permission: Option<PermissionMode>,
    pub max_turns: Option<u32>,
    /// The model chosen for this run: one, or one per agent (`--model claude=opus`); `None`:
    /// `[agents.<agent>] model`, then the CLI's own.
    pub model: Option<AgentValue>,
    /// The effort chosen, as `model`.
    pub effort: Option<AgentValue>,
    pub batch_id: Option<String>,
    pub parent: Option<String>,
    /// The mode of the recipe step it runs for (after an explicit choice, before the apps'
    /// defaults).
    pub step_permission: Option<PermissionMode>,
    /// "Both": a task for Claude and one for Codex (`agent` is then not used), each headless.
    pub both: bool,
    /// In headless sessions of the official CLIs, on copies in the task folder, not in the apps'
    /// windows.
    pub headless: bool,
    /// A file copied into the folder of every task, for it to work on (the daemon copies it).
    pub input: Option<PathBuf>,
    /// Folders with the material to work from (absolute; the daemon checks them).
    pub folders: Vec<PathBuf>,
}

/// Add the tasks for `spec` (`Queued`), one per app or one for all.
pub fn enqueue(conn: &Connection, spec: &TaskSpec, config: &Config) -> Result<Vec<Task>, String> {
    if spec.prompt.trim().is_empty() {
        return Err("the prompt is empty".into());
    }
    if spec.apps.is_empty() {
        return Err("a task needs at least one app".into());
    }
    let groups: Vec<Vec<CraftApp>> = match spec.mode {
        RunMode::PerApp => spec.apps.iter().map(|a| vec![*a]).collect(),
        RunMode::Single => vec![spec.apps.clone()],
    };
    // Tasks started together share a batch.
    let batch_id = spec.batch_id.clone().or_else(|| (groups.len() > 1).then(|| format!("b{:x}", now_ms())));
    let agents = if spec.both { vec![AgentKind::Claude, AgentKind::Codex] } else { vec![spec.agent] };
    for (what, value) in [("model", &spec.model), ("effort", &spec.effort)] {
        check_choice(what, value.as_ref(), &agents, spec.both)?;
    }
    // Two agents for one prompt share a batch too.
    let batch_id = batch_id.or_else(|| (agents.len() > 1).then(|| format!("b{:x}", now_ms())));
    let mut tasks = Vec::new();
    for (apps, agent) in groups.iter().flat_map(|apps| agents.iter().map(move |a| (apps.clone(), *a))) {
        let (permission, source) = resolve_permission(spec.permission, spec.step_permission, &apps, config);
        let new = NewTask {
            batch_id: batch_id.clone(),
            kind: TaskKind::Agent,
            mode: Some(spec.mode),
            apps,
            agent: Some(agent),
            permission,
            permission_source: Some(source.as_str().to_owned()),
            prompt: spec.prompt.clone(),
            workdir: None,
            parent_task_id: spec.parent.clone(),
        };
        let task = insert_task(conn, &new).map_err(|e| e.to_string())?;
        let model = spec.model.as_ref().and_then(|m| m.for_agent(agent));
        let effort = spec.effort.as_ref().and_then(|e| e.for_agent(agent));
        set_task_options(conn, &task.id, model, effort, spec.max_turns).map_err(|e: DbError| e.to_string())?;
        if spec.headless || spec.both {
            crate::repo::set_task_headless(conn, &task.id, true).map_err(|e: DbError| e.to_string())?;
        }
        if !spec.folders.is_empty() {
            crate::repo::set_task_folders(conn, &task.id, &spec.folders).map_err(|e: DbError| e.to_string())?;
        }
        tasks.push(crate::repo::get_task(conn, &task.id).map_err(|e| e.to_string())?.unwrap_or(task));
    }
    Ok(tasks)
}

/// The recipe step an agent's tasks are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepOrigin<'a> {
    pub run_id: &'a str,
    pub step_id: &'a str,
    /// The prompt template the step is sent with (`tasks.template`).
    pub template: Option<&'a str>,
}

/// [`enqueue`] for a recipe's agent step: the tasks are noted on their step and get its
/// template in the same breath, before the queue can start one of them (what the agent is given
/// is read from both when it starts).
pub fn enqueue_for_step(conn: &Connection, spec: &TaskSpec, config: &Config, origin: &StepOrigin<'_>) -> Result<Vec<Task>, String> {
    let mut tasks = enqueue(conn, spec, config)?;
    for task in &mut tasks {
        crate::repo::add_step_task(conn, origin.run_id, origin.step_id, &task.id).map_err(|e| e.to_string())?;
        if let Some(template) = origin.template {
            crate::repo::set_task_template(conn, &task.id, template).map_err(|e| e.to_string())?;
            task.template = Some(template.to_owned());
        }
    }
    Ok(tasks)
}

/// `--model` / `--effort` (`what`) for a run of `agents`: with "Both" each agent its own
/// (`claude=…`), never one for both; otherwise one, or `<agent>=…` for that very agent.
fn check_choice(what: &str, value: Option<&AgentValue>, agents: &[AgentKind], both: bool) -> Result<(), String> {
    match value {
        None => Ok(()),
        Some(AgentValue::One(v)) if both && !v.trim().is_empty() => Err(format!(
            "with --agent both, give each agent its own: --{what} claude=… --{what} codex=… (e.g. --model claude=opus --model codex=gpt-6-sol), \
             or set [agents.<agent>] {what}"
        )),
        Some(AgentValue::One(_)) => Ok(()),
        Some(AgentValue::PerAgent(map)) => match map.keys().find(|a| !agents.contains(a)) {
            Some(other) => {
                let names: Vec<&str> = agents.iter().map(|a| a.as_str()).collect();
                Err(format!("--{what} {other}=… names {other}, but the task's agent is {}", names.join(" and ")))
            }
            None => Ok(()),
        },
    }
}

/// The model and effort `task`'s agent is started with: the task's own choice, then
/// `[agents.<agent>]`; `None`: no flag, the CLI's own default.
pub fn agent_choice(task: &Task, config: &Config) -> (Option<String>, Option<String>) {
    let defaults = task.agent.map(|a| config.agents.of(a));
    let model = task.model.clone().filter(|m| !m.trim().is_empty()).or_else(|| defaults.and_then(|d| d.model()));
    let effort = task.effort.clone().filter(|e| !e.trim().is_empty()).or_else(|| defaults.and_then(|d| d.effort()));
    (model, effort)
}

/// The concurrency limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub global: u32,
    pub per_app: u32,
    pub claude: u32,
    pub codex: u32,
    pub gemini: u32,
}

impl From<&Concurrency> for Limits {
    fn from(c: &Concurrency) -> Self {
        Self { global: c.global, per_app: c.per_app, claude: c.claude, codex: c.codex, gemini: c.gemini }
    }
}

impl Limits {
    fn agent(&self, agent: AgentKind) -> u32 {
        match agent {
            AgentKind::Claude => self.claude,
            AgentKind::Codex => self.codex,
            AgentKind::Gemini => self.gemini,
        }
    }
}

/// Whether a task takes up its apps and its agent: running, or waiting for an approval mid-run.
pub fn is_active(state: TaskState) -> bool {
    matches!(state, TaskState::Running | TaskState::WaitingApproval)
}

/// The ids of the waiting tasks that may start now, oldest first (ties in the order given).
/// `waiting`: `Queued` tasks, and
/// `Limited` ones to resume; `active`: the tasks running now; `limited`: whether an agent is
/// still over its usage limit.
pub fn pick(waiting: &[&Task], active: &[&Task], limits: Limits, limited: &dyn Fn(AgentKind) -> bool) -> Vec<String> {
    let mut total = active.len() as u64;
    let mut per_agent: HashMap<AgentKind, u32> = HashMap::new();
    let mut per_app: HashMap<CraftApp, u32> = HashMap::new();
    for t in active {
        if let Some(a) = t.agent {
            *per_agent.entry(a).or_default() += 1;
        }
        // A headless task has its own session: it takes up no app's window.
        for app in t.apps.iter().filter(|_| !t.headless) {
            *per_app.entry(*app).or_default() += 1;
        }
    }
    // Oldest first; tasks made at the same moment keep the order given (the order they were added).
    let mut ordered: Vec<&&Task> = waiting.iter().collect();
    ordered.sort_by_key(|t| t.created_at);
    let mut picked = Vec::new();
    for t in ordered {
        if total >= u64::from(limits.global) {
            break;
        }
        let Some(agent) = t.agent else { continue };
        if limited(agent) || per_agent.get(&agent).copied().unwrap_or(0) >= limits.agent(agent) {
            continue;
        }
        if !t.headless && t.apps.iter().any(|app| per_app.get(app).copied().unwrap_or(0) >= limits.per_app) {
            continue;
        }
        total += 1;
        *per_agent.entry(agent).or_default() += 1;
        for app in t.apps.iter().filter(|_| !t.headless) {
            *per_app.entry(*app).or_default() += 1;
        }
        picked.push(t.id.clone());
    }
    picked
}

/// Why the waiting task `t` is not started now, by the rules of [`pick`], against the tasks that
/// run (`active`) — the tasks that wait before it are not counted, so `None` means nothing holds
/// it: it starts with the scheduler's next look, or right after the ones before it. `limited`:
/// when an agent's usage limit resets, if it is over it.
pub fn held_by(t: &Task, active: &[&Task], limits: Limits, limited: &dyn Fn(AgentKind) -> Option<i64>) -> Option<craftcrew_proto::progress::Waits> {
    use craftcrew_proto::progress::Waits;
    let agent = t.agent?;
    if let Some(until) = limited(agent) {
        return Some(Waits::Limit { agent, until: Some(until) });
    }
    if t.state == TaskState::Limited {
        return Some(Waits::Limit { agent, until: None });
    }
    // The app first: it says more than "the queue is full" when both hold.
    let has = |app: &CraftApp| active.iter().filter(|a| !a.headless && a.apps.contains(app)).collect::<Vec<_>>();
    if !t.headless
        && let Some((app, by)) = t.apps.iter().map(|app| (*app, has(app))).find(|(_, by)| by.len() as u64 >= u64::from(limits.per_app))
    {
        return Some(Waits::App { app, by: by.first().map(|a| a.id.clone()) });
    }
    if active.iter().filter(|a| a.agent == Some(agent)).count() as u64 >= u64::from(limits.agent(agent)) {
        return Some(Waits::Agent { agent });
    }
    (active.len() as u64 >= u64::from(limits.global)).then_some(Waits::Queue)
}

/// `~/CraftCrew/tasks/<id>/`.
pub fn task_dir(task: &Task, workspace: &Path) -> PathBuf {
    task.workdir.clone().unwrap_or_else(|| workspace.join("tasks").join(&task.id))
}

/// Where a task puts the files it moves between apps: `~/CraftCrew/exchange`, or for a message of a
/// session its folder's `exchange/`, so everything of the session is in one place.
pub fn exchange_dir(task: &Task, workspace: &Path) -> PathBuf {
    if task.crew_session.is_some() { task_dir(task, workspace).join(crate::layout::EXCHANGE) } else { workspace.join("exchange") }
}

/// Told to the agent of one app in a session with an agent per app.
pub fn lane_role(app: CraftApp) -> String {
    let app = app.display_name();
    format!(
        "You are the {app} agent of this session. Other agents work in the other apps; the session journal (`crew.md`) says what they \
         did and which files they made. Work only in {app}. When you need something from another app, say so in your answer."
    )
}

/// Told to an agent that starts a fresh conversation in a session.
pub const FRESH_START: &str =
    "You start a fresh conversation in this session to keep the context small; the journal and the files in the folder are what was done so far.";

/// Added to a session's own message: a message is talk or an order to work, and the agent tells
/// them apart before anything else. Not sure: it answers and asks whether to start
/// ([`craftcrew_proto::proposal`]).
pub const TALK_OR_WORK: &str = r#"
## Talk or work

The user talks with you here as with a colleague, so first decide what this message wants. Read
it together with what was said before in the session.

- **Talk.** A question ("what do you think", "how would you", "can it", "why", "which is
  better"), an idea to think through, a remark on what you made, something to explain, a greeting
  or a thank-you. Answer in words, as long as the question needs, with your recommendation when
  they ask for an opinion. Make nothing: open or touch no app, make, change or save no file, and
  do not start "just to show". You may look (the session's folder and journal, the material,
  `apps_list`, `app_commands`, the web) when the answer needs it.
- **Work.** They tell you to make, change, fix, export, send or continue something ("make",
  "add", "change it to", "do it", "go", "yes, start"), they answer a question you asked about the
  work, or the message comes with a template. Do the work as these instructions say.
- **Not sure.** It reads both ways ("a poster for the sale would be nice", "what about a short
  video?", an idea described with nothing asked): do not work. Answer what they said in a few
  sentences, say what you would make and how, and ask whether to start. End that answer with one
  block, nothing after it (the window shows it as a "Start working" button):

```craftcrew-proposal
{"work": "One or two sentences: exactly what you would make if they say go."}
```

When they then say yes ("go", "yes", "do it", "start"), do what you proposed without asking
again. Use the block only when you made nothing and wait for that yes: never with work done, never
with a ```craftcrew-questions block. If the user told you to stop asking and just work, treat "not
sure" as work.

Write your answers to the user in the language they write to you in; the texts in what you make
are in the language the work calls for.
"#;

/// [`TALK_OR_WORK`] for a crew's coordinator: talk it answers itself, with no plan and no app.
pub const COORDINATOR_TALK_OR_WORK: &str = r#"
## Talk or work

Before you plan, decide what the user's message wants. Read it together with the session so far.

- **Talk.** A question, an opinion asked, an idea to think through, a remark on what was made, a
  greeting; nothing to make or change. Answer it yourself, in plain words, in the language the
  user writes in: no ```json block and no steps. Your words are then the message's answer, and no
  app starts. You know the session from its journal and the files in its folder, and you may read
  them.
- **Work.** They tell you to make, change, fix, export or continue something, they answer a
  question you asked, or the message comes with a template. Plan the steps, as above.
- **Not sure.** It reads both ways, or an idea is described with nothing asked: do not plan. Answer
  what they said in a few sentences, say what you would have the apps make, and ask whether to
  start. End with one block, nothing after it and no ```json block (the window shows it as a "Start
  working" button):

```craftcrew-proposal
{"work": "One or two sentences: exactly what would be made if they say go."}
```

When the next message says yes ("go", "yes", "do it"), plan the steps for what you proposed. If
the user told you to stop asking and just work, treat "not sure" as work.
"#;

/// What the instructions of a session's own message say about telling talk from work.
pub fn talk_section(coordinator: bool) -> &'static str {
    if coordinator { COORDINATOR_TALK_OR_WORK } else { TALK_OR_WORK }
}

/// Added to a session's message when it may ask the user before it starts
/// (`[sessions] ask_first`): a quick quiz ([`craftcrew_proto::questions`]) instead of a guess.
pub const ASK_FIRST: &str = r#"
## Questions before you start

When a message is work (see *Talk or work*) and CraftCrew's note on it does not say that nobody
answers, you may ask before you start: a quick quiz the user answers in a few clicks. Ask only
when one of these is true, otherwise just do the work:

- The request can be done in two or more clearly different ways (the look, the format, the
  length, the angle, the hook, the platform, the tone) that the prompt, the material and the
  session so far do not settle, and choosing wrong would waste the work.
- The user's own material would make the result far better than anything you can make or find:
  a photo of their real product, their logo file, a screen recording of their app, their footage,
  their voice, an ad or a design they like.

How to ask:

- Ask before you open any app or make anything. Look at the material and the session folder
  first; never ask what you can find out yourself (the files, the apps, the web) or what has a
  sensible default.
- 1 to 5 questions (2 or 3 is best). A choice question has 2 to 4 concrete options, each of which
  would give a good result, the one you recommend first with " (recommended)". A files question
  says exactly what to send and, in `why`, what it changes. The window adds "Not sure: do what you
  think is best" to every choice question and "I don't have it" to every files question: do not
  write those yourself.
- Your whole answer is then one or two sentences and the block below, nothing after it. Then stop.
- Ask once per request. When the next message answers, do the work: "not sure" means you choose
  the best way; a file the user does not have means you do your best without it (a reference from
  the web may help). If the user said not to ask, or to just do it, do not ask.

The block, exactly in this form:

```craftcrew-questions
{"intro": "Two quick choices before I start:",
 "questions": [
  {"id": "hook", "question": "How should the video open?", "options": ["The result first: the finished room in 1 s (recommended)", "The problem: the messy room, then the fix", "A bold claim on screen: \"10 minutes, 1 tool\""]},
  {"id": "photo", "kind": "files", "question": "Can you add 2-3 photos of the real product?", "why": "Your actual product instead of a generic one; the ad will look like yours."},
  {"id": "cta", "kind": "text", "question": "What should the last screen say?"}]}
```

`kind` is `choice` (the default; add `"multiple": true` when several may be chosen), `files` or
`text`. Each `id` is short and unique.
"#;

/// Added to every other task: nobody answers questions while it works.
pub const NO_QUESTIONS: &str = "
## No questions

Nobody can answer questions while this task works: do not ask, decide yourself the best way and do
the whole job. Where a choice mattered, say in your summary which way you went and what the user
could send (a photo of the product, the logo, footage) for a better next version.
";

/// Added to a coordinator when the message may ask the user before it is planned.
pub const COORDINATOR_ASK_FIRST: &str = r#"
## Questions before you plan

When the message is work (see *Talk or work*), you may ask the user before you plan, when it can
be done in clearly different ways that it does not settle (the look, the format, the length, the hook, which apps make what), or when the
user's own material (a photo of the real product, the logo file, footage, a screen recording, their
voice) would make the result far better. Then answer instead of the plan with one or two sentences
and one ```craftcrew-questions block (no ```json block), nothing after it:

```craftcrew-questions
{"intro": "Two quick choices before the apps start:",
 "questions": [
  {"id": "style", "question": "Which look?", "options": ["Clean and minimal (recommended)", "Bold and colorful"]},
  {"id": "logo", "kind": "files", "question": "Can you add your logo file (SVG or PNG)?", "why": "The real logo instead of a placeholder."}]}
```

1 to 5 questions (2 or 3 is best); a choice question has 2 to 4 options, the recommended one first;
`kind` is `choice` (default), `files` or `text`. Do not write a "not sure" option: the window adds
one. Ask once per request: when the next message answers (or says to just do it), plan, choosing
the best way where the answer is "not sure". Never ask what has a sensible default; the steps
cannot ask anything, so whatever only the user can settle is asked here or not at all.
"#;

/// Added to a coordinator that may not ask.
pub const COORDINATOR_NO_QUESTIONS: &str = "
## No questions

Do not ask the user anything: plan the best way yourself. The steps cannot ask either; tell them to
decide and to name in their result what material from the user would make it better.
";

/// What the instructions say about asking: [`ASK_FIRST`] or [`NO_QUESTIONS`], or a coordinator's.
pub fn questions_section(may_ask: bool, coordinator: bool) -> &'static str {
    match (coordinator, may_ask) {
        (false, true) => ASK_FIRST,
        (false, false) => NO_QUESTIONS,
        (true, true) => COORDINATOR_ASK_FIRST,
        (true, false) => COORDINATOR_NO_QUESTIONS,
    }
}

/// The earlier messages told to an agent that does not have them in its own session, at most.
pub const SESSION_RECALLED: usize = 12;
/// The characters kept of each earlier prompt and answer.
const SESSION_TEXT_MAX: usize = 1500;

/// Added to the instructions of a conversation of a session, once, when it starts (a conversation
/// keeps the instructions it started with, so nothing here is about one message; that comes with
/// each message, [`session_note`]): the one folder and how it is sorted; the newest entries of the
/// session's journal (`crew.md`, [`crate::journal`]) from before it (`remembered`: the tasks of its
/// own agent session); and, when the agent's own session is not resumed, what was asked and
/// answered in the earlier messages the journal has no entry for (a session from before the
/// journal). `fresh`: it starts a fresh agent conversation instead of resuming one that had grown
/// too big (or the user asked). `lane`: in a session with an agent per app, the app this agent
/// works in (told its role; the other lanes are in the journal).
pub fn session_context(
    folder: &Path,
    earlier: &[Task],
    resumed: bool,
    journal: Option<&str>,
    remembered: &BTreeSet<String>,
    fresh: bool,
    lane: Option<CraftApp>,
) -> String {
    let mut text = format!(
        "\n## Session\n\nThe user is having a conversation with you here, message after message, in one folder. Under each \
         message CraftCrew adds a note that starts with \"{NOTE_HEAD}\": which message it is, the apps and the permission mode \
         for it, where its results go, what the user attached and what was done in the session meanwhile. The note is \
         CraftCrew's, never the user's words, and what it says holds for that message. What is already made stays: when a \
         message asks for work, go on from it, and do not start over unless the user asks.\n\n{}",
        crate::layout::instructions(folder)
    );
    if let Some(app) = lane {
        text.push_str(&format!("\n{}\n", lane_role(app)));
    }
    if earlier.is_empty() {
        return text;
    }
    if fresh {
        text.push_str(&format!("\n{FRESH_START}\n"));
    }
    let journaled: BTreeSet<String> = journal.map(crate::journal::entries).unwrap_or_default().into_iter().map(|(id, _)| id).collect();
    let recalled: Vec<(usize, &Task)> = earlier.iter().enumerate().filter(|(_, t)| !journaled.contains(&t.id)).collect();
    if !resumed && !recalled.is_empty() {
        text.push_str(
            "\nYou do not remember the earlier messages of this session (they were answered in another agent session); this is what was asked and answered:\n",
        );
        let skip = recalled.len().saturating_sub(SESSION_RECALLED);
        if skip > 0 {
            text.push_str(&format!("\n({skip} older messages left out.)\n"));
        }
        for (i, t) in recalled.iter().skip(skip) {
            let answer = match (&t.final_text, &t.error) {
                (Some(answer), _) => cut(answer, SESSION_TEXT_MAX),
                (None, Some(error)) => format!("(it did not finish: {})", cut(error, 300)),
                (None, None) => format!("(no answer; {})", t.state.label()),
            };
            text.push_str(&format!("\n### Message {}\n\nThe user: {}\n\nThe answer: {answer}\n", i + 1, cut(&t.prompt, SESSION_TEXT_MAX)));
        }
    }
    if let Some(entries) = journal.and_then(|j| crate::journal::tail(j, remembered, crate::journal::TAIL_MAX)) {
        text.push_str(&format!(
            "\n## Session journal\n\n`{}` in the session folder is CraftCrew's journal of this session: who did what, with which files. \
             Read it before you start; do not edit it. Its newest entries you do not remember:\n\n{entries}\n",
            crate::journal::FILE
        ));
    }
    text
}

/// The reminder of [`TALK_OR_WORK`] that goes with every message of a session ([`session_note`]).
pub const TALK_REMINDER: &str = "Talk or work: a question or an idea to discuss is answered in words, in the user's language, and \
    nothing is made; when you are not sure which it is, say what you would make and end with a \
    ```craftcrew-proposal block ({\"work\": \"what you would make\"}) instead of working.";
/// [`TALK_REMINDER`] for a crew's coordinator.
pub const COORDINATOR_TALK_REMINDER: &str = "Talk or work: a question or an idea to discuss you answer yourself in words, in the user's \
    language, with no ```json block; when you are not sure which it is, say what you would have the \
    apps make and end with a ```craftcrew-proposal block ({\"work\": \"what would be made\"}) \
    instead of a plan.";
/// Told with a message the user marked as talk only.
pub const TALK_ONLY: &str = "The user marked this message as talk only: answer it in words, in their language. Make and change \
    nothing (no app, no file, no plan of steps), and do not offer to start either.";
/// Told with a message that is work nobody waits on: a step of a crew's plan, a phase.
pub const WORK_ONLY: &str = "This is work to do now, not talk. Nobody answers questions while it runs: do not ask, and do not offer \
    to start; decide the best way yourself and do it.";
/// Told with the user's own message when `[sessions] ask_first` is off.
pub const NO_QUIZ: &str = "Questions before starting are turned off: when it is work, do it without a quiz.";

/// What a message of a session is, for its note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    /// The user's own words: the agent tells talk from work (`ask`: it may ask a quiz before work).
    Own { ask: bool },
    /// The user marked it as talk only.
    Talk,
    /// A step of a crew's plan or a phase of work in phases: work, and nobody answers.
    Work,
}

/// What CraftCrew tells an agent with one message of a session ([`session_note`]).
#[derive(Debug, Clone, Copy)]
pub struct Note<'a> {
    pub folder: &'a Path,
    /// The message's number in the session.
    pub n: usize,
    /// The apps the agent may use for it (a coordinator: the apps of the message).
    pub apps: &'a [CraftApp],
    /// Those of `apps` the conversation has not been told about: its instructions were written
    /// for the apps of the message it started with, so their notes ([`APP_NOTES`]) come now.
    pub new_apps: &'a [CraftApp],
    /// Who speaks the message's voice-overs ([`narrator_note`]); `None`: it has no narrator.
    pub narrator: Option<&'a str>,
    /// The permission mode of the message; `None`: not told (a coordinator works in no app).
    pub mode: Option<PermissionMode>,
    pub kind: MessageKind,
    /// It goes to a crew's coordinator.
    pub coordinator: bool,
    /// The files and folders the user attached (absolute).
    pub material: &'a [PathBuf],
    /// The session's journal, and the tasks whose entries the conversation knows already.
    pub journal: Option<&'a str>,
    pub known: &'a BTreeSet<String>,
}

/// The files of one attached folder listed in a note.
const NOTE_LISTED: usize = 25;

/// What goes under the prompt of every message of a session. A conversation keeps the instructions
/// it started with (the CLIs record them and take no new ones when it is resumed), so whatever
/// holds for one message only cannot be an instruction: its number, its apps and permission mode,
/// where its results go (`<app>/v<K>/`), what to know about an app the conversation has not had
/// before, a coordinator's apps by id, whether it is the user's own words (talk or work), talk
/// only, or work nobody waits on, who speaks its voice-overs, what the user attached, and the
/// journal's entries the conversation does not know yet.
pub fn session_note(note: &Note<'_>) -> String {
    let Note { folder, n, apps, coordinator, .. } = *note;
    let mut text = format!("{NOTE_HEAD}\n- This is message {n} of the session.");
    if let Some(mode) = note.mode {
        text.push_str(&format!(" Permission mode: {} ({mode}).", mode.label()));
    }
    text.push('\n');
    if !apps.is_empty() {
        let names: Vec<&str> = apps.iter().map(|a| a.display_name()).collect();
        let dirs: Vec<String> = apps.iter().map(|a| format!("`{}`", crate::layout::app_results_name(folder, n, *a))).collect();
        let (names, dirs) = (names.join(", "), dirs.join(", "));
        text.push_str(&if coordinator {
            // The plan names an app by its id, and the apps may differ from message to message.
            let ids: Vec<String> = apps.iter().map(|a| format!("{} (`{}`)", a.display_name(), a.as_str())).collect();
            format!(
                "- The apps of this message, each with the id a step's `app` takes: {}. Plan only for these, whatever an earlier \
                 message had. Their results of this message go in {dirs} of the session folder: name these in the steps.\n",
                ids.join(", ")
            )
        } else {
            format!(
                "- Apps you may use now: {names}. Results made in this message go in {dirs} of the session folder (each app's next \
                 version; the folders are there, and one left empty is removed).\n"
            )
        });
    }
    // What the instructions say only for the apps the conversation started with.
    for (app, about) in APP_NOTES.iter().filter(|(app, _)| !coordinator && note.new_apps.contains(app)) {
        text.push_str(&format!("- {} is new to this conversation. What to know about it: {about}\n", app.display_name()));
    }
    match note.kind {
        MessageKind::Own { ask } => {
            text.push_str(&format!("- {}\n", if coordinator { COORDINATOR_TALK_REMINDER } else { TALK_REMINDER }));
            if !ask {
                text.push_str(&format!("- {NO_QUIZ}\n"));
            }
        }
        MessageKind::Talk => text.push_str(&format!("- {TALK_ONLY}\n")),
        MessageKind::Work => text.push_str(&format!("- {WORK_ONLY}\n")),
    }
    if let Some(narrator) = note.narrator.filter(|_| !coordinator) {
        text.push_str(&format!("- {narrator}\n"));
    }
    if !note.material.is_empty() {
        text.push_str(
            "- The user attached these to the message. Read them and open them in the apps by their full paths; never change, move or delete them:\n",
        );
        for path in note.material {
            if path.is_dir() {
                let files: String = listing(path, NOTE_LISTED).lines().map(|l| format!("    {l}\n")).collect();
                text.push_str(&format!("  - the folder `{}`:\n{files}", path.display()));
            } else {
                let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                text.push_str(&format!("  - `{}` ({})\n", path.display(), human_size(size)));
            }
        }
    }
    if let Some(entries) = note.journal.and_then(|j| crate::journal::tail(j, note.known, crate::journal::TAIL_MAX)) {
        text.push_str(&format!("- Done in the session meanwhile (new entries of its journal, `{}`):\n\n{entries}\n", crate::journal::FILE));
    }
    text
}

/// The first line of what CraftCrew adds to a prompt, so the agent does not take it for the
/// user's words.
pub const NOTE_HEAD: &str = "CraftCrew's note on this message (not the user's words):";

/// `prompt` with CraftCrew's `note` under it.
pub fn with_note(prompt: &str, note: &str) -> String {
    format!("{}\n\n---\n{}", prompt.trim_end(), note.trim_end())
}

/// `template` with every `{name}` of `values` filled in, in one pass: what is filled in is never
/// read again, so a value that holds `{plan}` (a title, the user's comment) stays as it is. A
/// `{name}` that `values` does not have stays too.
pub fn fill(template: &str, values: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(rest.get(..open).unwrap_or_default());
        let after = rest.get(open + 1..).unwrap_or_default();
        let name = after.find('}').and_then(|close| after.get(..close));
        match name.and_then(|name| values.iter().find(|(key, _)| *key == name)) {
            Some((key, value)) => {
                out.push_str(value);
                rest = after.get(key.len() + 1..).unwrap_or_default();
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// At most `max` characters of `text`, marked when cut.
fn cut(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max { text.to_owned() } else { format!("{}…", text.chars().take(max).collect::<String>()) }
}

/// What the agent should know about saving and opening files in an app, where the usual
/// commands do not work under automation.
/// For the video and sound apps: how their long work (an export, a render, a bounce) is followed.
pub const APP_NOTES: &[(CraftApp, &str)] = &[
    (
        CraftApp::PhotoCraft,
        "Under automation PhotoCraft refuses commands that work with paths (`file.open`, `file.save`, `file.saveAs`, \
     `file.saveACopy`, `file.export.*`, `layer.exportAs`, `file.placeEmbedded`, `file.placeLinked`). Open with the `app_call` \
     method `app.open {\"path\": …}`, and save and export with `app.save {\"path\": …}` (format by extension: `.psd` and `.pcraft` keep the layers, `.png` and `.jpg` are \
     flattened; a JPEG's `quality` is 0–12, Photoshop's scale with 12 the best, not 0–100). To place an image into the \
     active document, call `transfer` with `from_file`, `to_app: \"photocraft\"` and `as: \"place\"` (one call, centred, a new layer). \
     By hand: `app.open` the image (it opens as a document of its own), copy it over with `layer.copyToDocument \
     {\"document\": <the target's index>, \"source\": <the opened image's index>, \"center\": true}` (or `\"at\": [x, y]`), \
     then close the opened image with `file.close {\"document\": <its index>, \"save\": \"discard\"}` (the file itself is \
     untouched; closing may ask for approval); `app_inspect` lists the open documents and their indexes. The official tools \
     `doc_place`, `doc_select`, `doc_close`, `doc_export_layers` and `doc_replace_smart_object`, and `format`, `quality` and \
     `index` of `doc_save` / `doc_export`, work only in a headless task, never with the window: use the methods above. \
     Keep every path in ~/CraftCrew; send to another app with the `transfer` tool.",
    ),
    (
        CraftApp::FilmCraft,
        "In FilmCraft an export, a render, proxies, scene detection and a model download are jobs: never send `wait: true`. \
     CraftCrew starts and follows `file.exportMedia`, `export.quick`, `export.queue.add`, `media.createProxies`, \
     `clip.sceneEditDetection` and `tts.render` itself: `app_execute` answers when the job has ended, with its result and the \
     finished file, for up to an hour. Any other job (`export.queue.start`, a model download), and one you start with \
     `wait: false` to work on meanwhile, answers at once with `{job, path}`: `app_wait` with `app: \"filmcraft\"` and the `job` \
     (or the `path`) waits for it. Progress is in `jobs.list` (`progress`, `etaSeconds`, `finished`, `result`); \
     `export.queue.list` shows only the export queue. When an answer says the job is still running (the hour, or the \
     `timeout_s` you gave `app_wait`, ended first), call `app_wait` again and never start the same export a second time; \
     `jobs.cancel` with the `job` stops it. A file that exists is not finished until its job is. An image sequence is \
     written as numbered files (`a000.png`, …): take `path` from the job's result.",
    ),
    (
        CraftApp::EffectCraft,
        "In EffectCraft `renderQueue.render` waits by default and a request to the app ends after 60 seconds, so CraftCrew \
     sends it with `wait: false` itself and follows the queue (never send `wait: true`): `app_execute` answers when nothing \
     renders any more, with the queue as it ended and every file complete, for up to an hour. With your own `wait: false` the \
     answer comes at once with the ids being rendered, and `app_wait` with `app: \"effectcraft\"` (and the output `path`) \
     waits for the render. Progress is in `renderQueue.list` (each item's status); tracking, stabilizing, Roto Brush and the \
     footage check are in `jobs.list` and in `track.status`, `warp.status`, `camera.solveStatus`, `roto.status` and \
     `objectMatte.status`. While a render runs a second one is refused, and edits made meanwhile are not in it. When an answer \
     says the render is still running (the hour, or the `timeout_s` you gave `app_wait`, ended first), call `app_wait` \
     again; `renderQueue.stop` stops it.",
    ),
    (
        CraftApp::SoundCraft,
        "SoundCraft has no jobs and no `wait`: `file.bounce_mix`, `file.bounce_stems` and `track.bounce` answer only when the \
     files are written, with the peak and the loudness in LUFS. A long bounce can outlast the app's reply limit (90 seconds): \
     CraftCrew then follows the file named in `path` until it stops growing and answers with its path and size, without the \
     peak and the loudness. When an answer is a timeout instead, the bounce is still running: do not bounce again; \
     `app_wait` with `app: \"soundcraft\"` and the `path` waits for the file. Bounce the exact range (`start`, `end`) the \
     video needs, and a new mix to a new file name.",
    ),
    (
        CraftApp::AniCraft,
        "AniCraft works without its window, in a session of its own for this task, starting with a new, empty document. Every \
     edit is a command: `app_commands` with a `filter` such as `tween` or `export` finds one, `app_execute` runs it, and \
     `anicraft__anicraft_run_script` runs several in order (`steps: [{\"command\": …, \"params\": {…}}]`). Frames in params are \
     0-based. Look at a frame with `app_screenshot` or `anicraft__anicraft_render {\"frame\": …, \"scale\": …}`, and at the \
     document with `app_inspect`. Save with `file.save_as {\"path\": …}` and export (`file.export_gif`, `file.export_video`, \
     `file.export_png_sequence`, `file.export_png`) with an absolute path to a new file name in this task's folder. The app \
     refuses to replace a file or to drop unsaved work until the params say `\"confirm\": true`: do not add it to get past a \
     refusal; write to a new file name instead, and confirm only what the user asked for.",
    ),
];

/// The agent's instructions for `task`, which may take `max_turns` turns.
pub fn instructions(task: &Task, workspace: &Path, max_turns: u32) -> String {
    let apps: Vec<&str> = task.apps.iter().map(|a| a.display_name()).collect();
    let dir = task_dir(task, workspace);
    // A session's conversation keeps these instructions for all its messages: what may change from
    // one message to the next (the apps, the mode, the material) comes with each ([`session_note`]).
    let session = task.crew_session.is_some();
    let apps = if session { "the ones CraftCrew's note on each message names".to_owned() } else { apps.join(", ") };
    let mode = if session {
        "the one CraftCrew's note on each message names".to_owned()
    } else {
        format!("{} ({})", task.permission.label(), task.permission)
    };
    let mut text = AGENT_PROMPT
        .replace("{apps}", &apps)
        .replace("{task_folder}", &dir.display().to_string())
        .replace("{exchange}", &exchange_dir(task, workspace).display().to_string())
        .replace("{mode}", &mode)
        .replace("{max_turns}", &max_turns.to_string());
    let notes: Vec<&str> = APP_NOTES.iter().filter(|(app, _)| task.apps.contains(app)).map(|(_, note)| *note).collect();
    if !notes.is_empty() {
        text.push_str("\n## Notes for the apps\n\n");
        for note in notes {
            text.push_str(&format!("- {note}\n"));
        }
    }
    let folders = if session { Vec::new() } else { material_folders(task, workspace) };
    if !folders.is_empty() {
        text.push_str(MATERIAL_PROMPT);
        for folder in &folders {
            text.push_str(&format!("\n### `{}`\n\n", folder.display()));
            text.push_str(&listing(folder, MATERIAL_LISTED));
        }
    }
    if task.headless {
        let inputs: Vec<String> = std::fs::read_dir(&dir)
            .map(|r| r.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_file()).map(|p| format!("`{}`", p.display())).collect())
            .unwrap_or_default();
        let inputs = if inputs.is_empty() { "none".to_owned() } else { inputs.join(", ") };
        text.push_str(&HEADLESS_PROMPT.replace("{task_folder}", &dir.display().to_string()).replace("{inputs}", &inputs));
    }
    text
}

/// The instructions of the agent that plans work in phases: no app; the `apps` the phases may use,
/// the session's folder, the material.
pub fn planner_instructions(task: &Task, workspace: &Path, apps: &[CraftApp], folder: &Path) -> String {
    let names: Vec<&str> = apps.iter().map(|a| a.display_name()).collect();
    let ids: Vec<&str> = apps.iter().map(|a| a.as_str()).collect();
    let mut text = PLANNER_PROMPT
        .replace("{apps}", &names.join(", "))
        .replace("{app_ids}", &ids.join(", "))
        .replace("{folder}", &folder.display().to_string())
        .replace("{min_phases}", &craftcrew_proto::phases::MIN_PHASES.to_string())
        .replace("{max_phases}", &craftcrew_proto::phases::MAX_PHASES.to_string());
    let folders = material_folders(task, workspace);
    if !folders.is_empty() {
        text.push_str(MATERIAL_PROMPT);
        for folder in &folders {
            text.push_str(&format!("\n### `{}`\n\n", folder.display()));
            text.push_str(&listing(folder, MATERIAL_LISTED));
        }
    }
    text
}

/// Who speaks the voice-overs of one message of a session (the hub's `narrate`), for its note
/// ([`Note::narrator`]): the user may change the narrator between two messages, so it is told with
/// each and is not an instruction of the conversation. `voice` and `language` are the user's
/// choice for the session; without one the agent picks it for the video. `fallback` says who
/// speaks when no voice is passed.
pub fn narrator_note(provider: craftcrew_proto::TtsProvider, voice: Option<&str>, language: Option<&str>, fallback: &str) -> String {
    let language = match language {
        Some(l) => format!("{l}, the user's choice for this session."),
        None => "the one the voice-over is in: the language the user asks for, otherwise the one they write in. Pass it as \
                 language to narration_voices and narrate (Edge: a locale such as sr-RS or en-US; ElevenLabs: a code such as sr or en)."
            .to_owned(),
    };
    let voice = match voice {
        Some(v) => format!("{v}, the user's choice: use it (another voice only for a second speaker or a quote)."),
        None => format!(
            "choose the one that fits this video best: narration_voices with the language lists them with gender and description. \
             Match the brand, the audience and the tone, keep one voice for the whole video and pass it as voice on every clip. \
             Without voice, {fallback} speaks."
        ),
    };
    format!(
        "The narrator of this message is {}. Use narrate only when the user asks for a voice-over or narration, never on your own. \
         Language: {language} Voice: {voice}",
        provider.display_name()
    )
}

/// Where a task finds its material (folders and files): the paths themselves, or for a headless
/// task (whose apps see only its folder) their copies in `<task folder>/material/`.
pub fn material_folders(task: &Task, workspace: &Path) -> Vec<PathBuf> {
    if !task.headless {
        return task.folders.clone();
    }
    let dir = task_dir(task, workspace).join("material");
    task.folders.iter().filter_map(|f| f.file_name()).map(|name| dir.join(name)).collect()
}

/// The folders the agent may read for `material`: each folder, and the folder of each file.
pub fn material_dirs(material: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for path in material {
        let dir = if path.is_file() { path.parent().map_or_else(|| path.clone(), Path::to_path_buf) } else { path.clone() };
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

/// Files listed per material folder in the instructions.
pub const MATERIAL_LISTED: usize = 80;

/// Added when a task has material.
pub const MATERIAL_PROMPT: &str = "
## Material

The user marked these files and folders as the material to work from. Open the files from here in
the apps (give their full paths), but never change, move or delete them: save every result in the
task folder (or the exchange folder when another app needs it). What is in each folder now:
";

/// The files under `folder` (hidden ones left out), at most `max`, with their sizes; then how many
/// more there are. A file: its size.
pub fn listing(folder: &Path, max: usize) -> String {
    if folder.is_file() {
        let size = std::fs::metadata(folder).map(|m| m.len()).unwrap_or(0);
        return format!("A file ({})\n", human_size(size));
    }
    let mut files = Vec::new();
    let mut stack = vec![folder.to_owned()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).filter(|e| !e.file_name().to_string_lossy().starts_with('.')).collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for e in entries.iter().rev() {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
            }
        }
        for e in entries {
            let path = e.path();
            if path.is_file() {
                let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                files.push((path.strip_prefix(folder).unwrap_or(&path).display().to_string(), size));
            }
        }
    }
    if files.is_empty() {
        return "(empty)\n".to_owned();
    }
    let mut out: String = files.iter().take(max).map(|(name, size)| format!("- `{name}` ({})\n", human_size(*size))).collect();
    if files.len() > max {
        out.push_str(&format!("- … and {} more files\n", files.len() - max));
    }
    out
}

fn human_size(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / f64::from(1u32 << 30)),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / f64::from(1u32 << 20)),
        b if b >= 1 << 10 => format!("{:.0} KB", b as f64 / 1024.0),
        b => format!("{b} B"),
    }
}

/// Added for a headless task (`craftcrew run --agent both`, a recipe's `headless` step).
pub const HEADLESS_PROMPT: &str = "

## Headless session

The apps have no window here: each runs in its own headless session of the official CLI, apart from
the user's open documents, and sees only this task's folder (`{task_folder}`). You work on copies
in that folder (input files: {inputs}): open them with the app's tools, do the task and export the
result into the same folder as `result.<format>`. Take screenshots with `app_screenshot`.
";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::temp_db;

    fn spec(mode: RunMode, apps: &[CraftApp], agent: AgentKind) -> TaskSpec {
        TaskSpec {
            mode,
            apps: apps.to_vec(),
            agent,
            prompt: "Draw a logo".into(),
            permission: None,
            max_turns: Some(12),
            model: Some(AgentValue::One("sonnet".into())),
            effort: None,
            batch_id: None,
            parent: None,
            step_permission: None,
            both: false,
            headless: false,
            input: None,
            folders: Vec::new(),
        }
    }

    #[test]
    fn the_question_sections_teach_the_block_the_window_reads() {
        for coordinator in [false, true] {
            let ask = questions_section(true, coordinator);
            let q = craftcrew_proto::questions::parse(ask).unwrap_or_else(|| panic!("the example must parse: {ask}"));
            assert!(q.questions.len() >= 2, "{q:?}");
            assert!(questions_section(false, coordinator).contains("## No questions"));
        }
        assert!(ASK_FIRST.contains("Ask once per request"));
    }

    #[test]
    fn every_message_of_a_session_comes_with_its_note() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = Path::new("/Users/ana/CraftCrew/sessions/s1");
        let mut m1 = task("m1", Claude, &[PhotoCraft], 0);
        m1.state = TaskState::Done;
        m1.final_text = Some("A poster.".into());
        let mut m2 = task("m2", Codex, &[VectorCraft], 1);
        m2.prompt = "A logo".into();
        m2.state = TaskState::Done;
        m2.final_text = Some("The logo is in vectorcraft/v1/logo.svg.".into());
        let mut journal = String::from("# Session journal\n");
        for (n, t) in [(1, &m1), (2, &m2)] {
            journal.push('\n');
            journal.push_str(&crate::journal::entry(n, t, "16.10. 20:00", &[]));
        }
        // The PhotoCraft agent's third message: it knows m1, not what the other agent did.
        let known: BTreeSet<String> = ["m1".to_owned(), "m3".to_owned()].into();
        let base = Note {
            folder,
            n: 3,
            apps: &[PhotoCraft],
            new_apps: &[],
            narrator: None,
            mode: Some(PermissionMode::Standard),
            kind: MessageKind::Own { ask: true },
            coordinator: false,
            material: &[],
            journal: Some(&journal),
            known: &known,
        };
        let note = session_note(&base);
        assert!(note.starts_with("CraftCrew's note on this message (not the user's words):\n- This is message 3 of the session."), "{note}");
        assert!(note.contains("Permission mode: Standard (standard)."), "{note}");
        assert!(note.contains("Apps you may use now: PhotoCraft. Results made in this message go in `photocraft/v1`"), "{note}");
        assert!(note.contains(TALK_REMINDER) && note.contains("```craftcrew-proposal") && !note.contains(NO_QUIZ), "{note}");
        assert!(note.contains("Done in the session meanwhile") && note.contains("<!-- craftcrew task m2 -->"), "{note}");
        assert!(!note.contains("<!-- craftcrew task m1 -->") && !note.contains("attached"), "{note}");
        assert!(!note.contains("new to this conversation") && !note.contains("narrator"), "{note}");
        // An app the conversation has not had before: what its instructions would have said of it.
        let about = APP_NOTES.iter().find(|(app, _)| *app == PhotoCraft).map(|(_, about)| *about).unwrap();
        let new = session_note(&Note { apps: &[VectorCraft, PhotoCraft], new_apps: &[PhotoCraft], ..base });
        assert!(new.contains(&format!("- PhotoCraft is new to this conversation. What to know about it: {about}\n")), "{new}");
        assert!(!new.contains("VectorCraft is new"), "{new}");
        // An app with nothing to know about it has no line.
        assert!(!session_note(&Note { apps: &[VectorCraft], new_apps: &[VectorCraft], ..base }).contains("is new to this conversation"));
        // Who speaks this message's voice-overs.
        let voice = narrator_note(craftcrew_proto::TtsProvider::Edge, Some("bs-BA-VesnaNeural"), Some("bs-BA"), "bs-BA-VesnaNeural");
        let spoken = session_note(&Note { narrator: Some(&voice), ..base });
        assert!(spoken.contains(&format!("- {voice}\n")) && spoken.find(&voice) < spoken.find("Done in the session meanwhile"), "{spoken}");
        // Questions turned off; talk only; a step of a crew that knows everything.
        assert!(session_note(&Note { kind: MessageKind::Own { ask: false }, ..base }).contains(NO_QUIZ));
        let talk = session_note(&Note { kind: MessageKind::Talk, ..base });
        assert!(talk.contains(TALK_ONLY) && !talk.contains(TALK_REMINDER), "{talk}");
        let all: BTreeSet<String> = ["m1", "m2", "m3"].iter().map(|s| (*s).to_owned()).collect();
        let step = session_note(&Note { kind: MessageKind::Work, mode: Some(PermissionMode::Read), known: &all, ..base });
        assert!(step.contains(WORK_ONLY) && !step.contains("Talk or work") && !step.contains("journal"), "{step}");
        // What the user attached: a file with its size, a folder with its files.
        let shots = tmp.path().join("shots");
        std::fs::create_dir_all(&shots).unwrap();
        std::fs::write(shots.join("a.jpg"), vec![0u8; 2048]).unwrap();
        let logo = tmp.path().join("logo.svg");
        std::fs::write(&logo, "<svg/>").unwrap();
        let material = [logo.clone(), shots.clone()];
        let with = session_note(&Note { material: &material, known: &all, ..base });
        assert!(with.contains(&format!("  - `{}` (6 B)\n", logo.display())), "{with}");
        assert!(with.contains(&format!("  - the folder `{}`:\n    - `a.jpg` (2 KB)\n", shots.display())), "{with}");
        // The coordinator: the apps of the message and where their results go; no mode of its own.
        let coordinator = session_note(&Note {
            apps: &[VectorCraft, PhotoCraft],
            new_apps: &[PhotoCraft],
            narrator: Some(&voice),
            mode: None,
            coordinator: true,
            journal: None,
            known: &all,
            ..base
        });
        assert!(
            coordinator.contains(
                "The apps of this message, each with the id a step's `app` takes: VectorCraft (`vectorcraft`), PhotoCraft (`photocraft`). Plan \
                 only for these, whatever an earlier message had. Their results of this message go in `vectorcraft/v1`, `photocraft/v1`"
            ),
            "{coordinator}"
        );
        // It works in no app and speaks nothing: no app's note and no narrator.
        assert!(!coordinator.contains("new to this conversation") && !coordinator.contains("narrator"), "{coordinator}");
        assert!(coordinator.contains(COORDINATOR_TALK_REMINDER) && !coordinator.contains("Permission mode"), "{coordinator}");
        assert_eq!(with_note("Make it red \n", "CraftCrew's note\n"), "Make it red\n\n---\nCraftCrew's note");
    }

    #[test]
    fn a_template_is_filled_in_one_pass() {
        let text = fill(
            "Phase {n} of {total}: {title}. {unknown} {\"json\": 1} {plan}",
            &[("n", "2".into()), ("total", "4".into()), ("title", "The {plan} of {n}".into()), ("plan", "P".into())],
        );
        assert_eq!(text, "Phase 2 of 4: The {plan} of {n}. {unknown} {\"json\": 1} P");
        assert_eq!(fill("no braces", &[]), "no braces");
        assert_eq!(fill("open { only", &[("only", "x".into())]), "open { only");
    }

    #[test]
    fn the_talk_sections_teach_the_block_the_window_reads() {
        for coordinator in [false, true] {
            let talk = talk_section(coordinator);
            assert!(talk.contains("## Talk or work") && talk.contains("**Not sure.**"), "{talk}");
            let p = craftcrew_proto::proposal::parse(talk).unwrap_or_else(|| panic!("the example must parse: {talk}"));
            assert!(p.work.contains("if they say go"), "{p:?}");
            // The example is a proposal, not a quiz and not a plan of steps.
            assert!(craftcrew_proto::questions::parse(talk).is_none());
            assert!(craftcrew_proto::proposal::is_talk(talk));
        }
        assert!(TALK_OR_WORK.contains("in the language they write to you in"));
        assert!(COORDINATOR_TALK_OR_WORK.contains("no ```json block and no steps"));
    }

    #[test]
    fn the_narrator_of_a_message() {
        let chosen = narrator_note(craftcrew_proto::TtsProvider::Edge, Some("bs-BA-VesnaNeural"), Some("bs-BA"), "bs-BA-VesnaNeural");
        assert_eq!(
            chosen,
            "The narrator of this message is Edge TTS. Use narrate only when the user asks for a voice-over or narration, never on your own. \
             Language: bs-BA, the user's choice for this session. \
             Voice: bs-BA-VesnaNeural, the user's choice: use it (another voice only for a second speaker or a quote)."
        );
        // Nothing chosen: the agent picks the language and the voice, the settings' voice is the fallback.
        let open = narrator_note(craftcrew_proto::TtsProvider::ElevenLabs, None, None, "Rachel (21m00Tcm4TlvDq8ikWAM)");
        assert!(open.starts_with("The narrator of this message is ElevenLabs."), "{open}");
        assert!(open.contains("Language: the one the voice-over is in"), "{open}");
        assert!(open.contains("Voice: choose the one that fits this video best"), "{open}");
        assert!(open.contains("Without voice, Rachel (21m00Tcm4TlvDq8ikWAM) speaks."), "{open}");
    }

    #[test]
    fn per_app_and_single() {
        let (_tmp, db) = temp_db();
        let config = Config::default();
        db.with(|c| {
            let per_app = enqueue(c, &spec(RunMode::PerApp, &[CraftApp::VectorCraft, CraftApp::PhotoCraft], AgentKind::Claude), &config).unwrap();
            assert_eq!(per_app.len(), 2);
            assert_eq!(per_app.iter().map(|t| t.apps.clone()).collect::<Vec<_>>(), [vec![CraftApp::VectorCraft], vec![CraftApp::PhotoCraft]]);
            assert!(per_app[0].batch_id.is_some() && per_app[0].batch_id == per_app[1].batch_id);
            assert!(per_app.iter().all(|t| t.state == TaskState::Queued && t.model.as_deref() == Some("sonnet") && t.max_turns == Some(12)));
            assert_eq!(per_app[0].permission_source.as_deref(), Some("global"));
            let single = enqueue(
                c,
                &TaskSpec {
                    permission: Some(PermissionMode::Dangerous),
                    ..spec(RunMode::Single, &[CraftApp::VectorCraft, CraftApp::PhotoCraft], AgentKind::Codex)
                },
                &config,
            )
            .unwrap();
            assert_eq!(single.len(), 1);
            assert_eq!((single[0].permission, single[0].permission_source.as_deref()), (PermissionMode::Dangerous, Some("explicit")));
            assert_eq!(single[0].batch_id, None);
            assert!(
                enqueue(c, &TaskSpec { prompt: " ".into(), ..spec(RunMode::Single, &[CraftApp::VectorCraft], AgentKind::Codex) }, &config).is_err()
            );
            assert!(enqueue(c, &spec(RunMode::Single, &[], AgentKind::Codex), &config).is_err());
            Ok(())
        })
        .unwrap();
    }

    fn per_agent(pairs: &[(AgentKind, &str)]) -> Option<AgentValue> {
        Some(AgentValue::PerAgent(pairs.iter().map(|(a, v)| (*a, (*v).to_owned())).collect()))
    }

    #[test]
    fn both_agents_each_get_their_own_model_and_effort() {
        let (_tmp, db) = temp_db();
        let config = Config::default();
        db.with(|c| {
            let both = TaskSpec {
                both: true,
                model: per_agent(&[(AgentKind::Claude, "opus"), (AgentKind::Codex, "gpt-6-sol")]),
                effort: per_agent(&[(AgentKind::Codex, "high")]),
                ..spec(RunMode::Single, &[CraftApp::VectorCraft], AgentKind::Claude)
            };
            let tasks = enqueue(c, &both, &config).unwrap();
            let got: Vec<_> = tasks.iter().map(|t| (t.agent, t.model.as_deref(), t.effort.as_deref())).collect();
            assert_eq!(got, [(Some(AgentKind::Claude), Some("opus"), None), (Some(AgentKind::Codex), Some("gpt-6-sol"), Some("high"))]);
            // One model for both is refused, with what to do.
            let bare = TaskSpec { model: Some(AgentValue::One("opus".into())), ..both.clone() };
            let e = enqueue(c, &bare, &config).unwrap_err();
            assert!(e.starts_with("with --agent both, give each agent its own: --model claude=… --model codex=…"), "{e}");
            let bare = TaskSpec { model: None, effort: Some(AgentValue::One("high".into())), ..both.clone() };
            assert!(enqueue(c, &bare, &config).unwrap_err().contains("--effort claude=…"));
            // `<agent>=…` must name the task's agent.
            let wrong = TaskSpec {
                model: per_agent(&[(AgentKind::Codex, "gpt-6-sol")]),
                ..spec(RunMode::Single, &[CraftApp::VectorCraft], AgentKind::Claude)
            };
            assert_eq!(enqueue(c, &wrong, &config).unwrap_err(), "--model codex=… names codex, but the task's agent is claude");
            let right = TaskSpec { model: per_agent(&[(AgentKind::Claude, "opus")]), ..wrong };
            assert_eq!(enqueue(c, &right, &config).unwrap()[0].model.as_deref(), Some("opus"));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn the_task_s_choice_then_the_agent_s_defaults_then_nothing() {
        let mut config = Config::default();
        let mut t = task("a", AgentKind::Codex, &[CraftApp::VectorCraft], 0);
        assert_eq!(agent_choice(&t, &config), (None, None), "no flag: the CLI's own");
        config.agents.codex = crate::config::AgentDefaults { model: "gpt-6-sol".into(), effort: " high ".into() };
        config.agents.claude.effort = "max".into();
        assert_eq!(agent_choice(&t, &config), (Some("gpt-6-sol".into()), Some("high".into())));
        t.effort = Some("low".into());
        assert_eq!(agent_choice(&t, &config), (Some("gpt-6-sol".into()), Some("low".into())), "the task's own first");
        t.model = Some("gpt-5.6-luna".into());
        assert_eq!(agent_choice(&t, &config).0.as_deref(), Some("gpt-5.6-luna"));
    }

    fn task(id: &str, agent: AgentKind, apps: &[CraftApp], created_at: i64) -> Task {
        Task {
            id: id.into(),
            batch_id: None,
            kind: TaskKind::Agent,
            mode: None,
            apps: apps.to_vec(),
            agent: Some(agent),
            permission: PermissionMode::Standard,
            permission_source: None,
            prompt: String::new(),
            state: TaskState::Queued,
            session_id: None,
            workdir: None,
            parent_task_id: None,
            created_at,
            started_at: None,
            finished_at: None,
            final_text: None,
            error: None,
            usage: None,
            model: None,
            effort: None,
            max_turns: None,
            headless: false,
            folders: Vec::new(),
            crew_session: None,
            fresh_reason: None,
            crew_role: None,
            crew_step: None,
            crew_json: None,
            lane: None,
            intent: None,
            phase: None,
            template: None,
            end_reason: None,
            auto_continued: 0,
        }
    }

    use AgentKind::{Claude, Codex};
    use CraftApp::{PhotoCraft, VectorCraft};

    const LIMITS: Limits = Limits { global: 3, per_app: 1, claude: 2, codex: 2, gemini: 2 };

    #[test]
    fn one_task_per_app() {
        let a = task("a", Claude, &[VectorCraft], 1);
        let b = task("b", Codex, &[VectorCraft], 2);
        let c = task("c", Codex, &[PhotoCraft], 3);
        assert_eq!(pick(&[&a, &b, &c], &[], LIMITS, &|_| false), ["a", "c"], "b waits for VectorCraft");
        assert_eq!(pick(&[&b, &c], &[&a], LIMITS, &|_| false), ["c"]);
        // Oldest first, whatever the order given.
        assert_eq!(pick(&[&c, &b], &[], LIMITS, &|_| false), ["b", "c"]);
        // A task with two apps needs both free.
        let both = task("d", Claude, &[VectorCraft, PhotoCraft], 0);
        assert_eq!(pick(&[&both], &[&c], LIMITS, &|_| false), Vec::<String>::new());
    }

    #[test]
    fn headless_tasks_share_an_app() {
        // Each in its own headless session: no window to share.
        let mut a = task("a", Claude, &[VectorCraft], 1);
        let mut b = task("b", Codex, &[VectorCraft], 2);
        a.headless = true;
        b.headless = true;
        assert_eq!(pick(&[&a, &b], &[], LIMITS, &|_| false), ["a", "b"]);
        // And they leave the window to a task that needs it.
        let w2 = task("w2", Codex, &[VectorCraft], 3);
        assert_eq!(pick(&[&w2], &[&a], LIMITS, &|_| false), ["w2"]);
    }

    #[test]
    fn both_agents_headless() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let two = TaskSpec { both: true, model: None, ..spec(RunMode::Single, &[CraftApp::VectorCraft], AgentKind::Codex) };
            let tasks = enqueue(c, &two, &Config::default()).unwrap();
            assert_eq!(tasks.iter().map(|t| t.agent).collect::<Vec<_>>(), [Some(AgentKind::Claude), Some(AgentKind::Codex)]);
            assert!(tasks.iter().all(|t| t.headless && t.apps == [CraftApp::VectorCraft]));
            assert!(tasks[0].batch_id.is_some() && tasks[0].batch_id == tasks[1].batch_id);
            // Not both: one task, in the window.
            let one = enqueue(c, &spec(RunMode::Single, &[CraftApp::VectorCraft], AgentKind::Codex), &Config::default()).unwrap();
            assert_eq!(one.len(), 1);
            assert!(!one[0].headless);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn global_and_per_agent() {
        let apps = [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft, CraftApp::DesignCraft];
        let tasks: Vec<Task> = apps.iter().enumerate().map(|(i, app)| task(&format!("t{i}"), Claude, &[*app], i as i64)).collect();
        let refs: Vec<&Task> = tasks.iter().collect();
        assert_eq!(pick(&refs, &[], LIMITS, &|_| false), ["t0", "t1"], "two Claude at most");
        assert_eq!(pick(&refs, &[], Limits { claude: 9, ..LIMITS }, &|_| false), ["t0", "t1", "t2"], "three in all");
        let running = task("r", Codex, &[CraftApp::FilmCraft], 0);
        assert_eq!(pick(&refs, &[&running], Limits { claude: 9, ..LIMITS }, &|_| false), ["t0", "t1"]);
    }

    #[test]
    fn a_limited_agent_waits_and_the_other_goes_on() {
        let a = task("a", Claude, &[VectorCraft], 1);
        let b = task("b", Codex, &[PhotoCraft], 2);
        assert_eq!(pick(&[&a, &b], &[], LIMITS, &|agent| agent == Claude), ["b"]);
    }

    #[test]
    fn a_waiting_task_says_what_holds_it() {
        use craftcrew_proto::progress::Waits;
        let free = |_: AgentKind| None;
        let a = task("a", Claude, &[VectorCraft], 1);
        let b = task("b", Codex, &[VectorCraft, PhotoCraft], 2);
        // Nothing runs: nothing holds it.
        assert_eq!(held_by(&b, &[], LIMITS, &free), None);
        // Its app is busy: which one, and with which task.
        assert_eq!(held_by(&b, &[&a], LIMITS, &free), Some(Waits::App { app: VectorCraft, by: Some("a".into()) }));
        // A headless task takes no window, and waits for none.
        let mut copy = task("h", Claude, &[VectorCraft], 0);
        copy.headless = true;
        assert_eq!(held_by(&b, &[&copy], LIMITS, &free), None);
        assert_eq!(held_by(&copy, &[&a], LIMITS, &free), None);
        // Its agent runs as many as it may; then the queue as a whole.
        let c = task("c", Claude, &[PhotoCraft], 3);
        let d = task("d", Claude, &[CraftApp::LightCraft], 4);
        let e = task("e", Claude, &[CraftApp::DesignCraft], 5);
        assert_eq!(held_by(&e, &[&a, &c], LIMITS, &free), Some(Waits::Agent { agent: Claude }));
        let other = task("o", Codex, &[CraftApp::FilmCraft], 6);
        assert_eq!(held_by(&other, &[&a, &c, &d], Limits { claude: 9, ..LIMITS }, &free), Some(Waits::Queue));
        // The agent's limit comes before all: nothing of it starts until it resets.
        let limited = |agent: AgentKind| (agent == Claude).then_some(1_700_000_000_000);
        assert_eq!(held_by(&e, &[&a], LIMITS, &limited), Some(Waits::Limit { agent: Claude, until: Some(1_700_000_000_000) }));
        let mut waiting = task("l", Codex, &[PhotoCraft], 7);
        waiting.state = TaskState::Limited;
        assert_eq!(held_by(&waiting, &[], LIMITS, &limited), Some(Waits::Limit { agent: Codex, until: None }));
    }

    #[test]
    fn headless_instructions_name_the_copies() {
        let tmp = tempfile::tempdir().unwrap();
        let mut t = task("h1", Claude, &[VectorCraft], 0);
        t.headless = true;
        let dir = tmp.path().join("tasks/h1");
        std::fs::create_dir_all(dir.join("screenshots")).unwrap();
        std::fs::write(dir.join("logo.svg"), "<svg/>").unwrap();
        let text = instructions(&t, tmp.path(), 40);
        assert!(text.contains("## Headless session"), "{text}");
        assert!(text.contains(&format!("input files: `{}`", dir.join("logo.svg").display())), "{text}");
        assert!(text.contains("`result.<format>`"));
        t.headless = false;
        assert!(!instructions(&t, tmp.path(), 40).contains("Headless"));
    }

    #[test]
    fn material_is_listed_for_the_agent() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join("Concert");
        std::fs::create_dir_all(folder.join("b")).unwrap();
        for n in 0..5 {
            std::fs::write(folder.join(format!("a{n}.jpg")), vec![0u8; 2048]).unwrap();
        }
        std::fs::write(folder.join("b/big.tif"), vec![0u8; 3 << 20]).unwrap();
        std::fs::write(folder.join(".hidden"), "x").unwrap();
        assert_eq!(listing(&folder, 3), "- `a0.jpg` (2 KB)\n- `a1.jpg` (2 KB)\n- `a2.jpg` (2 KB)\n- … and 3 more files\n");
        assert!(listing(&folder, 10).contains("- `b/big.tif` (3.0 MB)\n"));
        assert_eq!(listing(&tmp.path().join("empty"), 10), "(empty)\n");
        let mut t = task("m1", Claude, &[VectorCraft], 0);
        t.folders = vec![folder.clone()];
        let text = instructions(&t, tmp.path(), 40);
        assert!(text.contains("## Material") && text.contains(&format!("### `{}`", folder.display())), "{text}");
        // Headless: the copies in the task folder.
        t.headless = true;
        assert_eq!(material_folders(&t, tmp.path()), [tmp.path().join("tasks/m1/material/Concert")]);
        // A file: its size, and the agent reads its folder.
        let file = folder.join("a0.jpg");
        assert_eq!(listing(&file, 10), "A file (2 KB)\n");
        assert_eq!(material_dirs(&[file, folder.clone(), folder.join("a1.jpg")]), [folder]);
    }

    /// The video and sound apps: each gets its own note on long work, and only where it is used.
    #[test]
    fn notes_for_the_video_and_sound_apps() {
        use CraftApp::{EffectCraft, FilmCraft, SoundCraft};
        let note = |app: CraftApp| {
            let notes: Vec<&str> = APP_NOTES.iter().filter(|(a, _)| *a == app).map(|(_, n)| *n).collect();
            assert_eq!(notes.len(), 1, "{app}: one note");
            notes[0]
        };
        let (film, effect, sound) = (note(FilmCraft), note(EffectCraft), note(SoundCraft));
        for (app, text) in [("filmcraft", film), ("effectcraft", effect), ("soundcraft", sound)] {
            // CraftCrew follows the long work; the agent waits with `app_wait` and never starts it twice.
            assert!(text.contains(&format!("`app_wait` with `app: \"{app}\"`")), "{text}");
            assert!(text.contains("still run") && text.contains("again"), "{app}: what to do when the wait ends first: {text}");
            // `wait: true` is named only to forbid it.
            for (at, _) in text.match_indices("`wait: true`") {
                assert!(text[..at].ends_with("never send ") || text[..at].ends_with("never with "), "{app}: {text}");
            }
            assert!(!text.contains("  "), "{app}: the line breaks of the source are not in the text: {text:?}");
        }
        // Where the progress is read, per app.
        assert!(film.contains("never send `wait: true`") && film.contains("`jobs.list`") && film.contains("`jobs.cancel`"), "{film}");
        assert!(effect.contains("`wait: false`") && effect.contains("`renderQueue.list`") && effect.contains("`renderQueue.stop`"), "{effect}");
        assert!(sound.contains("no jobs and no `wait`") && sound.contains("`file.bounce_mix`"), "{sound}");

        let mut t = task("abc123", Claude, &[FilmCraft, SoundCraft], 0);
        let text = instructions(&t, Path::new("/Users/ana/CraftCrew"), 40);
        let notes = text.split_once("## Notes for the apps").map(|(_, n)| n).unwrap_or_default();
        assert!(notes.contains(&format!("- {film}\n")) && notes.contains(&format!("- {sound}\n")), "{text}");
        assert!(!notes.contains("renderQueue.render") && !notes.contains("PhotoCraft refuses"), "only the apps of the task: {notes}");
        t.apps = vec![EffectCraft];
        let text = instructions(&t, Path::new("/Users/ana/CraftCrew"), 40);
        assert!(text.contains(&format!("- {effect}\n")) && !text.contains("file.bounce_mix") && !text.contains("jobs.cancel"), "{text}");
    }

    /// What AniCraft's note must keep saying: the tools by the names a task has them under, and
    /// not to confirm a way past the app's own refusal.
    #[test]
    fn the_anicraft_note() {
        let note = APP_NOTES.iter().find(|(app, _)| *app == CraftApp::AniCraft).map(|(_, note)| *note).unwrap();
        // The names the agent has in a task: CraftCrew's own tools, and the app's two under its prefix.
        for part in
            ["`app_commands`", "`app_execute`", "`app_screenshot`", "`app_inspect`", "`anicraft__anicraft_run_script`", "`anicraft__anicraft_render"]
        {
            assert!(note.contains(part), "{part}: {note}");
        }
        assert!(note.contains("0-based") && note.contains("\"confirm\": true") && note.contains("new file name"), "{note}");
    }

    /// What PhotoCraft's note must keep saying: the way to place that works under automation, the
    /// JPEG quality scale, and the official tools that need a headless task.
    #[test]
    fn the_photocraft_note() {
        let note = APP_NOTES.iter().find(|(app, _)| *app == PhotoCraft).map(|(_, note)| *note).unwrap();
        for part in ["`app.open`", "`layer.copyToDocument", "\"center\": true", "`file.close {", "\"save\": \"discard\"", "`app_inspect`"] {
            assert!(note.contains(part), "the placing recipe lacks {part}: {note}");
        }
        assert!(note.contains("`quality` is 0–12") && note.contains("not 0–100"), "{note}");
        assert!(note.contains("`file.placeEmbedded`") && note.contains("refuses"), "{note}");
        for tool in ["`doc_place`", "`doc_select`", "`doc_close`", "`doc_export_layers`", "`doc_replace_smart_object`"] {
            assert!(note.contains(tool), "{tool}: {note}");
        }
        assert!(note.contains("only in a headless task"), "{note}");
    }

    #[test]
    fn the_instructions() {
        let mut t = task("abc123", Claude, &[VectorCraft, PhotoCraft], 0);
        t.permission = PermissionMode::Dangerous;
        let text = instructions(&t, Path::new("/Users/ana/CraftCrew"), 40);
        assert!(text.contains("ArtCraft apps\n(VectorCraft, PhotoCraft) through the tools of the MCP server `craftcrew`"), "{text}");
        // Video with FFmpeg (the full build), pictures with the image tool, never a slideshow in an app.
        assert!(text.contains("**Video: FFmpeg, never a slideshow in an app.**") && text.contains("`ffmpeg-full`"), "{text}");
        assert!(text.contains("**Pictures made from a description: `generate_image`**"), "{text}");
        assert!(text.contains("`apps_list`, then `app_commands`"));
        assert!(text.contains("you need with `filter`") && text.contains("The `transfer` tool moves a file"), "{text}");
        assert!(text.contains("You have at most 40 turns"), "{text}");
        // PhotoCraft's own way of saving, only where PhotoCraft is.
        assert!(text.contains("## Notes for the apps") && text.contains("`app.save {\"path\": …}`"), "{text}");
        t.apps = vec![VectorCraft];
        assert!(!instructions(&t, Path::new("/Users/ana/CraftCrew"), 40).contains("Notes for the apps"));
        assert!(text.contains("`app_screenshot`"));
        assert!(text.contains("Do not quit the apps and do not close documents without saving"));
        assert!(text.contains("`/Users/ana/CraftCrew/tasks/abc123`"));
        assert!(text.contains("`/Users/ana/CraftCrew/exchange`"));
        assert!(text.contains("Dangerously skip permissions (dangerous)"));
        assert!(text.contains("short summary for the user, in the language they write to you in"));
        for placeholder in ["{apps}", "{task_folder}", "{exchange}", "{mode}", "{max_turns}"] {
            assert!(!text.contains(placeholder), "{placeholder} filled: {text}");
        }
        assert!(text.contains("Use only the apps this task needs"), "{text}");
    }

    /// `text` with every run of white space as one space: a prompt is wrapped, a rule is not.
    fn flat(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Minutes of export and a few dozen turns: every agent is told how long work is done, and
    /// whoever sizes the work (the coordinator's steps, the planner's phases) how much fits.
    #[test]
    fn the_prompts_teach_long_work_and_the_budget() {
        let t = task("abc123", Claude, &[CraftApp::FilmCraft], 0);
        let text = instructions(&t, Path::new("/Users/ana/CraftCrew"), 40);
        let long = text.split("## Long work").nth(1).and_then(|rest| rest.split("\n## ").next()).map(flat);
        let long = long.unwrap_or_else(|| panic!("no Long work: {text}"));
        assert!(long.contains("You have at most 40 turns"), "{long}");
        // The hub follows the job; the file is checked; many files in few calls; saved in time.
        for rule in [
            "**CraftCrew's hub follows exports and renders.**",
            "never pass `wait: true` to an app's command",
            "wait for it with `app_wait`",
            "**Check the file when the job has ended.**",
            "**Many files in few calls.**",
            "**Save before the turns run out.**",
        ] {
            assert!(long.contains(rule), "{rule}: {long}");
        }
        // Where things go: text is a file too, and the reports are CraftCrew's.
        let text = flat(&text);
        assert!(text.contains("save it (in a session, in `work/`)"), "{text}");
        assert!(text.contains("the plan and the phase reports of a session are CraftCrew's"), "{text}");

        for (prompt, budget) in [(COORDINATOR_PROMPT, "**A step has a budget.**"), (PLANNER_PROMPT, "**A phase has a budget.**")] {
            let rule = prompt.split(budget).nth(1).map(flat).unwrap_or_else(|| panic!("{budget}: {prompt}"));
            assert!(rule.contains("at most {max_turns} turns") && rule.contains("room to spare"), "{rule}");
            assert!(rule.contains("CraftCrew's hub waits for it"), "{rule}");
        }
        let coordinator = flat(COORDINATOR_PROMPT);
        assert!(coordinator.contains("at most {max_steps}") && coordinator.contains("(a script, a shot list, captions, a test render) in `work/`"));
    }

    /// The examples the planner and a phase are shown read as what they teach, and they agree on
    /// what a preview is: a picture, a clip (with its poster frame), a sound or a document.
    #[test]
    fn the_plan_and_the_report_examples_parse_and_agree_on_the_preview() {
        use craftcrew_proto::phases::{parse_plan, parse_report, validate_plan};
        let t = task("abc123", Claude, &[CraftApp::FilmCraft], 0);
        let planner =
            planner_instructions(&t, Path::new("/Users/ana/CraftCrew"), &[CraftApp::FilmCraft], Path::new("/Users/ana/CraftCrew/sessions/s1"));
        let plan = parse_plan(&planner).unwrap_or_else(|e| panic!("the example must parse ({e}): {planner}"));
        validate_plan(&plan, &[CraftApp::FilmCraft]).unwrap();
        let previews: Vec<&str> = plan.phases.iter().map(|p| p.preview.as_str()).collect();
        assert_eq!(previews, ["script.md", "preview.mp4"]);
        assert!(plan.phases.iter().any(|p| p.deliverable.contains("preview-poster.png")), "{plan:?}");
        for placeholder in ["{apps}", "{app_ids}", "{folder}", "{min_phases}", "{max_phases}"] {
            assert!(!planner.contains(placeholder), "{placeholder} filled: {planner}");
        }

        let phase = fill(PHASE_PROMPT, &[("nn", "02".to_owned())]);
        let report = parse_report(&phase).unwrap_or_else(|e| panic!("the example must parse ({e}): {phase}"));
        // A clip, and its poster frame beside it.
        assert_eq!(report.previews, ["work/previews/phase-02/preview.mp4", "work/previews/phase-02/preview-poster.png"]);
        assert!(!report.summary.is_empty() && !report.files.is_empty(), "{report:?}");

        for prompt in [PLANNER_PROMPT, PHASE_PROMPT].map(flat) {
            assert!(prompt.contains("a picture, a clip") && prompt.contains("a sound"), "{prompt}");
            assert!(prompt.contains("A clip comes with a poster frame") && prompt.contains("(`preview.mp4` and `preview-poster.png`)"), "{prompt}");
            assert!(!prompt.contains("(PNG) or the document"), "a preview is not only a PNG: {prompt}");
        }
        // Where a phase puts things.
        let phase = flat(PHASE_PROMPT);
        assert!(phase.contains("made in no app (a brief, a script, captions, prompts) in `work/`"), "{phase}");
        assert!(phase.contains("The plan (`plan.md`) and the reports (`phases/`) are CraftCrew's"), "{phase}");
    }

    #[test]
    fn a_session_works_in_one_folder() {
        let workspace = Path::new("/Users/ana/CraftCrew");
        let mut t = task("m2", Claude, &[VectorCraft, PhotoCraft], 0);
        t.workdir = Some(workspace.join("sessions/s1"));
        t.crew_session = Some("s1".into());
        // Files moved between apps stay in the session's folder too.
        assert_eq!(exchange_dir(&t, workspace), workspace.join("sessions/s1/exchange"));
        assert!(instructions(&t, workspace, 40).contains("`/Users/ana/CraftCrew/sessions/s1`"));
        t.crew_session = None;
        assert_eq!(exchange_dir(&t, workspace), workspace.join("exchange"));

        let mut first = task("m1", Claude, &[VectorCraft], 0);
        first.prompt = "Draw a logo".into();
        first.final_text = Some("The logo is in logo.svg.".into());
        let folder = workspace.join("sessions/s1");
        let none = BTreeSet::new();
        let resumed = session_context(&folder, std::slice::from_ref(&first), true, None, &none, false, None);
        assert!(resumed.contains("Under each message CraftCrew adds a note") && resumed.contains("`/Users/ana/CraftCrew/sessions/s1`"), "{resumed}");
        assert!(resumed.contains("`/Users/ana/CraftCrew/sessions/s1/<app>/v<K>` — the results, by the app"), "{resumed}");
        // Nothing of one message: the conversation keeps these instructions for all of them.
        assert!(!resumed.contains("This message's") && !resumed.contains("message 2"), "{resumed}");
        assert!(!resumed.contains("Draw a logo"), "the agent's own session has it: {resumed}");
        // Another agent (or no session to resume), in a session without a journal: told what was said.
        let told = session_context(&folder, std::slice::from_ref(&first), false, None, &none, false, None);
        assert!(told.contains("The user: Draw a logo") && told.contains("The answer: The logo is in logo.svg."), "{told}");
        assert!(!told.contains("## Session journal"), "{told}");
        assert!(!session_context(&folder, &[], false, None, &none, false, None).contains("do not remember"));
    }

    #[test]
    fn a_session_with_a_journal() {
        let folder = Path::new("/Users/ana/CraftCrew/sessions/s1");
        // m1 is from before the journal; m2 and m3 have entries.
        let mut m1 = task("m1", Claude, &[VectorCraft], 0);
        m1.prompt = "Draw a logo".into();
        m1.final_text = Some("The logo is in logo.svg.".into());
        let mut m2 = task("m2", Claude, &[VectorCraft], 1);
        m2.prompt = "Make it red".into();
        m2.final_text = Some("It is red.".into());
        m2.state = TaskState::Done;
        let mut m3 = task("m3", Codex, &[PhotoCraft], 2);
        m3.prompt = "A poster with it".into();
        m3.error = Some("PhotoCraft did not answer".into());
        m3.state = TaskState::Failed;
        let mut journal = String::from("# Session journal\n");
        for (n, t) in [(2, &m2), (3, &m3)] {
            journal.push('\n');
            let files = [craftcrew_proto::results::ResultFile { path: "logo.svg".into(), ..Default::default() }];
            journal.push_str(&crate::journal::entry(n, t, "16.10. 20:00", &files));
        }
        let earlier = [m1, m2, m3];

        // Another agent: the journal, and the recap only for the message it has no entry for.
        let told = session_context(folder, &earlier, false, Some(&journal), &BTreeSet::new(), false, None);
        assert!(told.contains("## Session journal") && told.contains("Read it before you start; do not edit it."), "{told}");
        assert!(told.contains("<!-- craftcrew task m2 -->") && told.contains("<!-- craftcrew task m3 -->"), "{told}");
        assert!(told.contains("**Result:** did not finish: PhotoCraft did not answer"), "{told}");
        assert!(told.contains("### Message 1\n\nThe user: Draw a logo"), "{told}");
        assert!(!told.contains("The user: Make it red") && !told.contains("### Message 2"), "not told twice: {told}");

        // Its own session resumed (it remembers m1 and m2): only what it does not remember.
        let remembered: BTreeSet<String> = ["m1".to_owned(), "m2".to_owned()].into();
        let resumed = session_context(folder, &earlier, true, Some(&journal), &remembered, false, None);
        assert!(resumed.contains("<!-- craftcrew task m3 -->") && !resumed.contains("<!-- craftcrew task m2 -->"), "{resumed}");
        assert!(!resumed.contains("The user:"), "{resumed}");
        // It remembers everything: no journal section.
        let all: BTreeSet<String> = ["m1", "m2", "m3"].iter().map(|s| (*s).to_owned()).collect();
        assert!(!session_context(folder, &earlier, true, Some(&journal), &all, false, None).contains("## Session journal"));
        assert!(!told.contains("fresh conversation"), "{told}");
        // A fresh start (the conversation had grown too big): told so, with the journal.
        let fresh = session_context(folder, &earlier, false, Some(&journal), &BTreeSet::new(), true, None);
        assert!(fresh.contains(FRESH_START) && fresh.contains("## Session journal"), "{fresh}");
        // The PhotoCraft agent of a session with an agent per app: its role, and the other lanes' entries.
        let lane: BTreeSet<String> = ["m3".to_owned()].into();
        let photo = session_context(folder, &earlier, true, Some(&journal), &lane, false, Some(PhotoCraft));
        assert!(photo.contains("You are the PhotoCraft agent of this session.") && photo.contains("Work only in PhotoCraft."), "{photo}");
        assert!(photo.contains("<!-- craftcrew task m2 -->") && !photo.contains("<!-- craftcrew task m3 -->"), "{photo}");
        let first = session_context(folder, &[], false, None, &BTreeSet::new(), false, Some(VectorCraft));
        assert!(first.contains("You are the VectorCraft agent"), "even with the first message: {first}");
        assert!(!told.contains("You are the"), "one agent for every app: {told}");
    }
}
