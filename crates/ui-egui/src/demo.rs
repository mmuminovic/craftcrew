//! A made-up state to look at the window without a daemon (`craftcrew-app --demo`, the kittest
//! tests): the sketch's example, VectorCraft and PhotoCraft installed and working, the other four
//! not installed, with screenshots drawn in memory.

use std::collections::VecDeque;

use craftcrew_proto::ipc::{
    AgentLogin, AgentStatus, AppState, AppStatus, AppUpdate, ApprovalInfo, ChannelState, CommandsSummary, RecipeRunInfo, RecipeRunSummary,
    RecipeStepInfo, RecipeStepPlan, Release, ReleaseAsset, TaskInfo, TaskSummary, Unreviewed, UpdateState, WhatsNew,
};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};
use egui::{Color32, ColorImage};
use serde_json::json;

use crate::state::{Connection, StreamLine, UiState};
use craftcrew_proto::results::{FileKind, FileRole, ResultFile, ResultsManifest};

use crate::files::{FileEntry, Listing, Scan};
use crate::task_detail::TaskDetail;

/// The demo's screenshots, as [`UiState::shots`] names them.
pub const VECTORCRAFT_SHOT: &str = "demo:vectorcraft.png";
pub const PHOTOCRAFT_SHOT: &str = "demo:photocraft.png";

fn app(app: CraftApp, state: AppState, version: Option<&str>, port: u16) -> AppStatus {
    let installed = state != AppState::NotInstalled;
    AppStatus {
        app,
        state,
        installed,
        path: installed.then(|| format!("/Applications/{}.app", app.display_name())),
        version: version.map(str::to_owned),
        running: matches!(state, AppState::RunningWithChannel | AppState::RunningWithoutChannel),
        pid: None,
        control_port: Some(port),
        channel: if state == AppState::RunningWithChannel { ChannelState::Responds } else { ChannelState::NoAnswer },
        cli_version: None,
        cli_matches: None,
        problem: None,
        started_by_craftcrew: false,
        source: craftcrew_proto::AppSource::Release,
        commit: None,
    }
}

/// What PhotoCraft's last update brought (as the real 0.12.0 → 0.15.1 did, before the contour
/// commands were documented): two commands waiting for review.
fn photocraft_whats_new() -> WhatsNew {
    let ids = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let added = ids(&[
        "layer.layerStyle.contours.delete",
        "layer.layerStyle.contours.list",
        "layer.layerStyle.contours.load",
        "layer.layerStyle.contours.new",
        "layer.layerStyle.contours.save",
        "layer.xmpMetadata",
        "layerComp.reorder",
        "tools.firstBrush",
        "tools.lastBrush",
        "tools.nextBrush",
        "tools.previousBrush",
    ]);
    let waiting =
        |id: &str, label: &str, word: &str| Unreviewed { id: id.into(), label: Some(label.into()), version: "0.7.0".into(), word: word.into() };
    WhatsNew {
        headless: false,
        app: CraftApp::PhotoCraft,
        version: "0.7.0".into(),
        summary: CommandsSummary {
            previous: Some("0.6.0".into()),
            informative: false,
            added,
            removed: Vec::new(),
            changed: ids(&["file.new", "layer.translate"]),
            suspicious: ids(&["layer.layerStyle.contours.delete", "layer.layerStyle.contours.load"]),
            removed_documented: Vec::new(),
        },
        unreviewed: vec![
            waiting("layer.layerStyle.contours.delete", "Delete Contour", "delete"),
            waiting("layer.layerStyle.contours.load", "Load Contours…", "load"),
        ],
        updated_at: None,
    }
}

fn update(app: CraftApp, installed: Option<&str>, latest: &str) -> AppUpdate {
    AppUpdate {
        app,
        installed: installed.map(str::to_owned),
        latest: Some(Release {
            tag: format!("v{latest}"),
            version: latest.to_owned(),
            name: None,
            published_at: None,
            url: None,
            dmg: Some(ReleaseAsset {
                name: format!("{app}-{latest}-macos-universal.dmg"),
                url: format!("https://github.com/storytold/{app}/releases/download/v{latest}/{app}-{latest}-macos-universal.dmg"),
                size: None,
            }),
            cli_zip: None,
            sums: None,
            portable: None,
            platform: None,
            msi: None,
        }),
        state: if installed.is_some() { UpdateState::UpToDate } else { UpdateState::Available },
        checked_at: None,
        error: None,
        cached: true,
        previous: None,
        source: craftcrew_proto::AppSource::Release,
        commit: None,
        build_log: None,
        whats_new: None,
    }
}

fn agent(agent: AgentKind, method: &str) -> AgentStatus {
    AgentStatus {
        agent,
        path: Some(format!("/opt/homebrew/bin/{}", agent.as_str())),
        version: Some(
            match agent {
                AgentKind::Claude => "2.1.305",
                AgentKind::Codex => "0.163.0",
                AgentKind::Gemini => "1.4.3",
            }
            .into(),
        ),
        login: AgentLogin::Subscription,
        auth_method: Some(method.to_owned()),
        subscription_type: None,
        problem: None,
    }
}

/// What each CLI offers (as `craftcrew agents models` read it on a Mac in October 2026).
pub fn catalogs() -> std::collections::BTreeMap<AgentKind, crate::state::Catalog> {
    use craftcrew_proto::ipc::{AgentModel, AgentModels, CatalogSource};
    let strings = |s: &[&str]| s.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    let model = |id: &str, name: &str, efforts: &[&str], default: Option<&str>| AgentModel {
        id: id.into(),
        name: name.into(),
        efforts: strings(efforts),
        default_effort: default.map(str::to_owned),
    };
    let all = ["low", "medium", "high", "xhigh", "max"];
    let with_ultra = ["low", "medium", "high", "xhigh", "max", "ultra"];
    let catalog = |agent, models, efforts: &[&str], default: Option<&str>, version: &str| AgentModels {
        agent,
        models,
        efforts: strings(efforts),
        default_effort: default.map(str::to_owned),
        source: CatalogSource::Cli,
        cli_version: Some(version.into()),
        error: None,
    };
    [
        catalog(
            AgentKind::Claude,
            vec![
                model("fable", "Fable", &all, None),
                model("opus", "Opus", &all, None),
                model("sonnet", "Sonnet", &all, None),
                model("haiku", "Haiku", &all, None),
            ],
            &all,
            None,
            "2.1.305",
        ),
        catalog(
            AgentKind::Codex,
            vec![
                model("gpt-6.1-sol", "GPT-6.1-Sol", &with_ultra, Some("low")),
                model("gpt-6-sol", "GPT-6-Sol", &with_ultra, Some("medium")),
                model("gpt-6-luna", "GPT-6-Luna", &all, Some("medium")),
                model("gpt-5.6-luna", "GPT-5.6-Luna", &all, Some("medium")),
            ],
            &with_ultra,
            Some("low"),
            "0.163.0",
        ),
        catalog(
            AgentKind::Gemini,
            vec![
                model("gemini-3.8-flash-high", "Gemini 3.8 Flash (High)", &[], None),
                model("gemini-3.8-flash-low", "Gemini 3.8 Flash (Low)", &[], None),
                model("claude-sonnet-4-6", "Claude Sonnet 4.6 (Thinking)", &all, None),
            ],
            &all,
            None,
            "1.4.3",
        ),
    ]
    .into_iter()
    .map(|c| (c.agent, crate::state::Catalog::Loaded(c)))
    .collect()
}

/// A followed job's report, as the hub words it.
const EXPORT_JOB: &str = "PhotoCraft: file.export 42% (job 7, 35 s)";

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

fn task(id: &str, app: CraftApp, agent: AgentKind, permission: PermissionMode, title: &str) -> TaskSummary {
    let started = now() - 134_000;
    TaskSummary {
        id: id.to_owned(),
        kind: TaskKind::Agent,
        state: TaskState::Running,
        apps: vec![app],
        agent: Some(agent),
        permission,
        title: title.to_owned(),
        created_at: started,
        started_at: Some(started),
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

fn stream(lines: &[StreamLine]) -> VecDeque<StreamLine> {
    lines.iter().cloned().collect()
}

/// The sample sessions that open from the list (the one open first, and the crew's).
static SESSIONS: std::sync::Mutex<Vec<craftcrew_proto::ipc::SessionInfo>> = std::sync::Mutex::new(Vec::new());

/// The sample session `id`, when the sample state has it.
pub fn session(id: &str) -> Option<craftcrew_proto::ipc::SessionInfo> {
    SESSIONS.lock().ok()?.iter().find(|s| s.summary.id == id).cloned()
}

/// The folder of the demo's session with an agent per app.
const CREW_FOLDER: &str = "~/CraftCrew/sessions/jz8k2q";

/// What the demo's sessions made, as the daemon's manifests would say it (`sessions.results`),
/// and what else is in their folders.
fn manifests(id: &str) -> (Vec<ResultsManifest>, Vec<FileEntry>) {
    let made = |path: &str, bytes: u64, role: FileRole, named: bool| ResultFile {
        path: path.into(),
        kind: FileKind::of(path),
        bytes,
        role,
        named,
        ..ResultFile::default()
    };
    let message = |n: u32, tasks: &[&str], files: Vec<ResultFile>| ResultsManifest {
        schema: 1,
        session: id.into(),
        message: n,
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        updated_at: now(),
        files,
    };
    match id {
        "jz8k2q" => (
            vec![
                message(
                    1,
                    &["dmo010"],
                    vec![
                        made(LOGO_PNG, 148_300, FileRole::Result, true),
                        made("vectorcraft/v1/logo.svg", 18_204, FileRole::Result, true),
                        made("vectorcraft/v1/logo.vectorcraft", 96_480, FileRole::Result, false),
                    ],
                ),
                message(
                    2,
                    &["dmo020", "dmo021", "dmo022", "dmo023"],
                    vec![
                        made(POSTER_PNG, 2_412_550, FileRole::Result, true),
                        made("photocraft/v1/poster.photocraft", 9_804_112, FileRole::Result, false),
                        made(BADGE_PNG, 96_100, FileRole::Result, true),
                        made("work/badge-check.md", 1_240, FileRole::Work, false),
                    ],
                ),
            ],
            vec![
                FileEntry::new(CREW_FOLDER, "assets/concert.jpg", 3_904_220, FileRole::Asset),
                FileEntry::new(CREW_FOLDER, "crew.md", 2_180, FileRole::Other),
            ],
        ),
        _ => (
            Vec::new(),
            vec![
                FileEntry::new(PHASES_FOLDER, "plan.md", 3_100, FileRole::Other),
                FileEntry::new(PHASES_FOLDER, "assets/script.md", 5_800, FileRole::Asset),
                FileEntry::new(PHASES_FOLDER, VOICE, VOICE_BYTES, FileRole::Asset),
                FileEntry::new(PHASES_FOLDER, PREVIEW_CLIP, CLIP_BYTES, FileRole::Preview),
                FileEntry::new(PHASES_FOLDER, PREVIEW_HOOK, 184_300, FileRole::Preview),
                FileEntry::new(PHASES_FOLDER, PREVIEW_END, 201_900, FileRole::Preview),
            ],
        ),
    }
}

/// A demo session as the window shows it: its messages, and its files as the link would have
/// read them.
pub fn session_view(info: craftcrew_proto::ipc::SessionInfo) -> crate::sessions_screen::SessionView {
    let (manifests, files) = manifests(&info.summary.id);
    let listing = Listing::new(&info.summary.workdir, &manifests, Scan { files, ..Scan::default() });
    let mut view = crate::sessions_screen::SessionView::new(info);
    view.files = std::sync::Arc::new(listing);
    view.stale = false;
    view
}

pub fn state() -> UiState {
    use CraftApp::*;
    let mut s = UiState { connection: Connection::Demo, media_tools: crate::media_tools_view::demo(), ..UiState::default() };
    s.apps = vec![
        app(VectorCraft, AppState::RunningWithChannel, Some("0.9.0"), 7979),
        app(PhotoCraft, AppState::RunningWithChannel, Some("0.7.0"), 7878),
        app(LightCraft, AppState::NotInstalled, None, 7980),
        app(DesignCraft, AppState::NotInstalled, None, 7981),
        app(EffectCraft, AppState::NotInstalled, None, 9877),
        app(FilmCraft, AppState::NotInstalled, None, 9876),
        app(FigCraft, AppState::NotInstalled, None, 7982),
        app(SoundCraft, AppState::NotInstalled, None, 7801),
        app(AniCraft, AppState::NotInstalled, None, 7992),
        app(MaterialCraft, AppState::NotInstalled, None, 7988),
        app(TextureCraft, AppState::NotInstalled, None, 7987),
        app(SolidCraft, AppState::NotInstalled, None, 7989),
        app(CADCraft, AppState::NotInstalled, None, 7983),
        // Used only headless: installed, with its CLI.
        AppStatus { cli_version: Some("0.19.0".into()), ..app(PdfCraft, AppState::NotRunning, Some("0.19.0"), 7991) },
        app(WordCraft, AppState::NotInstalled, None, 7986),
        app(GridCraft, AppState::NotInstalled, None, 7985),
        app(DeckCraft, AppState::NotInstalled, None, 7984),
    ];
    s.updates = vec![
        update(VectorCraft, Some("0.9.0"), "0.9.0"),
        AppUpdate { whats_new: Some(photocraft_whats_new()), ..update(PhotoCraft, Some("0.7.0"), "0.7.0") },
        update(LightCraft, None, "0.6.0"),
        update(DesignCraft, None, "0.6.0"),
        update(EffectCraft, None, "0.8.0"),
        update(FilmCraft, None, "0.6.0"),
        update(FigCraft, None, "0.6.0"),
        update(SoundCraft, None, "0.7.0"),
        update(AniCraft, None, "0.3.0"),
        update(MaterialCraft, None, "0.2.0"),
        update(TextureCraft, None, "0.4.0"),
        update(SolidCraft, None, "0.30.1"),
        update(CADCraft, None, "0.18.0"),
        update(PdfCraft, Some("0.19.0"), "0.19.0"),
        update(WordCraft, None, "0.16.0"),
        update(GridCraft, None, "0.17.0"),
        update(DeckCraft, None, "0.16.0"),
    ];
    if let Some(vc) = s.updates.first_mut() {
        vc.previous = Some("0.8.2".into());
    }
    s.agents = vec![agent(AgentKind::Claude, "claude.ai"), agent(AgentKind::Codex, "ChatGPT"), agent(AgentKind::Gemini, "Google account")];
    // What `doctor` found for the CLIs: all within the tested versions; `agy` said that this
    // account has no Auto mode.
    s.cli_checks = vec![craftcrew_proto::drift::CliCheck {
        agent: AgentKind::Gemini,
        version: Some("1.4.3".into()),
        tested_from: "1.4.3".into(),
        tested_to: "1.5.25".into(),
        standing: craftcrew_proto::drift::CliStanding::Tested,
        probe: craftcrew_proto::drift::CliProbe {
            state: craftcrew_proto::drift::ProbeState::Ok,
            detail: None,
            notes: vec!["in the \"Auto\" mode: --mode auto is not available for this account; continuing in the default mode.".into()],
        },
    }];
    // What Settings › Health shows: all well but an API key in the shell and the user's own MCP
    // servers in Antigravity.
    s.health = crate::health::Health {
        known: true,
        narration: craftcrew_proto::ipc::NarrationHealth { edge_ok: Some(true), afconvert: true, afplay: true, ..Default::default() },
        shell_api_vars: vec!["ANTHROPIC_API_KEY".into()],
        gemini_mcp_servers: vec!["figma".into(), "notion".into()],
        ..Default::default()
    };
    // An export a running task waits for, as the sidebar's list shows it.
    s.jobs.insert("dmo002".into(), crate::progress::Job { text: EXPORT_JOB.into(), fraction: Some(0.42) });
    s.catalogs = catalogs();
    s.agent_defaults.insert(AgentKind::Codex, crate::state::AgentChoice { model: "gpt-6-sol".into(), effort: String::new() });
    s.tasks = vec![
        task("dmo001", VectorCraft, AgentKind::Claude, PermissionMode::Standard, "Logo for Sarajevo Jazz"),
        // Belongs to the crew's session: the sidebar's list of what works leads there.
        TaskSummary {
            session: Some("jz8k2q".into()),
            ..task("dmo002", PhotoCraft, AgentKind::Codex, PermissionMode::Dangerous, "Contrast and stage lights")
        },
        TaskSummary {
            state: TaskState::Done,
            apps: vec![VectorCraft, PhotoCraft],
            finished_at: Some(now() - 600_000),
            session: None,
            started_at: Some(now() - 731_000),
            ..task("dmo000", VectorCraft, AgentKind::Claude, PermissionMode::Standard, POSTER)
        },
    ];
    if let Some(t) = s.tasks.first_mut() {
        t.state = TaskState::WaitingApproval;
    }
    s.streams.insert(
        "dmo001".into(),
        stream(&[
            StreamLine::Tool("→ vectorcraft engine.commands".into()),
            StreamLine::Tool("→ vectorcraft engine.execute shape.rectangle".into()),
            StreamLine::Tool("→ vectorcraft ui.screenshot".into()),
            StreamLine::Say("The logo is ready, now tuning the typography.".into()),
        ]),
    );
    s.streams.insert(
        "dmo002".into(),
        stream(&[
            StreamLine::Tool("→ photocraft auth".into()),
            StreamLine::Tool("→ photocraft document.inspect".into()),
            StreamLine::Tool("→ photocraft engine.commands".into()),
            StreamLine::Say("Raising the contrast and bringing out the stage lights.".into()),
        ]),
    );
    s.settings.path = Some("~/.craftcrew/config.toml".into());
    s.settings.config = Some(json!({
        "app_dirs": ["/Applications", "~/Applications"], "install_dir": "/Applications",
        "default_agent": "claude", "default_mode": "per_app", "default_permission": "standard", "confirm_dangerous": true,
        "max_turns": 40, "approval_timeout_s": 300, "isolate_mcp": true, "isolate_skills": true,
        "concurrency": {"global": 3, "per_app": 1, "claude": 2, "codex": 2},
        "apps": {"photocraft": {"default_permission": "read", "always_on": true}},
        "updates": {"check_every_hours": 6, "keep_old_versions": 2},
        "sessions": {"stall_minutes": 20, "max_minutes": 0},
        "media": {"skill_dir": "", "job_minutes": 120},
        "ui": {"control_port": 7990},
        "skills": {"disabled": [], "sources": ["~/.claude/skills", "~/.agents/skills"]},
        "narration": {
            "provider": "edge", "max_chars": 5000,
            "edge": {"language": "bs-BA", "voice": "bs-BA-VesnaNeural", "rate": "+0%", "pitch": "+0Hz"},
            "elevenlabs": {"model": "eleven_multilingual_v2", "voice": "21m00Tcm4TlvDq8ikWAM", "voice_name": "Rachel", "language": "",
                "speed": 1.0, "stability": 0.5, "similarity": 0.75},
        },
    }));
    s.settings.narrator = narrator();
    s.settings.limits = vec![(AgentKind::Claude, None), (AgentKind::Codex, Some(now() + 2 * 3_600_000 + 5 * 60_000))];
    let record = |id: i64, ago_min: i64, action: &str, task: Option<&str>, details: serde_json::Value| craftcrew_proto::ipc::AuditRecord {
        id,
        ts: now() - ago_min * 60_000,
        action: action.into(),
        task_id: task.map(str::to_owned),
        details,
    };
    s.audit = Some(vec![
        record(6, 2, "dangerous_run", Some("dmo002"), json!({"agent": "codex", "apps": ["photocraft"], "source": "explicit"})),
        record(5, 9, "approval", Some("dmo001"), json!({"app": "vectorcraft", "action": "file.close", "decision": "denied", "by": "desktop"})),
        record(4, 31, "approval", Some("dmo000"), json!({"app": "photocraft", "action": "file.place", "decision": "always", "by": "desktop"})),
        record(3, 75, "update", None, json!({"app": "vectorcraft", "from": "0.8.2", "to": "0.9.0", "result": "ok"})),
        record(8, 76, "update", None, json!({"app": "vectorcraft", "from": "0.8.2", "to": "0.9.0", "result": "failed"})),
        record(
            7,
            1450,
            "app_stop",
            None,
            json!({"app": "lightcraft", "pid": 17782, "reason": "started_by_craftcrew", "force": false, "outcome": "stopped"}),
        ),
        record(2, 1440, "install", None, json!({"app": "photocraft", "from": null, "to": "0.7.0", "result": "ok"})),
        record(1, 1500, "dangerous_run", Some("dmo-old"), json!({"agent": "claude", "apps": ["vectorcraft"], "source": "global"})),
    ]);
    let usage = |i: u64, o: u64, turns: u32| {
        Some(craftcrew_proto::ipc::TaskUsage { input_tokens: Some(i), output_tokens: Some(o), turns: Some(turns), ..Default::default() })
    };
    let rows = [("20:31", 0, usage(48_210, 3_904, 14)), ("20:29", 1, None), ("20:18", 2, usage(126_480, 9_115, 23))];
    s.history.result = Some(craftcrew_proto::ipc::HistoryPage {
        total: 3,
        offset: 0,
        tasks: rows
            .into_iter()
            .filter_map(|(when, i, usage)| {
                Some(craftcrew_proto::ipc::HistoryRow { summary: s.tasks.get(i)?.clone(), usage, when: format!("12.10. {when}") })
            })
            .collect(),
    });
    // The Transfer screen: PhotoCraft's photo into the VectorCraft poster, as in the sketch, and
    // the last transfer done.
    let doc = |title: &str, active: bool, size: &str| craftcrew_proto::ipc::OpenDocument {
        title: title.into(),
        active,
        dirty: false,
        size: Some(size.into()),
    };
    let options = |app, documents, formats: &[&str], place: Option<&str>| craftcrew_proto::ipc::TransferOptions {
        app,
        documents,
        documents_note: None,
        formats: formats.iter().map(|f| (*f).to_owned()).collect(),
        place_unsupported: place.map(str::to_owned),
        open_unsupported: None,
        checked: true,
    };
    s.transfer.from = Some(PhotoCraft);
    s.transfer.to = Some(VectorCraft);
    s.transfer.options.insert(
        PhotoCraft,
        options(
            PhotoCraft,
            vec![doc("concert.jpg", true, "2400 × 1600"), doc("portrait.psd", false, "1200 × 1800")],
            &["png", "jpg", "tiff", "psd", "webp"],
            Some("PhotoCraft automation refuses file.placeEmbedded, file.placeLinked and file.import.*"),
        ),
    );
    s.transfer.options.insert(VectorCraft, options(VectorCraft, vec![doc("poster.svg", true, "1080 × 1350")], &["svg", "pdf", "png", "jpg"], None));
    s.transfer.asked = [PhotoCraft, VectorCraft].into_iter().collect();
    s.transfer.result = Some(crate::transfer_screen::TransferResult {
        task: TaskSummary {
            kind: TaskKind::Transfer,
            state: TaskState::Done,
            apps: vec![PhotoCraft, VectorCraft],
            agent: None,
            title: "Transfer PhotoCraft → VectorCraft: png, place into the active document".into(),
            started_at: Some(now() - 120_000),
            finished_at: Some(now() - 119_000),
            session: None,
            ..task("dmo003", PhotoCraft, AgentKind::Claude, PermissionMode::Standard, "")
        },
        agent_reason: None,
        to: VectorCraft,
        screenshot: Some(VECTORCRAFT_SHOT.into()),
        text: Some(
            "PhotoCraft → VectorCraft: \"concert\" exported as png and placed into the active document (~/CraftCrew/exchange/concert-20261012-203110.png)."
                .into(),
        ),
    });
    // The Recipes screen: the built-in recipes, as on a Mac with VectorCraft and PhotoCraft.
    let step = |id: &str, kind: &str, apps: &[&str], needs: &[&str], permission: Option<PermissionMode>| craftcrew_proto::ipc::RecipeStepEntry {
        id: id.into(),
        kind: kind.into(),
        apps: apps.iter().map(|a| (*a).to_owned()).collect(),
        needs: needs.iter().map(|n| (*n).to_owned()).collect(),
        permission,
    };
    let var = |name: &str, description: &str, default: Option<&str>| craftcrew_proto::ipc::RecipeVarInfo {
        name: name.into(),
        description: Some(description.into()),
        default: default.map(str::to_owned),
        kind: String::new(),
        choices: Vec::new(),
    };
    let typed = |var: craftcrew_proto::ipc::RecipeVarInfo, kind: &str, choices: &[&str]| craftcrew_proto::ipc::RecipeVarInfo {
        kind: kind.into(),
        choices: choices.iter().map(|c| (*c).to_owned()).collect(),
        ..var
    };
    let recipe = |key: &str, name: &str, description: &str, apps: Vec<CraftApp>, vars, steps| {
        let missing = apps.iter().copied().filter(|a| !matches!(a, VectorCraft | PhotoCraft)).collect();
        craftcrew_proto::ipc::RecipeEntry {
            key: key.into(),
            name: name.into(),
            description: description.into(),
            builtin: true,
            origin: "built-in".into(),
            source: format!("name = \"{name}\""),
            apps,
            missing,
            permission: None,
            vars,
            steps,
            errors: vec![],
            warnings: vec![],
        }
    };
    s.recipes.list = Some(vec![
        recipe(
            "raw-to-pdf",
            "RAW to PDF",
            "LightCraft develops the RAW, PhotoCraft retouches it, DesignCraft lays out the page and exports a PDF.",
            vec![PhotoCraft, LightCraft, DesignCraft],
            vec![
                var("raw", "RAW photo (absolute path)", None),
                var("out", "Where the PDF goes", None),
                var("title", "Title on the page", Some("Concert")),
            ],
            vec![
                step("develop", "agent", &["lightcraft"], &[], None),
                step("to-photocraft", "transfer", &["lightcraft", "photocraft"], &["develop"], None),
                step("retouch", "agent", &["photocraft"], &["to-photocraft"], None),
                step("new-document", "app", &["designcraft"], &[], None),
                step("to-designcraft", "transfer", &["photocraft", "designcraft"], &["retouch", "new-document"], None),
                step("layout", "agent", &["designcraft"], &["to-designcraft"], None),
                step("pdf", "app", &["designcraft"], &["layout"], None),
            ],
        ),
        recipe(
            "same-prompt-everywhere",
            "Same prompt everywhere",
            "The same task in every installed app (an agent per app), then a summary with a screenshot from each.",
            vec![],
            vec![var("prompt", "What the agent should do in each app", None)],
            vec![step("everywhere", "agent", &["all installed"], &[], None), step("summary", "summary", &[], &["everywhere"], None)],
        ),
        recipe(
            "logo-everywhere",
            "Logo in every format",
            "The active VectorCraft document as SVG, PDF and PNG (1x, 2x, 3x), then a preview in PhotoCraft. Without AI.",
            vec![VectorCraft, PhotoCraft],
            vec![var("name", "Base of the file names", Some("logo"))],
            vec![step("files", "app", &["vectorcraft"], &[], None), step("preview", "transfer", &["vectorcraft", "photocraft"], &["files"], None)],
        ),
        recipe(
            "better-of-two",
            "Better of two",
            "Claude and Codex do the same task, each in its own headless session; a judge picks the better one.",
            vec![VectorCraft],
            vec![var("task", "What needs to be done", None), var("input", "The file they work on", None)],
            vec![
                step("a", "agent", &["{{vars.app}}"], &[], None),
                step("b", "agent", &["{{vars.app}}"], &[], None),
                step("judge", "agent", &["{{vars.app}}"], &["a", "b"], Some(PermissionMode::Read)),
            ],
        ),
        // Work on files: the variables say what they are (a file to browse for, one of a few values).
        recipe(
            "video-to-shorts",
            "Video to shorts",
            "Vertical shorts from one long video: the media tools find its scenes, an agent chooses the moments, and the media tools cut \
each one, crop it to 9:16 and export it for the platform.",
            vec![FilmCraft],
            vec![
                typed(var("video", "The long video", None), "file", &[]),
                var("count", "How many shorts", Some("3")),
                typed(var("platform", "Where the shorts go", Some("shorts")), "choice", &["shorts", "reels", "tiktok"]),
                typed(var("captions", "Burn captions written from the speech into each short", Some("no")), "choice", &["no", "yes"]),
            ],
            vec![
                step("scenes", "tool", &[], &[], None),
                step("choose", "agent", &["filmcraft"], &["scenes"], Some(PermissionMode::Read)),
                step("cut", "tool", &[], &["choose"], None),
                step("export", "tool", &[], &["cut"], None),
                step("captions", "tool", &[], &["export"], None),
            ],
        ),
    ]);
    s.recipes.dirty = false;
    s.recipes.runs = Some(["rp0002", "rp0001"].iter().filter_map(|id| recipe_run(id)).map(|r| r.summary).collect());
    s.history.stats = Some(craftcrew_proto::ipc::TaskStats {
        since: 0,
        total: 3,
        by_agent: vec![(AgentKind::Claude, 2), (AgentKind::Codex, 1)],
        by_app: vec![(VectorCraft, 2), (PhotoCraft, 2)],
        done: 1,
        failed: 0,
        cancelled: 0,
        active: 2,
        limit_hits: 1,
    });
    s.history.dirty = false;
    s.prompt.text = "Make a poster for the \"Sarajevo Jazz\" concert: a logo in VectorCraft, edit the photo in PhotoCraft, then put them \
together and export a PNG."
        .into();
    s.prompt.apps = [VectorCraft, PhotoCraft].into_iter().collect();
    s.prompt.seeded = true;
    s.shots.insert(VectorCraft, VECTORCRAFT_SHOT.into());
    s.shots.insert(PhotoCraft, PHOTOCRAFT_SHOT.into());
    sessions(&mut s);
    s.capabilities = Some(capabilities());
    // A newer CraftCrew is out: the top bar offers it.
    s.self_update = Some(craftcrew_proto::ipc::SelfUpdate {
        current: "0.1.0".into(),
        latest: Some("0.2.0".into()),
        newer: true,
        notes: Some("- Sessions: an agent per app, and a coordinator for messages that need several apps.\n- The session's journal, crew.md.\n- An Update button when a new version is out.".into()),
        page: Some("https://github.com/mmuminovic/craftcrew/releases/tag/v0.2.0".into()),
        asset: Some("CraftCrew-macos-universal.zip".into()),
        ..craftcrew_proto::ipc::SelfUpdate::default()
    });
    s
}

/// The Sessions screen: a poster made in a session with an agent per app — a logo by the
/// VectorCraft agent, a message for both apps done by a crew (a plan of two steps and its answer),
/// a PhotoCraft message still working — and an older session.
fn sessions(s: &mut UiState) {
    use craftcrew_proto::SessionMode;
    use craftcrew_proto::ipc::{SessionAgent, SessionInfo, SessionMessage, SessionSummary};
    let workdir = CREW_FOLDER;
    let summary = |id: &str, title: &str, count: u32, state: TaskState, ago: i64| SessionSummary {
        id: id.into(),
        title: title.into(),
        workdir: format!("~/CraftCrew/sessions/{id}"),
        created_at: now() - ago - 600_000,
        updated_at: now() - ago,
        message_count: count,
        state: Some(state),
        agent: Some(AgentKind::Claude),
        skills: None,
        mode: SessionMode::Single,
        agents: Vec::new(),
        narrator: None,
        project: None,
        settings: Default::default(),
        progress: None,
    };
    // A task of the session: (id, its apps, its part in a crew, its step), started `ago` ms ago.
    let task_of = |id: &str, apps: &[CraftApp], role: Option<&str>, step: Option<&str>, prompt: &str, state: TaskState, ago: i64| {
        let started = now() - ago;
        let usage = (state == TaskState::Done)
            .then(|| json!({"input_tokens": 61_200, "output_tokens": 1_850, "turns": 6, "cache_read_tokens": 55_900, "context_tokens": 24_300}));
        TaskInfo {
            summary: TaskSummary {
                state,
                apps: apps.to_vec(),
                session: Some("jz8k2q".into()),
                created_at: started - 2_000,
                started_at: Some(started),
                finished_at: (state == TaskState::Done).then_some(started + 48_000),
                crew_role: role.map(str::to_owned),
                crew_step: step.map(str::to_owned),
                intent: None,
                phase: None,
                template: None,
                ..task(id, apps.first().copied().unwrap_or(CraftApp::VectorCraft), AgentKind::Claude, PermissionMode::Standard, prompt)
            },
            batch_id: role.map(|_| "dmo020".to_owned()),
            prompt: prompt.into(),
            permission_source: Some("global".into()),
            session_id: Some(format!("{id}-conversation")),
            workdir: workdir.into(),
            final_text: None,
            error: None,
            usage,
            model: Some("opus".into()),
            effort: Some("high".into()),
            max_turns: None,
            parent: None,
            folders: Vec::new(),
        }
    };
    let message = |task: TaskInfo, answer: Option<&str>, events: Vec<AgentEvent>| SessionMessage {
        task: TaskInfo { final_text: answer.map(str::to_owned), ..task },
        events,
        approvals: Vec::new(),
    };
    let call = |app: &str, command: &str| AgentEvent::ToolCall { name: "app_execute".into(), input: json!({"app": app, "command": command}) };
    let (vc, ph) = (&[CraftApp::VectorCraft][..], &[CraftApp::PhotoCraft][..]);
    let logo = message(
        task_of(
            "dmo010",
            vc,
            None,
            None,
            "Make a logo for the \"Sarajevo Jazz\" concert: a saxophone and the name, dark blue and gold.",
            TaskState::Done,
            1_500_000,
        ),
        Some("The logo is ready: **logo.svg** and **logo.png** in the session folder. A saxophone in gold on dark blue, the name set in Futura."),
        vec![
            call("vectorcraft", "file.new"),
            call("vectorcraft", "shape.path"),
            AgentEvent::Text { text: "Drawing the saxophone, then the lettering.".into() },
            call("vectorcraft", "file.export.svg"),
            AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: VECTORCRAFT_SHOT.into() },
        ],
    );
    // A message for both apps: the coordinator's plan, two steps, the answer.
    let plan = "```json\n{\"steps\": [\
        {\"id\": \"badge\", \"app\": \"vectorcraft\", \"prompt\": \"Make a square badge of logo.svg for the poster corner and save badge.png (1200 px).\", \"needs\": []},\
        {\"id\": \"poster\", \"app\": \"photocraft\", \"prompt\": \"Open concert.jpg, place badge.png in the top right corner, export poster.png.\", \"needs\": [\"badge\"]}],\
        \"note\": \"The badge first, then the poster.\"}\n```";
    let ask = "Put the logo on the concert photo as a poster, with a square badge version of the logo in the corner.";
    let coordinator = message(task_of("dmo020", &[], Some("coordinator"), None, ask, TaskState::Done, 900_000), Some(plan), Vec::new());
    let badge = message(
        task_of("dmo021", vc, Some("step"), Some("badge"), "Make a square badge of logo.svg…", TaskState::Done, 850_000),
        Some("badge.png is saved (1200 × 1200)."),
        vec![
            call("vectorcraft", "file.open"),
            call("vectorcraft", "file.export.png"),
            AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: VECTORCRAFT_SHOT.into() },
        ],
    );
    let poster = message(
        task_of("dmo022", ph, Some("step"), Some("poster"), "Open concert.jpg, place badge.png…", TaskState::Done, 780_000),
        Some("poster.png is exported (3000 × 4000)."),
        vec![
            call("photocraft", "app.open"),
            AgentEvent::Text { text: "Placing badge.png in the top right corner.".into() },
            AgentEvent::Screenshot { app: CraftApp::PhotoCraft, path: PHOTOCRAFT_SHOT.into() },
        ],
    );
    let answer = message(
        task_of("dmo023", &[], Some("merge"), None, "The steps of your plan have ended.", TaskState::Done, 700_000),
        Some("The poster is ready: **poster.png** in the session folder, with the gold badge (**badge.png**) in the top right corner."),
        Vec::new(),
    );
    let warmer = message(
        task_of("dmo030", ph, None, None, "Make the poster's colors a little warmer.", TaskState::Running, 40_000),
        None,
        vec![
            call("photocraft", "app.open"),
            AgentEvent::Text { text: "Opening poster.png and warming the midtones.".into() },
            call("photocraft", "file.export"),
            // A followed job: the hub reports it every few seconds, the view keeps the last.
            AgentEvent::Progress { text: EXPORT_JOB.into(), done: Some(42), total: Some(100) },
        ],
    );
    let mut open = summary("jz8k2q", "Sarajevo Jazz poster", 6, TaskState::Running, 60_000);
    open.mode = SessionMode::PerApp;
    // What the daemon tells of its working message: in a call that waits for the export.
    open.progress = Some(craftcrew_proto::progress::MessageProgress {
        done: 0,
        total: 1,
        parts: vec![craftcrew_proto::progress::PartProgress {
            task: Some("dmo030".into()),
            name: "message".into(),
            app: Some(CraftApp::PhotoCraft),
            agent: Some(AgentKind::Claude),
            state: TaskState::Running,
            tool: Some("app_wait".into()),
            in_call: true,
            idle_s: Some(95),
            stalled: false,
            waits: None,
        }],
    });
    let lane = |app: CraftApp, messages: u32, last: &str, context: u64, state: TaskState| SessionAgent {
        app,
        agent: AgentKind::Claude,
        messages,
        last_task: last.into(),
        context_tokens: Some(context),
        state: Some(state),
    };
    open.agents =
        vec![lane(CraftApp::VectorCraft, 2, "dmo021", 31_800, TaskState::Done), lane(CraftApp::PhotoCraft, 2, "dmo030", 120_400, TaskState::Running)];
    let day = 86_400_000;
    // A storyboard: its stills were generated here, its clips the user makes (the hand-off).
    let board = summary(GENERATED_SESSION, "Storyboard for the 30 s spot", 1, TaskState::Done, 8 * day);
    let board_info = generated_session(&task_of, &message, board.clone());
    // A promo video in phases: the plan approved, two phases approved (one by Auto-accept), the
    // voice-over waits for review.
    let (phased, phased_messages) = phases_session(&task_of, &message, now());
    s.sessions.list = Some(vec![
        phased.clone(),
        open.clone(),
        summary("p4m1xa", "Holiday photos, warmer tones", 3, TaskState::Done, day + 3_600_000),
        summary("k2v9rc", "Promo images for the app launch", 12, TaskState::Done, 2 * day),
        summary("w7d4nt", "Logo variants for the bakery", 5, TaskState::Failed, 4 * day),
        board.clone(),
    ]);
    // The crew's session is on the list (it opens from there); the one in phases is open.
    let crew = SessionInfo { summary: open, messages: vec![logo, coordinator, badge, poster, answer, warmer], handoff: None };
    let _ = workdir;
    s.sessions.open = Some(phased.id.clone());
    let phased_info = SessionInfo { summary: phased, messages: phased_messages, handoff: None };
    if let Ok(mut kept) = SESSIONS.lock() {
        *kept = vec![phased_info.clone(), crew, board_info];
    }
    s.sessions.view = Some(session_view(phased_info));
    media(s);
    let skill = |name: &str, description: &str, enabled: bool| craftcrew_proto::ipc::SkillInfo {
        name: name.into(),
        description: description.into(),
        builtin: true,
        enabled,
    };
    s.sessions.skills = Some(vec![
        skill("craftcrew-basics", "How to work in the ArtCraft apps through the CraftCrew tools.", true),
        skill("brand-kit", "The brand's colors, fonts and logo in brand.json, for every file of a campaign.", true),
        skill("promo-video", "A short promo video for social media, from structure to export.", false),
    ]);
    s.settings.skills = s.sessions.skills.clone().unwrap_or_default();
    let template = |id: &str, name: &str, category: &str, description: &str, skills: &[&str], plan_first: bool| craftcrew_proto::ipc::TemplateInfo {
        generator: false,
        generator_note: None,
        id: id.into(),
        name: name.into(),
        category: category.into(),
        description: description.into(),
        skills: skills.iter().map(|s| (*s).to_owned()).collect(),
        plan_first,
        builtin: true,
        fields: vec!["PRODUCT".into(), "BRAND".into(), "AUDIENCE".into(), "KEY_MESSAGE".into()],
        body: None,
    };
    s.sessions.templates = Some(vec![
        template(
            "spec-hero-reveal",
            "Hero product reveal (15 s, one-take 2.5D)",
            "Spec ad",
            "One-take 2.5D launch spot for a new physical product; the product lands mid-spot.",
            &["spec-ad", "music-for-video"],
            false,
        ),
        template(
            "spec-fragrance-luxury",
            "Fragrance luxury film (30 s)",
            "Spec ad",
            "A slow, glide-only film for a perfume launch.",
            &["spec-ad"],
            false,
        ),
        template(
            "promo-product-in-hand",
            "Product in hand (Reels/TikTok, 15 s)",
            "Promo video",
            "A fast 9:16 ad around the product in hand.",
            &["promo-video"],
            false,
        ),
        template(
            "ugc-honest-review",
            "Honest review (real creator, 30 s)",
            "UGC video",
            "A brief and a shot list for a real creator's review.",
            &["ugc-video"],
            false,
        ),
        template(
            "print-event-poster",
            "Event poster (500×700 mm, A3, Instagram)",
            "Posters & print",
            "One poster system for print and social.",
            &["graphic-design"],
            false,
        ),
        template(
            "campaign-app-launch",
            "Mobile app launch",
            "Full campaigns",
            "A whole launch campaign, from strategy to delivery, phase by phase.",
            &["campaign-plan"],
            true,
        ),
        template(
            "photo-single-fix",
            "Fix one photo (straighten, light, color, clean-up)",
            "Photo editing",
            "One photo made right for its use, with a before/after board. The original stays untouched.",
            &["photo-edit"],
            false,
        ),
        template(
            "photo-portrait-retouch",
            "Portrait retouch (natural, for a profile or a team page)",
            "Photo editing",
            "A portrait cleaned up the way a careful photographer would; the person unchanged.",
            &["photo-edit"],
            false,
        ),
        template(
            "photo-background-replace",
            "Background replaced or cleaned",
            "Photo editing",
            "The subject cut out cleanly and set on a new or tidied background.",
            &["photo-edit"],
            false,
        ),
        template(
            "edit-talking-head-shorten-caption",
            "Talking head shortened and captioned",
            "Video editing",
            "A recording of a person talking, tightened and captioned for social.",
            &["video-editing"],
            false,
        ),
        template(
            "edit-reformat-finished-video",
            "Finished video into other formats",
            "Video editing",
            "One finished video delivered as 9:16, 1:1 and 16:9, reframed shot by shot.",
            &["video-editing"],
            false,
        ),
        template(
            "edit-clean-level-sound",
            "Sound of a video cleaned and leveled",
            "Video editing",
            "Noise down, voices level, loudness to the platform's target.",
            &["video-editing"],
            false,
        ),
    ]);
}

const POSTER: &str = "Poster \"Sarajevo Jazz\": logo in VectorCraft, photo in PhotoCraft, PNG";

/// A demo task: id, apps, part in a crew, step, prompt, state, started how long ago.
type TaskOf<'a> = &'a dyn Fn(&str, &[CraftApp], Option<&str>, Option<&str>, &str, TaskState, i64) -> TaskInfo;
/// A demo message: the task with its answer and events.
type MessageOf<'a> = &'a dyn Fn(TaskInfo, Option<&str>, Vec<AgentEvent>) -> craftcrew_proto::ipc::SessionMessage;

/// The demo's session in phases: its summary (with the project) and its messages.
fn phases_session(
    task_of: TaskOf<'_>,
    message: MessageOf<'_>,
    t: i64,
) -> (craftcrew_proto::ipc::SessionSummary, Vec<craftcrew_proto::ipc::SessionMessage>) {
    use craftcrew_proto::ipc::{ProjectInfo, SessionSummary};
    use serde_json::Value;
    let plan = json!({"brief": "A 15-second promo for the app launch, for Reels, with a voice-over.", "phases": [
        {"id": "brief", "title": "Script and hooks", "deliverable": "script.md: 5 hooks scored, the shot list", "review": "Read the hooks", "done": ["One hook chosen"]},
        {"id": "material", "title": "Key frames", "deliverable": "A still per shot", "review": "The contact sheet", "done": ["Every shot has a still"], "apps": ["photocraft"]},
        {"id": "voice", "title": "Voice-over", "deliverable": "The lines recorded, vo-script.md", "review": "Listen to the lines", "done": ["Under 15 s"], "apps": ["filmcraft"]},
        {"id": "preview", "title": "Rough cut", "deliverable": "A half-resolution render", "review": "Watch the preview", "done": ["The first 3 s pass"], "apps": ["filmcraft"]}],
        "missing": ["A screen recording of the app"], "assumptions": ["English voice-over"]});
    let plan_text = format!("Four phases, each with something quick to look at before the finals.\n\n```craftcrew-plan\n{plan}\n```");
    let report = |summary: &str, not_done: &[&str], files: &[&str], previews: &[&str]| json!({"summary": summary, "done": ["The criteria of the phase"], "not_done": not_done, "files": files, "previews": previews, "notes": []});
    let brief = report("Five hooks scored; \"The result first\" won. The shot list adds up to 15 s.", &[], &["assets/script.md"], &[]);
    let material = report("Six key frames, one per shot.", &[], &["photocraft/v1/sheet.png"], &[]);
    let voice = report(
        "Four lines recorded with the session's narrator; 14.2 s in all.",
        &["The last line runs 0.3 s into the end card"],
        &[VOICE, "assets/vo-script.md"],
        &[PREVIEW_CLIP, PREVIEW_HOOK, PREVIEW_END],
    );
    let answer = |r: &Value| format!("Done.\n\n```craftcrew-phase\n{r}\n```");
    let prompt = |n: u32, title: &str, id: &str| format!("This is phase {n} of 4 of work in phases the user approved: **{title}** (`{id}`).");
    let messages = vec![
        message(
            task_of("dph010", &[], None, None, "A 15-second promo video for the app launch, with a voice-over.", TaskState::Done, 3_000_000),
            Some(&plan_text),
            Vec::new(),
        ),
        message(
            task_of("dph011", &[], None, None, &prompt(1, "Script and hooks", "brief"), TaskState::Done, 2_600_000),
            Some(&answer(&brief)),
            Vec::new(),
        ),
        message(
            task_of("dph012", &[CraftApp::PhotoCraft], None, None, &prompt(2, "Key frames", "material"), TaskState::Done, 1_800_000),
            Some(&answer(&material)),
            Vec::new(),
        ),
        message(
            task_of("dph013", &[CraftApp::FilmCraft], None, None, &prompt(3, "Voice-over", "voice"), TaskState::Done, 600_000),
            Some(&answer(&voice)),
            Vec::new(),
        ),
        // Talk while the phase waits: answered, nothing changed, and the change asked for offered
        // back as one click on Improve.
        message(
            task_of("dph014", &[], None, None, "Why does the voice sound so fast? Could it be calmer?", TaskState::Done, 120_000),
            Some(
                "The lines are spoken at normal speed, but the script has 46 words for 15 seconds, so there is no room to breathe. A calmer \
                 read needs fewer words or a slower voice.\n\n```craftcrew-proposal\n{\"work\": \"Cut the script to 34 words (drop the second \
                 benefit), and narrate it again at 0.9 speed in a warmer voice.\"}\n```",
            ),
            Vec::new(),
        ),
    ];
    let phase = |n: u32, id: &str, state: &str, task: &str, report: Option<&Value>, auto: bool| {
        json!({"n": n, "id": id, "title": plan["phases"][(n - 1) as usize]["title"], "state": state, "iteration": u32::from(task != "-"), "task": task,
            "report": report, "auto_approved": auto, "locked": if state == "approved" { json!(["assets/script.md"]) } else { json!([]) }, "updated_at": t})
    };
    let project: Option<ProjectInfo> = serde_json::from_value(json!({
        "id": "dpr001", "session": "f5ph2s", "state": "phase_review", "plan_task": "dph010", "plan_version": 1, "plan": plan, "asking": false,
        "auto_accept": false, "auto_next": true, "auto_approved_count": 1, "current": 3,
        "phases": [phase(1, "brief", "approved", "dph011", Some(&brief), true), phase(2, "material", "approved", "dph012", Some(&material), false),
            phase(3, "voice", "review", "dph013", Some(&voice), false), phase(4, "preview", "pending", "-", None, false)],
        "created_at": t - 3_000_000, "updated_at": t
    }))
    .ok();
    let summary = SessionSummary {
        id: "f5ph2s".into(),
        title: "Promo video for the launch".into(),
        workdir: PHASES_FOLDER.into(),
        created_at: t - 3_100_000,
        updated_at: t - 500_000,
        message_count: 5,
        state: Some(TaskState::Done),
        agent: Some(AgentKind::Claude),
        skills: None,
        mode: craftcrew_proto::SessionMode::Single,
        agents: Vec::new(),
        narrator: None,
        project: project.map(Box::new),
        settings: Default::default(),
        progress: None,
    };
    (summary, messages)
}

/// The demo's recipe runs: "RAW to PDF" as it goes (retouching, in dangerous mode), and
/// "Better of two" done, with the judge's decision.
pub fn recipe_run(id: &str) -> Option<RecipeRunInfo> {
    use craftcrew_proto::RecipeStepState::{Done, Pending, Running};
    let t = now();
    let plan =
        |id: &str, kind: &str, needs: &[&str], apps: &[&str], what: &str, mode: Option<PermissionMode>, agent: Option<AgentKind>| RecipeStepPlan {
            id: id.into(),
            kind: kind.into(),
            needs: needs.iter().map(|n| (*n).to_owned()).collect(),
            apps: apps.iter().map(|a| (*a).to_owned()).collect(),
            what: what.into(),
            permission: mode,
            permission_source: mode.map(|_| "recipe step".to_owned()),
            agent,
            headless: false,
        };
    let step =
        |id: &str, kind: &str, state, apps: Vec<CraftApp>, tasks: &[&str], output: Option<&str>, files: &[&str], at: Option<(i64, Option<i64>)>| {
            RecipeStepInfo {
                id: id.into(),
                kind: kind.into(),
                state,
                apps,
                tasks: tasks.iter().map(|x| (*x).to_owned()).collect(),
                output: output.map(str::to_owned),
                files: files.iter().map(|x| (*x).to_owned()).collect(),
                error: None,
                started_at: at.map(|a| t - a.0),
                finished_at: at.and_then(|a| a.1).map(|b| t - b),
            }
        };
    let summary = |id: &str, name: &str, state| RecipeRunSummary {
        id: id.into(),
        name: name.into(),
        state,
        permission: None,
        created_at: t - 300_000,
        started_at: Some(t - 300_000),
        finished_at: (state == TaskState::Done).then_some(t - 20_000),
        error: None,
    };
    use PermissionMode::{Dangerous, Read, Standard};
    let (claude, codex) = (Some(AgentKind::Claude), Some(AgentKind::Codex));
    let info = match id {
        "rp0002" => RecipeRunInfo {
            summary: summary(id, "RAW to PDF", TaskState::Running),
            path: None,
            vars: Default::default(),
            plan: vec![
                plan("develop", "agent", &[], &["lightcraft"], "Develop the RAW and export a full-size JPG.", Some(Standard), claude),
                plan(
                    "to-photocraft",
                    "transfer",
                    &["develop"],
                    &["lightcraft", "photocraft"],
                    "LightCraft → PhotoCraft, jpg, open as new document",
                    Some(Standard),
                    None,
                ),
                plan("retouch", "agent", &["to-photocraft"], &["photocraft"], "Retouch the photo, then export a PNG.", Some(Dangerous), codex),
                plan("new-document", "app", &[], &["designcraft"], "file.new", Some(Standard), None),
                plan(
                    "to-designcraft",
                    "transfer",
                    &["retouch", "new-document"],
                    &["photocraft", "designcraft"],
                    "PhotoCraft → DesignCraft, png, place into document",
                    Some(Standard),
                    None,
                ),
                plan(
                    "layout",
                    "agent",
                    &["to-designcraft"],
                    &["designcraft"],
                    "Lay out the page with the title \"Concert\".",
                    Some(Standard),
                    claude,
                ),
                plan("pdf", "app", &["layout"], &["designcraft"], "file.exportPdf", Some(Standard), None),
            ],
            steps: vec![
                step(
                    "develop",
                    "agent",
                    Done,
                    vec![CraftApp::LightCraft],
                    &["rz0001"],
                    Some("Developed and exported: concert.jpg"),
                    &["/Users/ana/CraftCrew/tasks/rz0001/concert.jpg"],
                    Some((290_000, Some(200_000))),
                ),
                step(
                    "to-photocraft",
                    "transfer",
                    Done,
                    vec![CraftApp::LightCraft, CraftApp::PhotoCraft],
                    &["rz0002"],
                    None,
                    &[],
                    Some((199_000, Some(190_000))),
                ),
                step("retouch", "agent", Running, vec![CraftApp::PhotoCraft], &["rz0003"], None, &[], Some((189_000, None))),
                step("new-document", "app", Done, vec![CraftApp::DesignCraft], &["rz0004"], None, &[], Some((290_000, Some(288_000)))),
                step("to-designcraft", "transfer", Pending, vec![], &[], None, &[], None),
                step("layout", "agent", Pending, vec![], &[], None, &[], None),
                step("pdf", "app", Pending, vec![], &[], None, &[], None),
            ],
            warnings: vec![],
        },
        "rp0001" => RecipeRunInfo {
            summary: summary(id, "Better of two", TaskState::Done),
            path: None,
            vars: Default::default(),
            plan: vec![
                plan("a", "agent", &[], &["vectorcraft"], "Simplify the logo.", Some(Standard), claude),
                plan("b", "agent", &[], &["vectorcraft"], "Simplify the logo.", Some(Standard), codex),
                plan("judge", "agent", &["a", "b"], &["vectorcraft"], "Compare the two solutions and pick the better one.", Some(Read), claude),
            ],
            steps: vec![
                step(
                    "a",
                    "agent",
                    Done,
                    vec![CraftApp::VectorCraft],
                    &["bd0001"],
                    Some("I removed the shadows and narrowed the palette to three colors."),
                    &["/Users/ana/CraftCrew/tasks/bd0001/result.svg"],
                    Some((280_000, Some(150_000))),
                ),
                step(
                    "b",
                    "agent",
                    Done,
                    vec![CraftApp::VectorCraft],
                    &["bd0002"],
                    Some("I merged the shapes into one path and aligned the text."),
                    &["/Users/ana/CraftCrew/tasks/bd0002/result.svg"],
                    Some((280_000, Some(120_000))),
                ),
                step(
                    "judge",
                    "agent",
                    Done,
                    vec![CraftApp::VectorCraft],
                    &["bd0003"],
                    Some("{\"winner\": \"b\", \"reasons\": [\"Cleaner paths, fewer nodes\", \"The text is aligned with the mark\"]}"),
                    &[],
                    Some((110_000, Some(20_000))),
                ),
            ],
            warnings: vec![],
        },
        _ => return None,
    };
    Some(info)
}

fn tool(app: &str, command: &str) -> AgentEvent {
    AgentEvent::ToolCall { name: "app_execute".into(), input: json!({"app": app, "command": command}) }
}

fn say(text: &str) -> AgentEvent {
    AgentEvent::Text { text: text.into() }
}

/// The demo's tasks in full (Tasks screen).
pub fn detail(id: &str) -> Option<TaskDetail> {
    let state = state();
    let summary = state.tasks.iter().find(|t| t.id == id)?.clone();
    let workdir = format!("~/CraftCrew/tasks/{id}");
    let mut info = TaskInfo {
        summary,
        batch_id: None,
        prompt: String::new(),
        permission_source: Some("explicit".into()),
        session_id: Some("0199d1a2-demo".into()),
        workdir: workdir.clone(),
        final_text: None,
        error: None,
        usage: None,
        model: None,
        effort: None,
        max_turns: None,
        parent: None,
        folders: vec!["/Users/ana/Pictures/Sarajevo Jazz".into()],
    };
    let (events, approvals, shots, files) = match id {
        "dmo000" => {
            info.prompt = POSTER.into();
            info.final_text = Some(
                "## The poster is done\n\nI made the **logo** in VectorCraft and edited the photo in PhotoCraft, then put them together.\n\n\
                 - `logo.svg` — the logo, vector\n- `poster.png` — the poster, 1080×1350\n\nNext: you can ask for another letter color with **Continue**."
                    .into(),
            );
            let events = vec![
                say("Making the logo in VectorCraft and editing the photo in PhotoCraft, then combining them."),
                AgentEvent::ToolCall { name: "ToolSearch".into(), input: json!({"query": "vectorcraft"}) },
                AgentEvent::ToolCall {
                    name: "Bash".into(),
                    input: json!({"command": "ls -la /Users/ana/Pictures/Sarajevo\\ Jazz\nfile concert.jpg"}),
                },
                AgentEvent::ToolCall { name: "Read".into(), input: json!({"file_path": "/Users/ana/Pictures/Sarajevo Jazz/brief.md"}) },
                tool("vectorcraft", "file.new"),
                tool("vectorcraft", "shape.ellipse"),
                AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: VECTORCRAFT_SHOT.into() },
                say("The logo looks good. Exporting it as SVG."),
                tool("vectorcraft", "file.export.svg"),
                AgentEvent::ToolCall { name: "app_call".into(), input: json!({"app": "photocraft", "method": "document.inspect"}) },
                tool("photocraft", "image.levels"),
                say("I set the levels. Now placing the logo over the photo."),
                tool("photocraft", "file.place"),
                AgentEvent::Screenshot { app: CraftApp::PhotoCraft, path: PHOTOCRAFT_SHOT.into() },
                tool("photocraft", "file.export.png"),
            ];
            let files = [("logo.svg", 18_204), ("poster.png", 2_412_550)]
                .iter()
                .map(|(name, size)| FileEntry::new(&workdir, name, *size, FileRole::Result))
                .collect();
            (events, Vec::new(), vec![VECTORCRAFT_SHOT.to_owned(), PHOTOCRAFT_SHOT.to_owned()], files)
        }
        "dmo001" => {
            info.prompt = "Logo for Sarajevo Jazz: a circle and two lines of lettering, then close the old draft.".into();
            let events = vec![
                AgentEvent::ToolCall { name: "app_commands".into(), input: json!({"app": "vectorcraft"}) },
                tool("vectorcraft", "shape.rectangle"),
                AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: VECTORCRAFT_SHOT.into() },
                say("The logo is ready, now tuning the typography."),
                AgentEvent::ApprovalNeeded { request_id: "7".into(), subject: CraftApp::VectorCraft.into(), action: "file.close".into() },
            ];
            let approval = ApprovalInfo {
                id: 7,
                task_id: id.into(),
                subject: CraftApp::VectorCraft.into(),
                action: "file.close".into(),
                params: json!({"document": "old-draft.svg", "discard": true}),
                reason: Some("Closes the document \"old-draft.svg\" without saving changes.".into()),
                created_at: now(),
                decision: None,
                decided_at: None,
            };
            (events, vec![approval], vec![VECTORCRAFT_SHOT.to_owned()], Vec::new())
        }
        _ => {
            info.prompt = "Raise the contrast and bring out the stage lights.".into();
            let events = vec![
                AgentEvent::ToolCall { name: "app_call".into(), input: json!({"app": "photocraft", "method": "auth"}) },
                AgentEvent::ToolCall { name: "app_call".into(), input: json!({"app": "photocraft", "method": "document.inspect"}) },
                say("Raising the contrast and bringing out the stage lights."),
            ];
            (events, Vec::new(), vec![PHOTOCRAFT_SHOT.to_owned()], Vec::new())
        }
    };
    let mut d = TaskDetail::new(info, events, approvals);
    d.shots = shots;
    d.files = files;
    d.stale = false;
    Some(d)
}

const W: usize = 640;
const H: usize = 300;

fn rgb(hex: u32) -> Color32 {
    let [_, r, g, b] = hex.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

/// The demo's two screenshots (a logo on a VectorCraft artboard, a stage photo in PhotoCraft), the
/// previews of its phase in review and the stills its storyboard session generated.
pub fn images() -> Vec<(String, ColorImage)> {
    let mut out = vec![(VECTORCRAFT_SHOT.into(), vectorcraft()), (PHOTOCRAFT_SHOT.into(), photocraft())];
    out.push((GENERATED_HERO.into(), still(rgb(0xf0b263), rgb(0x1d2a4a))));
    out.push((GENERATED_PACK.into(), still(rgb(0x7fd6c2), rgb(0x2a1830))));
    // The previews of the demo's phase in review.
    for (name, image) in [(PREVIEW_HOOK, photocraft()), (PREVIEW_END, vectorcraft())] {
        out.push((FileEntry::new(PHASES_FOLDER, name, 0, FileRole::Preview).path, image));
    }
    // What the session with an agent per app made, and the photo it was given.
    for (name, image) in [(LOGO_PNG, vectorcraft()), (BADGE_PNG, vectorcraft()), (POSTER_PNG, photocraft()), ("assets/concert.jpg", photocraft())] {
        out.push((FileEntry::new(CREW_FOLDER, name, 0, FileRole::Result).path, image));
    }
    out.push((CLIP_POSTER.into(), photocraft()));
    // The poster of the demo's finished task.
    out.push((FileEntry::new("~/CraftCrew/tasks/dmo000", "poster.png", 0, FileRole::Result).path, photocraft()));
    out
}

/// The demo's session whose stills were generated and whose clips the user makes.
pub const GENERATED_SESSION: &str = "b3q8zs";
/// The stills that session generated.
pub const GENERATED_HERO: &str = "~/CraftCrew/sessions/b3q8zs/assets/generated/shot-01-hero.png";
pub const GENERATED_PACK: &str = "~/CraftCrew/sessions/b3q8zs/assets/generated/shot-02-pack.png";

/// What the agents of the demo can make: Claude nothing, Codex pictures (its CLI said so), `agy`
/// pictures as its documentation says, nobody video.
pub fn capabilities() -> craftcrew_proto::capabilities::Capabilities {
    use craftcrew_proto::capabilities::{AgentCapabilities, Capabilities, Capability, CapabilitySource, RenderTool};
    let row = |agent, image, checked, how: Option<&str>, reason: Option<&str>, version: &str| AgentCapabilities {
        agent,
        image,
        video: Capability::No,
        how: how.map(str::to_owned),
        reason: reason.map(str::to_owned),
        checked,
        cli_version: Some(version.into()),
    };
    let tool = |name: &str, path: &str, note: &str| RenderTool { name: name.into(), path: Some(path.into()), note: note.into() };
    Capabilities {
        agents: vec![
            row(
                AgentKind::Claude,
                Capability::No,
                CapabilitySource::Known,
                None,
                Some("Claude Code has no image or video tool. It writes SVG and HTML, which the render_html tool turns into a picture."),
                "2.1.0",
            ),
            row(
                AgentKind::Codex,
                Capability::Yes,
                CapabilitySource::Cli,
                Some("Codex's built-in image_gen tool (image_generation: stable), on the ChatGPT plan's limits, no API key"),
                None,
                "0.171.0",
            ),
            row(
                AgentKind::Gemini,
                Capability::Yes,
                CapabilitySource::Assumed,
                Some("agy's built-in generate_image tool, on the Google AI plan (not confirmed by a run on this computer)"),
                None,
                "1.4.2",
            ),
        ],
        render: vec![
            tool("chromium", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "HTML and SVG into a picture (the render_html tool)"),
            tool("ffmpeg", "/opt/homebrew/bin/ffmpeg", "FFmpeg 7.1: frames into video, and cutting, joining and encoding (the media_run tool)"),
        ],
    }
}

/// The storyboard session: one message whose two stills were generated, and the hand-off of its
/// three clips: one made, one with a new take the session has not seen yet, one missing.
fn generated_session(
    task_of: TaskOf<'_>,
    message: MessageOf<'_>,
    summary: craftcrew_proto::ipc::SessionSummary,
) -> craftcrew_proto::ipc::SessionInfo {
    use craftcrew_proto::handoff::{HandoffClip, HandoffState, SessionHandoff};
    let folder = summary.workdir.clone();
    let own = |t: TaskInfo| TaskInfo {
        summary: TaskSummary { session: Some(summary.id.clone()), agent: Some(AgentKind::Claude), ..t.summary },
        batch_id: None,
        workdir: folder.clone(),
        ..t
    };
    let still = |path: &str, prompt: &str, n: u32, seconds: u32| AgentEvent::Generated {
        path: path.into(),
        prompt: prompt.into(),
        generator: AgentKind::Codex,
        width: 1254,
        height: 1254,
        n,
        max: 8,
        seconds,
    };
    let board = message(
        own(task_of(
            "dgn010",
            &[CraftApp::PhotoCraft],
            None,
            None,
            "A storyboard for the 30 s spot of the thermos: three shots, a still for each, and the prompts for the clips.",
            TaskState::Done,
            9 * 3_600_000,
        )),
        Some(
            "Three shots, a still for the first two (the third reuses the pack shot). The stills are in **assets/generated/**; the prompts \
             for the clips are in **handoff.md**. Make the clips in your video tool and save them into **assets/takes/**.",
        ),
        vec![
            AgentEvent::ToolCall { name: "generate_image".into(), input: json!({"name": "shot-01-hero", "size": "square"}) },
            still(
                GENERATED_HERO,
                "A steel thermos on a wooden table at sunrise, steam rising, warm rim light, shallow depth of field, 50 mm, no text, no logo",
                1,
                23,
            ),
            AgentEvent::ToolCall { name: "generate_image".into(), input: json!({"name": "shot-02-pack", "size": "square"}) },
            still(
                GENERATED_PACK,
                "The same steel thermos beside its box on a teal seamless background, soft studio light from the left, centered, room above \
                 for a headline, no text, no logo",
                2,
                27,
            ),
        ],
    );
    let clip = |id: &str, title: &str, prompt: &str, takes: &[&str]| HandoffClip {
        id: id.into(),
        title: title.into(),
        prompt: prompt.into(),
        notes: Some("Start frame: the shot's still. 5 s, 9:16.".into()),
        takes: takes.iter().map(|t| (*t).to_owned()).collect(),
    };
    let handoff = SessionHandoff {
        file: Some(format!("{folder}/handoff.md")),
        inbox: format!("{folder}/assets/takes"),
        clips: vec![
            clip("clip01", "Sunrise, the steam", "Slow push in on the thermos, steam drifting to the right, the light warming.", &["clip01.mp4"]),
            clip("clip02", "The pack turns", "The box and the thermos turn a quarter to the left on the teal background.", &["clip02_b.mov"]),
            clip("clip03", "The pour", "A hand pours coffee into the cup, close, steam, the logo side to the camera.", &[]),
        ],
        other_takes: Vec::new(),
        expected: 3,
        received: 2,
        new_takes: vec!["clip02_b.mov".into()],
        state: HandoffState::NewTakes,
        status: "1 new clip in assets/takes (2 of 3)".into(),
        continue_message: Some(
            "New clips are in `assets/takes/`: `clip02_b.mov`. Still missing: clip03. Go on with the ones that are there, as handoff.md says.".into(),
        ),
    };
    craftcrew_proto::ipc::SessionInfo { summary, messages: vec![board], handoff: Some(handoff) }
}

/// The folder of the demo's session in phases, and its phase in review's previews.
const PHASES_FOLDER: &str = "~/CraftCrew/sessions/f5ph2s";
const LOGO_PNG: &str = "vectorcraft/v1/logo.png";
const BADGE_PNG: &str = "vectorcraft/v2/badge.png";
const POSTER_PNG: &str = "photocraft/v1/poster.png";
const PREVIEW_HOOK: &str = "work/previews/phase-03/frame-0.5s.png";
/// The same phase's draft clip and its voice-over, with the sizes the files panel shows.
const PREVIEW_CLIP: &str = "work/previews/phase-03/draft.mp4";
const CLIP_BYTES: u64 = 2_184_000;
const CLIP_POSTER: &str = "demo:draft-poster.png";
const VOICE: &str = "assets/vo_01.wav";
const VOICE_BYTES: u64 = 412_000;

/// What the daemon would say about the demo's clip and voice-over (`media.info`, `media.poster`),
/// for both places they are shown: the files (with their sizes) and the phase's report (without).
fn media(s: &mut UiState) {
    use craftcrew_proto::media::{MediaInfo, MediaKind};
    let clip = FileEntry::new(PHASES_FOLDER, PREVIEW_CLIP, CLIP_BYTES, FileRole::Preview).path;
    let voice = FileEntry::new(PHASES_FOLDER, VOICE, VOICE_BYTES, FileRole::Asset).path;
    let about_clip = MediaInfo {
        kind: MediaKind::Video,
        width: Some(1080),
        height: Some(1920),
        duration_s: Some(15.0),
        fps: Some(30.0),
        video_codec: Some("h264".into()),
        audio_codec: Some("aac".into()),
        channels: Some(2),
        bytes: CLIP_BYTES,
    };
    let about_voice = MediaInfo {
        kind: MediaKind::Audio,
        width: None,
        height: None,
        duration_s: Some(14.2),
        fps: None,
        video_codec: None,
        audio_codec: Some("pcm_s16le".into()),
        channels: Some(1),
        bytes: VOICE_BYTES,
    };
    for size in [0, CLIP_BYTES] {
        s.media.set_info(&clip, size, about_clip.clone());
        s.media.set_poster(&clip, size, CLIP_POSTER);
    }
    for size in [0, VOICE_BYTES] {
        s.media.set_info(&voice, size, about_voice.clone());
    }
}
const PREVIEW_END: &str = "work/previews/phase-03/frame-14.0s.png";

fn vectorcraft() -> ColorImage {
    let (bg, ring, text, accent) = (rgb(0x141619), rgb(0xe59d66), rgb(0xe3e6ea), rgb(0x5d9df0));
    let (cx, cy, r) = (150.0_f32, 150.0_f32, 92.0_f32);
    let mut pixels = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f32, y as f32);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            let mut c = bg;
            if d < r - 30.0 {
                c = mix(bg, ring, 0.35);
            }
            if (r - 16.0..=r).contains(&d) {
                c = ring;
            }
            // Two lines of "lettering".
            let in_line = |top: f32| (top..top + 34.0).contains(&fy) && (290.0..560.0).contains(&fx) && ((fx - 290.0) % 38.0) < 30.0;
            if in_line(100.0) || in_line(150.0) && fx < 470.0 {
                c = text;
            }
            // Selection handles around the ring.
            let handle = |hx: f32, hy: f32| (fx - hx).abs() <= 6.0 && (fy - hy).abs() <= 6.0;
            if handle(cx - r - 8.0, cy - r - 8.0)
                || handle(cx + r + 8.0, cy - r - 8.0)
                || handle(cx - r - 8.0, cy + r + 8.0)
                || handle(cx + r + 8.0, cy + r + 8.0)
            {
                c = accent;
            }
            pixels.push(c);
        }
    }
    ColorImage::new([W, H], pixels)
}

/// A generated still: a lit object on a table, in two colours.
fn still(light: Color32, dark: Color32) -> ColorImage {
    let (cx, cy) = (0.5 * W as f32, 0.52 * H as f32);
    let mut pixels = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f32, y as f32);
            let far = (((fx - cx) / 300.0).powi(2) + ((fy - 60.0) / 190.0).powi(2)).sqrt();
            let mut c = mix(light, dark, far);
            // The table.
            if fy > 0.8 * H as f32 {
                c = mix(c, dark, 0.7);
            }
            // The object: a rounded body with a lid and a highlight.
            let body = (fx - cx).abs() < 44.0 && (cy - 80.0..cy + 96.0).contains(&fy);
            let lid = (fx - cx).abs() < 34.0 && (cy - 104.0..cy - 80.0).contains(&fy);
            if body || lid {
                c = mix(dark, rgb(0xe3e6ea), if (fx - cx + 20.0).abs() < 7.0 { 0.75 } else { 0.28 });
            }
            pixels.push(c);
        }
    }
    ColorImage::new([W, H], pixels)
}

fn photocraft() -> ColorImage {
    let (a, b, base, d, white) = (rgb(0xf0b263), rgb(0x8a5cf0), rgb(0x2a1830), rgb(0xf26d5b), rgb(0xe3e6ea));
    let glow = |x: f32, y: f32, cx: f32, cy: f32, radius: f32| (1.0 - ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / radius).max(0.0);
    let mut pixels = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f32, y as f32);
            let mut c = base;
            c = mix(c, a, glow(fx, fy, 0.28 * W as f32, 0.38 * H as f32, 230.0));
            c = mix(c, b, glow(fx, fy, 0.74 * W as f32, 0.22 * H as f32, 250.0));
            c = mix(c, d, glow(fx, fy, 0.60 * W as f32, 0.95 * H as f32, 170.0));
            // The marquee of a selection.
            let (l, r, t, btm) = (0.18 * W as f32, 0.70 * W as f32, 30.0, H as f32 - 30.0);
            let on_edge = ((fx - l).abs() < 1.0 || (fx - r).abs() < 1.0) && (t..=btm).contains(&fy)
                || ((fy - t).abs() < 1.0 || (fy - btm).abs() < 1.0) && (l..=r).contains(&fx);
            if on_edge && ((x + y) / 6) % 2 == 0 {
                c = mix(c, white, 0.8);
            }
            pixels.push(c);
        }
    }
    ColorImage::new([W, H], pixels)
}

/// The Narrator section: both providers with a few voices, an ElevenLabs key (masked) and its
/// characters.
pub fn narrator() -> crate::state::NarratorState {
    use craftcrew_proto::ipc::{EdgeStatus, ElevenLabsStatus, TtsStatus};
    use craftcrew_proto::{TtsCredits, TtsLanguage, TtsModel, TtsProvider, TtsVoice};
    let edge_voice = |id: &str, name: &str, locale: &str, gender: &str, description: &str| TtsVoice {
        id: id.into(),
        name: name.into(),
        locale: Some(locale.into()),
        languages: vec![locale.into()],
        gender: Some(gender.into()),
        description: Some(description.into()),
        preview_url: None,
    };
    let eleven_voice = |id: &str, name: &str, languages: &[&str], gender: &str, description: &str| TtsVoice {
        id: id.into(),
        name: name.into(),
        locale: None,
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        gender: Some(gender.into()),
        description: Some(description.into()),
        preview_url: Some(format!("https://example.invalid/{id}.mp3")),
    };
    let language = |code: &str, name: &str| TtsLanguage { code: code.into(), name: name.into() };
    let mut n = crate::state::NarratorState {
        status: Some(TtsStatus {
            default_provider: TtsProvider::Edge,
            edge: EdgeStatus { voice: "bs-BA-VesnaNeural".into(), language: "bs-BA".into(), problem: None },
            elevenlabs: ElevenLabsStatus {
                key_set: true,
                key_masked: Some("sk_…a1b2".into()),
                voice: Some("21m00Tcm4TlvDq8ikWAM".into()),
                voice_name: Some("Rachel".into()),
                model: "eleven_multilingual_v2".into(),
                language: None,
                credits: Some(TtsCredits { used: 87_655, limit: 100_000, resets_at_ms: Some(now() + 6 * 86_400_000 + 3_600_000) }),
                problem: None,
            },
        }),
        ..Default::default()
    };
    n.voices.insert(
        TtsProvider::Edge,
        vec![
            edge_voice("bs-BA-VesnaNeural", "Vesna", "bs-BA", "Female", "General, Friendly, Positive"),
            edge_voice("bs-BA-GoranNeural", "Goran", "bs-BA", "Male", "General, Friendly, Positive"),
            edge_voice("hr-HR-GabrijelaNeural", "Gabrijela", "hr-HR", "Female", "General, Friendly, Positive"),
            edge_voice("sr-RS-SophieNeural", "Sophie", "sr-RS", "Female", "General, Friendly, Positive"),
            edge_voice("en-US-AriaNeural", "Aria", "en-US", "Female", "News, Novel, Positive, Confident"),
            edge_voice("en-US-GuyNeural", "Guy", "en-US", "Male", "News, Passion"),
        ],
    );
    n.languages.insert(
        TtsProvider::Edge,
        vec![
            language("bs-BA", "Bosnian (Bosnia and Herzegovina)"),
            language("en-US", "English (United States)"),
            language("hr-HR", "Croatian (Croatia)"),
            language("sr-RS", "Serbian (Cyrillic, Serbia)"),
        ],
    );
    n.voices.insert(
        TtsProvider::ElevenLabs,
        vec![
            eleven_voice("21m00Tcm4TlvDq8ikWAM", "Rachel", &["en", "bs"], "Female", "american, calm"),
            eleven_voice("pNInz6obpgDQGcFmaJgB", "Adam", &["en"], "Male", "british, deep"),
            eleven_voice("custom0001", "My clone", &["hr"], "Female", "my own voice"),
        ],
    );
    n.languages.insert(TtsProvider::ElevenLabs, vec![language("en", "English"), language("bs", "Bosnian"), language("hr", "Croatian")]);
    n.models = vec![
        TtsModel {
            id: "eleven_multilingual_v2".into(),
            name: "Eleven Multilingual v2".into(),
            languages: vec![language("en", "English"), language("hr", "Croatian")],
        },
        TtsModel {
            id: "eleven_flash_v2_5".into(),
            name: "Eleven Flash v2.5".into(),
            languages: vec![language("en", "English"), language("bs", "Bosnian")],
        },
    ];
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_is_the_sketch() {
        let s = state();
        assert_eq!(s.apps.len(), CraftApp::ALL.len());
        assert_eq!(s.latest(CraftApp::EffectCraft), Some("0.8.0"));
        assert_eq!(s.running_task(CraftApp::PhotoCraft).map(|t| t.permission), Some(PermissionMode::Dangerous));
        assert_eq!(s.stream_tail("dmo001", 2).len(), 2);
        assert!(images().iter().all(|(_, i)| i.size == [W, H] && i.pixels.len() == W * H));
    }
}
