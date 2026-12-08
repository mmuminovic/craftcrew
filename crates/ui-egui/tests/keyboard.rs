//! The window by keyboard, with `egui_kittest`: the command key with 1–8 for the screens and `,`
//! for the settings, N and an opened session give the composer the keyboard, the arrows and Enter
//! choose a search result, `.` asks before it stops the running message; and the control
//! channel's `ui.key` and `ui.text` reach whatever has the keyboard.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::control::{self, ControlRequest, Outcome};
use craftcrew_ui_egui::prompt_bar;
use craftcrew_ui_egui::shell::{SCREEN_KEYS, SEARCH_FIELD, screen_keys};
use craftcrew_ui_egui::state::{Dialog, Screen, SearchHit};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn harness() -> Harness<'static, CraftCrewApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 800.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        CraftCrewApp::demo(),
    );
    h.run_steps(4);
    h
}

fn command(h: &mut Harness<'static, CraftCrewApp>, key: Key) {
    h.key_press_modifiers(Modifiers::COMMAND, key);
    h.run_steps(3);
}

fn has_keyboard(h: &Harness<'static, CraftCrewApp>, field: &str) -> bool {
    h.ctx.memory(|m| m.has_focus(egui::Id::new(field)))
}

#[test]
fn the_command_key_with_a_number_opens_each_screen() {
    let mut h = harness();
    // In the sidebar's order, and each one from a different screen.
    let order: Vec<Screen> = SCREEN_KEYS.iter().map(|(_, s)| *s).collect();
    assert_eq!(
        order,
        [Screen::Sessions, Screen::Tasks, Screen::Recipes, Screen::Transfer, Screen::Apps, Screen::Updates, Screen::Settings, Screen::Audit]
    );
    for (key, screen) in SCREEN_KEYS.iter().rev() {
        command(&mut h, *key);
        assert_eq!(h.state().state.screen, *screen, "{key:?}");
    }
    // The comma is the settings, as on every Mac app; a number without the command key is nothing.
    command(&mut h, Key::Comma);
    assert_eq!(h.state().state.screen, Screen::Settings);
    h.key_press(Key::Num2);
    h.run_steps(2);
    assert_eq!(h.state().state.screen, Screen::Settings);
    // What the sidebar says on hover is what works.
    assert_eq!(screen_keys(Screen::Tasks), craftcrew_ui_egui::platform::keys("2"));
    assert!(screen_keys(Screen::Settings).ends_with(&craftcrew_ui_egui::platform::keys(",")));
}

#[test]
fn a_new_session_and_an_opened_one_give_the_composer_the_keyboard() {
    let mut h = harness();
    h.state_mut().state.screen = Screen::Apps;
    h.run_steps(2);
    assert!(!has_keyboard(&h, prompt_bar::FIELD));
    // The command key with N: a new session, and what is typed next is its first message.
    command(&mut h, Key::N);
    assert_eq!((h.state().state.screen, h.state().state.sessions.open.clone()), (Screen::Sessions, None));
    assert!(has_keyboard(&h, prompt_bar::FIELD), "the composer has the keyboard");
    h.state_mut().state.prompt.text.clear();
    h.event(egui::Event::Text("A logo for the bakery".into()));
    h.run_steps(2);
    assert_eq!(h.state().state.prompt.text, "A logo for the bakery");
    // The keyboard goes elsewhere (the search), then a session is opened from the list.
    command(&mut h, Key::K);
    assert!(has_keyboard(&h, SEARCH_FIELD) && !has_keyboard(&h, prompt_bar::FIELD));
    h.event(egui::Event::Text("promo".into()));
    h.run_steps(2);
    assert!(h.state().state.search.open);
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(!h.state().state.search.open && !has_keyboard(&h, SEARCH_FIELD), "Escape closes the results and leaves the field");
    h.get_by_label("Holiday photos, warmer tones").click();
    h.run_steps(4);
    assert!(h.state().state.sessions.open.is_some());
    assert!(has_keyboard(&h, prompt_bar::FIELD), "an opened session is ready to write to");
}

#[test]
fn the_arrows_and_enter_choose_a_search_result() {
    let mut h = harness();
    h.state_mut().state.screen = Screen::Apps;
    h.run_steps(2);
    command(&mut h, Key::K);
    assert!(has_keyboard(&h, SEARCH_FIELD));
    h.event(egui::Event::Text("promo".into()));
    h.run_steps(3);
    let hits = h.state().state.search_results("promo", 6);
    let titles: Vec<String> = hits
        .iter()
        .map(|hit| match hit {
            SearchHit::Session { title, .. } | SearchHit::Task { title, .. } => title.clone(),
        })
        .collect();
    assert!(hits.len() >= 2, "{titles:?}");
    let selected = |h: &Harness<'static, CraftCrewApp>, title: &str| {
        h.query_all_by_role_and_label(Role::Button, title).any(|n| n.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True))
    };
    // The first result is the one Enter would open; the arrows move, and wrap at the ends.
    assert_eq!(h.state().state.search.selected, 0);
    assert!(selected(&h, &titles[0]) && !selected(&h, &titles[1]));
    h.key_press(Key::ArrowDown);
    h.run_steps(2);
    assert_eq!(h.state().state.search.selected, 1);
    assert!(selected(&h, &titles[1]) && !selected(&h, &titles[0]));
    h.key_press(Key::ArrowUp);
    h.run_steps(2);
    h.key_press(Key::ArrowUp);
    h.run_steps(2);
    assert_eq!(h.state().state.search.selected, hits.len() - 1, "up from the first is the last");
    h.key_press(Key::ArrowDown);
    h.run_steps(2);
    h.key_press(Key::ArrowDown);
    h.run_steps(2);
    assert_eq!(h.state().state.search.selected, 1);
    assert_eq!(h.state().state.search.query, "promo", "the keys are not typed into the field");
    // Enter opens it: the session, on its screen, with the composer ready.
    let SearchHit::Session { id, .. } = &hits[1] else { panic!("{:?}", hits[1]) };
    h.key_press(Key::Enter);
    h.run_steps(4);
    let state = &h.state().state;
    assert_eq!((state.screen, state.sessions.open.as_deref()), (Screen::Sessions, Some(id.as_str())));
    assert!(!state.search.open && state.search.query.is_empty());
    assert!(has_keyboard(&h, prompt_bar::FIELD) && !has_keyboard(&h, SEARCH_FIELD));
}

#[test]
fn command_period_asks_before_it_stops_the_running_message() {
    let mut h = harness();
    // A session that is not working: nothing to stop, nothing asked.
    h.state_mut().state.open_session("s-holiday-nothing");
    h.run_steps(3);
    command(&mut h, Key::Period);
    assert_eq!(h.state().state.dialog, None);
    // The demo's session with a message still running.
    h.state_mut().state.open_session("jz8k2q");
    h.run_steps(4);
    let running = h.state().state.sessions.view.as_ref().and_then(|v| v.running()).map(|t| t.id.clone());
    assert_eq!(running.as_deref(), Some("dmo030"));
    command(&mut h, Key::Period);
    assert!(matches!(&h.state().state.dialog, Some(Dialog::StopMessage { task, .. }) if task == "dmo030"), "{:?}", h.state().state.dialog);
    h.get_by_label("Stop this message?");
    // "Keep working": nothing is stopped.
    h.get_by_role_and_label(Role::Button, "Keep working").click();
    h.run_steps(3);
    assert_eq!(h.state().state.dialog, None);
    assert!(h.state().state.notices.is_empty());
    // Asked again and answered: the stop goes out (the demo has no daemon, and says so).
    command(&mut h, Key::Period);
    h.get_by_role_and_label(Role::Button, "Stop the message").click();
    h.run_steps(3);
    assert_eq!(h.state().state.dialog, None);
    assert_eq!(h.state().state.notices.len(), 1, "{:?}", h.state().state.notices.texts());
    // On another screen the shortcut does nothing.
    h.state_mut().state.screen = Screen::Apps;
    h.run_steps(2);
    command(&mut h, Key::Period);
    assert_eq!(h.state().state.dialog, None);
}

/// One request of the control channel, and the input it made given to the window as eframe does.
fn control(h: &mut Harness<'static, CraftCrewApp>, method: &str, params: Value) -> Value {
    let ctx = h.ctx.clone();
    let (req, _reply) = ControlRequest::new(method, params);
    let Outcome::Done(answer) = control::handle(h.state_mut(), &ctx, &req) else { panic!("{method} is answered at once") };
    let mut raw = egui::RawInput::default();
    h.state_mut().raw_input_hook(&mut raw);
    for event in raw.events {
        h.event(event);
    }
    h.run_steps(3);
    answer
}

#[test]
fn keys_and_text_of_the_control_channel_reach_what_has_the_keyboard() {
    let mut h = harness();
    h.state_mut().state.screen = Screen::Apps;
    h.run_steps(2);
    // A shortcut, then text: it is typed into the search, which the shortcut gave the keyboard.
    assert_eq!(control(&mut h, "ui.key", json!({"key": "K", "modifiers": ["command"]}))["ok"], true);
    assert!(has_keyboard(&h, SEARCH_FIELD));
    assert_eq!(control(&mut h, "ui.text", json!({"text": "promo"}))["ok"], true);
    assert_eq!(h.state().state.search.query, "promo");
    // Keys without a modifier: down to the second result, Enter opens it.
    let hits = h.state().state.search_results("promo", 6);
    let SearchHit::Session { id, .. } = &hits[1] else { panic!("{:?}", hits[1]) };
    control(&mut h, "ui.key", json!({"key": "ArrowDown"}));
    control(&mut h, "ui.key", json!({"key": "Enter"}));
    assert_eq!(h.state().state.sessions.open.as_deref(), Some(id.as_str()));
    // The composer has the keyboard now, and the text goes there.
    assert!(has_keyboard(&h, prompt_bar::FIELD));
    h.state_mut().state.prompt.text.clear();
    control(&mut h, "ui.text", json!({"text": "Make it warmer"}));
    assert_eq!(h.state().state.prompt.text, "Make it warmer");
    // The screens by number, as from the keyboard.
    control(&mut h, "ui.key", json!({"key": "2", "modifiers": "command"}));
    assert_eq!(h.state().state.screen, Screen::Tasks);
    assert_eq!(control(&mut h, "ui.state", json!({}))["result"]["screen"], "tasks");
}
