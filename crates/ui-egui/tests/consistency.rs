//! The small things that make the window read as one, with `egui_kittest` on the demo state: the
//! Updates counter counts upgrades only, the search says what it searches, a recipe's path
//! variable is chosen or dropped instead of typed, and the third agent has one name.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::os::unix::fs::PermissionsExt as _;
use std::time::{Duration, Instant};

use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{RecipeVarInfo, UpdateState};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::recipes_screen::path_kind;
use craftcrew_ui_egui::shell::{Pick, SEARCH_HINT};
use craftcrew_ui_egui::state::{AGENT_NAMES, Screen, agent_hint, agent_name};
use craftcrew_ui_egui::updates_screen::available;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 1400.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.run_steps(2);
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_updates_counter_counts_only_upgrades() {
    let mut h = harness(CraftCrewApp::demo());
    // The demo: three apps installed and up to date, thirteen more that could be installed.
    let count = |h: &Harness<'static, CraftCrewApp>, s: UpdateState| h.state().state.updates.iter().filter(|u| u.state == s).count();
    assert_eq!((count(&h, UpdateState::UpToDate), count(&h, UpdateState::Available)), (3, 13));
    assert_eq!(available(&h.state().state), 0, "an app that is not installed is not an update");
    // One of them gets a newer release: that one is counted.
    h.state_mut().state.updates[0].state = UpdateState::UpdateAvailable;
    assert_eq!(available(&h.state().state), 1);
    h.state_mut().state.screen = Screen::Updates;
    h.run_steps(3);
    assert_eq!(available(&h.state().state), 1);
}

#[test]
fn the_search_says_what_it_searches() {
    let h = harness(CraftCrewApp::demo());
    assert_eq!(SEARCH_HINT, "Search sessions and tasks by title");
    assert!(!SEARCH_HINT.to_lowercase().contains("file") && !SEARCH_HINT.to_lowercase().contains("message"));
    let state = &h.state().state;
    // Titles are found; a file of a session's folder and words of a message are not looked in.
    assert!(!state.search_results("jazz", 6).is_empty());
    assert!(state.search_results("poster.png", 6).is_empty());
    assert!(state.search_results("warming the midtones", 6).is_empty());
}

#[test]
fn a_recipes_path_variable_is_chosen_or_dropped() {
    let var = |name: &str, description: &str| RecipeVarInfo {
        name: name.into(),
        description: Some(description.into()),
        default: None,
        kind: String::new(),
        choices: Vec::new(),
    };
    assert_eq!(path_kind(&var("raw", "RAW photo (absolute path)")), Some(Pick::Files));
    assert_eq!(path_kind(&var("logo_file", "")), Some(Pick::Files));
    assert_eq!(path_kind(&var("out", "The output folder")), Some(Pick::Folders));
    assert_eq!(path_kind(&var("title", "Title on the page")), None);
    assert_eq!(path_kind(&var("profile", "The colour profile's name")), None, "a word that only contains \"file\"");
    // What the recipe says of a variable (`type`) comes before how it is named.
    let typed = |name: &str, description: &str, kind: &str| RecipeVarInfo { kind: kind.into(), ..var(name, description) };
    assert_eq!(path_kind(&typed("video", "The long one", "file")), Some(Pick::Files));
    assert_eq!(path_kind(&typed("clips", "", "folder")), Some(Pick::Folders));
    assert_eq!(path_kind(&typed("folder", "Which folder style", "choice")), None);
    assert_eq!(path_kind(&typed("raw", "RAW photo (absolute path)", "text")), Some(Pick::Files), "a recipe that says nothing of it: as before");

    let dir = tempfile::tempdir().unwrap();
    let (photo, other) = (dir.path().join("concert.raw"), dir.path().join("other.raw"));
    std::fs::write(&photo, b"raw").unwrap();
    std::fs::write(&other, b"raw").unwrap();
    // The system's chooser, as osascript answers: one path per line.
    let picker = dir.path().join("pick.sh");
    std::fs::write(&picker, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", photo.display())).unwrap();
    std::fs::set_permissions(&picker, std::fs::Permissions::from_mode(0o755)).unwrap();

    let mut h = harness(CraftCrewApp::demo().with_material_picker(&picker));
    h.state_mut().state.screen = Screen::Recipes;
    h.run_steps(3);
    h.get_by_role_and_label(Role::RadioButton, "RAW to PDF").click();
    h.run_steps(3);
    // One of its three variables is a path: it has "Browse…", and the chooser's answer fills it.
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Browse…").count(), 1);
    assert_eq!(h.state().state.recipes.path_variable().as_deref(), Some("raw"));
    h.get_by_role_and_label(Role::Button, "Browse…").click();
    until(&mut h, "the chosen file", |a| a.state.recipes.vars.get("raw").is_some_and(|v| !v.is_empty()));
    assert_eq!(h.state().state.recipes.vars["raw"], photo.display().to_string());
    assert!(h.state().state.prompt.folders.is_empty(), "it is not the prompt's material");
    // A file dropped on the Recipes screen goes to that variable too, not to the prompt.
    h.state_mut().state.take_dropped(vec![other.clone()]);
    assert_eq!(h.state().state.recipes.vars["raw"], other.display().to_string());
    assert!(h.state().state.prompt.folders.is_empty());
    // On the other screens a dropped file is the prompt's material, as before.
    h.state_mut().state.screen = Screen::Sessions;
    h.state_mut().state.take_dropped(vec![other.clone()]);
    assert_eq!(h.state().state.prompt.folders, [other.display().to_string()]);
}

#[test]
fn the_third_agent_is_antigravity_everywhere() {
    assert_eq!(agent_name(AgentKind::Gemini), "Antigravity");
    assert_eq!(AGENT_NAMES.map(|(_, name)| name), ["Claude", "Codex", "Antigravity"]);
    // The CLI it runs as is in the hint.
    assert!(agent_hint(AgentKind::Gemini).contains("`agy`"));
    let mut h = harness(CraftCrewApp::demo());
    // The top bar's agents: by that name.
    assert!(h.query_by_label_contains("Antigravity · Google account").is_some());
    // The settings: the default agent's choice and the agent's own row.
    h.state_mut().state.screen = Screen::Settings;
    h.run_steps(4);
    assert!(h.query_all_by_label("Antigravity").count() >= 1);
    assert_eq!(h.query_all_by_label("Gemini").count(), 0, "no control is called Gemini (its models still are)");
    // The history's filter offers the same three names.
    h.state_mut().state.screen = Screen::Tasks;
    h.run_steps(4);
    assert_eq!(h.query_all_by_label("Gemini").count(), 0);
}
