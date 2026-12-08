//! A recipe's typed variables on the Recipes screen: a file or a folder gets "Browse…" whatever
//! it is called, and a choice is picked from its values, not typed.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::json;

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 1200.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    )
}

#[test]
fn a_file_is_browsed_for_and_a_choice_is_picked() {
    // The sample state (nothing runs), with one recipe of typed variables.
    let mut state: UiState = craftcrew_ui_egui::demo::state();
    state.screen = Screen::Recipes;
    state.recipes.list = Some(
        serde_json::from_value(json!([
            {"key": "video-to-shorts", "name": "Video to shorts", "description": "Vertical shorts from one long video.", "builtin": true,
             "origin": "built-in", "source": "name = \"Video to shorts\"\n", "apps": ["filmcraft"],
             "vars": [
                 {"name": "video", "description": "The long one", "kind": "file"},
                 {"name": "count", "description": "How many shorts", "default": "3", "kind": "text"},
                 {"name": "platform", "description": "Where the shorts go", "default": "shorts", "kind": "choice", "choices": ["shorts", "reels", "tiktok"]}
             ],
             "steps": [{"id": "scenes", "kind": "tool"}, {"id": "choose", "kind": "agent", "apps": ["filmcraft"], "needs": ["scenes"]}]}
        ]))
        .unwrap(),
    );
    state.recipes.select("video-to-shorts");
    let mut h = harness(CraftCrewApp::new(state));
    h.run_steps(3);

    // One "Browse…": beside the file, though nothing in its name or description says "file".
    h.get_by_label("video *");
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Browse…").count(), 1);
    // The choice: its values side by side, the default one picked; nothing to type.
    let picked =
        |h: &Harness<'static, CraftCrewApp>, label: &str| h.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True);
    assert!(picked(&h, "shorts") && !picked(&h, "reels") && !picked(&h, "tiktok"));
    let fields = h.query_all_by_role(Role::TextInput).count();
    // Where it is drawn: under its name, in line with the field above it (the count's), its
    // values side by side inside the window.
    let (name, field) = (h.get_by_label("platform").rect(), h.query_all_by_role(Role::TextInput).last().unwrap().rect());
    let values: Vec<egui::Rect> = ["shorts", "reels", "tiktok"].iter().map(|v| h.get_by_label(v).rect()).collect();
    assert!(values.iter().all(|r| r.min.y > name.max.y - 1.0 && r.min.y < name.max.y + 24.0), "{name:?} {values:?}");
    assert!((values[0].min.x - field.min.x).abs() < 6.0, "{field:?} {values:?}");
    assert!(values.windows(2).all(|w| w[0].max.x <= w[1].min.x + 0.5 && (w[0].min.y - w[1].min.y).abs() < 0.5), "{values:?}");
    assert!(values[2].max.x < 1280.0 && values.iter().all(|r| r.height() >= 22.0), "{values:?}");
    h.get_by_label("reels").click();
    h.run_steps(3);
    assert_eq!(h.state().state.recipes.vars.get("platform").map(String::as_str), Some("reels"));
    assert!(picked(&h, "reels") && !picked(&h, "shorts"));
    h.get_by_label("platform");
    assert_eq!(h.state().state.recipes.path_variable().as_deref(), Some("video"), "a dropped file goes to the file variable");
    // The same variable without its choices is a field to type in: one more than before.
    for var in h.state_mut().state.recipes.list.iter_mut().flatten().flat_map(|e| e.vars.iter_mut()) {
        var.choices.clear();
    }
    h.run_steps(3);
    assert_eq!(h.query_all_by_role(Role::TextInput).count(), fields + 1);
}
