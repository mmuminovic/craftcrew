//! The permission policy for the apps: may an agent's call to an app go through, must the user
//! approve it, or is it refused? (docs/ARCHITECTURE.md › permission modes)
//!
//! | Mode | Reading | Changing | Risky | Unknown command |
//! |---|---|---|---|---|
//! | `read` | allowed | refused | refused | refused |
//! | `standard` | allowed | allowed | the user approves | by its name |
//! | `auto` | allowed | allowed | refused | by its name |
//! | `dangerous` | allowed | allowed | allowed | allowed |
//!
//! A call is a control-channel method (`ui.inspect`, `app.quit`, …) or a command
//! (`engine.execute` / `ui.menu.invoke` with `command`). The apps take a command in other
//! spellings too (`{id}`, the method `command`, `command.run {id}`): [`normalize`] turns each
//! into the one form before anything is decided or sent, and refuses a command call that names
//! no command. Its classification comes from the
//! app's command list (`capabilities`); without one it is classified by its name
//! (`craftcrew_craft::capabilities::classify`). That classification ignores parameters, so here:
//!
//! 1. **Parameter conditions** from `docs/APPS.md`: a command risky only with a parameter
//!    (`file.revert {confirmed: true}`, `file.closeProject {force: true}`, …) is not risky
//!    without it, and a harmless-looking call is risky with one (`ui.dialog.set {field:
//!    "discard", value: true}`).
//! 2. **Paths**: a call that writes a file is risky (overwrite) when it writes over an existing
//!    file outside `~/CraftCrew`. Writing inside `~/CraftCrew`, or a new file elsewhere, is a
//!    change, except in a place where a new file changes how the computer or its programs
//!    behave ([`Policy::sensitive`]: the home folder's dot-files, `~/Library/LaunchAgents`,
//!    CraftCrew's own folder, `/Applications`, the system's folders): there it is risky too.
//!    A write whose target cannot be checked (no path, a relative one, `$1.path`) stays as
//!    classified.
//! 3. **Real input**: a key press that is a quit or close shortcut (Cmd+Q, Alt+F4, Cmd+W) and a
//!    click on the button that drops unsaved work are risky as the commands they stand for
//!    (`craftcrew_craft::capabilities::{key_risk, click_risk}`); a click by coordinates or a key
//!    press while the prompt about unsaved work is open is decided by
//!    [`Policy::input_over_dialog`] (the hub looks at `ui.inspect` first).
//! 4. **Batches** (`command.batch {commands: [{command, params}]}`, `steps: [{id, params}]`,
//!    `calls: […]`): every step is decided, a batch inside a batch too, and the strictest
//!    decision wins. A batch with a step that names no command is refused.
//! 5. **An app that asks by itself** (AniCraft): it refuses what would lose work or replace a
//!    file until the call says `confirm: true`, and tells the agent to ask the person first. So
//!    the flag is the risk: a command on files, plug-ins or settings with it is risky, wherever
//!    its path is, and one that only loses unsaved work is a change without it. A confirmed edit
//!    of the session's own document is a change (`edit.undo` brings it back). A command with an
//!    `ffmpeg` parameter runs that program (0.2; 0.3 refuses the parameter): risky.
//!
//! The command list a classification comes from carries the user's reviews: a command new in a
//! version, suspicious by its name and not reviewed yet is `Risky` with `Risk::Unreviewed` there
//! (asked about in Standard, refused in Auto), one the user reviewed is what they said.
//!
//! Decisions are made per call and never cached; an approval "always for this task" is the
//! task's to remember.

use std::path::{Component, Path, PathBuf};

use craftcrew_craft::capabilities::{classify, click_risk, is_click_call, is_key_call, key_risk};
use craftcrew_proto::ipc::CommandInfo;
use craftcrew_proto::{CommandKind, CraftApp, PermissionMode, Risk};
use serde_json::Value;

use crate::config::Config;

/// What the policy says about one call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// Only after the user says yes (`standard`).
    NeedsApproval {
        reason: String,
        /// What makes it risky, when known.
        risk: Option<Risk>,
    },
    Deny {
        reason: String,
    },
}

impl Decision {
    /// How strict: allow < approval < deny.
    fn rank(&self) -> u8 {
        match self {
            Self::Allow => 0,
            Self::NeedsApproval { .. } => 1,
            Self::Deny { .. } => 2,
        }
    }
}

/// One call to an app's control channel.
#[derive(Debug, Clone, Copy)]
pub struct AppCall<'a> {
    pub method: &'a str,
    pub params: &'a Value,
}

impl<'a> AppCall<'a> {
    pub fn new(method: &'a str, params: &'a Value) -> Self {
        Self { method, params }
    }

    /// `engine.execute` / `ui.menu.invoke`: the command id and its parameters.
    pub fn command(&self) -> Option<(&'a str, &'a Value)> {
        if !matches!(self.method, "engine.execute" | "ui.menu.invoke") {
            return None;
        }
        let id = self.params.get("command").and_then(Value::as_str)?;
        Some((id, self.params.get("params").unwrap_or(&Value::Null)))
    }

    /// What is called (the command id, or the method) and with which parameters.
    fn target(&self) -> (&'a str, &'a Value) {
        self.command().unwrap_or((self.method, self.params))
    }
}

/// How a call is classified: from the app's command list, or by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub kind: CommandKind,
    /// Set for `Risky`.
    pub risk: Option<Risk>,
    /// When or why.
    pub note: Option<String>,
}

impl From<&CommandInfo> for Classification {
    fn from(c: &CommandInfo) -> Self {
        Self { kind: c.kind, risk: c.risk, note: c.note.clone() }
    }
}

impl From<craftcrew_craft::capabilities::Class> for Classification {
    fn from(c: craftcrew_craft::capabilities::Class) -> Self {
        Self { kind: c.kind, risk: c.risk, note: c.note.map(str::to_owned) }
    }
}

/// The mode for `app` in a task: the task's own mode applies to every app; without one, the
/// app's `default_permission`, then the global one.
pub fn effective_mode(task: Option<PermissionMode>, app: CraftApp, config: &Config) -> PermissionMode {
    crate::permissions::resolve_permission(task, None, &[app], config).0
}

/// The policy for one workspace (`~/CraftCrew`, absolute).
#[derive(Debug, Clone)]
pub struct Policy {
    workspace: PathBuf,
    /// The user's home folder (`None`: not known, so nothing under it is told apart).
    home: Option<PathBuf>,
    /// More folders where a new file is risky: CraftCrew's own (`~/.craftcrew` or wherever
    /// `CRAFTCREW_HOME` points).
    guarded: Vec<PathBuf>,
}

/// Folders under the home folder, besides its dot-files, where a new file is run or loaded by
/// the system without anyone opening it.
const HOME_SENSITIVE: &[(&str, &str)] = &[
    ("Library/LaunchAgents", "where programs that start at login are kept"),
    ("Library/LaunchDaemons", "where programs that start with the system are kept"),
    ("AppData/Roaming/Microsoft/Windows/Start Menu/Programs/Startup", "where programs that start at login are kept"),
];

/// Folders of the system and of its programs.
#[cfg(unix)]
const SYSTEM_FOLDERS: &[&str] = &[
    "/Applications",
    "/System",
    "/Library",
    "/usr",
    "/bin",
    "/sbin",
    "/etc",
    "/opt",
    "/boot",
    "/lib",
    "/lib64",
    "/dev",
    "/proc",
    "/sys",
    "/private/etc",
    "/var/root",
    "/var/db",
    "/private/var/root",
    "/private/var/db",
];

/// The system's folders: the unix ones as they are, the Windows ones from the environment.
fn system_folders() -> Vec<PathBuf> {
    #[cfg(unix)]
    {
        SYSTEM_FOLDERS.iter().map(PathBuf::from).collect()
    }
    #[cfg(windows)]
    {
        ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"]
            .iter()
            .filter_map(|name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from))
            .collect()
    }
}

impl Policy {
    /// The policy for the workspace `workspace`, with the home folder of whoever runs this.
    pub fn new(workspace: impl Into<PathBuf>) -> Self {
        Self { workspace: workspace.into(), home: crate::paths::user_home().ok(), guarded: Vec::new() }
    }

    /// With `home` as the user's home folder.
    pub fn with_home(mut self, home: impl Into<PathBuf>) -> Self {
        self.home = Some(home.into());
        self
    }

    /// With `folder` as one more place where a new file is risky (CraftCrew's own folder).
    pub fn with_guarded(mut self, folder: impl Into<PathBuf>) -> Self {
        self.guarded.push(folder.into());
        self
    }

    /// Why a new file at `path` (absolute, outside the workspace) is more than a change: the
    /// place holds settings, keys, programs or what starts by itself. `None`: a place for files
    /// (`~/Pictures`, a material folder, a temporary folder).
    pub fn sensitive(&self, path: &Path) -> Option<String> {
        // As written and as it resolves: a link may lead into such a place.
        let spellings = [lexical(path), resolve(&lexical(path))];
        let within = |folder: &Path| {
            let folders = [lexical(folder), resolve(&lexical(folder))];
            spellings.iter().any(|p| folders.iter().any(|f| p.starts_with(f)))
        };
        if let Some(folder) = self.guarded.iter().find(|f| within(f)) {
            return Some(format!("in CraftCrew's own folder {}, where its settings, skills and tokens are", folder.display()));
        }
        if let Some(home) = &self.home {
            let homes = [lexical(home), resolve(&lexical(home))];
            // What the path is called right under the home folder, in either spelling.
            let firsts = spellings.iter().flat_map(|p| homes.iter().filter_map(|h| p.strip_prefix(h).ok()));
            let mut firsts = firsts.filter_map(|rest| rest.components().next()).filter_map(|c| c.as_os_str().to_str());
            if let Some(first) = firsts.find(|first| first.starts_with('.')) {
                return Some(format!("among the home folder's dot-files (`~/{first}`), where settings, keys and start-up files are"));
            }
            if let Some((folder, what)) = HOME_SENSITIVE.iter().find(|(folder, _)| within(&home.join(folder))) {
                return Some(format!("in `~/{folder}`, {what}"));
            }
        }
        system_folders().iter().find(|f| within(f)).map(|folder| format!("in {}, a folder of the system or of its programs", folder.display()))
    }

    /// A click by coordinates or a key press sent to `app` while its prompt about unsaved work
    /// (`dialog`, as `ui.inspect` names it) is open: it may be the answer that drops the work,
    /// so it is risky as closing without saving is.
    pub fn input_over_dialog(&self, mode: PermissionMode, app: CraftApp, dialog: &str) -> Decision {
        let reason = format!("{}: real input while the prompt about unsaved changes (`{dialog}`) is open may drop the changes", app.display_name());
        match mode {
            PermissionMode::Dangerous => Decision::Allow,
            PermissionMode::Standard => Decision::NeedsApproval { reason, risk: Some(Risk::Discard) },
            PermissionMode::Auto => Decision::Deny { reason: format!("{reason} — in Auto mode risky actions are denied without asking") },
            PermissionMode::Read => Decision::Deny { reason: format!("{reason} — the Read only mode allows only reading") },
        }
    }

    /// The folders inside the workspace that `call` needs before it can write: the folder of
    /// each file it writes, and each folder it writes into. Only for targets the path check
    /// reads (absolute paths under known keys); a batch's steps too.
    pub fn folders_needed(&self, app: CraftApp, call: &AppCall<'_>, class: Option<&Classification>) -> Vec<PathBuf> {
        let Ok((method, params)) = normalize(app, call.method, call.params) else { return Vec::new() };
        let call = AppCall::new(&method, &params);
        let (id, params) = call.target();
        let workspace = resolve(&self.workspace);
        let mut folders = Vec::new();
        let mut collect = |id: &str, params: &Value, class: Classification| {
            for target in write_targets(id, params, class.risk == Some(Risk::Overwrite)) {
                let Some(path) = target.value.as_str().map(Path::new).filter(|p| p.is_absolute()).map(lexical) else { continue };
                if !resolve(&path).starts_with(&workspace) {
                    continue;
                }
                let folder = if target.folder { Some(path) } else { path.parent().map(Path::to_path_buf) };
                if let Some(folder) = folder.filter(|f| !folders.contains(f)) {
                    folders.push(folder);
                }
            }
        };
        collect(id, params, class.cloned().unwrap_or_else(|| classify(app, id).into()));
        for (step, step_params) in batch_steps(params) {
            collect(step, step_params, classify(app, step).into());
        }
        folders
    }

    /// Decide `call` to `app` in `mode`. `class` is the call's classification from the app's
    /// command list; `None` means the list does not have it (an unknown command, or a method).
    /// Batch steps are classified by name.
    pub fn decide(&self, mode: PermissionMode, app: CraftApp, call: &AppCall<'_>, class: Option<&Classification>) -> Decision {
        self.decide_with(mode, app, call, class, &|_| None)
    }

    /// [`Policy::decide`], with the classification of a batch step from the app's command list
    /// (`steps`; `None`: by name), so the user's reviews and the commands waiting for one count
    /// in a batch as they do alone.
    pub fn decide_with(
        &self,
        mode: PermissionMode,
        app: CraftApp,
        call: &AppCall<'_>,
        class: Option<&Classification>,
        steps: &dyn Fn(&str) -> Option<Classification>,
    ) -> Decision {
        if mode == PermissionMode::Dangerous {
            return Decision::Allow;
        }
        // Decided as the one form, whichever spelling the caller used.
        let (method, params) = match normalize(app, call.method, call.params) {
            Ok(normalized) => normalized,
            Err(reason) => return Decision::Deny { reason },
        };
        let call = &AppCall::new(&method, &params);
        let (id, params) = call.target();
        let name = app.display_name();
        if is_batch(id)
            && let Some(n) = nameless_step(params)
        {
            return Decision::Deny {
                reason: format!("{name}: step {n} of `{id}` names no command (`command` or `id`), so it cannot be checked; nothing was sent"),
            };
        }
        let class = match class {
            Some(c) => c.clone(),
            None if mode == PermissionMode::Read && call.command().is_some() => {
                return Decision::Deny {
                    reason: format!(
                        "{name}: the command `{id}` is not in this version's command list, and the Read only mode allows only known read commands"
                    ),
                };
            }
            None => classify(app, id).into(),
        };
        let mut decision = self.decide_one(mode, app, id, params, class);
        for (step, step_params) in batch_steps(params) {
            let class = steps(step).unwrap_or_else(|| classify(app, step).into());
            let step_decision = self.decide_one(mode, app, step, step_params, class);
            if step_decision.rank() > decision.rank() {
                decision = step_decision;
            }
        }
        decision
    }

    /// Writing over the existing file `path` on purpose (a transfer given a file name that is
    /// taken): risky wherever the file is, even inside the workspace.
    pub fn overwrite(&self, mode: PermissionMode, app: CraftApp, path: &Path) -> Decision {
        let reason = format!("{}: saving over the existing file {}", app.display_name(), path.display());
        match mode {
            PermissionMode::Dangerous => Decision::Allow,
            PermissionMode::Standard => Decision::NeedsApproval { reason, risk: Some(Risk::Overwrite) },
            PermissionMode::Auto => Decision::Deny { reason: format!("{reason} — in Auto mode risky actions are denied without asking") },
            PermissionMode::Read => Decision::Deny { reason: format!("{reason} — the Read only mode allows only reading") },
        }
    }

    fn decide_one(&self, mode: PermissionMode, app: CraftApp, id: &str, params: &Value, class: Classification) -> Decision {
        let name = app.display_name();
        let (class, why) = self.with_params(app, id, params, class);
        match (mode, class.kind) {
            (PermissionMode::Dangerous, _) | (_, CommandKind::Read) => Decision::Allow,
            (PermissionMode::Read, kind) => {
                Decision::Deny { reason: format!("{name}: `{id}` is a {} command, and the Read only mode allows only reading", kind.label()) }
            }
            (PermissionMode::Standard | PermissionMode::Auto, CommandKind::Modify) => Decision::Allow,
            (PermissionMode::Standard, CommandKind::Risky) => {
                Decision::NeedsApproval { reason: risky_reason(name, id, &class, why.as_deref()), risk: class.risk }
            }
            (PermissionMode::Auto, CommandKind::Risky) => Decision::Deny {
                reason: format!("{} — in Auto mode risky actions are denied without asking", risky_reason(name, id, &class, why.as_deref())),
            },
        }
    }

    /// The classification after the parameter conditions and the path check, with why it
    /// changed.
    fn with_params(&self, app: CraftApp, id: &str, params: &Value, mut class: Classification) -> (Classification, Option<String>) {
        // What the call is when it turns out harmless (a snapshot into ~/CraftCrew still reads).
        let mut harmless = CommandKind::Modify;
        // The call replaces an existing file on purpose: the path does not make it harmless.
        let mut on_purpose = false;
        // Real input that stands for a risky command.
        let input = if is_key_call(id) {
            key_risk(params)
        } else if is_click_call(id) {
            click_risk(params)
        } else {
            None
        };
        if let Some((risk, note)) = input {
            class = risky(risk, note);
        }
        if let Some(rule) = PARAM_RULES.iter().find(|r| r.app.is_none_or(|a| a == app) && r.command == id) {
            if let Effect::OnlyRiskyWhen(otherwise) | Effect::OnPurpose(otherwise) = rule.effect {
                harmless = otherwise;
            }
            match ((rule.risky_when)(params), rule.effect) {
                (true, Effect::RiskyWhen(risk)) => class = risky(risk, rule.note),
                (true, Effect::OnPurpose(_)) => on_purpose = true,
                (false, Effect::OnlyRiskyWhen(otherwise) | Effect::OnPurpose(otherwise)) if class.kind == CommandKind::Risky => {
                    class = Classification { kind: otherwise, risk: None, note: None };
                }
                _ => {}
            }
        }

        // AniCraft refuses to lose work or replace a file without `confirm: true`.
        if app == CraftApp::AniCraft {
            // What undo cannot bring back: files on disk, unsaved work, plug-ins. A confirmed
            // edit of the session's own document (`layer.delete`) is undone with `edit.undo`.
            let lasting = ANICRAFT_LASTING.iter().any(|group| id.starts_with(group));
            if has(params, "ffmpeg") {
                class = risky(Risk::Code, "runs the program named in `ffmpeg`");
            } else if flag(params, "confirm") && lasting {
                on_purpose = true;
                if class.kind != CommandKind::Risky {
                    class = risky(Risk::Discard, CONFIRMED);
                }
            } else if !flag(params, "confirm") && class.risk == Some(Risk::Discard) {
                class = Classification { kind: CommandKind::Modify, risk: None, note: None };
            }
        }

        let writes = write_targets(id, params, class.risk == Some(Risk::Overwrite));
        let overwrite_existing =
            params.get("conflict").and_then(Value::as_str) == Some("overwrite") || params.get("overwrite").and_then(Value::as_bool) == Some(true);
        let mut unverifiable = writes.is_empty();
        for target in &writes {
            match self.check_write(target, overwrite_existing) {
                Write::Safe => {}
                Write::Unverifiable => unverifiable = true,
                Write::OverExisting(path) => {
                    let why = format!("{} already exists outside {}", path.display(), self.workspace.display());
                    return (risky(Risk::Overwrite, ""), Some(why));
                }
                Write::Sensitive(path, place) => {
                    return (risky(Risk::Profile, ""), Some(format!("{} is {place}", path.display())));
                }
            }
        }
        // Every target checked and none overwrites a file outside the workspace: a change.
        if class.risk == Some(Risk::Overwrite) && !unverifiable && !on_purpose {
            class = Classification { kind: harmless, risk: None, note: None };
        }
        (class, None)
    }

    fn check_write(&self, target: &Target<'_>, overwrite_existing: bool) -> Write {
        let Some(text) = target.value.as_str() else { return Write::Unverifiable };
        let path = Path::new(text);
        if !path.is_absolute() {
            return Write::Unverifiable;
        }
        let path = lexical(path);
        if resolve(&path).starts_with(resolve(&self.workspace)) {
            return Write::Safe;
        }
        // A new file is a change, except where it changes how the computer behaves.
        if let Some(place) = self.sensitive(&path) {
            return Write::Sensitive(path, place);
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else { return Write::Safe };
        // A folder outside the workspace only matters when files in it may be replaced.
        if target.folder && meta.is_dir() && !overwrite_existing { Write::Safe } else { Write::OverExisting(path) }
    }
}

enum Write {
    Safe,
    Unverifiable,
    OverExisting(PathBuf),
    /// In a place where a new file is risky too, and what the place is.
    Sensitive(PathBuf, String),
}

/// What `confirm: true` means in an app that refuses without it (AniCraft).
const CONFIRMED: &str = "`confirm: true` tells the app to go on where it would lose work or replace a file";
/// The groups of AniCraft's commands whose loss `edit.undo` does not bring back.
const ANICRAFT_LASTING: &[&str] = &["file.", "plugin.", "publish.", "prefs.", "macro."];

fn risky(risk: Risk, note: &'static str) -> Classification {
    Classification { kind: CommandKind::Risky, risk: Some(risk), note: (!note.is_empty()).then(|| note.to_owned()) }
}

fn risky_reason(name: &str, id: &str, class: &Classification, why: Option<&str>) -> String {
    // "PhotoCraft wants to use `x`, new in 0.15.1 and not reviewed yet".
    if class.risk == Some(Risk::Unreviewed) {
        let fallback = format!("new and {}", craftcrew_proto::ipc::NOT_REVIEWED);
        let note = class.note.as_deref().unwrap_or(&fallback);
        return format!("{name} wants to use `{id}`, {note}");
    }
    let what = class.risk.map_or("is a risky action", Risk::label);
    match why.or(class.note.as_deref()) {
        Some(detail) => format!("{name}: `{id}` {what} ({detail})"),
        None => format!("{name}: `{id}` {what}"),
    }
}

// ---- parameters -------------------------------------------------------------------------------

/// What a parameter rule does.
#[derive(Debug, Clone, Copy)]
enum Effect {
    /// Risky (for this reason) when the condition holds, whatever the classification.
    RiskyWhen(Risk),
    /// Risky only when the condition holds; otherwise this kind.
    OnlyRiskyWhen(CommandKind),
    /// Like `OnlyRiskyWhen`, but the condition replaces an existing file on purpose (`replace:
    /// true`), which is risky even inside the workspace (as [`Policy::overwrite`]).
    OnPurpose(CommandKind),
}

struct ParamRule {
    app: Option<CraftApp>,
    command: &'static str,
    risky_when: fn(&Value) -> bool,
    effect: Effect,
    note: &'static str,
}

fn flag(params: &Value, key: &str) -> bool {
    params.get(key).and_then(Value::as_bool) == Some(true)
}

fn has(params: &Value, key: &str) -> bool {
    params.get(key).is_some_and(|v| !v.is_null())
}

/// SoundCraft: a `clap:`, `vst3:` or `au:` plug-in rather than a built-in one.
fn hosted_plugin(params: &Value) -> bool {
    params.get("plugin").and_then(Value::as_str).is_some_and(|p| ["clap:", "vst3:", "au:"].iter().any(|k| p.starts_with(k)))
}

/// The commands of `app` whose parameters the policy looks at (for the warning when a version
/// no longer has one).
pub fn param_rule_commands(app: CraftApp) -> Vec<&'static str> {
    PARAM_RULES.iter().filter(|r| r.app.is_none_or(|a| a == app)).map(|r| r.command).collect()
}

/// Conditions from `docs/APPS.md` › risky actions ("with `force: true`", …).
const PARAM_RULES: &[ParamRule] = {
    use CommandKind::{Modify, Read};
    use CraftApp::{FigCraft, FilmCraft, LightCraft, PhotoCraft, SoundCraft, VectorCraft};
    use Effect::{OnPurpose, OnlyRiskyWhen, RiskyWhen};
    &[
        ParamRule {
            app: Some(VectorCraft),
            command: "ui.dialog.set",
            risky_when: |p| p.get("field").and_then(Value::as_str) == Some("discard") && flag(p, "value"),
            effect: RiskyWhen(Risk::Discard),
            note: "the dialog will drop unsaved changes",
        },
        ParamRule { app: Some(VectorCraft), command: "file.revert", risky_when: |p| flag(p, "confirmed"), effect: OnlyRiskyWhen(Modify), note: "" },
        ParamRule {
            app: Some(LightCraft),
            command: "ui.clickWidget",
            risky_when: |p| matches!(p.get("id").and_then(Value::as_str), Some("button:quitAnyway" | "button:libraryTemporary")),
            effect: RiskyWhen(Risk::Discard),
            note: "the button loses unwritten changes",
        },
        ParamRule {
            app: Some(LightCraft),
            command: "library.import",
            risky_when: |p| p.get("mode").and_then(Value::as_str) == Some("move"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule {
            app: Some(LightCraft),
            command: "library.xmpPreferences",
            risky_when: |p| flag(p, "autoWrite"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule { app: Some(LightCraft), command: "ui.screenshot", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(LightCraft), command: "ui.render", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(PhotoCraft), command: "ui.screenshot", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        // 0.15: the unsaved-changes prompt is a dialog; "Don't Save" drops the changes.
        ParamRule {
            app: Some(PhotoCraft),
            command: "ui.dialog.confirm",
            risky_when: |p| p.get("dialog").and_then(Value::as_str) == Some("discard") && p.get("choice").and_then(Value::as_str) == Some("dontSave"),
            effect: RiskyWhen(Risk::Discard),
            note: "\"Don't Save\" drops the document's unsaved changes",
        },
        // 0.13: destroying the GPU device saves to Recovery and closes the app.
        ParamRule {
            app: Some(PhotoCraft),
            command: "ui.gpu.simulateLoss",
            risky_when: |p| flag(p, "destroy"),
            effect: RiskyWhen(Risk::Quit),
            note: "closes PhotoCraft (unsaved documents go to Recovery)",
        },
        ParamRule {
            app: Some(PhotoCraft),
            command: "edit.keyboardShortcuts",
            risky_when: |p| flag(p, "reset"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        // Appending contours keeps the saved ones.
        ParamRule {
            app: Some(PhotoCraft),
            command: "layer.layerStyle.contours.load",
            risky_when: |p| p.get("mode").and_then(Value::as_str) == Some("replace"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule { app: Some(FilmCraft), command: "file.closeProject", risky_when: |p| flag(p, "force"), effect: OnlyRiskyWhen(Modify), note: "" },
        ParamRule {
            app: Some(FilmCraft),
            command: "file.closeAllProjects",
            risky_when: |p| flag(p, "force"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule {
            app: Some(FilmCraft),
            command: "file.newProjectFromTemplate",
            risky_when: |p| flag(p, "force"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule { app: Some(FilmCraft), command: "file.import", risky_when: |p| flag(p, "replace"), effect: OnlyRiskyWhen(Modify), note: "" },
        ParamRule {
            app: Some(FilmCraft),
            command: "media.makeOffline",
            risky_when: |p| flag(p, "deleteFiles"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule {
            app: Some(FilmCraft),
            command: "file.projectManager",
            risky_when: |p| flag(p, "overwrite"),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule { app: Some(FilmCraft), command: "file.exportFrame", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Modify), note: "" },
        // These write where they are told only with the path (the thumbnails return the picture without it).
        ParamRule {
            app: Some(FilmCraft),
            command: "graphics.template.thumbnail",
            risky_when: |p| has(p, "path"),
            effect: OnlyRiskyWhen(Read),
            note: "",
        },
        ParamRule {
            app: Some(FilmCraft),
            command: "lumetri.presetThumbnails",
            risky_when: |p| has(p, "path"),
            effect: OnlyRiskyWhen(Read),
            note: "",
        },
        ParamRule { app: Some(FilmCraft), command: "tts.preview", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Modify), note: "" },
        ParamRule { app: Some(FilmCraft), command: "clip.extractAudio", risky_when: |p| has(p, "dir"), effect: OnlyRiskyWhen(Modify), note: "" },
        ParamRule { app: Some(FigCraft), command: "file.close", risky_when: |p| flag(p, "force"), effect: OnlyRiskyWhen(Modify), note: "" },
        // Without `path` these return the file as base64 and write nothing.
        ParamRule { app: Some(FigCraft), command: "file.save", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Modify), note: "" },
        ParamRule { app: Some(FigCraft), command: "file.export", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(FigCraft), command: "file.exportSvg", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(FigCraft), command: "file.exportFramesPdf", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(FigCraft), command: "file.exportLayers", risky_when: |p| has(p, "dir"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(FigCraft), command: "variable.export", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(FigCraft), command: "codeConnect.export", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        ParamRule { app: Some(FigCraft), command: "component.playground", risky_when: |p| has(p, "path"), effect: OnlyRiskyWhen(Read), note: "" },
        // A session save refuses another existing file unless `replace` is true, which writes over
        // that session wherever it is.
        ParamRule { app: Some(SoundCraft), command: "session.save", risky_when: |p| flag(p, "replace"), effect: OnPurpose(Modify), note: "" },
        ParamRule { app: Some(SoundCraft), command: "session.save_as", risky_when: |p| flag(p, "replace"), effect: OnPurpose(Modify), note: "" },
        ParamRule { app: Some(SoundCraft), command: "session.save_copy", risky_when: |p| flag(p, "replace"), effect: OnPurpose(Modify), note: "" },
        // A hosted plug-in is native code from the system's plug-in folders.
        ParamRule { app: Some(SoundCraft), command: "mix.insert", risky_when: hosted_plugin, effect: RiskyWhen(Risk::Code), note: "" },
        ParamRule { app: Some(SoundCraft), command: "mix.instrument", risky_when: hosted_plugin, effect: RiskyWhen(Risk::Code), note: "" },
        // Recording only when it is turned on.
        ParamRule {
            app: Some(SoundCraft),
            command: "mix.record_arm",
            risky_when: |p| p.get("value") != Some(&Value::Bool(false)),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
        ParamRule {
            app: Some(SoundCraft),
            command: "mix.input_monitor",
            risky_when: |p| p.get("value") != Some(&Value::Bool(false)),
            effect: OnlyRiskyWhen(Modify),
            note: "",
        },
    ]
};

/// Parameter names that hold a path (compared without case).
pub const PATH_KEYS: &[&str] = &[
    "path",
    "file",
    "filepath",
    "filename",
    "out",
    "output",
    "outpath",
    "outputpath",
    "outfile",
    "outputfile",
    "dest",
    "destination",
    "destpath",
    "saveto",
    "dir",
    "directory",
    "folder",
    "outdir",
    "outputdir",
];

/// Of [`PATH_KEYS`], those that always name what is written, whatever the command.
const OUTPUT_KEYS: &[&str] =
    &["out", "output", "outpath", "outputpath", "outfile", "outputfile", "dest", "destination", "destpath", "saveto", "outdir", "outputdir"];

/// Of [`PATH_KEYS`], those that name a folder.
const FOLDER_KEYS: &[&str] = &["dir", "directory", "folder", "outdir", "outputdir"];

/// Commands whose `path` is what they write, by the beginning of their last segment.
const WRITING_WORDS: &[&str] = &["save", "export", "screenshot", "render", "write", "package", "copyTo"];

struct Target<'a> {
    value: &'a Value,
    folder: bool,
}

/// The paths `id` writes: every path parameter when it writes files (an overwrite, or a
/// save/export/screenshot/render by name), only the output ones otherwise. A list of paths
/// gives each.
fn write_targets<'a>(id: &str, params: &'a Value, overwrite: bool) -> Vec<Target<'a>> {
    let last = id.rsplit('.').next().unwrap_or(id);
    let writes_files = overwrite || WRITING_WORDS.iter().any(|w| last.starts_with(w));
    let Some(map) = params.as_object() else { return Vec::new() };
    let mut out = Vec::new();
    for (key, value) in map {
        let key = key.to_ascii_lowercase();
        if !(PATH_KEYS.contains(&key.as_str()) && (writes_files || OUTPUT_KEYS.contains(&key.as_str()))) {
            continue;
        }
        let folder = FOLDER_KEYS.contains(&key.as_str());
        match value {
            Value::Array(items) => out.extend(items.iter().map(|value| Target { value, folder })),
            Value::Null => {}
            value => out.push(Target { value, folder }),
        }
    }
    out
}

// ---- one form for every spelling ----------------------------------------------------------------

/// Channel methods that run a command by its id (`docs/APPS.md` › Common protocol: `command` is
/// an alias of `engine.execute` in most apps, `command.run` is TextureCraft's and MaterialCraft's).
const EXECUTE_METHODS: &[&str] = &["engine.execute", "command", "command.run"];
/// A command as a menu choice: it may open a dialog, so it stays its own method.
const MENU_INVOKE: &str = "ui.menu.invoke";
/// The keys the apps take a command's id in; `command` is the one CraftCrew uses.
const ID_KEYS: &[&str] = &["command", "id", "command_id"];

/// `method params` in the one form the policy decides and the hub sends: a command is
/// `engine.execute {command, params}` (or `ui.menu.invoke {command, …}`), whichever alias it came
/// in (`{id}`, the method `command`, `command.run {id}`). Any other method is returned as it is.
/// A command call that names no command, or two different ones, is an error: what would run
/// could not be checked.
pub fn normalize(app: CraftApp, method: &str, params: &Value) -> Result<(String, Value), String> {
    let menu = method == MENU_INVOKE;
    if !menu && !EXECUTE_METHODS.contains(&method) {
        return Ok((method.to_owned(), params.clone()));
    }
    let name = app.display_name();
    let needs =
        || format!("{name}: `{method}` needs the command's id in `command` (e.g. {{\"command\": \"file.new\", \"params\": {{}}}}); nothing was sent");
    let map = match params {
        Value::Object(map) => map,
        Value::Null => return Err(needs()),
        _ => return Err(format!("{name}: the parameters of `{method}` must be an object; nothing was sent")),
    };
    let mut id: Option<&str> = None;
    for key in ID_KEYS {
        match map.get(*key) {
            None | Some(Value::Null) => {}
            Some(Value::String(given)) => match id {
                None => id = Some(given),
                Some(first) if first == given => {}
                Some(first) => {
                    return Err(format!("{name}: `{method}` names two commands (`{first}` and `{given}`); give one, in `command`; nothing was sent"));
                }
            },
            // Only `command` must be the id; another key may be a parameter of the app's own.
            Some(_) if *key == "command" => return Err(needs()),
            Some(_) => {}
        }
    }
    let id = id.filter(|id| !id.trim().is_empty()).ok_or_else(needs)?;
    let mut out = serde_json::Map::new();
    out.insert("command".to_owned(), Value::String(id.to_owned()));
    for (key, value) in map {
        let alias = ID_KEYS.contains(&key.as_str()) && (value.is_string() || value.is_null());
        if !alias {
            out.insert(key.clone(), value.clone());
        }
    }
    Ok((if menu { MENU_INVOKE } else { "engine.execute" }.to_owned(), Value::Object(out)))
}

// ---- batches ------------------------------------------------------------------------------------

/// Where the apps take the steps of a batch: `commands` (VectorCraft `command.batch`, the
/// official `batch` tools), `steps` (`command_batch`), `calls` (SoundCraft's `batch`).
const STEP_KEYS: &[&str] = &["commands", "steps", "calls"];
/// A batch inside a batch is followed this deep; deeper steps count as naming no command.
const BATCH_DEPTH: usize = 8;

/// A command (or official tool) that runs several commands: `command.batch`, `engine.batch`.
fn is_batch(id: &str) -> bool {
    id.rsplit('.').next() == Some("batch")
}

fn step_lists(params: &Value) -> impl Iterator<Item = &Value> {
    STEP_KEYS.iter().filter_map(|key| params.get(key).and_then(Value::as_array)).flatten()
}

/// One step: its command id and parameters. A step is `{command | id, params}`, a request
/// (`{method: "engine.execute", params: {command, params}}`, or any other method), or just an id.
fn step_of(step: &Value) -> Option<(&str, &Value)> {
    const NONE: &Value = &Value::Null;
    if let Some(id) = step.as_str() {
        return Some((id, NONE));
    }
    let params = step.get("params").unwrap_or(NONE);
    // `cmd` is the id in a step of AniCraft's `macro.run {steps: [{cmd, params}]}` (0.3).
    if let Some(id) = ID_KEYS.iter().chain(&["cmd"]).find_map(|key| step.get(*key).and_then(Value::as_str)) {
        return Some((id, params));
    }
    let method = step.get("method").and_then(Value::as_str)?;
    if method == MENU_INVOKE || EXECUTE_METHODS.contains(&method) {
        let id = ID_KEYS.iter().find_map(|key| params.get(*key).and_then(Value::as_str))?;
        return Some((id, params.get("params").unwrap_or(NONE)));
    }
    Some((method, params))
}

/// The steps of a batch, in order: `commands: [{command, params}]` (VectorCraft
/// `command.batch`), `steps: [{id, params}]` or `calls: […]`, and the steps of every batch
/// among them.
pub fn batch_steps(params: &Value) -> Vec<(&str, &Value)> {
    let mut out = Vec::new();
    collect_steps(params, BATCH_DEPTH, &mut out);
    out
}

fn collect_steps<'a>(params: &'a Value, depth: usize, out: &mut Vec<(&'a str, &'a Value)>) {
    if depth == 0 {
        return;
    }
    for step in step_lists(params) {
        if let Some((id, step_params)) = step_of(step) {
            out.push((id, step_params));
            collect_steps(step_params, depth - 1, out);
        }
    }
}

/// The number (from 1) of the first step that names no command, itself or in a batch under it;
/// a batch nested deeper than [`BATCH_DEPTH`] counts.
fn nameless_step(params: &Value) -> Option<usize> {
    step_lists(params).position(|step| !named(step, BATCH_DEPTH - 1)).map(|n| n + 1)
}

/// `step` names a command, and so does every step of a batch under it (`depth` more levels).
fn named(step: &Value, depth: usize) -> bool {
    let Some((_, inner)) = step_of(step) else { return false };
    let mut steps = step_lists(inner).peekable();
    steps.peek().is_none() || (depth > 0 && steps.all(|s| named(s, depth - 1)))
}

// ---- tools without an app ----------------------------------------------------------------------

/// What a call of a hub tool that works without an app would do, as the hub found by checking
/// its arguments (the media tools: [`crate::media::check`]).
///
/// | Mode | Reading | A look | A new file in the task's folders | Risky | Outside what the task may read |
/// |---|---|---|---|---|---|
/// | `read` | allowed | allowed | refused | refused | refused |
/// | `standard` | allowed | allowed | allowed | the user approves | refused |
/// | `auto` | allowed | allowed | allowed | refused | refused |
/// | `dangerous` | allowed | allowed | allowed | allowed | allowed |
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolEffect {
    /// Reads and reports; writes nothing.
    Read,
    /// Writes pictures into the task's screenshots folder, for the agent to see.
    Look,
    /// Writes new files inside the task's own folders.
    Write,
    /// Something the user should agree to first: writing over a file, or outside the task's
    /// folders. `why` is for people.
    Risky { why: String, risk: Risk },
    /// It would read outside the folders the task may read.
    Fenced { why: String },
}

impl Policy {
    /// Decide a call of a hub tool that works without an app (the tool subject: `narrate`,
    /// `fetch_file`, `media_run`, …) in `mode`. `what` names it in what the agent and the user
    /// are told ("Narration", "media tool `cut`").
    pub fn tool(&self, mode: PermissionMode, what: &str, effect: &ToolEffect) -> Decision {
        match (mode, effect) {
            (PermissionMode::Dangerous, _) | (_, ToolEffect::Read | ToolEffect::Look) => Decision::Allow,
            (_, ToolEffect::Fenced { why }) => Decision::Deny { reason: format!("{what}: {why}") },
            (PermissionMode::Read, ToolEffect::Write) => {
                Decision::Deny { reason: format!("{what} writes a file, and the Read only mode allows only reading") }
            }
            (PermissionMode::Read, ToolEffect::Risky { why, .. }) => {
                Decision::Deny { reason: format!("{what}: {why}, and the Read only mode allows only reading") }
            }
            (PermissionMode::Standard | PermissionMode::Auto, ToolEffect::Write) => Decision::Allow,
            (PermissionMode::Standard, ToolEffect::Risky { why, risk }) => {
                Decision::NeedsApproval { reason: format!("{what}: {why}"), risk: Some(*risk) }
            }
            (PermissionMode::Auto, ToolEffect::Risky { why, .. }) => {
                Decision::Deny { reason: format!("{what}: {why} — in Auto mode risky actions are denied without asking") }
            }
        }
    }

    /// [`Policy::tool`] for the media tool `tool`.
    pub fn media(&self, mode: PermissionMode, tool: &str, effect: &ToolEffect) -> Decision {
        self.tool(mode, &format!("media tool `{tool}`"), effect)
    }
}

// ---- paths ------------------------------------------------------------------------------------

/// `path` without `.` and `..` (lexically; `..` at the root stays at the root).
pub(crate) fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// `path` with symlinks resolved as far as it exists (`/var` → `/private/var`, a link inside
/// the workspace that leads out of it), the rest appended.
pub(crate) fn resolve(path: &Path) -> PathBuf {
    let mut existing = path.to_path_buf();
    let mut rest = Vec::new();
    loop {
        if let Ok(real) = std::fs::canonicalize(&existing) {
            return rest.iter().rev().fold(real, |p, part| p.join(part));
        }
        match (existing.file_name().map(ToOwned::to_owned), existing.parent().map(Path::to_path_buf)) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                existing = parent;
            }
            _ => return path.to_path_buf(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn paths_are_normalized_and_resolved() {
        assert_eq!(lexical(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
        assert_eq!(lexical(Path::new("/../a")), PathBuf::from("/a"));
        let tmp = tempfile::tempdir().unwrap();
        let real = std::fs::canonicalize(tmp.path()).unwrap();
        assert_eq!(resolve(&tmp.path().join("missing/x.png")), real.join("missing/x.png"));
    }

    #[test]
    fn write_targets_by_command_and_key() {
        let p = json!({"path": "/a.svg", "out": "/b.png", "dir": "/c", "name": "x", "paths": ["/d"]});
        let keys = |t: Vec<Target<'_>>| t.iter().filter_map(|t| t.value.as_str()).map(str::to_owned).collect::<Vec<_>>();
        // Opening reads `path`; only the output key is a write.
        assert_eq!(keys(write_targets("file.open", &p, false)), ["/b.png"]);
        let mut all = keys(write_targets("document.export", &p, false));
        all.sort();
        assert_eq!(all, ["/a.svg", "/b.png", "/c"]);
        assert_eq!(write_targets("file.save", &json!({"PATH": ["/x", "/y"]}), false).len(), 2);
    }

    #[test]
    fn overwriting_on_purpose_is_risky_even_in_the_workspace() {
        let policy = Policy::new("/w");
        let path = Path::new("/w/exchange/logo.png");
        let app = CraftApp::PhotoCraft;
        assert_eq!(policy.overwrite(PermissionMode::Dangerous, app, path), Decision::Allow);
        assert!(matches!(policy.overwrite(PermissionMode::Standard, app, path), Decision::NeedsApproval { risk: Some(Risk::Overwrite), .. }));
        assert!(matches!(policy.overwrite(PermissionMode::Auto, app, path), Decision::Deny { .. }));
        assert!(matches!(policy.overwrite(PermissionMode::Read, app, path), Decision::Deny { .. }));
    }

    #[test]
    fn media_tools_by_mode() {
        use PermissionMode::{Auto, Dangerous, Read, Standard};
        let policy = Policy::new("/w");
        let risky = ToolEffect::Risky { why: "it would write over /w/a.mp4".into(), risk: Risk::Overwrite };
        let fenced = ToolEffect::Fenced { why: "/etc/passwd is outside the task's folders".into() };
        let decide = |mode, effect: &ToolEffect| match policy.media(mode, "cut", effect) {
            Decision::Allow => "allow",
            Decision::NeedsApproval { .. } => "ask",
            Decision::Deny { .. } => "deny",
        };
        let row = |effect: &ToolEffect| [Read, Standard, Auto, Dangerous].map(|mode| decide(mode, effect));
        assert_eq!(row(&ToolEffect::Read), ["allow", "allow", "allow", "allow"]);
        assert_eq!(row(&ToolEffect::Look), ["allow", "allow", "allow", "allow"]);
        assert_eq!(row(&ToolEffect::Write), ["deny", "allow", "allow", "allow"]);
        assert_eq!(row(&risky), ["deny", "ask", "deny", "allow"]);
        assert_eq!(row(&fenced), ["deny", "deny", "deny", "allow"]);
        let Decision::NeedsApproval { reason, risk } = policy.media(Standard, "cut", &risky) else { panic!("asked") };
        assert_eq!((reason.as_str(), risk), ("media tool `cut`: it would write over /w/a.mp4", Some(Risk::Overwrite)));
    }

    #[test]
    fn batch_steps_both_shapes() {
        let p = json!({"commands": [{"command": "file.close"}, {"command": "shape.rect", "params": {"w": 1}}], "steps": [{"id": "app.quit"}]});
        let ids: Vec<&str> = batch_steps(&p).into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, ["file.close", "shape.rect", "app.quit"]);
    }

    #[test]
    fn batch_steps_inside_a_batch_and_other_shapes() {
        let ids = |p: &Value| batch_steps(p).into_iter().map(|(id, _)| id.to_owned()).collect::<Vec<_>>();
        // A batch as a step of a batch, two deep; SoundCraft's `calls`; a request; a bare id.
        let nested = json!({"steps": [
            {"id": "shape.rect"},
            {"id": "command.batch", "params": {"commands": [{"command": "layer.new"}, {"command": "command.batch", "params": {"steps": [{"id": "app.quit"}]}}]}},
        ]});
        assert_eq!(ids(&nested), ["shape.rect", "command.batch", "layer.new", "command.batch", "app.quit"]);
        assert_eq!(ids(&json!({"calls": [{"command": "transport.record"}, "mix.solo"]})), ["transport.record", "mix.solo"]);
        let requests =
            json!({"commands": [{"method": "engine.execute", "params": {"id": "file.close", "params": {"force": true}}}, {"method": "app.quit"}]});
        assert_eq!(batch_steps(&requests), [("file.close", &json!({"force": true})), ("app.quit", &Value::Null)]);
        assert_eq!(nameless_step(&nested), None);
        assert_eq!(nameless_step(&json!({"steps": [{"id": "a"}, {"params": {}}]})), Some(2));
        assert_eq!(nameless_step(&json!({"steps": [{"id": "a", "params": {"commands": [{"x": 1}]}}]})), Some(1));
        assert_eq!(nameless_step(&json!({"path": "/x"})), None);
    }

    #[test]
    fn every_spelling_of_a_command_is_one_form() {
        let app = CraftApp::VectorCraft;
        let one = ("engine.execute".to_owned(), json!({"command": "file.close", "params": {"force": true}}));
        for (method, params) in [
            ("engine.execute", json!({"command": "file.close", "params": {"force": true}})),
            ("engine.execute", json!({"id": "file.close", "params": {"force": true}})),
            ("engine.execute", json!({"command_id": "file.close", "params": {"force": true}})),
            ("engine.execute", json!({"command": "file.close", "id": "file.close", "params": {"force": true}})),
            ("command", json!({"id": "file.close", "params": {"force": true}})),
            ("command.run", json!({"id": "file.close", "params": {"force": true}})),
        ] {
            assert_eq!(normalize(app, method, &params).unwrap(), one, "{method} {params}");
        }
        // A menu choice stays one; what else the call carries stays.
        assert_eq!(
            normalize(app, "ui.menu.invoke", &json!({"id": "file.close", "wait": false})).unwrap(),
            ("ui.menu.invoke".to_owned(), json!({"command": "file.close", "wait": false}))
        );
        assert_eq!(
            normalize(app, "engine.execute", &json!({"command": "layer.select", "id": 5})).unwrap().1,
            json!({"command": "layer.select", "id": 5})
        );
        // Any other method is not touched.
        assert_eq!(normalize(app, "ui.click", &json!({"id": "button:ok"})).unwrap(), ("ui.click".to_owned(), json!({"id": "button:ok"})));
        // No command, or two: refused.
        for (method, params) in [
            ("engine.execute", json!({})),
            ("engine.execute", Value::Null),
            ("engine.execute", json!({"params": {"path": "/x"}})),
            ("engine.execute", json!({"command": 7})),
            ("engine.execute", json!({"command": " "})),
            ("command", json!({"name": "file.close"})),
            ("command.run", json!([1])),
            ("ui.menu.invoke", json!({})),
        ] {
            assert!(normalize(app, method, &params).unwrap_err().contains("nothing was sent"), "{method} {params}");
        }
        let two = normalize(app, "engine.execute", &json!({"command": "layers.list", "id": "app.quit"})).unwrap_err();
        assert!(two.contains("names two commands (`layers.list` and `app.quit`)"), "{two}");
    }
}
