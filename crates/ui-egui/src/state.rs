//! What the window shows: the screen, the link to the daemon and what the daemon last said. Only
//! [`UiState::apply`] changes it from the daemon's side, so a test builds any state without one.

use orkestar_proto::AgentKind;
use orkestar_proto::ipc::{AgentStatus, AppStatus, DoctorReport, HelloReply, Push, TaskSummary};
use serde_json::{Value, json};

/// The screens of the left menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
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
    pub const ALL: [Screen; 7] = [Screen::Apps, Screen::Tasks, Screen::Transfer, Screen::Recipes, Screen::Updates, Screen::Settings, Screen::Audit];

    pub const fn label(self) -> &'static str {
        match self {
            Screen::Apps => "Aplikacije",
            Screen::Tasks => "Zadaci",
            Screen::Transfer => "Prenos",
            Screen::Recipes => "Recepti",
            Screen::Updates => "Ažuriranja",
            Screen::Settings => "Podešavanja",
            Screen::Audit => "Audit",
        }
    }

    /// For the control channel (`ui.state`, `ui.set {screen}`).
    pub const fn id(self) -> &'static str {
        match self {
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

/// The link to `ork daemon`.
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
}

impl Connection {
    pub fn is_connected(&self) -> bool {
        matches!(self, Connection::Connected { .. })
    }

    /// One line for the window, in Serbian.
    pub fn describe(&self) -> String {
        match self {
            Connection::Connecting => "Povezujem se sa daemon-om…".into(),
            Connection::Starting => "Daemon ne radi; pokrećem ga…".into(),
            Connection::Connected { version, pid } => format!("Povezano sa daemon-om {version} (pid {pid})"),
            Connection::Unavailable(why) => format!("Daemon nije dostupan: {why}"),
        }
    }

    fn id(&self) -> &'static str {
        match self {
            Connection::Connecting => "connecting",
            Connection::Starting => "starting",
            Connection::Connected { .. } => "connected",
            Connection::Unavailable(_) => "unavailable",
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
    /// „Claude · claude.ai“.
    pub text: String,
    /// The problem, or where the CLI is.
    pub tooltip: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiState {
    pub screen: Screen,
    pub connection: Connection,
    /// From `doctor`; empty until it answers.
    pub agents: Vec<AgentStatus>,
    pub apps: Vec<AppStatus>,
    /// Newest first.
    pub tasks: Vec<TaskSummary>,
    /// The last error of something the window asked for.
    pub notice: Option<String>,
}

pub const fn agent_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude",
        AgentKind::Codex => "Codex",
    }
}

impl UiState {
    /// A window without a daemon, saying why.
    pub fn unavailable(why: impl Into<String>) -> Self {
        Self { connection: Connection::Unavailable(why.into()), ..Self::default() }
    }

    pub fn apply(&mut self, event: LinkEvent) {
        match event {
            LinkEvent::Connecting => self.connection = Connection::Connecting,
            LinkEvent::Starting => self.connection = Connection::Starting,
            LinkEvent::Connected(hello) => {
                self.connection = Connection::Connected { version: hello.version, pid: hello.pid };
                self.notice = None;
            }
            LinkEvent::Unavailable(why) => self.connection = Connection::Unavailable(why),
            LinkEvent::Doctor(report) => {
                self.agents = report.agents;
                self.apps = report.apps;
            }
            LinkEvent::Apps(apps) => self.apps = apps,
            LinkEvent::Tasks(tasks) => self.tasks = tasks,
            LinkEvent::Push(Push::Task(task)) => match self.tasks.iter_mut().find(|t| t.id == task.id) {
                Some(t) => *t = task,
                None => self.tasks.insert(0, task),
            },
            LinkEvent::Push(Push::App(app)) => match self.apps.iter_mut().find(|a| a.app == app.app) {
                Some(a) => *a = app,
                None => self.apps.push(app),
            },
            // Shown by the screens that come later.
            LinkEvent::Push(Push::Event { .. } | Push::Approval(_)) => {}
            LinkEvent::Failed { method, error } => self.notice = Some(format!("{method}: {error}")),
        }
    }

    /// Tasks that still run or wait (what „Zaustavi sve“ stops).
    pub fn active_tasks(&self) -> usize {
        self.tasks.iter().filter(|t| !t.state.is_terminal()).count()
    }

    /// The subscription badges of the top bar: Claude, then Codex.
    pub fn badges(&self) -> Vec<Badge> {
        AgentKind::ALL
            .iter()
            .map(|&agent| {
                let name = agent_name(agent);
                match self.agents.iter().find(|a| a.agent == agent) {
                    None => Badge { agent, state: BadgeState::Unknown, text: format!("{name} · …"), tooltip: "Proveravam pretplatu…".into() },
                    Some(a) if a.ok() => Badge {
                        agent,
                        state: BadgeState::Ok,
                        text: format!("{name} · {}", a.auth_method.as_deref().unwrap_or("pretplata")),
                        tooltip: format!("{} {}", a.path.as_deref().unwrap_or(name), a.version.as_deref().unwrap_or_default()).trim().to_owned(),
                    },
                    Some(a) => Badge {
                        agent,
                        state: BadgeState::Problem,
                        text: format!("{name} · bez pretplate"),
                        tooltip: a.problem.clone().unwrap_or_else(|| "Agent ne može da radi preko pretplate.".into()),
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
            "notice": self.notice,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use orkestar_proto::ipc::AgentLogin;
    use orkestar_proto::{PermissionMode, TaskKind, TaskState};

    use super::*;

    fn agent(agent: AgentKind, login: AgentLogin) -> AgentStatus {
        AgentStatus {
            agent,
            path: Some(format!("/usr/local/bin/{}", agent.as_str())),
            version: Some("1.0".into()),
            login,
            auth_method: Some(if agent == AgentKind::Claude { "claude.ai" } else { "ChatGPT" }.into()),
            subscription_type: None,
            problem: (login != AgentLogin::Subscription).then(|| "Prijavi se: codex login".into()),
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
        }
    }

    #[test]
    fn screens_parse_by_id_and_label() {
        for s in Screen::ALL {
            assert_eq!(Screen::parse(s.id()), Some(s));
            assert_eq!(Screen::parse(s.label()), Some(s));
        }
        assert_eq!(Screen::parse("nema"), None);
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
        };
        s.apply(LinkEvent::Doctor(report));
        let b = s.badges();
        assert_eq!((b[0].state, b[0].text.as_str()), (BadgeState::Ok, "Claude · claude.ai"));
        assert_eq!((b[1].state, b[1].text.as_str()), (BadgeState::Problem, "Codex · bez pretplate"));
        assert_eq!(b[1].tooltip, "Prijavi se: codex login");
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
        let mut s = UiState::unavailable("nema ork-a");
        assert_eq!(s.to_json()["daemon"]["state"], "unavailable");
        s.apply(LinkEvent::Failed { method: "tasks.cancel_all".into(), error: "x".into() });
        assert_eq!(s.notice.as_deref(), Some("tasks.cancel_all: x"));
        s.apply(LinkEvent::Connected(HelloReply { protocol: 1, version: "0.1.0".into(), pid: 7 }));
        assert!(s.connection.is_connected() && s.notice.is_none());
        assert_eq!(s.to_json()["daemon"]["message"], "Povezano sa daemon-om 0.1.0 (pid 7)");
    }
}
