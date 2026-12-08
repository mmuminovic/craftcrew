//! The picture viewer with `egui_kittest`, on real files: the arrows (keys and buttons) go
//! through the pictures and Esc closes, the wheel zooms and a drag moves, "Compare" shows both
//! pictures by name side by side or under the slider, "Use as material" and "Change this…" fill
//! the prompt, and versions of one picture are one tile (and one row of a list) that opens the
//! comparison of its last two.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::time::{Duration, Instant};

use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::state::{Screen, UiState};
use craftcrew_ui_egui::thumbs::Thumbnails;
use craftcrew_ui_egui::viewer::{self, CompareMode, Zoom};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

const SIZE: egui::Vec2 = egui::vec2(1280.0, 800.0);

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    let mut h = Harness::builder().with_size(SIZE).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

/// Pictures of `w` × `h` pixels in `dir`, each of its own color; their paths.
fn pictures(dir: &Path, names: &[&str], w: u32, h: u32) -> Vec<String> {
    names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let path = dir.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            image::RgbaImage::from_pixel(w, h, image::Rgba([40 * i as u8 + 30, 90, 200 - 30 * i as u8, 255])).save(&path).unwrap();
            path.display().to_string()
        })
        .collect()
}

/// Steps until the window shows a label holding `text` (a file read on another thread).
fn until_label<S>(h: &mut Harness<'static, S>, text: &str) {
    let started = Instant::now();
    loop {
        h.step();
        if h.query_all(egui_kittest::kittest::By::new().label_contains(text)).next().is_some() {
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "no label with `{text}`");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn shown(h: &Harness<'static, CraftCrewApp>) -> Option<String> {
    h.state().state.viewer.as_ref().and_then(|v| v.current()).map(str::to_owned)
}

#[test]
fn the_arrows_go_through_the_pictures_and_esc_closes() {
    let dir = tempfile::tempdir().unwrap();
    let paths = pictures(dir.path(), &["a.png", "b.png", "c.png"], 640, 480);
    let mut h = harness(CraftCrewApp::demo());
    // The composer has the keyboard, as after a session is opened: the viewer takes it away, so
    // the arrows are the viewer's and nothing is typed behind it.
    h.state_mut().state.focus_composer = true;
    h.run_steps(3);
    let written = h.state().state.prompt.text.clone();
    viewer::open(&mut h.state_mut().state, &paths, 0);
    h.run_steps(3);
    h.get_by_role_and_label(Role::Label, "a.png");
    // Which one of how many, its pixels and its size on disk.
    until_label(&mut h, "1 of 3 · 640 × 480 · ");

    h.key_press(egui::Key::ArrowRight);
    h.run_steps(2);
    assert_eq!(shown(&h).as_deref(), paths.get(1).map(String::as_str));
    h.get_by_role_and_label(Role::Label, "b.png");
    until_label(&mut h, "2 of 3");
    // Around the ends, both ways; the buttons at the sides do the same.
    h.key_press(egui::Key::ArrowLeft);
    h.key_press(egui::Key::ArrowLeft);
    h.run_steps(2);
    assert_eq!(shown(&h).as_deref(), paths.get(2).map(String::as_str));
    h.get_by_role_and_label(Role::Button, "Next picture").click();
    h.run_steps(2);
    assert_eq!(shown(&h).as_deref(), paths.first().map(String::as_str));
    h.get_by_role_and_label(Role::Button, "Previous picture").click();
    h.run_steps(2);
    assert_eq!(shown(&h).as_deref(), paths.get(2).map(String::as_str));
    // A tile of the strip shows its picture.
    h.get_by_role_and_label(Role::Button, "b.png").click();
    h.run_steps(2);
    assert_eq!(shown(&h).as_deref(), paths.get(1).map(String::as_str));
    assert_eq!(h.state().state.prompt.text, written, "the arrows did not go to the composer");

    // 640 × 480 fits whole at its own size: "Fit" and 100% are the same until the wheel turns.
    assert_eq!(h.state().state.viewer.as_ref().unwrap().zoom, Zoom::Fit);
    let middle = (SIZE / 2.0).to_pos2();
    h.event(egui::Event::PointerMoved(middle));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, 3.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(12);
    let zoomed = h.state().state.viewer.as_ref().unwrap().zoom;
    assert!(matches!(zoomed, Zoom::Scale(s) if s > 1.0), "the wheel zooms in: {zoomed:?}");
    // A drag moves it.
    h.drag_at(middle);
    h.event(egui::Event::PointerMoved(middle + egui::vec2(40.0, 25.0)));
    h.run_steps(2);
    h.drop_at(middle + egui::vec2(40.0, 25.0));
    h.run_steps(2);
    let pan = h.state().state.viewer.as_ref().unwrap().pan;
    assert!(pan.x > 20.0 && pan.y > 10.0, "{pan:?}");
    // 1 is 100%, 0 fits again; so do the two buttons.
    h.key_press(egui::Key::Num1);
    h.run_steps(2);
    assert_eq!(h.state().state.viewer.as_ref().unwrap().zoom, Zoom::Scale(1.0));
    h.key_press(egui::Key::Num0);
    h.run_steps(2);
    assert_eq!((h.state().state.viewer.as_ref().unwrap().zoom, h.state().state.viewer.as_ref().unwrap().pan), (Zoom::Fit, egui::Vec2::ZERO));
    h.get_by_label("100%").click();
    h.run_steps(2);
    assert_eq!(h.state().state.viewer.as_ref().unwrap().zoom, Zoom::Scale(1.0));
    h.get_by_label("Fit").click();
    h.run_steps(2);
    assert_eq!(h.state().state.viewer.as_ref().unwrap().zoom, Zoom::Fit);

    // Esc closes; so does the button.
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.state().state.viewer, None);
    assert!(h.query_by_role_and_label(Role::Button, "Next picture").is_none());
    viewer::open(&mut h.state_mut().state, &paths, 2);
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Close the viewer").click();
    h.run_steps(2);
    assert_eq!(h.state().state.viewer, None);
}

#[test]
fn compare_shows_both_pictures_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let paths = pictures(dir.path(), &["logo-v1.png", "logo-v2.png", "poster.png", "banner.png"], 320, 200);
    let mut h = harness(CraftCrewApp::demo());
    viewer::open(&mut h.state_mut().state, &paths, 1);
    h.run_steps(3);
    assert!(h.query_by_role_and_label(Role::Label, "logo-v1.png").is_none(), "one picture until Compare");

    h.get_by_label("Compare").click();
    h.run_steps(3);
    // The version before it, on the left; each under its own name.
    let compare = h.state().state.viewer.as_ref().unwrap().compare.clone().unwrap();
    assert_eq!((compare.with.as_str(), compare.mode), (paths[0].as_str(), CompareMode::Side));
    h.get_by_role_and_label(Role::Label, "logo-v1.png");
    h.get_by_role_and_label(Role::Label, "logo-v2.png");
    h.get_by_label("Comparing logo-v1.png and logo-v2.png");
    until_label(&mut h, "v1 · 320 × 200 · ");
    until_label(&mut h, "v2 · 320 × 200 · ");

    // Under the slider: the same two names, and the line follows a drag.
    h.get_by_label("Slider").click();
    h.run_steps(3);
    assert_eq!(h.state().state.viewer.as_ref().unwrap().compare.as_ref().unwrap().mode, CompareMode::Slider);
    h.get_by_role_and_label(Role::Label, "logo-v1.png");
    h.get_by_role_and_label(Role::Label, "logo-v2.png");
    let middle = h.get_by_label("Comparison slider").rect().center();
    h.drag_at(middle);
    h.event(egui::Event::PointerMoved(middle + egui::vec2(-80.0, 0.0)));
    h.run_steps(2);
    h.drop_at(middle + egui::vec2(-80.0, 0.0));
    h.run_steps(2);
    let split = h.state().state.viewer.as_ref().unwrap().compare.as_ref().unwrap().split;
    assert!((0.2..0.3).contains(&split), "80 of 320 points left of the middle: {split}");

    // Another picture from the menu.
    h.get_by_label("with logo-v1.png").click();
    h.run_steps(3);
    // (The strip has a tile of the same name below; the menu's row is the upper one.)
    let rows: Vec<_> = h.query_all_by_role_and_label(Role::Button, "banner.png").collect();
    let row = rows.iter().min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap();
    row.click();
    drop(rows);
    h.run_steps(3);
    assert_eq!(h.state().state.viewer.as_ref().unwrap().compare.as_ref().unwrap().with, paths[3]);
    h.get_by_label("Comparing logo-v2.png and banner.png");

    // Off again.
    h.get_by_label("Compare").click();
    h.run_steps(3);
    assert_eq!(h.state().state.viewer.as_ref().unwrap().compare, None);
    assert!(h.query_by_label("Slider").is_none());
    // One picture: nothing to compare with, and no strip.
    viewer::open(&mut h.state_mut().state, &paths[2..3], 0);
    h.run_steps(3);
    h.get_by_label("Compare").click();
    h.run_steps(2);
    assert_eq!(h.state().state.viewer.as_ref().unwrap().compare, None);
    assert!(h.query_by_role_and_label(Role::Button, "Next picture").is_none());
}

#[test]
fn use_as_material_and_change_this_fill_the_prompt() {
    let dir = tempfile::tempdir().unwrap();
    let paths = pictures(dir.path(), &["poster.png", "badge.png"], 200, 120);
    // No demo here: the file is checked as a dropped one is.
    let mut h = harness(CraftCrewApp::new(UiState::default()));
    h.state_mut().state.screen = Screen::Tasks;
    viewer::open(&mut h.state_mut().state, &paths, 0);
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Use as material").click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.folders, &paths[..1]);
    assert!(h.state().state.viewer.is_some(), "the viewer stays: the next picture can join too");
    // The button says so, and takes it out again.
    h.get_by_role_and_label(Role::Button, "In the material").click();
    h.run_steps(3);
    assert!(h.state().state.prompt.folders.is_empty());
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Use as material").click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.folders, &paths[1..]);

    // "Change this…": the composer of the Sessions screen, with the picture and a start.
    h.get_by_role_and_label(Role::Button, "Change this…").click();
    h.run_steps(3);
    let state = &h.state().state;
    assert_eq!((state.viewer.clone(), state.screen), (None, Screen::Sessions));
    assert_eq!(state.prompt.text, "Change badge.png: ");
    assert_eq!(state.prompt.folders, &paths[1..]);
}

#[test]
fn the_actions_are_icons_in_a_small_window_and_reach_the_transfer_screen() {
    let dir = tempfile::tempdir().unwrap();
    let paths = pictures(dir.path(), &["poster.png"], 200, 120);
    let mut h = Harness::builder().with_size(egui::vec2(1024.0, 700.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        CraftCrewApp::demo(),
    );
    h.run_steps(4);
    viewer::open(&mut h.state_mut().state, &paths, 0);
    h.run_steps(3);
    // The same names, as icons.
    h.get_by_role_and_label(Role::Button, "Use as material").click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.folders, paths);
    h.get_by_role_and_label(Role::Button, "Change this…");
    h.get_by_role_and_label(Role::Button, &craftcrew_ui_egui::platform::in_file_manager("Show"));
    h.get_by_role_and_label(Role::Button, "Transfer to…").click();
    h.run_steps(3);
    let state = &h.state().state;
    assert_eq!((state.viewer.clone(), state.screen, state.transfer.file.as_deref()), (None, Screen::Transfer, Some(paths[0].as_str())));
}

#[test]
fn versions_are_one_tile_that_opens_the_comparison_of_the_last_two() {
    let dir = tempfile::tempdir().unwrap();
    let names = ["poster.png", "vectorcraft/v1/logo.png", "vectorcraft/v2/logo.png", "vectorcraft/v3/logo.png"];
    let paths = pictures(dir.path(), &names, 320, 200);
    let mut h = harness(CraftCrewApp::demo());
    viewer::open(&mut h.state_mut().state, &paths, 0);
    h.run_steps(3);
    // Two tiles for four pictures; nothing about versions while the poster is shown.
    h.get_by_role_and_label(Role::Button, "poster.png");
    assert!(h.query_by_label("Compare last two").is_none());
    h.get_by_role_and_label(Role::Button, "logo.png · 3 versions").click();
    h.run_steps(3);
    // The newest one, and a chip for each.
    assert_eq!(shown(&h).as_deref(), Some(paths[3].as_str()));
    h.get_by_role_and_label(Role::Label, "v3/logo.png");
    h.get_by_label("3 versions");
    h.get_by_label("v1").click();
    h.run_steps(3);
    assert_eq!(shown(&h).as_deref(), Some(paths[1].as_str()));

    h.get_by_role_and_label(Role::Button, "Compare last two").click();
    h.run_steps(3);
    let v = h.state().state.viewer.clone().unwrap();
    assert_eq!((v.current(), v.compare.as_ref().map(|c| c.with.as_str())), (Some(paths[3].as_str()), Some(paths[2].as_str())));
    h.get_by_role_and_label(Role::Label, "v2/logo.png");
    h.get_by_role_and_label(Role::Label, "v3/logo.png");
    h.get_by_label("Comparing v2/logo.png and v3/logo.png");
    // The arrow goes on to the poster, which has no versions: the comparison ends.
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    assert_eq!((shown(&h).as_deref(), h.state().state.viewer.as_ref().unwrap().compare.clone()), (Some(paths[0].as_str()), None));
}

#[test]
fn a_row_of_versions_in_a_list_opens_the_comparison() {
    let dir = tempfile::tempdir().unwrap();
    let paths = pictures(dir.path(), &["logo-v1.png", "logo-v2.png", "logo-v3.png", "poster.png"], 320, 200);
    let groups = viewer::group_versions(&paths);
    let mut h = Harness::builder().with_size(egui::vec2(1100.0, 700.0)).build_ui_state(
        move |ui, (state, thumbs): &mut (UiState, Thumbnails)| {
            // The fonts are bound from the frame after `theme::apply`.
            if !ui.ctx().fonts(|f| f.definitions().families.contains_key(&craftcrew_ui_egui::theme::weight::semibold())) {
                craftcrew_ui_egui::theme::apply(ui.ctx());
                return;
            }
            ui.set_max_width(320.0);
            for group in &groups {
                viewer::version_row(ui, state, thumbs, group);
            }
            let mut actions = Vec::new();
            viewer::show(ui.ctx(), state, thumbs, &mut actions);
        },
        (UiState::default(), Thumbnails::default()),
    );
    h.run_steps(4);
    // Three files are one row with their count; the poster is a row of its own without "Compare".
    h.get_by_role_and_label(Role::Button, "logo.png · 3 versions");
    h.get_by_role_and_label(Role::Button, "poster.png");
    h.get_by_role_and_label(Role::Button, "Compare").click();
    h.run_steps(4);
    let v = h.state().0.viewer.clone().unwrap();
    assert_eq!(v.paths, &paths[..3]);
    assert_eq!((v.current(), v.compare.as_ref().map(|c| c.with.as_str())), (Some(paths[2].as_str()), Some(paths[1].as_str())));
    h.get_by_role_and_label(Role::Label, "logo-v2.png");
    h.get_by_role_and_label(Role::Label, "logo-v3.png");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert_eq!(h.state().0.viewer, None);
    // The rest of the row opens the newest version by itself.
    h.get_by_role_and_label(Role::Button, "logo.png · 3 versions").click();
    h.run_steps(4);
    let v = h.state().0.viewer.clone().unwrap();
    assert_eq!((v.current(), v.compare.clone()), (Some(paths[2].as_str()), None));
}
