//! A made-up state to look at the window without a daemon (`orkestar --demo`, the kittest
//! tests): the sketch's example, VectorCraft and PhotoCraft installed and working, the other four
//! not installed, with screenshots drawn in memory.

use std::collections::VecDeque;

use egui::{Color32, ColorImage};
use orkestar_proto::ipc::{AgentLogin, AgentStatus, AppState, AppStatus, AppUpdate, ChannelState, Release, TaskSummary, UpdateState};
use orkestar_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TaskState};

use crate::state::{Connection, StreamLine, UiState};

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
        problem: None,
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
            dmg: None,
            cli_zip: None,
            sums: None,
        }),
        state: if installed.is_some() { UpdateState::UpToDate } else { UpdateState::Available },
        checked_at: None,
        error: None,
        cached: true,
    }
}

fn agent(agent: AgentKind, method: &str) -> AgentStatus {
    AgentStatus {
        agent,
        path: None,
        version: None,
        login: AgentLogin::Subscription,
        auth_method: Some(method.to_owned()),
        subscription_type: None,
        problem: None,
    }
}

fn task(id: &str, app: CraftApp, agent: AgentKind, permission: PermissionMode, title: &str) -> TaskSummary {
    TaskSummary {
        id: id.to_owned(),
        kind: TaskKind::Agent,
        state: TaskState::Running,
        apps: vec![app],
        agent: Some(agent),
        permission,
        title: title.to_owned(),
        created_at: 0,
        started_at: Some(0),
        finished_at: None,
    }
}

fn stream(lines: &[StreamLine]) -> VecDeque<StreamLine> {
    lines.iter().cloned().collect()
}

pub fn state() -> UiState {
    use CraftApp::*;
    let mut s = UiState { connection: Connection::Demo, ..UiState::default() };
    s.apps = vec![
        app(VectorCraft, AppState::RunningWithChannel, Some("0.9.0"), 7979),
        app(PhotoCraft, AppState::RunningWithChannel, Some("0.7.0"), 7878),
        app(LightCraft, AppState::NotInstalled, None, 7980),
        app(DesignCraft, AppState::NotInstalled, None, 7981),
        app(EffectCraft, AppState::NotInstalled, None, 9877),
        app(FilmCraft, AppState::NotInstalled, None, 9876),
    ];
    s.updates = vec![
        update(VectorCraft, Some("0.9.0"), "0.9.0"),
        update(PhotoCraft, Some("0.7.0"), "0.7.0"),
        update(LightCraft, None, "0.6.0"),
        update(DesignCraft, None, "0.6.0"),
        update(EffectCraft, None, "0.8.0"),
        update(FilmCraft, None, "0.6.0"),
    ];
    s.agents = vec![agent(AgentKind::Claude, "claude.ai"), agent(AgentKind::Codex, "ChatGPT")];
    s.tasks = vec![
        task("dmo001", VectorCraft, AgentKind::Claude, PermissionMode::Standard, "Logo za Sarajevo Jazz"),
        task("dmo002", PhotoCraft, AgentKind::Codex, PermissionMode::Dangerous, "Kontrast i svetla bine"),
    ];
    s.streams.insert(
        "dmo001".into(),
        stream(&[
            StreamLine::Tool("→ vectorcraft engine.commands".into()),
            StreamLine::Tool("→ vectorcraft engine.execute shape.rectangle".into()),
            StreamLine::Tool("→ vectorcraft ui.screenshot".into()),
            StreamLine::Say("Logo je spreman, sad podešavam tipografiju.".into()),
        ]),
    );
    s.streams.insert(
        "dmo002".into(),
        stream(&[
            StreamLine::Tool("→ photocraft auth".into()),
            StreamLine::Tool("→ photocraft document.inspect".into()),
            StreamLine::Tool("→ photocraft engine.commands".into()),
            StreamLine::Say("Podižem kontrast i ističem bine svetla.".into()),
        ]),
    );
    s.prompt.text = "Napravi poster za koncert „Sarajevo Jazz“: logo u VectorCraft-u, obradi fotografiju u PhotoCraft-u, pa ih složi \
zajedno i izvezi PNG."
        .into();
    s.prompt.apps = [VectorCraft, PhotoCraft].into_iter().collect();
    s.prompt.seeded = true;
    s.prompt.mode = Some(orkestar_proto::RunMode::Single);
    s.shots.insert(VectorCraft, VECTORCRAFT_SHOT.into());
    s.shots.insert(PhotoCraft, PHOTOCRAFT_SHOT.into());
    s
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

/// The demo's two screenshots: a logo on a VectorCraft artboard, a stage photo in PhotoCraft.
pub fn images() -> Vec<(String, ColorImage)> {
    vec![(VECTORCRAFT_SHOT.into(), vectorcraft()), (PHOTOCRAFT_SHOT.into(), photocraft())]
}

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
            // Two lines of „lettering“.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_is_the_sketch() {
        let s = state();
        assert_eq!(s.apps.len(), 6);
        assert_eq!(s.latest(CraftApp::EffectCraft), Some("0.8.0"));
        assert_eq!(s.running_task(CraftApp::PhotoCraft).map(|t| t.permission), Some(PermissionMode::Dangerous));
        assert_eq!(s.stream_tail("dmo001", 2).len(), 2);
        assert!(images().iter().all(|(_, i)| i.size == [W, H] && i.pixels.len() == W * H));
    }
}
