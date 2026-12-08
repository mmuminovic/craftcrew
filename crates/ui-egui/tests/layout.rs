//! The window at its smallest supported size (1024 × 640) and at 1280 × 800, with `egui_kittest`
//! on the demo's state: on the Sessions, Tasks (history) and Transfer screens the named controls
//! do not cover one another and all lie inside the window.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::state::Screen;
use egui::Rect;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

const SIZES: [egui::Vec2; 2] = [egui::vec2(1024.0, 640.0), egui::vec2(1280.0, 800.0)];

fn harness(size: egui::Vec2, screen: Screen) -> Harness<'static, CraftCrewApp> {
    let mut app = CraftCrewApp::demo();
    app.state.screen = screen;
    app.state.open_task = None;
    let mut h = Harness::builder().with_size(size).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    );
    // The fonts, then the blocks of wrapping rows, settle over a few passes.
    h.run_steps(6);
    h
}

/// The one control or text named exactly `label`.
fn named(h: &Harness<'static, CraftCrewApp>, label: &str) -> (String, Rect) {
    let nodes: Vec<_> = h.query_all_by_label(label).collect();
    assert_eq!(nodes.len(), 1, "one thing named {label:?}, found {}", nodes.len());
    (label.to_owned(), nodes[0].rect())
}

/// The one thing of `role` named `label` (a card's title beside a button of the same name).
fn named_as(h: &Harness<'static, CraftCrewApp>, role: Role, label: &str) -> (String, Rect) {
    let nodes: Vec<_> = h.query_all_by_role_and_label(role, label).collect();
    assert_eq!(nodes.len(), 1, "one {role:?} named {label:?}, found {}", nodes.len());
    (label.to_owned(), nodes[0].rect())
}

/// The one control whose name starts with `prefix` (names that carry a value: "Apps: 2 apps").
fn starting(h: &Harness<'static, CraftCrewApp>, prefix: &str) -> (String, Rect) {
    let nodes: Vec<_> = h.query_all_by_label_contains(prefix).filter(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with(prefix))).collect();
    assert_eq!(nodes.len(), 1, "one control named {prefix:?}…, found {}", nodes.len());
    (prefix.to_owned(), nodes[0].rect())
}

/// The controls of the top bar, on every screen: the search (the window's first single-line
/// field), the update button, the agents, the permission mode and "Stop all".
fn top_bar(h: &Harness<'static, CraftCrewApp>) -> Vec<(String, Rect)> {
    let field = h.query_all_by_role(Role::TextInput).next().expect("the search field");
    let search = ("the search field".to_owned(), field.rect());
    assert!(search.1.width() >= 150.0, "the search keeps room to type in: {}", search.1);
    vec![search, named(h, "Update to 0.2.0"), starting(h, "Agents: "), named(h, "Standard · 1 skip"), named(h, "Stop all")]
}

/// No control is cut by the window's sides and no two cover one another. `whole`: each is also
/// inside the window from top to bottom (what is not in a scrolling part of the screen).
fn fits(size: egui::Vec2, what: &str, controls: &[(String, Rect)], whole: bool) {
    for (name, rect) in controls {
        assert!(rect.width() > 4.0 && rect.height() > 4.0, "{what} at {size}: {name} has no size ({rect})");
        assert!(rect.left() >= 0.0 && rect.right() <= size.x, "{what} at {size}: {name} is cut by the window's side ({rect})");
        if whole {
            assert!(rect.top() >= 0.0 && rect.bottom() <= size.y, "{what} at {size}: {name} is outside the window ({rect})");
        }
    }
    for (i, (a, ra)) in controls.iter().enumerate() {
        for (b, rb) in controls.iter().skip(i + 1) {
            // Touching edges are fine; a shared pixel row or more is not.
            assert!(!ra.shrink(0.5).intersects(rb.shrink(0.5)), "{what} at {size}: {a} ({ra}) and {b} ({rb}) overlap");
        }
    }
}

/// The composer's row: every control and Send, which is right of or below all of them.
fn composer(h: &Harness<'static, CraftCrewApp>, size: egui::Vec2, labels: &[&str]) -> Vec<(String, Rect)> {
    let mut controls: Vec<(String, Rect)> = labels.iter().map(|l| if l.ends_with(':') { starting(h, l) } else { named(h, l) }).collect();
    let send = named(h, &format!("Send  {}", craftcrew_ui_egui::prompt_bar::SEND_KEYS));
    for (name, rect) in &controls {
        assert!(rect.bottom() <= send.1.bottom() + 0.5, "{size}: Send ({}) is above {name} ({rect})", send.1);
    }
    assert!(size.x - send.1.right() < 60.0, "{size}: Send is at the composer's right edge ({})", send.1);
    // On the last row of controls, or on the row right under it: never drifting away.
    let last = controls.iter().map(|(_, r)| r.bottom()).fold(0.0, f32::max);
    assert!(send.1.bottom() - last < 60.0, "{size}: Send ({}) is right under the controls (they end at {last})", send.1);
    controls.push(send);
    controls
}

#[test]
fn the_sessions_screen_fits() {
    for size in SIZES {
        // An open session with work in phases (no mode switch), then a new session (all controls).
        let h = harness(size, Screen::Sessions);
        let mut controls = top_bar(&h);
        controls.extend(composer(&h, size, &["Add files or folders…", "Apps:", "Model:", "Options"]));
        controls.push(named(&h, "Open folder"));
        fits(size, "Sessions", &controls, true);

        let mut h = harness(size, Screen::Sessions);
        h.state_mut().state.new_session();
        h.run_steps(4);
        let mut controls = top_bar(&h);
        controls.extend(composer(&h, size, &["Add files or folders…", "Apps:", "Talk", "Plan first", "Work", "Model:", "Options"]));
        fits(size, "New session", &controls, true);
    }
}

/// Every width between the smallest window and the design's: the controls wrap onto more rows
/// and Send moves under them and back, without ever covering one of them.
#[test]
fn the_composer_fits_at_every_width() {
    let mut h = harness(egui::vec2(1024.0, 700.0), Screen::Sessions);
    h.state_mut().state.new_session();
    let mut rows = std::collections::BTreeSet::new();
    for width in (1024..=1440).step_by(16) {
        let size = egui::vec2(width as f32, 700.0);
        h.set_size(size);
        h.run_steps(4);
        let controls = composer(&h, size, &["Add files or folders…", "Apps:", "Talk", "Plan first", "Work", "Model:", "Options"]);
        fits(size, "New session", &controls, true);
        let send = controls.last().unwrap().1;
        let options = controls[controls.len() - 2].1;
        rows.insert(send.center().y > options.bottom());
    }
    assert_eq!(rows.len(), 2, "Send was both beside the last row and on a row of its own");
}

#[test]
fn the_history_fits() {
    for size in SIZES {
        let h = harness(size, Screen::Tasks);
        let mut controls = top_bar(&h);
        // Today's cards (their titles), the filters and the table's header, whichever columns it shows.
        for label in ["Today", "By agent", "By app", "Success", "Plan limit"] {
            controls.push(named_as(&h, Role::Label, label));
        }
        // The four choices (app, agent, state, mode) and the days.
        let choices: Vec<Rect> = h.query_all_by_role(Role::ComboBox).map(|n| n.rect()).collect();
        assert_eq!(choices.len(), 4, "{size}: the four filters");
        controls.extend(choices.into_iter().enumerate().map(|(i, rect)| (format!("filter {}", i + 1), rect)));
        for label in ["7 days", "30 days", "Dates"] {
            controls.push(named(&h, label));
        }
        // The table's header (captions are upper case).
        for label in ["TIME", "PROMPT", "APPS", "AGENT", "MODE", "STATE", "DURATION"] {
            controls.push(named(&h, label));
        }
        fits(size, "Tasks", &controls, true);
        // The usage columns are there when they fit, and on hover when they do not; never cut off.
        let usage: Vec<(String, Rect)> = ["TURNS", "TOKENS (IN / OUT)"]
            .iter()
            .flat_map(|l| h.query_all_by_label(l).map(|n| ((*l).to_owned(), n.rect())).collect::<Vec<_>>())
            .collect();
        assert!(usage.is_empty() || usage.len() == 2, "{size}: both usage columns or none");
        // The rows' last column that always shows, and the pages under the table (a 640 high
        // window scrolls to them: they are not cut by its sides).
        let mut below = usage;
        for label in ["Needs approval", "Running", "Done", "Previous", "Next"] {
            below.push(named(&h, label));
        }
        fits(size, "Tasks", &below, size.y >= 800.0);
    }
}

#[test]
fn the_transfer_screen_fits() {
    for size in SIZES {
        let h = harness(size, Screen::Transfer);
        let mut controls = top_bar(&h);
        controls.push(named(&h, "Refresh"));
        controls.push(named(&h, "From"));
        fits(size, "Transfer", &controls, true);
        // The cards and what is between them scroll with the screen on a short window; nothing
        // is cut by the window's sides and nothing covers anything else.
        let mut cards = vec![named(&h, "From"), named(&h, "To"), named(&h, "~/CraftCrew/exchange")];
        for label in ["Without AI", "With an agent", "Open as new document", "Place into document", "Transfer"] {
            cards.push(named_as(&h, if label.contains("document") { Role::RadioButton } else { Role::Button }, label));
        }
        fits(size, "Transfer", &cards, false);
    }
}

#[test]
fn the_history_columns_follow_the_width() {
    use craftcrew_ui_egui::history_view::Columns;
    assert_eq!(Columns::for_width(1300.0), Columns::Full);
    assert_eq!(Columns::for_width(950.0), Columns::NoUsage);
    assert_eq!(Columns::for_width(700.0), Columns::Compact);
    assert_eq!(Columns::Full.titles().len(), 9);
    assert!(!Columns::NoUsage.titles().contains(&"Turns") && !Columns::Compact.titles().contains(&"Tokens (in / out)"));
}
