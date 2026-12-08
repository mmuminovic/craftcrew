//! What the window shows: the screen, the link to the daemon and what the daemon last said. Only
//! [`UiState::apply`] changes it from the daemon's side, so a test builds any state without one.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use craftcrew_proto::ipc::{
    AgentModels, AgentStatus, AppStarted, AppStatus, AppUpdate, ApprovalInfo, AuditRecord, DoctorReport, HelloReply, HistoryPage, InstallPlan,
    InstallProgress, Push, TaskStats, TaskSummary,
};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, InstallAction, PermissionMode};
use serde_json::{Value, json};

use crate::task_detail::TaskDetail;

/// Lines of a task's stream the window keeps.
pub const STREAM_LINES: usize = 40;
/// The most tasks the window keeps (newest first). Past it the oldest finished ones go: the
/// history is asked from the daemon by the page, and a task that still runs or waits always stays.
pub const TASKS_KEPT: usize = 500;

/// The screens of the left menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    Sessions,
    #[default]
    Apps,
    Tasks,
    Transfer,
    Recipes,
    Updates,
    Settings,
    Audit,
}

impl Screen {
    pub const ALL: [Screen; 8] =
        [Screen::Sessions, Screen::Apps, Screen::Tasks, Screen::Transfer, Screen::Recipes, Screen::Updates, Screen::Settings, Screen::Audit];

    pub const fn label(self) -> &'static str {
        match self {
            Screen::Sessions => "Sessions",
            Screen::Apps => "Apps",
            Screen::Tasks => "Tasks",
            Screen::Transfer => "Transfer",
            Screen::Recipes => "Recipes",
            Screen::Updates => "Updates",
            Screen::Settings => "Settings",
            Screen::Audit => "Audit",
        }
    }

    /// For the control channel (`ui.state`, `ui.set {screen}`).
    pub const fn id(self) -> &'static str {
        match self {
            Screen::Sessions => "sessions",
            Screen::Apps => "apps",
            Screen::Tasks => "tasks",
            Screen::Transfer => "transfer",
            Screen::Recipes => "recipes",
            Screen::Updates => "updates",
            Screen::Settings => "settings",
            Screen::Audit => "audit",
        }
    }

    pub fn parse(s: &str) -> Option<Screen> {
        Self::ALL.into_iter().find(|x| x.id().eq_ignore_ascii_case(s) || x.label().eq_ignore_ascii_case(s))
    }

    /// Below the divider of the menu.
    pub const fn is_secondary(self) -> bool {
        matches!(self, Screen::Settings | Screen::Audit)
    }
}

/// The link to `craftcrew daemon`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Connection {
    /// Trying to connect.
    #[default]
    Connecting,
    /// Not running: being started.
    Starting,
    Connected {
        version: String,
        pid: u32,
    },
    /// Neither reached nor started; why, in Serbian. The link keeps trying.
    Unavailable(String),
    /// A made-up state to look at (`craftcrew-app --demo`): no daemon, nothing runs.
    Demo,
}

impl Connection {
    pub fn is_connected(&self) -> bool {
        matches!(self, Connection::Connected { .. })
    }

    /// Whether the screens show their content (connected, or the demo).
    pub fn shows_content(&self) -> bool {
        matches!(self, Connection::Connected { .. } | Connection::Demo)
    }

    /// One line for the window, in Serbian.
    pub fn describe(&self) -> String {
        match self {
            Connection::Connecting => "Connecting to the daemon…".into(),
            Connection::Starting => "The daemon is not running; starting it…".into(),
            Connection::Connected { version, pid } => format!("Connected to daemon {version} (pid {pid})"),
            Connection::Unavailable(why) => format!("The daemon is not available: {why}"),
            Connection::Demo => "Sample state (craftcrew-app --demo): no daemon connected, nothing runs".into(),
        }
    }

    fn id(&self) -> &'static str {
        match self {
            Connection::Connecting => "connecting",
            Connection::Starting => "starting",
            Connection::Connected { .. } => "connected",
            Connection::Unavailable(_) => "unavailable",
            Connection::Demo => "demo",
        }
    }
}

/// What the link to the daemon reports to the window.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkEvent {
    Connecting,
    Starting,
    Connected(HelloReply),
    /// Lost or never made; the link tries again.
    Unavailable(String),
    Doctor(DoctorReport),
    Apps(Vec<AppStatus>),
    Tasks(Vec<TaskSummary>),
    Push(Push),
    /// A request the window sent (`DaemonLink::request`) failed.
    Failed {
        method: String,
        error: String,
    },
    /// The newest screenshot of an app found in the folder of its last task (at connect;
    /// later ones come as `AgentEvent::Screenshot`).
    Shot {
        app: CraftApp,
        path: String,
    },
    /// The answer to `app.review`: what the app's installed version brought now.
    Reviewed {
        app: CraftApp,
        result: Result<Vec<craftcrew_proto::ipc::WhatsNew>, String>,
    },
    /// The answer to `app.read_commands`: what the installed version brought, compared again.
    CommandsRead {
        app: CraftApp,
        result: Result<Vec<craftcrew_proto::ipc::WhatsNew>, String>,
    },
    /// What the daemon answered to an [`AppOp`].
    AppOp {
        app: CraftApp,
        op: AppOp,
        result: Result<Value, String>,
    },
    /// The defaults of `config.toml` the prompt bar starts from.
    Config(Defaults),
    /// Something to say in the status line (not an error).
    Notice(String),
    /// `audit.list`, newest first.
    Audit(Vec<AuditRecord>),
    /// A page of `tasks.history`.
    History(HistoryPage),
    /// `tasks.stats` (today).
    Stats(TaskStats),
    /// `updates.list`: installed and latest official versions.
    Updates(Vec<AppUpdate>),
    /// `updates.self` / `updates.self_apply`: CraftCrew's own update.
    SelfUpdate(Result<craftcrew_proto::ipc::SelfUpdate, String>),
    /// `config.all`, `agents.limits` and `skills.list` (the Settings screen).
    Settings {
        path: String,
        config: Value,
        limits: Vec<(AgentKind, Option<i64>)>,
        skills: Vec<craftcrew_proto::ipc::SkillInfo>,
    },
    /// The narrator's part of the Settings screen (`tts.*`).
    Tts(TtsEvent),
    /// A setting was saved (`config.set`, `config.unset`, `apps.always_on`, `apps.new_token`):
    /// what it says now, or why not.
    Saved {
        key: String,
        result: Result<String, String>,
    },
    /// The open task, loaded (`tasks.get`, `tasks.events`, `approvals.list`).
    TaskLoaded(Box<TaskDetail>),
    /// The approvals still waiting for a task.
    Approvals {
        task_id: String,
        list: Vec<ApprovalInfo>,
    },
    /// The answer to `approvals.decide`.
    Decided {
        id: i64,
        result: Result<(), String>,
    },
    /// The answer to `tasks.continue`: the new task going on with the same session.
    Continued(Result<TaskSummary, String>),
    /// Something asked for a task failed (`tasks.cancel`, loading it).
    TaskError {
        task_id: String,
        error: String,
    },
    /// `transfer.options {app}` (the Transfer screen).
    TransferOptions(craftcrew_proto::ipc::TransferOptions),
    /// The answer to `transfer`: the task doing it, or why not.
    TransferStarted(Result<craftcrew_proto::ipc::TransferStarted, String>),
    /// `recipes.list`.
    Recipes(Vec<craftcrew_proto::ipc::RecipeEntry>),
    /// `recipes.preview`.
    RecipePreview(Result<craftcrew_proto::ipc::RecipePreview, String>),
    /// `recipes.run`: the run started, or why not.
    RecipeStarted(Result<craftcrew_proto::ipc::RecipeRunInfo, String>),
    /// `recipes.validate` / `recipes.save`.
    RecipeChecked(Result<craftcrew_proto::ipc::RecipeCheck, String>),
    /// `recipes.runs`.
    RecipeRuns(Vec<craftcrew_proto::ipc::RecipeRunSummary>),
    /// `recipes.get` / `recipes.cancel` / `recipes.resume`: the run to watch.
    RecipeRun(Result<craftcrew_proto::ipc::RecipeRunInfo, String>),
    /// `recipes.pick`.
    RecipePicked(Result<craftcrew_proto::ipc::TransferStarted, String>),
    /// `sessions.list`.
    Sessions(Vec<craftcrew_proto::ipc::SessionSummary>),
    /// `sessions.get`: the open session in full.
    SessionLoaded(Result<craftcrew_proto::ipc::SessionInfo, String>),
    /// What a session's messages made and what else is in its folder, read by the link
    /// ([`crate::link::DaemonLink::scan_session`]).
    SessionFiles {
        session: String,
        listing: Box<crate::files::Listing>,
    },
    /// The open task's files, read again by the link ([`crate::link::DaemonLink::scan_task`]).
    TaskFiles {
        task_id: String,
        found: crate::files::Scan,
    },
    /// The answer to the prompt bar's `sessions.send`.
    SessionSent(Result<craftcrew_proto::ipc::SessionSent, String>),
    /// What the daemon said about a video or a sound (`media.*`).
    Media(crate::media::MediaEvent),
    /// `skills.list` (for the Sessions screen).
    Skills(Vec<craftcrew_proto::ipc::SkillInfo>),
    /// `templates.list` (for the composer).
    Templates(Vec<craftcrew_proto::ipc::TemplateInfo>),
    /// `skills.discover` (the user's own skill libraries).
    SkillLibrary(craftcrew_proto::skills::SkillsFound),
    /// `skills.preview` for the request `key` (`None`: it failed).
    SkillsPreview {
        key: String,
        preview: Option<craftcrew_proto::skills::SkillsPreview>,
    },
    /// The answer to "Retry"'s `sessions.send`.
    SessionRetried(Result<craftcrew_proto::ipc::SessionSent, String>),
    /// The answer to `sessions.rename` / `sessions.delete` (the change itself comes as a push).
    SessionChanged(Result<(), String>),
    /// The answer to a `phases.*` call for session `session`: its work in phases as it is now.
    /// `composer`: the composer's text was its comment (cleared when it went).
    Project {
        session: String,
        result: Result<craftcrew_proto::ipc::ProjectInfo, String>,
        composer: bool,
    },
    /// `agents.models {agent}` for `agent`: its catalog, or why the request failed.
    Models(AgentKind, Result<Vec<AgentModels>, String>),
    /// `[agents.<agent>] model` / `effort` (at connect).
    AgentDefaults(BTreeMap<AgentKind, AgentChoice>),
    /// The answer to `agents.install`.
    AgentInstalled(AgentKind, Result<craftcrew_proto::ipc::AgentInstall, String>),
    /// An answer for Settings › Media tools (`deps.*`).
    Deps(crate::media_tools_view::DepsEvent),
    /// The answer to `agents.sign_in`.
    AgentSignIn(AgentKind, Result<craftcrew_proto::ipc::AgentSignIn, String>),
}

/// Settings' work on one agent CLI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentJob {
    /// `agents.install` runs (it may take minutes).
    Installing,
    Installed(craftcrew_proto::ipc::AgentInstall),
    /// A terminal was opened (or not) for the sign-in.
    SigningIn(craftcrew_proto::ipc::AgentSignIn),
    Failed(String),
}

/// The top bar's search.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchState {
    pub query: String,
    /// Its results are shown (the field has focus, or was just typed in).
    pub open: bool,
    /// ⌘K asked for the field's focus.
    pub focus: bool,
    /// The result the arrow keys are on (from the top); Enter opens it.
    pub selected: usize,
    /// Enter was pressed in the field: open the selected result.
    pub choose: bool,
}

/// One result of the top bar's search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchHit {
    Session { id: String, title: String, messages: u32 },
    Task { id: String, title: String, state: craftcrew_proto::TaskState },
}

/// What `config.toml` says the prompt bar starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defaults {
    pub agent: AgentKind,
    pub permission: PermissionMode,
    /// Ask before sending in dangerous mode.
    pub confirm_dangerous: bool,
    /// macOS notifications (`ui.notifications`).
    pub notifications: bool,
    /// A session's next message starts a fresh agent conversation when the last one read more
    /// than this many tokens (`sessions.fresh_after_tokens`; 0: never).
    pub fresh_after_tokens: u64,
    /// How a new session works (`sessions.default_mode`).
    pub session_mode: craftcrew_proto::SessionMode,
    /// Work in phases: the plan and every phase that ends well approve themselves
    /// (`sessions.auto_accept`), the start of "Auto-accept" in the composer.
    pub auto_accept: bool,
    /// Work in phases: the next phase starts after an approval (`sessions.auto_next`).
    pub auto_next: bool,
    /// The agents may make pictures from a prompt (`images.generate`).
    pub generate_images: bool,
    /// How many pictures a message makes before the user is asked (`images.max_per_message`).
    pub images_per_message: u32,
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            agent: AgentKind::Claude,
            permission: PermissionMode::Standard,
            confirm_dangerous: true,
            notifications: false,
            fresh_after_tokens: 150_000,
            session_mode: craftcrew_proto::SessionMode::PerApp,
            auto_accept: false,
            auto_next: false,
            generate_images: true,
            images_per_message: 8,
        }
    }
}

/// The Settings screen: `config.toml` as the daemon reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsState {
    /// `config.toml`.
    pub path: Option<String>,
    /// The whole effective config (`config.all`); `None` until loaded.
    pub config: Option<Value>,
    /// Each agent's subscription limit: until when its tasks wait (unix ms).
    pub limits: Vec<(AgentKind, Option<i64>)>,
    /// Fields being edited, by key, until saved.
    pub drafts: BTreeMap<String, String>,
    /// How saving each key ended: `(ok, text)`.
    pub results: BTreeMap<String, (bool, String)>,
    /// `skills.list`: the skills agents may get.
    pub skills: Vec<craftcrew_proto::ipc::SkillInfo>,
    /// The Narrator section (`tts.*`).
    pub narrator: NarratorState,
}

/// What the daemon answered to the Narrator section's requests.
#[derive(Clone, Debug, PartialEq)]
pub enum TtsEvent {
    /// `tts.status` (also the answer of `tts.set_key` / `tts.clear_key`).
    Status(Box<craftcrew_proto::ipc::TtsStatus>),
    Voices(craftcrew_proto::TtsProvider, Vec<craftcrew_proto::TtsVoice>),
    Languages(craftcrew_proto::TtsProvider, Vec<craftcrew_proto::TtsLanguage>),
    Models(Vec<craftcrew_proto::TtsModel>),
    /// How a request went, shown under `part` (`edge`, `elevenlabs`, `key`, `preview`).
    Message {
        part: String,
        ok: bool,
        text: String,
    },
}

/// The Narrator section of the Settings screen: what the daemon said, and what is being typed.
/// The ElevenLabs key typed here leaves memory as soon as it is sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NarratorState {
    pub status: Option<craftcrew_proto::ipc::TtsStatus>,
    pub voices: BTreeMap<craftcrew_proto::TtsProvider, Vec<craftcrew_proto::TtsVoice>>,
    pub languages: BTreeMap<craftcrew_proto::TtsProvider, Vec<craftcrew_proto::TtsLanguage>>,
    pub models: Vec<craftcrew_proto::TtsModel>,
    /// The ElevenLabs key being typed (a password field); emptied when it is sent.
    pub key_input: String,
    /// The text a preview speaks, per provider; empty: a short sentence (ElevenLabs: the voice's
    /// own sample, which spends no characters).
    pub samples: BTreeMap<craftcrew_proto::TtsProvider, String>,
    /// The filter typed at the top of an open list, by the list's id.
    pub filters: BTreeMap<String, String>,
    /// How the last request of each part went: `(ok, text)`.
    pub messages: BTreeMap<String, (bool, String)>,
    /// Whose voice the last preview was: its message shows beside that provider's Preview only.
    pub preview_provider: Option<craftcrew_proto::TtsProvider>,
    /// "Remove" was clicked: the confirmation is showing.
    pub confirm_remove: bool,
    /// To load everything (the screen was opened, or "Refresh voices" asked with `refresh`).
    pub dirty: Option<bool>,
    /// To load ElevenLabs' voices, languages and models (a key was saved).
    pub reload_elevenlabs: bool,
}

impl SettingsState {
    /// The value at `key` (`concurrency.global`, `apps.photocraft.control_port`).
    pub fn value(&self, key: &str) -> &Value {
        let mut v = self.config.as_ref().unwrap_or(&Value::Null);
        for part in key.split('.') {
            v = v.get(part).unwrap_or(&Value::Null);
        }
        v
    }

    pub fn text(&self, key: &str) -> Option<&str> {
        self.value(key).as_str()
    }

    pub fn number(&self, key: &str) -> Option<u64> {
        self.value(key).as_u64()
    }

    pub fn flag(&self, key: &str) -> Option<bool> {
        self.value(key).as_bool()
    }

    /// A list of texts (`automation_read_roots`).
    pub fn list(&self, key: &str) -> Vec<String> {
        self.value(key).as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
    }
}

impl NarratorState {
    pub fn apply(&mut self, event: TtsEvent) {
        use craftcrew_proto::TtsProvider;
        match event {
            TtsEvent::Status(status) => {
                let had_key = self.status.as_ref().is_some_and(|s| s.elevenlabs.key_set);
                if status.elevenlabs.key_set && !had_key {
                    self.reload_elevenlabs = true;
                }
                if !status.elevenlabs.key_set {
                    // Another account's (or none's) lists are gone.
                    self.voices.remove(&TtsProvider::ElevenLabs);
                    self.languages.remove(&TtsProvider::ElevenLabs);
                    self.models.clear();
                }
                self.status = Some(*status);
            }
            TtsEvent::Voices(provider, voices) => {
                self.voices.insert(provider, voices);
            }
            TtsEvent::Languages(provider, languages) => {
                self.languages.insert(provider, languages);
            }
            TtsEvent::Models(models) => self.models = models,
            TtsEvent::Message { part, ok, text } => {
                self.messages.insert(part, (ok, text));
            }
        }
    }

    /// The voices of `provider` that speak `language` (none: all). Edge: the locale starts with
    /// it; ElevenLabs: the voice lists it, or lists none (it speaks every language).
    pub fn voices_for(&self, provider: craftcrew_proto::TtsProvider, language: Option<&str>) -> Vec<&craftcrew_proto::TtsVoice> {
        let all = self.voices.get(&provider).map(Vec::as_slice).unwrap_or_default();
        let Some(language) = language.map(str::trim).filter(|l| !l.is_empty()) else { return all.iter().collect() };
        let primary = |s: &str| s.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
        all.iter()
            .filter(|v| match provider {
                craftcrew_proto::TtsProvider::Edge => {
                    v.locale.as_deref().is_some_and(|l| l.to_ascii_lowercase().starts_with(&language.to_ascii_lowercase()))
                }
                craftcrew_proto::TtsProvider::ElevenLabs => v.languages.is_empty() || v.languages.iter().any(|l| primary(l) == primary(language)),
            })
            .collect()
    }
}

/// Which days the history shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    #[default]
    All,
    Today,
    Week,
    Month,
    /// `from` / `to` of [`HistoryState`].
    Dates,
}

/// The Tasks screen's history: what it asks `tasks.history` for, and what it got.
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryState {
    pub app: Option<CraftApp>,
    pub agent: Option<AgentKind>,
    pub state: Option<craftcrew_proto::TaskState>,
    pub permission: Option<PermissionMode>,
    pub period: Period,
    /// `YYYY-MM-DD` (local days) for [`Period::Dates`].
    pub from: String,
    pub to: String,
    /// In the prompt.
    pub query: String,
    /// From 0.
    pub page: u32,
    pub page_size: u32,
    pub result: Option<HistoryPage>,
    pub stats: Option<TaskStats>,
    /// The filters changed (or tasks did): to ask again.
    pub dirty: bool,
    /// Why the last `tasks.history` failed, in plain words; `None` once one worked.
    pub error: Option<String>,
}

impl Default for HistoryState {
    fn default() -> Self {
        Self {
            app: None,
            agent: None,
            state: None,
            permission: None,
            period: Period::All,
            from: String::new(),
            to: String::new(),
            query: String::new(),
            page: 0,
            page_size: 25,
            result: None,
            stats: None,
            dirty: true,
            error: None,
        }
    }
}

impl HistoryState {
    /// The `tasks.history` params.
    pub fn params(&self) -> Value {
        let mut p = json!({"offset": self.page * self.page_size, "limit": self.page_size});
        let mut put = |k: &str, v: Value| {
            p[k] = v;
        };
        if let Some(app) = self.app {
            put("app", json!(app));
        }
        if let Some(agent) = self.agent {
            put("agent", json!(agent));
        }
        if let Some(state) = self.state {
            put("state", json!(state));
        }
        if let Some(permission) = self.permission {
            put("permission", json!(permission));
        }
        match self.period {
            Period::All => {}
            Period::Today => put("days", json!(1)),
            Period::Week => put("days", json!(7)),
            Period::Month => put("days", json!(30)),
            Period::Dates => {
                if !self.from.trim().is_empty() {
                    put("from", json!(self.from.trim()));
                }
                if !self.to.trim().is_empty() {
                    put("to", json!(self.to.trim()));
                }
            }
        }
        if !self.query.trim().is_empty() {
            put("query", json!(self.query.trim()));
        }
        p
    }

    /// Back to the first page, to ask again.
    pub fn changed(&mut self) {
        self.page = 0;
        self.dirty = true;
    }

    /// How many pages the result has.
    pub fn pages(&self) -> u32 {
        let total = self.result.as_ref().map_or(0, |r| r.total);
        u32::try_from(total.div_ceil(u64::from(self.page_size.max(1)))).unwrap_or(u32::MAX).max(1)
    }
}

/// The prompt bar of the Sessions screen: the next message and how it is to run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PromptState {
    pub text: String,
    pub apps: BTreeSet<CraftApp>,
    /// The installed apps were chosen once, when they were first known.
    pub seeded: bool,
    /// `None`: as the defaults say until the user picks.
    pub agent: Option<AgentKind>,
    /// `None`: the default mode, which `[apps.<app>]` may set per app (the daemon resolves it).
    pub permission: Option<PermissionMode>,
    /// Why the prompt was not sent.
    pub error: Option<String>,
    /// Waiting for the daemon's answer.
    pub sending: bool,
    /// The dangerous-mode question is open.
    pub confirming: bool,
    /// "Don't ask again" in that question.
    pub dont_ask: bool,
    /// Files and folders with the material to work from (absolute paths).
    pub folders: Vec<String>,
    /// "Fresh start": the next message starts a fresh agent conversation instead of resuming the
    /// last one (`fresh`); off again once it is sent.
    pub fresh: bool,
    /// The model for the next message; `None`: "Default" (`[agents.<agent>] model`, else the CLI's).
    pub model: Option<String>,
    /// The effort for the next message; `None`: "Default".
    pub effort: Option<String>,
    /// "Other…" was picked: a field for a full model name (Claude) shows beside the list.
    pub other_model: bool,
    /// "Plan first": the message is done in phases, a plan first (`plan_first`); off again once
    /// it is sent.
    pub plan_first: bool,
    /// "Auto-accept" with Plan first; `None`: as the settings say (`sessions.auto_accept`).
    pub auto_accept: Option<bool>,
    /// "Auto-next" with Plan first; `None`: as the settings say (`sessions.auto_next`).
    pub auto_next: Option<bool>,
    /// The prompt template the message is shaped into (`template`, its id); off again once it is
    /// sent.
    pub template: Option<String>,
    /// "Plan first" was turned on by the template chosen (one made for phases), not by the user:
    /// it goes off again with the template.
    pub plan_first_by_template: bool,
    /// "Talk only": the agent only answers, read only and with no app's tools (`talk`); off again
    /// once it is sent.
    pub talk: bool,
    /// The task the next message answers (its quiz, or what it offered to start): the message goes
    /// on in exactly that conversation (`reply_to`); set by "Send answers" and "Start working".
    pub reply_to: Option<String>,
    /// What was being written in the other sessions (by session id; `""`: a new session): a
    /// message started in one session is not sent to another.
    pub drafts: std::collections::BTreeMap<String, Draft>,
    /// The session whose settings (`SessionSummary.settings`) the composer takes once it is
    /// loaded: what its messages were sent with stays until a message changes it.
    pub settings_for: Option<String>,
    /// Options › Images, "Generate images" (`generate_images`); `None`: as the session's last
    /// message, else the settings (`images.generate`).
    pub generate_images: Option<bool>,
    /// Options › Images, the pictures a message makes before the user is asked
    /// (`images_per_message`); `None`: as the session's, else `images.max_per_message`.
    pub images_per_message: Option<u32>,
}

/// A message being written in a session that is not the open one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub text: String,
    pub folders: Vec<String>,
    pub fresh: bool,
    pub talk: bool,
}

impl PromptState {
    /// Another session is opened (`to`; none: a new one) while `from` was open: what was being
    /// written stays with `from`, and what was being written in `to` comes back. What holds for
    /// one message only (an answer's target, an error) goes, and so do `from`'s template and mode:
    /// `to`'s own choices come with it once it is loaded ([`Self::take_settings`]).
    pub fn switch_session(&mut self, from: Option<&str>, to: Option<&str>) {
        if from == to {
            return;
        }
        let key = |id: Option<&str>| id.unwrap_or_default().to_owned();
        let draft = Draft { text: std::mem::take(&mut self.text), folders: std::mem::take(&mut self.folders), fresh: self.fresh, talk: self.talk };
        if draft == Draft::default() {
            self.drafts.remove(&key(from));
        } else {
            self.drafts.insert(key(from), draft);
        }
        let back = self.drafts.remove(&key(to)).unwrap_or_default();
        self.text = back.text;
        self.folders = back.folders;
        self.fresh = back.fresh && to.is_some();
        self.talk = back.talk;
        self.template = None;
        self.plan_first = false;
        self.plan_first_by_template = false;
        self.auto_accept = None;
        self.auto_next = None;
        self.reply_to = None;
        self.error = None;
        self.confirming = false;
    }

    /// What a session's next message is sent with: what its messages were sent with (`s`), or
    /// for a session that has none yet (a new one) the defaults and every installed app.
    pub fn take_settings(&mut self, s: &craftcrew_proto::ipc::SessionSettings, installed: &[CraftApp]) {
        self.agent = s.agent;
        self.model = s.model.clone();
        self.effort = s.effort.clone();
        self.other_model = false;
        self.permission = s.permission;
        self.apps = s.apps.clone().unwrap_or_else(|| installed.to_vec()).into_iter().collect();
        self.template = s.template.clone();
        self.talk = s.talk;
        self.plan_first = s.plan_first;
        self.plan_first_by_template = false;
        self.auto_accept = s.auto_accept;
        self.auto_next = s.auto_next;
        self.generate_images = s.generate_images;
        self.images_per_message = s.images_per_message;
    }

    /// Another agent: its own model and effort start from "Default".
    pub fn set_agent(&mut self, agent: AgentKind) {
        self.agent = Some(agent);
        self.model = None;
        self.effort = None;
        self.other_model = false;
    }

    /// Another model: an effort it does not take goes back to "Default".
    pub fn set_model(&mut self, model: Option<String>, catalog: Option<&AgentModels>) {
        let keep = match (&self.effort, catalog) {
            (Some(effort), Some(catalog)) => crate::model_picker::efforts_for(catalog, model.as_deref()).is_some_and(|e| e.contains(effort)),
            (Some(_), None) => false,
            (None, _) => true,
        };
        if !keep {
            self.effort = None;
        }
        self.model = model;
    }
}

/// An agent's list of models and efforts (`agents.models`), as the window knows it.
#[derive(Clone, Debug, PartialEq)]
pub enum Catalog {
    /// Asked for; no answer yet.
    Loading,
    Loaded(AgentModels),
    /// The request itself failed (a CLI that is missing comes as `Loaded` with its `error`).
    Failed(String),
}

/// Why a message of a session with an agent per app is not sent without an app.
pub const NO_APP_PER_APP: &str =
    "Choose the apps for this message: in a session with an agent per app, one app goes to its agent and several go through a coordinator.";

/// Something the Apps screen asks the daemon to do with one app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppOp {
    /// `apps.start`: start it with its channel (or use the one already running with it).
    Start,
    /// `apps.stop`: quit it regularly (it asks about unsaved changes itself).
    Stop,
    /// `apps.restart {confirmed: true}`: quit one opened without the channel and start it with
    /// one; only after the user agreed.
    Restart,
    /// `updates.prepare {action}`: download and check what the action needs (install, update,
    /// install-cli, rollback); the plan is then shown for the user to agree to.
    Prepare(InstallAction),
    /// `updates.apply`: do what the plan said, once the user agreed.
    Apply { action: InstallAction, from: Option<String>, to: String },
}

impl AppOp {
    /// The IPC method and its params.
    pub fn request(&self, app: CraftApp) -> (&'static str, Value) {
        match self {
            AppOp::Start => ("apps.start", json!({"app": app})),
            AppOp::Stop => ("apps.stop", json!({"app": app})),
            AppOp::Restart => ("apps.restart", json!({"app": app, "confirmed": true})),
            AppOp::Prepare(action) => ("updates.prepare", json!({"app": app, "action": action})),
            AppOp::Apply { action, from, to } => ("updates.apply", json!({"app": app, "action": action, "from_version": from, "to_version": to})),
        }
    }

    /// Shown on the card while the daemon works.
    pub const fn busy_label(&self) -> &'static str {
        match self {
            AppOp::Start => "Starting…",
            AppOp::Stop => "Closing…",
            AppOp::Restart => "Closing and restarting with the channel…",
            AppOp::Prepare(InstallAction::Rollback) => "Checking the saved version…",
            AppOp::Prepare(_) => "Downloading and checking the official release…",
            AppOp::Apply { action: InstallAction::Update, .. } => "Updating…",
            AppOp::Apply { action: InstallAction::Rollback, .. } => "Restoring the previous version…",
            AppOp::Apply { .. } => "Installing…",
        }
    }

    /// The card's line once it worked.
    fn done_message(&self, app: CraftApp, result: &Value) -> String {
        let name = app.display_name();
        match self {
            AppOp::Start | AppOp::Restart => match serde_json::from_value::<AppStarted>(result.clone()) {
                Ok(s) if s.attached => format!("{name} is already running with the channel on port {}; CraftCrew uses it.", s.port),
                Ok(s) => format!("{name} is running with the channel on port {}.", s.port),
                Err(_) => format!("{name} is running with the channel."),
            },
            AppOp::Stop => match result.get("was_running").and_then(Value::as_bool) {
                Some(false) => format!("{name} was not running."),
                _ => format!("{name} is closed."),
            },
            AppOp::Prepare(_) => String::new(),
            AppOp::Apply { action, to, .. } => {
                let mut text = match action {
                    InstallAction::Install => format!("{name} {to} is installed."),
                    InstallAction::Update => format!("{name} is updated to {to}."),
                    InstallAction::InstallCli => format!("{}-cli {to} is installed.", app.as_str()),
                    InstallAction::Rollback => format!("{name} is rolled back to {to}."),
                    InstallAction::Build => format!("{name} {to} is built from source."),
                };
                if let Some(old) = result.get("old_path").and_then(Value::as_str) {
                    text.push_str(&format!(" The previous version is in {old}."));
                }
                // A failed check is among the warnings.
                if result.get("channel_check").and_then(Value::as_str) == Some("ok") {
                    text.push_str(&format!(" {name} runs again and its control channel answers."));
                }
                text
            }
        }
    }
}

/// A question the window asks before doing something.
#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    /// Restart an app opened without the channel: it may have unsaved changes.
    Restart(CraftApp),
    /// Install what this plan says.
    Install(InstallPlan),
    /// "Stop all": cancel every task that runs or waits.
    StopAll,
    /// Stop the message the open session works on (its task, and what it is called).
    StopMessage { task: String, title: String },
    /// A newer CraftCrew: what it is, and "Update and restart".
    SelfUpdate,
}

/// One line of a task's stream on a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamLine {
    /// What the agent says.
    Say(String),
    /// A tool call: `→ vectorcraft engine.execute shape.rectangle`.
    Tool(String),
    Error(String),
}

impl StreamLine {
    pub fn text(&self) -> &str {
        match self {
            StreamLine::Say(t) | StreamLine::Tool(t) | StreamLine::Error(t) => t,
        }
    }
}

/// The stream lines of `event` (as `craftcrew run` shows them).
pub fn stream_lines(event: &AgentEvent) -> Vec<StreamLine> {
    match event {
        AgentEvent::Text { text } => text.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| StreamLine::Say(l.to_owned())).collect(),
        AgentEvent::ToolCall { name, input } => craftcrew_proto::text::tool_line(name, input).map(StreamLine::Tool).into_iter().collect(),
        AgentEvent::ToolResult { name, ok: false, summary } if !name.as_deref().is_some_and(|n| n.starts_with("mcp__craftcrew__")) => {
            vec![StreamLine::Error(format!("✗ {}: {summary}", name.as_deref().unwrap_or("tool")))]
        }
        AgentEvent::ApprovalNeeded { action, .. } => vec![StreamLine::Error(format!("waiting for approval: {action}"))],
        AgentEvent::LimitReached { .. } => vec![StreamLine::Error("plan limit; the task is waiting".into())],
        AgentEvent::Error { message } => vec![StreamLine::Error(message.clone())],
        _ => Vec::new(),
    }
}

/// How a subscription badge reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeState {
    /// Not known yet.
    Unknown,
    Ok,
    Problem,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Badge {
    pub agent: AgentKind,
    pub state: BadgeState,
    /// "Claude · claude.ai".
    pub text: String,
    /// The problem, or where the CLI is.
    pub tooltip: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiState {
    /// The user's skill libraries and the preview of a message's skills (`skills_view`).
    pub skills_view: crate::skills_view::SkillsView,
    pub screen: Screen,
    /// The sidebar is folded to its icons.
    pub sidebar_folded: bool,
    pub connection: Connection,
    /// From `doctor`; empty until it answers.
    pub agents: Vec<AgentStatus>,
    /// From `doctor`: each agent CLI against the versions CraftCrew was tested with.
    pub cli_checks: Vec<craftcrew_proto::drift::CliCheck>,
    /// What each agent can make from a prompt, from `doctor` (`DoctorReport.capabilities`); `None`
    /// until it answers (or from a daemon from before it).
    pub capabilities: Option<craftcrew_proto::capabilities::Capabilities>,
    pub apps: Vec<AppStatus>,
    /// Newest first.
    pub tasks: Vec<TaskSummary>,
    /// What the window has to say about what it asked for: errors (they stay) and short
    /// confirmations (they leave by themselves).
    pub notices: crate::notices::Notices,
    /// The time zone the times on screen are in (the computer's; a fixed one in tests).
    pub clock: crate::clock::Clock,
    /// The composer asks for the keyboard at its next frame (a new session, a session opened).
    pub focus_composer: bool,
    /// Where the Sessions screen's composer began in the last frame (its top, in points): the
    /// notices sit above it there.
    pub composer_top: Option<f32>,
    /// What the daemon said about the videos and sounds on screen, and the sound playing.
    pub media: crate::media::Media,
    /// From `doctor`, and `Push::Settings` since: what Settings › Health says.
    pub health: crate::health::Health,
    /// The followed job (an export, a render) each working task is in, by task id: its last
    /// progress report, until anything else comes from the task.
    pub jobs: HashMap<String, crate::progress::Job>,
    /// From `doctor` (the cache of `updates.list`): the version "Install" offers.
    pub updates: Vec<AppUpdate>,
    /// The last lines of each task's stream, by task id.
    pub streams: HashMap<String, VecDeque<StreamLine>>,
    /// The newest screenshot of each app (a file in a task folder).
    pub shots: BTreeMap<CraftApp, String>,
    /// What the daemon is doing with an app for the window right now.
    pub busy: BTreeMap<CraftApp, String>,
    /// How the last thing asked for an app ended: `(ok, text)`.
    pub app_results: BTreeMap<CraftApp, (bool, String)>,
    /// What an install said to watch out for (Gatekeeper, a CLI left out).
    pub app_warnings: BTreeMap<CraftApp, Vec<String>>,
    pub dialog: Option<Dialog>,
    /// CraftCrew's own version and newest release (`updates.self`); `None` until known.
    pub self_update: Option<craftcrew_proto::ipc::SelfUpdate>,
    /// The user asked to update in this window: once the new app is in place, it opens it.
    pub self_update_asked: bool,
    /// What an install, update or rollback of each app is doing now (`Push::Progress`).
    pub progress: BTreeMap<CraftApp, InstallProgress>,
    /// The Updates screen is asking for the latest releases.
    pub checking_updates: bool,
    pub defaults: Defaults,
    pub settings: SettingsState,
    pub prompt: PromptState,
    /// The top bar's search (⌘K): what is typed, and whether its results are open.
    pub search: SearchState,
    /// The task the window was asked to show (after sending a prompt).
    pub open_task: Option<String>,
    /// The open task, once loaded.
    pub detail: Option<TaskDetail>,
    /// The picture viewer, while it is open ([`crate::viewer`]).
    pub viewer: Option<crate::viewer::ViewerState>,
    /// The Tasks screen's history: filters, page, today's numbers.
    pub history: HistoryState,
    /// The audit log, once loaded.
    pub audit: Option<Vec<AuditRecord>>,
    /// Why the audit log could not be loaded, in plain words (the screen shows it with "Retry").
    pub audit_error: Option<String>,
    pub audit_filter: crate::audit_screen::AuditFilter,
    /// The Transfer screen.
    pub transfer: crate::transfer_screen::TransferState,
    /// The Recipes screen.
    pub recipes: crate::recipes_screen::RecipesState,
    /// The Sessions screen.
    pub sessions: crate::sessions_screen::SessionsState,
    /// Each agent's models and efforts (`agents.models`), asked for once, when first needed.
    pub catalogs: BTreeMap<AgentKind, Catalog>,
    /// `[agents.<agent>] model` and `effort` of `config.toml` (empty: the CLI's own).
    pub agent_defaults: BTreeMap<AgentKind, AgentChoice>,
    /// What Settings › Subscriptions was asked to do with each agent CLI (install, sign in).
    pub agent_jobs: BTreeMap<AgentKind, AgentJob>,
    /// Settings › Media tools: the dependency registry's rows and what is being installed.
    pub media_tools: crate::media_tools_view::MediaToolsState,
}

/// A model and an effort; empty: none chosen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentChoice {
    pub model: String,
    pub effort: String,
}

/// A chosen or dropped path as text, without the separator a chooser may leave at its end (`/`
/// and `C:\` keep theirs).
pub fn path_text(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    let trimmed = text.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() || trimmed.ends_with(':') { text } else { trimmed.to_owned() }
}

/// "Codex · gpt-6-sol · high": the agent, and the model and effort when they are known.
pub fn agent_label(agent: AgentKind, model: Option<&str>, effort: Option<&str>) -> String {
    [Some(agent_name(agent)), model.filter(|m| !m.is_empty()), effort.filter(|e| !e.is_empty())].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// What the window calls an agent, everywhere. The third one is Antigravity, the name of the CLI
/// it runs as (`agy`); "Gemini" is the family of its models (and the id in the protocol).
pub const fn agent_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude",
        AgentKind::Codex => "Codex",
        AgentKind::Gemini => "Antigravity",
    }
}

/// What an agent is, for a hover: the CLI it runs as and the subscription it uses.
pub const fn agent_hint(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude Code (the `claude` CLI), on your claude.ai subscription.",
        AgentKind::Codex => "Codex (the `codex` CLI), on your ChatGPT subscription.",
        AgentKind::Gemini => "Antigravity (the `agy` CLI), with Gemini models on your Google AI Pro/Ultra subscription.",
    }
}

/// The three agents with their names, for a choice.
pub const AGENT_NAMES: [(AgentKind, &str); 3] = [
    (AgentKind::Claude, agent_name(AgentKind::Claude)),
    (AgentKind::Codex, agent_name(AgentKind::Codex)),
    (AgentKind::Gemini, agent_name(AgentKind::Gemini)),
];

impl UiState {
    /// A window without a daemon, saying why.
    pub fn unavailable(why: impl Into<String>) -> Self {
        Self { connection: Connection::Unavailable(why.into()), ..Self::default() }
    }

    /// A request failed. A list that has nothing to show yet says so in its own place, with
    /// "Retry" (it would otherwise read "Loading…" for good); everything else is a notice.
    fn failed(&mut self, method: &str, error: &str) {
        let text = crate::notices::failure_text(method, error);
        let in_place = match method {
            "sessions.list" => {
                self.sessions.list_error = Some(text);
                self.sessions.list.is_none()
            }
            "recipes.list" => {
                self.recipes.load_error = Some(text);
                self.recipes.list.is_none()
            }
            "tasks.history" => {
                self.history.error = Some(text);
                self.history.result.is_none()
            }
            "audit.list" => {
                self.audit_error = Some(text);
                self.audit.as_ref().is_none_or(Vec::is_empty)
            }
            _ => false,
        };
        if !in_place {
            self.notices.failed(method, error);
        }
    }

    pub fn apply(&mut self, event: LinkEvent) {
        match event {
            LinkEvent::Connecting => self.connection = Connection::Connecting,
            LinkEvent::Starting => self.connection = Connection::Starting,
            LinkEvent::Connected(hello) => {
                self.connection = Connection::Connected { version: hello.version, pid: hello.pid };
                self.notices.clear();
            }
            LinkEvent::Unavailable(why) => {
                self.connection = Connection::Unavailable(why);
                self.media.disconnected();
            }
            LinkEvent::Doctor(report) => {
                self.health = crate::health::Health::of(&report);
                self.settings_changed();
                // What each agent can make from a prompt comes with the report (a daemon from before
                // it says nothing, and the window shows "unknown").
                if !report.capabilities.is_empty() {
                    self.capabilities = Some(craftcrew_proto::capabilities::Capabilities { agents: report.capabilities.clone(), render: Vec::new() });
                }
                self.agents = report.agents;
                self.cli_checks = report.cli_checks;
                // `doctor` answers late (it asks both agent CLIs): `apps.list` and the pushes
                // since then are newer.
                if self.apps.is_empty() {
                    self.apps = report.apps;
                }
                if self.updates.is_empty() {
                    self.updates = report.updates;
                }
                self.seed_prompt_apps();
            }
            LinkEvent::Apps(apps) => {
                self.apps = apps;
                self.seed_prompt_apps();
            }
            LinkEvent::Tasks(tasks) => {
                self.tasks = tasks;
                self.trim_tasks();
                // Streams are kept for what still works (the apps' cards show them).
                let tasks = &self.tasks;
                self.streams.retain(|id, _| tasks.iter().any(|t| t.id == *id && !t.state.is_terminal()));
            }
            LinkEvent::Push(Push::Task(task)) => {
                // The history and today's numbers change with it.
                self.history.dirty = true;
                self.sessions.task_changed(&task);
                self.transfer.task_changed(&task);
                if let Some(d) = self.detail.as_mut().filter(|d| d.id() == task.id) {
                    if d.info.summary.state != task.state {
                        d.stale = true;
                    }
                    d.info.summary = task.clone();
                }
                // A finished task's stream is not shown anywhere any more.
                if task.state.is_terminal() {
                    self.streams.remove(&task.id);
                    self.jobs.remove(&task.id);
                }
                match self.tasks.iter_mut().find(|t| t.id == task.id) {
                    Some(t) => *t = task,
                    None => self.add_task(task),
                }
            }
            LinkEvent::Push(Push::App(app)) => {
                // Started or quit: its open documents are asked for again.
                if self.app(app.app).state != app.state {
                    self.transfer.asked.remove(&app.app);
                }
                match self.apps.iter_mut().find(|a| a.app == app.app) {
                    Some(a) => *a = app,
                    None => self.apps.push(app),
                }
            }
            LinkEvent::Push(Push::Event { task_id, event }) => {
                if let AgentEvent::Screenshot { app, path } = &event {
                    self.shots.insert(*app, path.clone());
                }
                self.transfer.task_event(&task_id, &event);
                self.sessions.event(&task_id, &event);
                // The job the task is in: its last report, until anything else comes.
                let job = crate::progress::job(std::slice::from_ref(&event));
                let ended_now = self.tasks.iter().any(|t| t.id == task_id && t.state.is_terminal());
                match job {
                    Some(job) if !ended_now => {
                        self.jobs.insert(task_id.clone(), job);
                    }
                    _ => {
                        self.jobs.remove(&task_id);
                    }
                }
                if let Some(d) = self.detail.as_mut().filter(|d| d.id() == task_id) {
                    d.push_event(event.clone());
                }
                let lines = stream_lines(&event);
                // A line that comes after its task ended would start a stream nobody drops.
                let ended = self.tasks.iter().any(|t| t.id == task_id && t.state.is_terminal());
                if !lines.is_empty() && !ended {
                    let stream = self.streams.entry(task_id).or_default();
                    stream.extend(lines);
                    while stream.len() > STREAM_LINES {
                        stream.pop_front();
                    }
                }
            }
            // Shown by the screens that come later.
            LinkEvent::Push(Push::Approval(a)) => {
                self.sessions.approval(&a);
                if let Some(d) = self.detail.as_mut().filter(|d| d.id() == a.task_id) {
                    d.push_approval(a);
                }
            }
            LinkEvent::TaskLoaded(detail) => {
                if self.open_task.as_deref() == Some(detail.id()) {
                    let mut detail = *detail;
                    // Loaded again (finished, reconnected): what was being typed stays.
                    if let Some(old) = self.detail.take().filter(|d| d.id() == detail.id()) {
                        detail.continue_text = old.continue_text;
                    }
                    self.detail = Some(detail);
                }
            }
            LinkEvent::Approvals { task_id, list } => {
                if let Some(d) = self.detail.as_mut().filter(|d| d.id() == task_id) {
                    d.approvals = list;
                }
            }
            LinkEvent::Decided { id, result } => {
                if result.is_ok() {
                    self.sessions.decided(id);
                }
                if let Some(d) = self.detail.as_mut() {
                    match result {
                        Ok(()) => d.approvals.retain(|a| a.id != id),
                        Err(e) => d.message = Some((false, e)),
                    }
                }
            }
            LinkEvent::Continued(result) => match result {
                Ok(child) => {
                    self.open_task = Some(child.id.clone());
                    if !self.tasks.iter().any(|t| t.id == child.id) {
                        self.add_task(child);
                    }
                }
                Err(e) => {
                    if let Some(d) = self.detail.as_mut() {
                        d.message = Some((false, e));
                    }
                }
            },
            LinkEvent::TaskError { task_id, error } => match self.detail.as_mut().filter(|d| d.id() == task_id) {
                Some(d) => d.message = Some((false, error)),
                None => self.notices.error(error, None),
            },
            LinkEvent::Failed { method, error } => self.failed(&method, &error),
            LinkEvent::Shot { app, path } => {
                self.shots.entry(app).or_insert(path);
            }
            LinkEvent::Config(defaults) => self.defaults = defaults,
            LinkEvent::AgentDefaults(defaults) => self.agent_defaults = defaults,
            LinkEvent::AgentInstalled(agent, result) => {
                let job = match result {
                    Ok(done) => {
                        match self.agents.iter_mut().find(|a| a.agent == agent) {
                            Some(status) => *status = done.status.clone(),
                            None => self.agents.push(done.status.clone()),
                        }
                        AgentJob::Installed(done)
                    }
                    Err(e) => AgentJob::Failed(e),
                };
                self.agent_jobs.insert(agent, job);
            }
            LinkEvent::AgentSignIn(agent, result) => {
                let job = match result {
                    Ok(signin) => AgentJob::SigningIn(signin),
                    Err(e) => AgentJob::Failed(e),
                };
                self.agent_jobs.insert(agent, job);
            }
            LinkEvent::Models(agent, answer) => match answer {
                Ok(catalogs) => {
                    for c in catalogs {
                        self.catalogs.insert(c.agent, Catalog::Loaded(c));
                    }
                    // Asked for one agent and got none: nothing to show but why.
                    self.catalogs.entry(agent).and_modify(|c| {
                        if *c == Catalog::Loading {
                            *c = Catalog::Failed("the daemon did not answer for this agent".into());
                        }
                    });
                }
                Err(e) => {
                    self.catalogs.insert(agent, Catalog::Failed(e));
                }
            },
            LinkEvent::Notice(text) => self.notices.ok(text),
            LinkEvent::Audit(records) => {
                self.audit = Some(records);
                self.audit_error = None;
            }
            LinkEvent::History(page) => {
                self.history.result = Some(page);
                self.history.error = None;
            }
            LinkEvent::Stats(stats) => self.history.stats = Some(stats),
            LinkEvent::Settings { path, config, limits, skills } => {
                self.settings.path = Some(path);
                self.settings.config = Some(config);
                self.settings.limits = limits;
                self.settings.skills = skills;
                // The prompt bar starts from what was just saved.
                let s = &self.settings;
                let d = Defaults::default();
                self.defaults = Defaults {
                    agent: s.text("default_agent").and_then(|v| v.parse().ok()).unwrap_or(d.agent),
                    permission: s.text("default_permission").and_then(|v| v.parse().ok()).unwrap_or(d.permission),
                    confirm_dangerous: s.flag("confirm_dangerous").unwrap_or(d.confirm_dangerous),
                    notifications: s.flag("ui.notifications").unwrap_or(d.notifications),
                    fresh_after_tokens: s.number("sessions.fresh_after_tokens").unwrap_or(d.fresh_after_tokens),
                    session_mode: s.text("sessions.default_mode").and_then(|v| v.parse().ok()).unwrap_or(d.session_mode),
                    auto_accept: s.flag("sessions.auto_accept").unwrap_or(d.auto_accept),
                    auto_next: s.flag("sessions.auto_next").unwrap_or(d.auto_next),
                    generate_images: s.flag("images.generate").unwrap_or(d.generate_images),
                    images_per_message: s.number("images.max_per_message").and_then(|n| u32::try_from(n).ok()).unwrap_or(d.images_per_message),
                };
            }
            LinkEvent::Tts(event) => self.settings.narrator.apply(event),
            LinkEvent::Saved { key, result } => {
                self.settings.drafts.remove(&key);
                // The Sessions screen's default skills follow.
                if key == "skills.disabled" {
                    self.sessions.dirty = true;
                }
                if key.starts_with("skills.") {
                    self.skills_view.settings_changed();
                }
                let shown = match result {
                    Ok(text) => (true, text),
                    Err(e) => (false, e),
                };
                self.settings.results.insert(key, shown);
            }
            LinkEvent::SelfUpdate(answer) => match answer {
                Ok(update) => self.self_update = Some(update),
                // The update could not be asked for: say so in its dialog.
                Err(e) => {
                    if let Some(update) = self.self_update.as_mut().filter(|u| u.state == craftcrew_proto::ipc::SelfUpdateState::Updating) {
                        update.state = craftcrew_proto::ipc::SelfUpdateState::Failed;
                        update.error = Some(e);
                    }
                }
            },
            LinkEvent::Updates(updates) => {
                self.updates = updates;
                self.checking_updates = false;
            }
            LinkEvent::Push(Push::Recipe(run)) => self.recipes.run_changed(run),
            LinkEvent::Push(Push::RecipeStep { run_id, step }) => {
                if let Some(view) = self.recipes.run.as_mut().filter(|v| v.id() == run_id) {
                    view.step(step);
                }
            }
            LinkEvent::RecipeRuns(runs) => self.recipes.runs = Some(runs),
            LinkEvent::RecipeRun(result) => match result {
                Ok(info) => {
                    self.recipes.run_changed(info.summary.clone());
                    match self.recipes.run.as_mut() {
                        Some(view) => view.refresh(info),
                        None => self.recipes.run = Some(crate::recipe_run::RunView::new(info)),
                    }
                }
                Err(e) => match self.recipes.run.as_mut() {
                    Some(view) => {
                        view.busy = false;
                        view.error = Some(e);
                    }
                    None => self.recipes.error = Some(e),
                },
            },
            LinkEvent::RecipePicked(result) => {
                if let Some(view) = self.recipes.run.as_mut() {
                    view.picking = None;
                    view.picked = Some(result);
                }
            }
            LinkEvent::Recipes(list) => {
                self.recipes.list = Some(list);
                self.recipes.load_error = None;
            }
            LinkEvent::RecipePreview(result) => {
                self.recipes.busy = false;
                self.recipes.preview = Some(result);
            }
            LinkEvent::RecipeStarted(result) => {
                self.recipes.busy = false;
                match result {
                    Ok(info) => {
                        self.recipes.error = None;
                        self.recipes.started = Some(info.summary.clone());
                        self.recipes.run_changed(info.summary.clone());
                        // Watched as it goes.
                        self.recipes.run = Some(crate::recipe_run::RunView::new(info));
                    }
                    Err(e) => self.recipes.error = Some(e),
                }
            }
            LinkEvent::RecipeChecked(result) => {
                if let Some(ed) = self.recipes.editor.as_mut() {
                    ed.busy = false;
                    match result {
                        Ok(check) => {
                            // Saved: the list shows it, chosen.
                            if check.saved.is_some() {
                                self.recipes.dirty = true;
                                self.recipes.selected = Some(ed.key.trim().trim_end_matches(".toml").to_owned());
                            }
                            ed.check = Some(check);
                        }
                        Err(e) => ed.error = Some(e),
                    }
                }
            }
            LinkEvent::Push(Push::Session(s)) => self.sessions.summary_changed(s),
            LinkEvent::Push(Push::SessionDeleted { id }) => self.sessions.deleted(&id),
            // `config.toml` became unusable or got unknown settings (or reads again): Settings ›
            // Health shows it, and an unusable file is said on every screen.
            LinkEvent::Push(Push::Settings(settings)) => {
                self.health.settings = settings;
                self.settings_changed();
            }
            LinkEvent::Sessions(list) => {
                self.sessions.list = Some(list);
                self.sessions.list_error = None;
            }
            LinkEvent::SessionLoaded(result) => {
                // A session just opened: the composer takes what its messages were sent with.
                if let Ok(info) = &result
                    && self.prompt.settings_for.as_deref() == Some(info.summary.id.as_str())
                {
                    self.prompt.settings_for = None;
                    let installed = self.installed_apps();
                    self.prompt.take_settings(&info.summary.settings, &installed);
                }
                self.sessions.loaded(result);
            }
            LinkEvent::Media(event) => {
                if let Some((text, details)) = self.media.apply(event) {
                    self.notices.error(text, Some(details));
                }
            }
            LinkEvent::SessionFiles { session, listing } => self.sessions.listed(&session, *listing),
            LinkEvent::TaskFiles { task_id, found } => {
                if let Some(d) = self.detail.as_mut().filter(|d| d.id() == task_id) {
                    d.scanned(found);
                }
            }
            LinkEvent::Skills(list) => self.sessions.skills = Some(list),
            LinkEvent::Templates(list) => self.sessions.templates = Some(list),
            LinkEvent::SkillLibrary(found) => self.skills_view.found(found),
            LinkEvent::SkillsPreview { key, preview } => self.skills_view.previewed(key, preview),
            LinkEvent::SessionChanged(result) => {
                if let Err(e) = result {
                    self.sessions.message = Some((false, e));
                }
            }
            LinkEvent::Project { session, result, composer } => {
                self.sessions.phases.busy = false;
                if composer {
                    self.prompt.sending = false;
                }
                match result {
                    Ok(project) => {
                        if composer {
                            self.prompt.text.clear();
                            self.prompt.error = None;
                        }
                        self.sessions.phases.improve = None;
                        self.sessions.message = None;
                        if let Some(view) = self.sessions.view.as_mut().filter(|v| v.id() == session) {
                            view.info.summary.project = Some(Box::new(project));
                        }
                        // The new run comes with the session again.
                        self.sessions.reload = true;
                    }
                    Err(e) if composer => self.prompt.error = Some(e),
                    Err(e) => self.sessions.message = Some((false, e)),
                }
            }
            LinkEvent::SessionSent(result) => {
                self.prompt.sending = false;
                match result {
                    Ok(sent) => {
                        // The words and the material were this message's; the choices (agent,
                        // model, permission, apps, template, mode) stay for the session's next.
                        self.prompt.text.clear();
                        self.prompt.folders.clear();
                        self.prompt.fresh = false;
                        self.prompt.reply_to = None;
                        self.prompt.error = None;
                        self.prompt.settings_for = None;

                        if !self.tasks.iter().any(|t| t.id == sent.task.id) {
                            self.add_task(sent.task.clone());
                        }
                        self.sessions.sent(&sent);
                        // What its skills need and the computer lacks: the chat offers to install it.
                        self.media_tools.wanted.clone_from(&sent.missing_deps);
                        self.media_tools.wanted_in = Some(sent.session.id.clone());
                        // What may not be what was meant (a skill a template names that is not
                        // there, a model the CLI does not list) is said above the chat.
                        if !sent.warnings.is_empty() {
                            self.sessions.message = Some((false, format!("Sent. Note: {}", sent.warnings.join(" · "))));
                        }
                    }
                    Err(e) => {
                        // Not sent: the next try is an ordinary message unless a button says otherwise.
                        self.prompt.reply_to = None;
                        self.prompt.error = Some(e);
                    }
                }
            }
            LinkEvent::SessionRetried(result) => {
                if let Ok(sent) = &result
                    && !self.tasks.iter().any(|t| t.id == sent.task.id)
                {
                    self.add_task(sent.task.clone());
                }
                self.sessions.retried(result);
            }
            LinkEvent::Push(Push::Progress(p)) => {
                self.progress.insert(p.app, p);
            }
            // An install of a media tool goes on (`deps.install`): Settings › Media tools shows it.
            LinkEvent::Push(Push::Dep(p)) => self.media_tools.apply(crate::media_tools_view::DepsEvent::Progress(p)),
            LinkEvent::Deps(event) => self.media_tools.apply(event),
            LinkEvent::TransferOptions(options) => {
                self.transfer.options.insert(options.app, options);
            }
            LinkEvent::TransferStarted(result) => {
                self.transfer.sending = false;
                match result {
                    Ok(started) => {
                        self.transfer.error = None;
                        if !self.tasks.iter().any(|t| t.id == started.task.id) {
                            self.add_task(started.task.clone());
                        }
                        self.transfer.result = Some(crate::transfer_screen::TransferResult::new(started));
                    }
                    Err(e) => self.transfer.error = Some(e),
                }
            }
            LinkEvent::CommandsRead { app, result } => {
                self.busy.remove(&app);
                let name = app.display_name();
                match result {
                    Ok(list) => {
                        if let (Some(news), Some(u)) = (list.into_iter().find(|n| n.app == app), self.updates.iter_mut().find(|u| u.app == app)) {
                            u.whats_new = Some(news);
                        }
                        self.app_results.insert(app, (true, format!("Read {name}'s full command list and compared it again.")));
                    }
                    Err(e) => {
                        self.app_results.insert(app, (false, e));
                    }
                }
            }
            LinkEvent::Reviewed { app, result } => match result {
                Ok(list) => {
                    if let (Some(news), Some(u)) = (list.into_iter().find(|n| n.app == app), self.updates.iter_mut().find(|u| u.app == app)) {
                        u.whats_new = Some(news);
                    }
                }
                Err(e) => {
                    self.app_results.insert(app, (false, e));
                }
            },
            LinkEvent::AppOp { app, op, result } => {
                self.busy.remove(&app);
                self.progress.remove(&app);
                let warnings: Vec<String> = result
                    .as_ref()
                    .ok()
                    .filter(|_| matches!(op, AppOp::Apply { .. }))
                    .and_then(|v| v.get("warnings"))
                    .and_then(Value::as_array)
                    .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                    .unwrap_or_default();
                if warnings.is_empty() {
                    self.app_warnings.remove(&app);
                } else {
                    self.app_warnings.insert(app, warnings);
                }
                match result {
                    Err(e) => {
                        self.app_results.insert(app, (false, e));
                    }
                    Ok(plan) if matches!(op, AppOp::Prepare(_)) => match serde_json::from_value::<InstallPlan>(plan) {
                        Ok(plan) => {
                            self.app_results.remove(&app);
                            self.dialog = Some(Dialog::Install(plan));
                        }
                        Err(e) => {
                            self.app_results.insert(app, (false, format!("unexpected install plan: {e}")));
                        }
                    },
                    Ok(v) => {
                        self.app_results.insert(app, (true, op.done_message(app, &v)));
                    }
                }
            }
        }
    }

    /// The installed apps, as the Apps screen knows them.
    pub fn installed_apps(&self) -> Vec<CraftApp> {
        self.apps.iter().filter(|a| a.installed).map(|a| a.app).collect()
    }

    /// The first time the apps are known, the prompt goes to every installed one.
    fn seed_prompt_apps(&mut self) {
        if !self.prompt.seeded && !self.apps.is_empty() {
            self.prompt.apps = self.apps.iter().filter(|a| a.installed).map(|a| a.app).collect();
            self.prompt.seeded = true;
        }
    }

    /// The permission mode the prompt would run in (as shown).
    pub fn prompt_permission(&self) -> PermissionMode {
        self.prompt.permission.unwrap_or(self.defaults.permission)
    }

    pub fn prompt_agent(&self) -> AgentKind {
        self.prompt.agent.unwrap_or(self.defaults.agent)
    }

    /// "Auto-accept" of the next Plan first message.
    pub fn prompt_auto_accept(&self) -> bool {
        self.prompt.auto_accept.unwrap_or(self.defaults.auto_accept)
    }

    /// "Auto-next" of the next Plan first message.
    pub fn prompt_auto_next(&self) -> bool {
        self.prompt.auto_next.unwrap_or(self.defaults.auto_next)
    }

    /// "Generate images" of the next message.
    pub fn prompt_generates(&self) -> bool {
        self.prompt.generate_images.unwrap_or(self.defaults.generate_images)
    }

    /// How many pictures the next message makes before the user is asked.
    pub fn prompt_image_limit(&self) -> u32 {
        self.prompt.images_per_message.unwrap_or(self.defaults.images_per_message)
    }

    /// The open session's work in phases, when it has one.
    pub fn open_project(&self) -> Option<&craftcrew_proto::ipc::ProjectInfo> {
        let open = self.sessions.open.as_deref()?;
        self.sessions.view.as_ref().filter(|v| v.id() == open)?.info.summary.project.as_deref()
    }

    /// `agent`'s catalog, when it has come.
    pub fn catalog(&self, agent: AgentKind) -> Option<&AgentModels> {
        match self.catalogs.get(&agent) {
            Some(Catalog::Loaded(c)) => Some(c),
            _ => None,
        }
    }

    /// Ask for `agent`'s catalog once (the first time a picker needs it), or again with `refresh`.
    pub fn want_models(&mut self, agent: AgentKind, refresh: bool, actions: &mut Vec<crate::shell::Action>) {
        if refresh || !self.catalogs.contains_key(&agent) {
            self.catalogs.insert(agent, Catalog::Loading);
            actions.push(crate::shell::Action::LoadModels { agent, refresh });
        }
    }

    /// How the open session (or the new one) gives its messages to agents.
    pub fn session_mode(&self) -> craftcrew_proto::SessionMode {
        match &self.sessions.open {
            Some(id) => self.sessions.view.as_ref().filter(|v| v.id() == id).map(|v| v.info.summary.mode).unwrap_or_default(),
            None => self.sessions.new_mode.unwrap_or(self.defaults.session_mode),
        }
    }

    /// The chosen apps that are installed: the ones a message goes to.
    pub fn prompt_apps(&self) -> Vec<CraftApp> {
        self.prompt.apps.iter().copied().filter(|a| self.app(*a).installed).collect()
    }

    /// The template chosen for the next message, once the list knows it.
    pub fn prompt_template(&self) -> Option<&craftcrew_proto::ipc::TemplateInfo> {
        let id = self.prompt.template.as_deref()?;
        self.sessions.templates.as_ref()?.iter().find(|t| t.id == id)
    }

    /// The `sessions.send` params of the prompt (to the open session, or a new one), or why it
    /// cannot be sent. No app chosen: the agent may use any installed app — but in a session with
    /// an agent per app the apps say which agents get it.
    pub fn session_request(&self) -> Result<Value, String> {
        let text = self.prompt.text.trim();
        if text.is_empty() {
            return Err("Write a message.".into());
        }
        if self.sessions.open.is_some() && self.sessions.view.as_ref().is_some_and(|v| Some(v.id()) == self.sessions.open.as_deref() && v.working()) {
            return Err("The agent is still working on the last message; wait for it or cancel it.".into());
        }
        let apps = self.prompt_apps();
        let per_app = self.session_mode() == craftcrew_proto::SessionMode::PerApp;
        // Talk needs no app, and neither does a message to work in phases that is going (an answer
        // to the planner, talk about what waits).
        let needs_apps = !self.prompt.talk && !self.open_project().is_some_and(|p| p.state.is_open());
        if per_app && apps.is_empty() && needs_apps {
            return Err(NO_APP_PER_APP.into());
        }
        // Every choice is said, as shown: the session keeps them for its next messages ("" and
        // "default": Default again).
        let mut params = json!({"prompt": text, "apps": apps, "agent": self.prompt_agent()});
        params["model"] = json!(self.prompt.model.as_deref().map(str::trim).unwrap_or_default());
        params["effort"] = json!(self.prompt.effort.as_deref().unwrap_or_default());
        match &self.sessions.open {
            Some(id) => params["id"] = json!(id),
            // A new session's mode goes with its first message.
            None => params["mode"] = json!(self.session_mode()),
        }
        params["permission"] = match self.prompt.permission {
            Some(permission) => json!(permission),
            None => json!("default"),
        };
        if !self.prompt.folders.is_empty() {
            params["folders"] = json!(self.prompt.folders);
        }
        // A new session has no conversation to resume.
        if self.prompt.fresh && self.sessions.open.is_some() {
            params["fresh"] = json!(true);
        }
        // The mode: Talk, Plan first (with the auto modes as chosen), or work.
        params["plan_first"] = json!(self.prompt.plan_first);
        if self.prompt.plan_first {
            params["auto_accept"] = json!(self.prompt_auto_accept());
            params["auto_next"] = json!(self.prompt_auto_next());
        }
        params["talk"] = json!(self.prompt.talk);
        // Options › Images, when chosen: the session keeps it for its next messages.
        if let Some(on) = self.prompt.generate_images {
            params["generate_images"] = json!(on);
        }
        if let Some(max) = self.prompt.images_per_message {
            params["images_per_message"] = json!(max);
        }
        // An answer to what the last message asked goes on in exactly its conversation.
        if let Some(task) = &self.prompt.reply_to {
            params["reply_to"] = json!(task);
        }
        // A new session's skills and narrator go with its first message.
        if self.sessions.open.is_none()
            && let Some(skills) = &self.sessions.new_skills
        {
            params["skills"] = json!(skills);
        }
        if self.sessions.open.is_none()
            && let Some(narrator) = &self.sessions.new_narrator
        {
            params["narrator"] = json!(narrator);
        }
        // Talk goes without the template, which stays for the next work message.
        if !self.prompt.talk || self.prompt.template.is_none() {
            params["template"] = json!(self.prompt.template.as_deref().unwrap_or_default());
        }
        Ok(params)
    }

    /// Files and folders picked or dropped as the prompt's material: each once, missing paths
    /// refused with a word.
    pub fn add_material(&mut self, paths: impl IntoIterator<Item = std::path::PathBuf>) {
        for path in paths {
            if !path.is_dir() && !path.is_file() {
                self.prompt.error = Some(format!("{} is not a file or folder: drop or pick the material again.", path.display()));
                continue;
            }
            let text = path_text(&path);
            if !self.prompt.folders.contains(&text) {
                self.prompt.folders.push(text);
            }
        }
    }

    /// Files or folders dropped on the window. On the Recipes screen the first one fills the
    /// chosen recipe's path variable (the first empty one, else the first); anywhere else, and for
    /// a recipe that takes no path, they are the prompt's material.
    pub fn take_dropped(&mut self, paths: Vec<std::path::PathBuf>) {
        let variable = (self.screen == Screen::Recipes).then(|| self.recipes.path_variable()).flatten();
        match (variable, paths.first()) {
            (Some(name), Some(path)) => {
                self.recipes.vars.insert(name, path_text(path));
            }
            _ => self.add_material(paths),
        }
    }

    /// The status of `app` (a not installed one while the daemon has not said yet).
    pub fn app(&self, app: CraftApp) -> AppStatus {
        self.apps.iter().find(|a| a.app == app).cloned().unwrap_or(AppStatus {
            app,
            state: craftcrew_proto::ipc::AppState::NotInstalled,
            installed: false,
            path: None,
            version: None,
            running: false,
            pid: None,
            control_port: None,
            channel: craftcrew_proto::ipc::ChannelState::NoAnswer,
            cli_version: None,
            cli_matches: None,
            problem: None,
            started_by_craftcrew: false,
            source: craftcrew_proto::AppSource::Release,
            commit: None,
        })
    }

    /// The latest official version of `app`, when known.
    pub fn latest(&self, app: CraftApp) -> Option<&str> {
        self.updates.iter().find(|u| u.app == app).and_then(|u| u.latest.as_ref()).map(|r| r.version.as_str())
    }

    /// The newest task of `app` that runs or waits.
    pub fn running_task(&self, app: CraftApp) -> Option<&TaskSummary> {
        self.tasks.iter().find(|t| !t.state.is_terminal() && t.apps.contains(&app))
    }

    /// The last `n` lines of a task's stream.
    pub fn stream_tail(&self, task_id: &str, n: usize) -> Vec<&StreamLine> {
        self.streams.get(task_id).map(|s| s.iter().skip(s.len().saturating_sub(n)).collect()).unwrap_or_default()
    }

    /// "New session": the Sessions screen with no session open; the next message starts one.
    pub fn new_session(&mut self) {
        self.screen = Screen::Sessions;
        self.focus_composer = true;
        let from = self.sessions.open.clone();
        self.prompt.switch_session(from.as_deref(), None);
        // A new session starts from the defaults.
        if from.is_some() {
            let installed = self.installed_apps();
            self.prompt.take_settings(&craftcrew_proto::ipc::SessionSettings::default(), &installed);
        }
        self.prompt.settings_for = None;
        self.sessions.quiz = None;
        self.sessions.open = None;
        self.sessions.lane = None;
        self.sessions.skills_open = false;
        self.sessions.narrator_open = false;
        self.sessions.view = None;
        self.sessions.renaming = None;
        self.sessions.message = None;
        self.sessions.intent = None;
    }

    /// Open session `id` on the Sessions screen.
    pub fn open_session(&mut self, id: &str) {
        self.screen = Screen::Sessions;
        self.focus_composer = true;
        if self.sessions.open.as_deref() != Some(id) {
            let from = self.sessions.open.clone();
            self.prompt.switch_session(from.as_deref(), Some(id));
            self.prompt.settings_for = Some(id.to_owned());
            self.sessions.quiz = None;
            self.sessions.open = Some(id.to_owned());
            self.sessions.lane = None;
            self.sessions.skills_open = false;
            self.sessions.narrator_open = false;
            self.sessions.view = None;
            self.sessions.renaming = None;
            self.sessions.message = None;
            self.sessions.reload = true;
        }
    }

    /// A task the window did not know, at the top (newest first), keeping the list bounded.
    fn add_task(&mut self, task: TaskSummary) {
        self.tasks.insert(0, task);
        self.trim_tasks();
    }

    /// Drops the oldest finished tasks past [`TASKS_KEPT`]; what runs or waits always stays.
    fn trim_tasks(&mut self) {
        while self.tasks.len() > TASKS_KEPT {
            let Some(oldest) = self.tasks.iter().rposition(|t| t.state.is_terminal()) else { return };
            let gone = self.tasks.remove(oldest);
            self.streams.remove(&gone.id);
            self.jobs.remove(&gone.id);
        }
    }

    /// The settings file's state changed: an unusable one is said once on every screen (the same
    /// notice twice is one).
    fn settings_changed(&mut self) {
        if let Some((text, details)) = crate::health::settings_notice(&self.health.settings) {
            self.notices.error(text, Some(details));
        }
    }

    /// The tasks that work or wait now, newest first: what the sidebar's counter counts.
    pub fn working_tasks(&self) -> Vec<&TaskSummary> {
        self.tasks.iter().filter(|t| !t.state.is_terminal()).collect()
    }

    /// The shortcut that stops the open session's running message: asks first (the dialog).
    /// `false` when no message of the session on screen is working.
    pub fn ask_stop_message(&mut self) -> bool {
        if self.screen != Screen::Sessions || self.dialog.is_some() {
            return false;
        }
        let open = self.sessions.open.as_deref();
        let Some(task) = self.sessions.view.as_ref().filter(|v| open == Some(v.id())).and_then(|v| v.running()) else { return false };
        let title = task.title.lines().next().unwrap_or_default().to_owned();
        self.dialog = Some(Dialog::StopMessage { task: task.id.clone(), title });
        true
    }

    /// What the top bar's search finds for `query`: sessions by title, tasks by title (at most
    /// `limit` of each), newest first.
    pub fn search_results(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<SearchHit> = self
            .sessions
            .list
            .iter()
            .flatten()
            .filter(|s| s.title.to_lowercase().contains(&q))
            .take(limit)
            .map(|s| SearchHit::Session { id: s.id.clone(), title: s.title.clone(), messages: s.message_count })
            .collect();
        hits.extend(self.tasks.iter().filter(|t| t.title.to_lowercase().contains(&q) || t.id.starts_with(&q)).take(limit).map(|t| SearchHit::Task {
            id: t.id.clone(),
            title: t.title.clone(),
            state: t.state,
        }));
        hits
    }

    /// Tasks that still run or wait (what "Stop all" stops).
    pub fn active_tasks(&self) -> usize {
        self.tasks.iter().filter(|t| !t.state.is_terminal()).count()
    }

    /// The subscription badges of the top bar: Claude, then Codex, then Gemini once doctor found
    /// its CLI (an extra agent that is not installed has none).
    pub fn badges(&self) -> Vec<Badge> {
        AgentKind::ALL
            .iter()
            .filter(|&&agent| !agent.is_extra() || self.agents.iter().any(|a| a.agent == agent && !a.absent_extra()))
            .map(|&agent| {
                let name = agent_name(agent);
                match self.agents.iter().find(|a| a.agent == agent) {
                    None => {
                        Badge { agent, state: BadgeState::Unknown, text: format!("{name} · …"), tooltip: "Checking the subscription…".into() }
                    }
                    Some(a) if a.ok() => Badge {
                        agent,
                        state: BadgeState::Ok,
                        text: format!("{name} · {}", a.auth_method.as_deref().unwrap_or("subscription")),
                        tooltip: format!("{} {}", a.path.as_deref().unwrap_or(name), a.version.as_deref().unwrap_or_default()).trim().to_owned(),
                    },
                    Some(a) => Badge {
                        agent,
                        state: BadgeState::Problem,
                        text: format!("{name} · no subscription"),
                        tooltip: a.problem.clone().unwrap_or_else(|| "The agent cannot run on a subscription.".into()),
                    },
                }
            })
            .collect()
    }

    /// For the control channel's `ui.state`.
    pub fn to_json(&self) -> Value {
        json!({
            "screen": self.screen.id(),
            "screens": Screen::ALL.iter().map(|s| json!({"id": s.id(), "label": s.label()})).collect::<Vec<_>>(),
            "daemon": {"state": self.connection.id(), "message": self.connection.describe()},
            "badges": self.badges().iter().map(|b| json!({
                "agent": b.agent,
                "state": match b.state { BadgeState::Unknown => "unknown", BadgeState::Ok => "ok", BadgeState::Problem => "problem" },
                "text": b.text,
            })).collect::<Vec<_>>(),
            "apps": self.apps.iter().map(|a| json!({"app": a.app, "state": a.state, "version": a.version})).collect::<Vec<_>>(),
            "tasks": {"total": self.tasks.len(), "active": self.active_tasks()},
            "dialog": self.dialog.as_ref().map(|d| match d {
                Dialog::Restart(_) => "restart",
                Dialog::Install(_) => "install",
                Dialog::StopAll => "stop_all",
                Dialog::StopMessage { .. } => "stop_message",
                Dialog::SelfUpdate => "self_update",
            }),
            "viewer": self.viewer.as_ref().map(|v| json!({
                "path": v.current(),
                "index": v.index,
                "count": v.paths.len(),
                "compare": v.compare.as_ref().map(|c| json!({
                    "with": c.with,
                    "mode": match c.mode { crate::viewer::CompareMode::Side => "side", crate::viewer::CompareMode::Slider => "slider" },
                })),
            })),
            "notice": self.notices.last_text(),
            "notices": self.notices.iter().map(|n| json!({"tone": n.tone.id(), "text": n.text, "details": n.details})).collect::<Vec<_>>(),
            "prompt": {
                "text": self.prompt.text,
                "apps": self.prompt.apps,
                "agent": self.prompt_agent(),
                "permission": self.prompt_permission(),
                "confirm_dangerous": self.defaults.confirm_dangerous,
                "confirming": self.prompt.confirming,
                "sending": self.prompt.sending,
                "error": self.prompt.error,
            },
            "open_task": self.open_task,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use craftcrew_proto::ipc::AgentLogin;
    use craftcrew_proto::{PermissionMode, TaskKind, TaskState};

    use super::*;

    #[test]
    fn what_is_being_written_stays_with_its_session() {
        let mut state = UiState { screen: Screen::Sessions, ..UiState::default() };
        state.prompt.text = "A poster for the sale".into();
        state.prompt.folders = vec!["/u/logo.svg".into()];
        state.prompt.template = Some("spec-hero".into());
        state.prompt.plan_first = true;
        state.prompt.error = Some("Write a message.".into());
        // Another session: its own empty composer; nothing of the first one's message goes to it.
        state.open_session("s2");
        assert_eq!((state.prompt.text.as_str(), state.prompt.folders.len(), &state.prompt.template, state.prompt.plan_first), ("", 0, &None, false));
        assert_eq!(state.prompt.error, None);
        state.prompt.text = "Make it bigger".into();
        state.prompt.talk = true;
        state.prompt.reply_to = Some("t7".into());
        // Back to a new session: what was being written there is there again.
        state.new_session();
        assert_eq!((state.prompt.text.as_str(), state.prompt.folders.clone()), ("A poster for the sale", vec!["/u/logo.svg".to_owned()]));
        assert!(!state.prompt.talk && state.prompt.reply_to.is_none());
        state.open_session("s2");
        assert_eq!((state.prompt.text.as_str(), state.prompt.talk), ("Make it bigger", true));
        assert!(state.prompt.drafts.contains_key("") && !state.prompt.drafts.contains_key("s2"));
    }

    #[test]
    fn talk_only_a_reply_and_a_templates_plan_go_with_the_message() {
        let mut state = UiState { screen: Screen::Sessions, ..UiState::default() };
        state.sessions.new_mode = Some(craftcrew_proto::SessionMode::Single);
        state.prompt.text = "What do you think?".into();
        // Every choice is said as shown, so the session keeps it for its next messages.
        let plain = state.session_request().unwrap();
        assert!(plain.get("reply_to").is_none(), "{plain}");
        assert_eq!(
            (&plain["talk"], &plain["plan_first"], &plain["template"], &plain["model"], &plain["effort"], &plain["permission"]),
            (&json!(false), &json!(false), &json!(""), &json!(""), &json!(""), &json!("default")),
            "{plain}"
        );
        state.prompt.talk = true;
        state.prompt.reply_to = Some("t7".into());
        let request = state.session_request().unwrap();
        assert_eq!((request["talk"].clone(), request["reply_to"].clone()), (json!(true), json!("t7")));
        // Talk goes without the template, which the session keeps for its next work message.
        state.prompt.template = Some("campaign-launch".into());
        assert!(state.session_request().unwrap().get("template").is_none());
        state.prompt.talk = false;
        assert_eq!(state.session_request().unwrap()["template"], json!("campaign-launch"));
        assert_eq!(state.session_request().unwrap()["plan_first"], json!(false));
        state.prompt.plan_first = true;
        assert_eq!(state.session_request().unwrap()["plan_first"], json!(true));
        // An opened session's composer takes what its messages were sent with; a new one, the
        // defaults.
        state.prompt.template = None;
        state.open_session("s5");
        let settings = craftcrew_proto::ipc::SessionSettings {
            agent: Some(AgentKind::Codex),
            model: Some("gpt-6-luna".into()),
            permission: Some(PermissionMode::Auto),
            apps: Some(vec![CraftApp::PhotoCraft]),
            template: Some("spec-hero-reveal".into()),
            ..Default::default()
        };
        let info: craftcrew_proto::ipc::SessionInfo = serde_json::from_value(json!({"id": "s5", "title": "x", "workdir": "/w/s5",
            "created_at": 0, "updated_at": 0, "message_count": 1, "state": "done", "agent": "codex", "settings": settings, "messages": []}))
        .unwrap();
        state.apply(LinkEvent::SessionLoaded(Ok(info)));
        let p = &state.prompt;
        assert_eq!(
            (p.agent, p.model.as_deref(), p.permission, p.apps.iter().copied().collect::<Vec<_>>(), p.template.as_deref(), p.plan_first),
            (Some(AgentKind::Codex), Some("gpt-6-luna"), Some(PermissionMode::Auto), vec![CraftApp::PhotoCraft], Some("spec-hero-reveal"), false)
        );
        state.new_session();
        assert_eq!((state.prompt.agent, state.prompt.template.as_deref(), state.prompt.permission), (None, None, None));
        // With an agent per app, work names its apps; talk needs none.
        state.prompt.plan_first = false;
        state.prompt.template = None;
        state.sessions.new_mode = Some(craftcrew_proto::SessionMode::PerApp);
        assert_eq!(state.session_request().unwrap_err(), NO_APP_PER_APP);
        state.prompt.talk = true;
        assert!(state.session_request().is_ok());
    }

    fn agent(agent: AgentKind, login: AgentLogin) -> AgentStatus {
        AgentStatus {
            agent,
            path: Some(format!("/usr/local/bin/{}", agent.as_str())),
            version: Some("1.0".into()),
            login,
            auth_method: Some(if agent == AgentKind::Claude { "claude.ai" } else { "ChatGPT" }.into()),
            subscription_type: None,
            problem: (login != AgentLogin::Subscription).then(|| "Log in: codex login".into()),
        }
    }

    fn task(id: &str, state: TaskState) -> TaskSummary {
        TaskSummary {
            id: id.into(),
            kind: TaskKind::Agent,
            state,
            apps: vec![],
            agent: Some(AgentKind::Claude),
            permission: PermissionMode::Standard,
            title: "x".into(),
            created_at: 0,
            started_at: None,
            finished_at: None,
            session: None,
            fresh_reason: None,
            crew_role: None,
            crew_step: None,
            intent: None,
            phase: None,
            template: None,
            end_reason: None,
        }
    }

    #[test]
    fn screens_parse_by_id_and_label() {
        for s in Screen::ALL {
            assert_eq!(Screen::parse(s.id()), Some(s));
            assert_eq!(Screen::parse(s.label()), Some(s));
        }
        assert_eq!(Screen::parse("none"), None);
    }

    #[test]
    fn who_did_it_and_with_what() {
        assert_eq!(agent_label(AgentKind::Codex, Some("gpt-6-sol"), Some("high")), "Codex · gpt-6-sol · high");
        assert_eq!(agent_label(AgentKind::Gemini, None, Some("low")), "Antigravity · low");
        assert!(agent_hint(AgentKind::Gemini).contains("`agy`") && agent_hint(AgentKind::Gemini).contains("Gemini"));
        assert_eq!(AGENT_NAMES.map(|(_, name)| name), ["Claude", "Codex", "Antigravity"]);
        assert_eq!(agent_label(AgentKind::Claude, Some(""), None), "Claude");
    }

    #[test]
    fn another_agent_or_model_resets_what_does_not_fit() {
        let catalogs = crate::demo::catalogs();
        let codex = match catalogs.get(&AgentKind::Codex) {
            Some(Catalog::Loaded(c)) => c.clone(),
            other => panic!("{other:?}"),
        };
        let mut p = PromptState::default();
        p.set_agent(AgentKind::Codex);
        p.set_model(Some("gpt-6.1-sol".into()), Some(&codex));
        p.effort = Some("ultra".into());
        p.set_model(Some("gpt-6-sol".into()), Some(&codex));
        assert_eq!(p.effort.as_deref(), Some("ultra"), "GPT-6-Sol takes ultra too");
        p.set_model(Some("gpt-6-luna".into()), Some(&codex));
        assert_eq!((p.model.as_deref(), p.effort), (Some("gpt-6-luna"), None), "GPT-6-Luna does not");
        p.effort = Some("high".into());
        p.set_agent(AgentKind::Claude);
        assert_eq!((p.agent, p.model, p.effort), (Some(AgentKind::Claude), None, None));
    }

    #[test]
    fn badges_follow_doctor() {
        let mut s = UiState::default();
        assert!(s.badges().iter().all(|b| b.state == BadgeState::Unknown));
        let report = DoctorReport {
            agents: vec![agent(AgentKind::Claude, AgentLogin::Subscription), agent(AgentKind::Codex, AgentLogin::NotLoggedIn)],
            apps: vec![],
            updates: vec![],
            shell_api_vars: vec![],
            daemon_api_vars: vec![],
            narration: Default::default(),
            gemini_user_mcp_servers: vec![],
            deps: vec![],
            codex_user: Default::default(),
            cli_checks: vec![],
            capabilities: vec![],
            settings: Default::default(),
        };
        s.apply(LinkEvent::Doctor(report));
        let b = s.badges();
        assert_eq!((b[0].state, b[0].text.as_str()), (BadgeState::Ok, "Claude · claude.ai"));
        assert_eq!((b[1].state, b[1].text.as_str()), (BadgeState::Problem, "Codex · no subscription"));
        assert_eq!(b[1].tooltip, "Log in: codex login");
        assert_eq!(b.len(), 2, "no Gemini badge without its report");
        let mut gemini = agent(AgentKind::Gemini, AgentLogin::NotLoggedIn);
        gemini.path = None;
        let mut report = DoctorReport {
            agents: vec![agent(AgentKind::Claude, AgentLogin::Subscription), gemini],
            apps: vec![],
            updates: vec![],
            shell_api_vars: vec![],
            daemon_api_vars: vec![],
            narration: Default::default(),
            gemini_user_mcp_servers: vec![],
            deps: vec![],
            codex_user: Default::default(),
            cli_checks: vec![],
            capabilities: vec![],
            settings: Default::default(),
        };
        s.apply(LinkEvent::Doctor(report.clone()));
        assert_eq!(s.badges().len(), 2, "`agy` is not installed: no badge");
        if let Some(g) = report.agents.get_mut(1) {
            g.path = Some("/Users/ana/.local/bin/agy".into());
        }
        s.apply(LinkEvent::Doctor(report));
        assert_eq!(s.badges().iter().map(|b| b.agent).collect::<Vec<_>>(), AgentKind::ALL);
    }

    #[test]
    fn pushed_tasks_are_upserted() {
        let mut s = UiState::default();
        s.apply(LinkEvent::Tasks(vec![task("a", TaskState::Running)]));
        s.apply(LinkEvent::Push(Push::Task(task("b", TaskState::Queued))));
        s.apply(LinkEvent::Push(Push::Task(task("a", TaskState::Done))));
        assert_eq!(s.tasks.iter().map(|t| (t.id.as_str(), t.state)).collect::<Vec<_>>(), [("b", TaskState::Queued), ("a", TaskState::Done)]);
        assert_eq!(s.active_tasks(), 1);
    }

    #[test]
    fn connection_and_notice() {
        let mut s = UiState::unavailable("no craftcrew");
        assert_eq!(s.to_json()["daemon"]["state"], "unavailable");
        s.apply(LinkEvent::Failed { method: "tasks.cancel_all".into(), error: "x".into() });
        s.apply(LinkEvent::Failed { method: "sessions.rename".into(), error: "no such session".into() });
        // Two failures are two notices, in plain words; what the daemon said is kept for "Details".
        assert_eq!(s.notices.texts(), ["Could not stop the tasks: x.", "Could not rename the session: no such session."]);
        assert_eq!(s.notices.iter().next().and_then(|n| n.details.as_deref()), Some("tasks.cancel_all: x"));
        assert_eq!(s.to_json()["notice"], "Could not rename the session: no such session.");
        assert_eq!(s.to_json()["notices"][0]["tone"], "error");
        s.apply(LinkEvent::Notice("Tasks stopped: 2.".into()));
        assert_eq!(s.notices.last().map(|n| n.tone), Some(crate::notices::NoticeTone::Ok));
        s.apply(LinkEvent::Connected(HelloReply { protocol: 1, version: "0.1.0".into(), pid: 7, ..Default::default() }));
        assert!(s.connection.is_connected() && s.notices.is_empty());
        assert_eq!(s.to_json()["daemon"]["message"], "Connected to daemon 0.1.0 (pid 7)");
    }

    #[test]
    fn the_tasks_and_their_streams_do_not_grow_without_end() {
        let say = |id: &str, text: &str| LinkEvent::Push(Push::Event { task_id: id.into(), event: AgentEvent::Text { text: text.into() } });
        let mut s = UiState::default();
        // Two that keep working, then far more finished ones than are kept.
        s.apply(LinkEvent::Push(Push::Task(task("run1", TaskState::Running))));
        s.apply(LinkEvent::Push(Push::Task(task("wait1", TaskState::WaitingApproval))));
        s.apply(say("run1", "still at it"));
        for n in 0..TASKS_KEPT + 120 {
            let id = format!("t{n}");
            s.apply(LinkEvent::Push(Push::Task(task(&id, TaskState::Running))));
            s.apply(say(&id, "working"));
            assert_eq!(s.stream_tail(&id, 5).len(), 1);
            s.apply(LinkEvent::Push(Push::Task(task(&id, TaskState::Done))));
            // Finished: its stream is dropped, and a late line does not bring it back.
            s.apply(say(&id, "a late line"));
            assert!(!s.streams.contains_key(&id), "{id}");
        }
        assert_eq!(s.tasks.len(), TASKS_KEPT);
        assert_eq!(s.streams.len(), 1, "only the task that still runs has a stream");
        assert_eq!(s.stream_tail("run1", 5).len(), 1);
        // The oldest finished ones went; what works stays however old, and the newest is first.
        assert!(s.tasks.iter().any(|t| t.id == "run1") && s.tasks.iter().any(|t| t.id == "wait1"));
        assert!(!s.tasks.iter().any(|t| t.id == "t0"));
        assert_eq!(s.tasks.first().map(|t| t.id.as_str()), Some(format!("t{}", TASKS_KEPT + 119).as_str()));
        assert_eq!(s.active_tasks(), 2);
        // A whole list from the daemon is bounded the same way, and drops the streams it ends.
        let mut all: Vec<TaskSummary> = (0..TASKS_KEPT + 10).map(|n| task(&format!("d{n}"), TaskState::Done)).collect();
        all.push(task("run1", TaskState::Done));
        s.apply(LinkEvent::Tasks(all));
        assert_eq!(s.tasks.len(), TASKS_KEPT);
        assert!(s.streams.is_empty());
    }
}
