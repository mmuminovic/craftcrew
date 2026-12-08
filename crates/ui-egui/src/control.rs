//! Programmatic control of the running window (agents, tests), in the format of the Craft apps'
//! control channel (vectorcraft `crates/ui-egui/src/control.rs`): one JSON object per line,
//! `{"id", "method", "params"}` in, `{"id", "ok": true, "result"}` or `{"id", "ok": false,
//! "error"}` out. The desktop app serves it on 127.0.0.1 only with `--control <port>`.
//!
//! Methods:
//! - `ui.state`: the screen, the link to the daemon, the subscription badges, apps and tasks
//! - `ui.screenshot {path?, data?, focus?}`: the window as PNG, written to `path`; with `data:
//!   true` (or without a path) also as `pngBase64`. Answered once a frame was presented.
//! - `ui.set {screen, task}`: show a screen of the left menu (`apps`, `tasks`, … or its label); open a task
//! - `ui.prompt {text?, apps?: [..], agent?, permission?, send?: true}`: fill the Sessions
//!   screen's prompt bar (and send it to the open session, as "Send" does: the same checks and
//!   dangerous-mode question)
//! - `ui.click {x, y, button?}` / `ui.move {x, y}`: real egui pointer input in screen points
//! - `ui.wheel {x, y, dx?, dy}`: mouse wheel notches over a point (`dy` < 0 scrolls down)
//! - `ui.key {key, modifiers?: [..]}`: a key pressed and released, as egui names it (`N`, `1`,
//!   `Enter`, `ArrowDown`, `Escape`, `Comma`, `Period`); modifiers `command` (⌘ on a Mac, Ctrl
//!   elsewhere), `ctrl`, `shift`, `alt`
//! - `ui.text {text}`: text typed into whatever has the keyboard
//! - `ui.notify {tone?, text, details?}`: a notice as the window shows them (`ok`, `info`, `error`)
//! - `ui.view {paths: [..], index?, compare?: side|slider}`: the picture viewer on those files (an
//!   empty list closes it); `compare` puts the version or picture before it beside the shown one
//! - `ui.resize {width, height}`, `ui.focus`

use std::sync::mpsc::{Receiver, Sender, channel};

use base64::Engine as _;
use serde_json::{Value, json};

use crate::CraftCrewApp;
use crate::state::Screen;

pub type ControlResponse = Value;

pub struct ControlRequest {
    pub method: String,
    pub params: Value,
    pub reply: Sender<ControlResponse>,
}

impl ControlRequest {
    pub fn new(method: impl Into<String>, params: Value) -> (Self, Receiver<ControlResponse>) {
        let (tx, rx) = channel();
        (Self { method: method.into(), params, reply: tx }, rx)
    }
}

pub enum Outcome {
    Done(Value),
    /// A window capture, answered once a frame was presented: written to `path`, the PNG sent
    /// back too with `data`.
    Screenshot {
        path: Option<String>,
        data: bool,
    },
}

fn ok(v: Value) -> Outcome {
    Outcome::Done(json!({"ok": true, "result": v}))
}

pub(crate) fn err(e: impl std::fmt::Display) -> Outcome {
    Outcome::Done(json!({"ok": false, "error": e.to_string()}))
}

/// `ui.state`.
pub fn state(app: &CraftCrewApp, ctx: &egui::Context) -> Value {
    let mut v = app.state.to_json();
    let r = ctx.content_rect();
    v["window"] = json!([r.width(), r.height()]);
    v
}

pub fn handle(app: &mut CraftCrewApp, ctx: &egui::Context, req: &ControlRequest) -> Outcome {
    let p = &req.params;
    let s = |k: &str| p.get(k).and_then(Value::as_str);
    let f = |k: &str| p.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    match req.method.as_str() {
        "ui.state" | "ui.inspect" => ok(state(app, ctx)),
        "ui.set" => {
            if let Some(name) = s("screen") {
                let Some(screen) = Screen::parse(name) else { return err(format!("unknown screen `{name}`")) };
                app.state.screen = screen;
            }
            // `task`: open that task (Tasks screen); empty: back to the history.
            if let Some(id) = s("task") {
                app.state.open_task = (!id.is_empty()).then(|| id.to_owned());
            }
            ctx.request_repaint();
            ok(state(app, ctx))
        }
        // A notice as the window itself would show one (`tone`: ok, info or error; `details`
        // only with an error), to look at the notices without making something fail.
        "ui.notify" => {
            let Some(text) = s("text").filter(|t| !t.is_empty()) else { return err("`text` is missing") };
            match s("tone").unwrap_or("info") {
                "ok" => app.state.notices.ok(text),
                "info" => app.state.notices.info(text),
                "error" => app.state.notices.error(text, s("details").map(str::to_owned)),
                other => return err(format!("unknown tone `{other}`")),
            }
            ctx.request_repaint();
            ok(state(app, ctx)["notices"].clone())
        }
        // The picture viewer on `paths` (`index`: which one, 0 by default; `compare`: `side` or
        // `slider`, with the version or picture before it), to look at pictures large and at
        // two of them together. An empty list closes it.
        "ui.view" => {
            let paths: Vec<&str> = p.get("paths").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
            let index = p.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
            let mode = match s("compare") {
                None => None,
                Some("side") => Some(crate::viewer::CompareMode::Side),
                Some("slider") => Some(crate::viewer::CompareMode::Slider),
                Some(other) => return err(format!("unknown compare `{other}` (side or slider)")),
            };
            if !paths.is_empty() && index >= paths.len() {
                return err(format!("`index` {index} is outside the {} paths", paths.len()));
            }
            let before = app.state.viewer.take();
            crate::viewer::open(&mut app.state, &paths, index);
            if let (Some(mode), Some(v)) = (mode, app.state.viewer.as_mut()) {
                let Some(with) = v.partner() else {
                    app.state.viewer = before;
                    return err("there is no other picture to compare with");
                };
                v.compare_with(&with);
                if let Some(c) = &mut v.compare {
                    c.mode = mode;
                }
            }
            ctx.request_repaint();
            ok(state(app, ctx)["viewer"].clone())
        }
        "ui.prompt" => {
            if let Some(text) = s("text") {
                app.state.prompt.text = text.to_owned();
            }
            if let Some(list) = p.get("apps") {
                match serde_json::from_value::<Vec<craftcrew_proto::CraftApp>>(list.clone()) {
                    Ok(apps) => app.state.prompt.apps = apps.into_iter().collect(),
                    Err(e) => return err(format!("apps: {e}")),
                }
            }
            for (key, slot) in [("agent", 0), ("permission", 1)] {
                let Some(v) = s(key) else { continue };
                let parsed = match slot {
                    0 => v.parse().map(|a| app.state.prompt.agent = Some(a)).map_err(|e| e.to_string()),
                    _ => v.parse().map(|m| app.state.prompt.permission = Some(m)).map_err(|e| e.to_string()),
                };
                if let Err(e) = parsed {
                    return err(e);
                }
            }
            if p.get("send").and_then(Value::as_bool) == Some(true) {
                app.prompt_send = true;
            }
            ctx.request_repaint();
            ok(state(app, ctx)["prompt"].clone())
        }
        "ui.move" => {
            app.synthetic.push(egui::Event::PointerMoved(egui::pos2(f("x"), f("y"))));
            ctx.request_repaint();
            ok(Value::Null)
        }
        "ui.click" => {
            let pos = egui::pos2(f("x"), f("y"));
            let button = match s("button") {
                Some("right" | "secondary") => egui::PointerButton::Secondary,
                _ => egui::PointerButton::Primary,
            };
            let modifiers = egui::Modifiers::NONE;
            app.synthetic.push(egui::Event::PointerMoved(pos));
            app.synthetic.push(egui::Event::PointerButton { pos, button, pressed: true, modifiers });
            app.synthetic.push(egui::Event::PointerButton { pos, button, pressed: false, modifiers });
            ctx.request_repaint();
            ok(Value::Null)
        }
        "ui.wheel" => {
            // Notches, not a flood: a turn stays within what a real wheel sends.
            let delta = egui::vec2(f("dx"), f("dy")).clamp(egui::Vec2::splat(-100.0), egui::Vec2::splat(100.0));
            app.synthetic.push(egui::Event::PointerMoved(egui::pos2(f("x"), f("y"))));
            app.synthetic.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta,
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            });
            ctx.request_repaint();
            ok(Value::Null)
        }
        "ui.key" => {
            let Some(name) = s("key") else { return err("`key` is missing") };
            let Some(key) = egui::Key::from_name(name) else { return err(format!("unknown key `{name}`")) };
            let modifiers = match modifiers(p.get("modifiers")) {
                Ok(m) => m,
                Err(e) => return err(e),
            };
            for pressed in [true, false] {
                app.synthetic.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
            }
            ctx.request_repaint();
            ok(Value::Null)
        }
        "ui.text" => {
            let Some(text) = s("text") else { return err("`text` is missing") };
            // As typing does: no line breaks or control characters (Enter is a key).
            let typed: String = text.chars().filter(|c| !c.is_control()).collect();
            if !typed.is_empty() {
                app.synthetic.push(egui::Event::Text(typed));
            }
            ctx.request_repaint();
            ok(Value::Null)
        }
        "ui.resize" => {
            let w = p.get("width").and_then(Value::as_f64).unwrap_or(1280.0) as f32;
            let h = p.get("height").and_then(Value::as_f64).unwrap_or(800.0) as f32;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
            ok(Value::Null)
        }
        "ui.focus" => {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            ok(Value::Null)
        }
        "ui.screenshot" => {
            if p.get("focus").and_then(Value::as_bool).unwrap_or(true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            ctx.request_repaint();
            let path = s("path").map(str::to_owned);
            let data = p.get("data").and_then(Value::as_bool) == Some(true) || path.is_none();
            Outcome::Screenshot { path, data }
        }
        other => err(format!("unknown method `{other}`")),
    }
}

/// `ui.key`'s `modifiers`: a list of names (or one name); `command` is ⌘ on a Mac and Ctrl
/// elsewhere, as the window's shortcuts are.
fn modifiers(v: Option<&Value>) -> Result<egui::Modifiers, String> {
    let names: Vec<&str> = match v {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(one)) => one.split('+').collect(),
        Some(Value::Array(list)) => list.iter().map(|n| n.as_str().ok_or("`modifiers` is a list of names")).collect::<Result<_, _>>()?,
        Some(_) => return Err("`modifiers` is a list of names".into()),
    };
    let mut out = egui::Modifiers::NONE;
    for name in names {
        out |= match name.trim().to_lowercase().as_str() {
            "command" | "cmd" | "meta" => egui::Modifiers::COMMAND,
            "ctrl" | "control" => egui::Modifiers::CTRL,
            "shift" => egui::Modifiers::SHIFT,
            "alt" | "option" => egui::Modifiers::ALT,
            "" => egui::Modifiers::NONE,
            other => return Err(format!("unknown modifier `{other}`")),
        };
    }
    Ok(out)
}

/// The PNG of an egui capture.
pub fn encode_png(image: &egui::ColorImage) -> Result<Vec<u8>, String> {
    let [w, h] = image.size;
    let (w, h) = (u32::try_from(w).map_err(|e| e.to_string())?, u32::try_from(h).map_err(|e| e.to_string())?);
    let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&rgba).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

/// The reply to `ui.screenshot`: the window capture `image` written to `path`, and sent back as
/// `pngBase64` with `data`.
pub fn save_screenshot(image: &egui::ColorImage, path: Option<&str>, data: bool) -> Value {
    let [w, h] = image.size;
    let png = match encode_png(image) {
        Ok(png) => png,
        Err(e) => return json!({"ok": false, "error": e}),
    };
    let mut result = json!({"width": w, "height": h});
    if let Some(path) = path {
        if let Err(e) = std::fs::write(path, &png) {
            return json!({"ok": false, "error": format!("{path}: {e}")});
        }
        result["path"] = json!(path);
    }
    if data {
        result["pngBase64"] = json!(base64::engine::general_purpose::STANDARD.encode(&png));
    }
    json!({"ok": true, "result": result})
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;
    use crate::state::UiState;

    fn run(app: &mut CraftCrewApp, method: &str, params: Value) -> Value {
        let (req, _) = ControlRequest::new(method, params);
        match handle(app, &egui::Context::default(), &req) {
            Outcome::Done(v) => v,
            Outcome::Screenshot { .. } => panic!("not done"),
        }
    }

    #[test]
    fn the_viewer_is_opened_compared_and_closed() {
        let mut app = CraftCrewApp::new(UiState::unavailable("none"));
        assert_eq!(run(&mut app, "ui.state", json!({}))["result"]["viewer"], Value::Null);
        let paths = json!(["/s/logo-v1.png", "/s/logo-v2.png", "/s/notes.md"]);
        let r = run(&mut app, "ui.view", json!({"paths": paths, "index": 1}));
        assert_eq!(r["result"], json!({"path": "/s/logo-v2.png", "index": 1, "count": 2, "compare": null}));
        let r = run(&mut app, "ui.view", json!({"paths": paths, "index": 1, "compare": "slider"}));
        assert_eq!(r["result"]["compare"], json!({"with": "/s/logo-v1.png", "mode": "slider"}));
        assert_eq!(run(&mut app, "ui.state", json!({}))["result"]["viewer"]["path"], "/s/logo-v2.png");
        // What cannot be done says so and leaves the viewer as it was.
        for bad in
            [json!({"paths": paths, "index": 3}), json!({"paths": paths, "compare": "over"}), json!({"paths": ["/s/one.png"], "compare": "side"})]
        {
            assert_eq!(run(&mut app, "ui.view", bad.clone())["ok"], false, "{bad}");
        }
        assert_eq!(app.state.viewer.as_ref().and_then(|v| v.current()), Some("/s/logo-v2.png"));
        assert_eq!(run(&mut app, "ui.view", json!({"paths": []}))["result"], Value::Null);
        assert_eq!(app.state.viewer, None);
    }

    #[test]
    fn state_and_set_screen() {
        let mut app = CraftCrewApp::new(UiState::unavailable("none"));
        let r = run(&mut app, "ui.state", json!({}));
        assert_eq!((r["ok"].clone(), r["result"]["screen"].clone()), (json!(true), json!("apps")));
        assert_eq!(r["result"]["daemon"]["state"], "unavailable");
        let r = run(&mut app, "ui.set", json!({"screen": "Updates"}));
        assert_eq!(r["result"]["screen"], "updates");
        assert_eq!(run(&mut app, "ui.set", json!({"screen": "x"}))["ok"], false);
        assert!(run(&mut app, "no.method", json!({}))["error"].as_str().unwrap().contains("unknown method"));
        // Keys and text become egui input, in order.
        assert_eq!(run(&mut app, "ui.key", json!({"key": "K", "modifiers": ["command"]}))["ok"], true);
        assert_eq!(run(&mut app, "ui.text", json!({"text": "jazz\n"}))["ok"], true);
        assert_eq!(run(&mut app, "ui.key", json!({"key": "ArrowDown", "modifiers": "shift+alt"}))["ok"], true);
        let mut raw = egui::RawInput::default();
        app.raw_input_hook(&mut raw);
        assert_eq!(raw.events.len(), 5, "{:?}", raw.events);
        assert_eq!(
            raw.events[0],
            egui::Event::Key { key: egui::Key::K, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }
        );
        assert!(matches!(raw.events[1], egui::Event::Key { pressed: false, .. }));
        assert_eq!(raw.events[2], egui::Event::Text("jazz".into()), "a line break is a key, not text");
        assert!(
            matches!(raw.events[3], egui::Event::Key { key: egui::Key::ArrowDown, modifiers, .. } if modifiers == egui::Modifiers::SHIFT | egui::Modifiers::ALT)
        );
        for bad in [json!({}), json!({"key": "NoSuchKey"}), json!({"key": "K", "modifiers": ["hyper"]}), json!({"key": "K", "modifiers": 3})] {
            assert_eq!(run(&mut app, "ui.key", bad.clone())["ok"], false, "{bad}");
        }
        assert_eq!(run(&mut app, "ui.text", json!({}))["ok"], false);
        // A notice put there from outside, to look at it.
        let r = run(&mut app, "ui.notify", json!({"tone": "error", "text": "Could not load the sessions.", "details": "sessions.list: x"}));
        assert_eq!(r["result"], json!([{"tone": "error", "text": "Could not load the sessions.", "details": "sessions.list: x"}]));
        assert_eq!(run(&mut app, "ui.notify", json!({"tone": "loud", "text": "x"}))["ok"], false);
        assert_eq!(run(&mut app, "ui.notify", json!({}))["ok"], false);
    }

    #[test]
    fn clicks_become_egui_input() {
        let mut app = CraftCrewApp::new(UiState::default());
        run(&mut app, "ui.click", json!({"x": 10, "y": 20}));
        let mut raw = egui::RawInput::default();
        app.raw_input_hook(&mut raw);
        assert_eq!(raw.events.len(), 3);
        assert!(matches!(raw.events[1], egui::Event::PointerButton { pressed: true, .. }));
        app.raw_input_hook(&mut raw);
        assert_eq!(raw.events.len(), 3, "sent once");
    }

    #[test]
    fn screenshot_is_a_png() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.png");
        let image = egui::ColorImage::new([3, 2], vec![egui::Color32::RED; 6]);
        let r = save_screenshot(&image, path.to_str(), true);
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!((r["result"]["width"].clone(), r["result"]["height"].clone()), (json!(3), json!(2)));
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"\x89PNG"));
        let decoded = base64::engine::general_purpose::STANDARD.decode(r["result"]["pngBase64"].as_str().unwrap()).unwrap();
        assert_eq!(decoded, bytes);
        let bad = save_screenshot(&image, Some("/no/such/folder/s.png"), false);
        assert_eq!(bad["ok"], false);
    }
}
