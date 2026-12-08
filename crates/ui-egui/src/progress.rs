//! How far long work is, in a message that is still working: what it does now, how many steps
//! are done, how long it has run, and how far a followed job is when the hub says so
//! (`AgentEvent::Progress {text, done?, total?}`: an export, a render, a media run).
//!
//! The hub reports a followed job every few seconds: an hour-long export gives about 780 such
//! events. A view keeps one per run of them ([`push`], [`collapse`]), so the activity has one
//! line that updates and the lists stay short.

use craftcrew_proto::AgentEvent;
use craftcrew_proto::progress::{MessageProgress, PartProgress};
use egui::{CornerRadius, Rect, Sense, Vec2, vec2};

use crate::icons::Icon;
use crate::kit;
use crate::state::{StreamLine, stream_lines};
use crate::theme::{TOKENS, font};

/// Add `event` to a task's events as a view keeps them: a progress report takes the place of the
/// one right before it.
pub fn push(events: &mut Vec<AgentEvent>, event: AgentEvent) {
    if matches!(event, AgentEvent::Progress { .. })
        && let Some(last) = events.last_mut().filter(|last| matches!(last, AgentEvent::Progress { .. }))
    {
        *last = event;
        return;
    }
    events.push(event);
}

/// The events of a task as a view keeps them: of each run of progress reports only the last.
pub fn collapse(events: &mut Vec<AgentEvent>) {
    let mut kept: Vec<AgentEvent> = Vec::with_capacity(events.len());
    for event in events.drain(..) {
        push(&mut kept, event);
    }
    *events = kept;
}

/// A followed job as its last report said: the text, and how far when it can be counted.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub text: String,
    /// 0 to 1.
    pub fraction: Option<f32>,
}

/// The job the task is in now: its last event when that is a progress report (anything after it
/// means the job is over).
pub fn job(events: &[AgentEvent]) -> Option<Job> {
    let Some(AgentEvent::Progress { text, done, total }) = events.last() else { return None };
    let fraction = match (done, total) {
        (Some(done), Some(total)) if *total > 0 => Some((*done as f32 / *total as f32).clamp(0.0, 1.0)),
        _ => None,
    };
    Some(Job { text: text.clone(), fraction })
}

/// What the agent did last, in words: its last step or line (`None` before the first).
pub fn last_step(events: &[AgentEvent]) -> Option<String> {
    events.iter().rev().find_map(|e| {
        stream_lines(e).into_iter().next_back().and_then(|line| match line {
            StreamLine::Say(s) | StreamLine::Tool(s) => Some(s),
            StreamLine::Error(_) => None,
        })
    })
}

/// How many steps the events hold: what the activity counts (a run of progress reports is one).
pub fn steps(events: &[AgentEvent]) -> usize {
    lines(events).len()
}

/// The activity's lines: every step in words, and a followed job as one line.
pub fn lines(events: &[AgentEvent]) -> Vec<StreamLine> {
    events
        .iter()
        .flat_map(|e| match e {
            AgentEvent::Progress { text, .. } => vec![StreamLine::Tool(craftcrew_proto::text::progress_line(text))],
            other => stream_lines(other),
        })
        .collect()
}

/// How a part of a message stands, for its mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartState {
    Working,
    /// It has not started, or waits for the user.
    Waiting,
    /// Its agent has been silent for longer than `sessions.stall_minutes`.
    Stalled,
}

/// One part of a message that has not ended, as the daemon tells it (`MessageProgress`): "step
/// poster (PhotoCraft): waits for step logo".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub text: String,
    pub state: PartState,
}

/// Seconds of silence from which a part that works is worth a line of its own.
const QUIET_S: u64 = 60;

fn part(p: &PartProgress) -> Part {
    let state = if p.stalled {
        PartState::Stalled
    } else if p.waits.is_some() || p.state != craftcrew_proto::TaskState::Running {
        PartState::Waiting
    } else {
        PartState::Working
    };
    Part { text: p.line(), state }
}

/// The parts of a message worth a line each. A crew's: every part that has not ended (what each
/// step does or waits for). One agent's message has one part, and the line above already says
/// what it does: it gets a line only when it is stalled, silent for a while, or held by something.
pub fn parts(progress: &MessageProgress, crew: bool) -> Vec<Part> {
    progress.parts.iter().filter(|p| crew || p.stalled || p.waits.is_some() || p.idle_s.is_some_and(|s| s >= QUIET_S)).map(part).collect()
}

/// What the sidebar's list says of a task the daemon told something notable about: stalled, or
/// what it waits for (the part's line without its name).
pub fn notable(progress: &MessageProgress, task: &str) -> Option<Part> {
    let p = progress.parts.iter().find(|p| p.task.as_deref() == Some(task)).filter(|p| p.stalled || p.waits.is_some())?;
    let line = p.line();
    let text = line.split_once(": ").map_or(line.as_str(), |(_, rest)| rest).to_owned();
    Some(Part { text, state: part(p).state })
}

/// The line of a message that is working.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// What it does now.
    pub doing: String,
    /// "3 steps", "2 of 3 steps done", "phase 2 of 4".
    pub steps: Option<String>,
    /// "1 min 15 s".
    pub elapsed: Option<String>,
    /// How far the followed job is, when it says.
    pub fraction: Option<f32>,
    /// Whether it works now (a spinner) or waits (queued, for an approval, for the limit).
    pub working: bool,
    /// What the daemon tells of the message's open parts, a line each under this one.
    pub parts: Vec<Part>,
}

impl Line {
    /// The line of one task: `waiting` is what it waits for when it is not running.
    pub fn of(events: &[AgentEvent], waiting: Option<&str>, elapsed: Option<String>) -> Self {
        let job = job(events);
        let count = steps(events);
        let doing = match (waiting, &job) {
            (Some(w), _) => w.to_owned(),
            (None, Some(job)) => job.text.clone(),
            (None, None) => last_step(events).unwrap_or_else(|| "Working…".to_owned()),
        };
        Self {
            doing,
            steps: (count > 0).then(|| format!("{count} {}", if count == 1 { "step" } else { "steps" })),
            elapsed,
            fraction: job.and_then(|j| j.fraction).filter(|_| waiting.is_none()),
            working: waiting.is_none(),
            parts: Vec::new(),
        }
    }

    /// With what the daemon tells of the message (`SessionSummary.progress`): its parts, and for
    /// a crew the count of its steps as the daemon counts them.
    #[must_use]
    pub fn told(mut self, progress: Option<&MessageProgress>, crew: bool) -> Self {
        let Some(progress) = progress else { return self };
        self.parts = parts(progress, crew);
        if crew && progress.total > 1 {
            self.steps = Some(format!("{} of {} steps done", progress.done, progress.total));
        }
        self
    }

    /// One of its parts looks stalled.
    pub fn stalled(&self) -> bool {
        self.parts.iter().any(|p| p.state == PartState::Stalled)
    }

    /// "42%", when the job says how far it is.
    pub fn percent(&self) -> Option<String> {
        self.fraction.map(|f| format!("{}%", (f * 100.0).round() as u32))
    }

    /// The right side: "42% · 3 steps · 1 min 15 s".
    pub fn facts(&self) -> String {
        [self.percent(), self.steps.clone(), self.elapsed.clone()].into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }
}

/// The bar's height.
const BAR: f32 = 4.0;

/// Draw the line: a spinner, what it does (cut to one line; all of it on hover), on the right how
/// far, the steps and the time, and under it a bar when the job says how far it is.
pub fn show(ui: &mut egui::Ui, line: &Line) {
    let t = TOKENS;
    let width = ui.available_width();
    let facts = line.facts();
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.allocate_ui_with_layout(vec2(width, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if line.working {
                ui.add(egui::Spinner::new().size(14.0).color(t.accent_text));
            }
            let facts_galley = ui.painter().layout_no_wrap(facts.clone(), font::small(), t.faint);
            let room = (ui.available_width() - facts_galley.size().x - 12.0).max(80.0);
            ui.allocate_ui_with_layout(vec2(room, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(kit::text(&line.doing, font::body(), t.muted)).truncate()).on_hover_text(&line.doing);
            });
            if !facts.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(kit::text(&facts, font::small(), t.faint))
                        .on_hover_text("How far the job is, the steps done so far, and how long this has run.");
                });
            }
        });
        if let Some(fraction) = line.fraction {
            let (rect, response) = ui.allocate_exact_size(vec2(width, BAR), Sense::hover());
            let label = format!("Progress: {}", line.percent().unwrap_or_default());
            response.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(egui::WidgetType::ProgressIndicator, true, &label);
                info.value = Some(f64::from(fraction));
                info
            });
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(2), t.line);
            let done = Rect::from_min_size(rect.min, Vec2::new(rect.width() * fraction, BAR));
            painter.rect_filled(done, CornerRadius::same(2), t.accent);
        }
        for part in &line.parts {
            let (icon, color, hint) = match part.state {
                PartState::Stalled => (
                    Icon::Alert,
                    t.warn_text,
                    "Its agent has given no sign of life for longer than the stall limit of the Settings. It is not stopped: it may still be thinking. If it stays silent, stop the message and continue it.",
                ),
                PartState::Waiting => (Icon::Clock, t.muted, "It has not started yet: this is what it waits for."),
                PartState::Working => (Icon::Spark, t.muted, "A part of this message that works now."),
            };
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                crate::icons::show(ui, icon, 14.0, if part.state == PartState::Stalled { t.warn } else { t.faint });
                ui.add(egui::Label::new(kit::text(&part.text, font::small(), color)).wrap()).on_hover_text(hint);
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn progress(text: &str, done: Option<u64>) -> AgentEvent {
        AgentEvent::Progress { text: text.into(), done, total: done.map(|_| 100) }
    }

    fn call(command: &str) -> AgentEvent {
        AgentEvent::ToolCall { name: "app_execute".into(), input: json!({"app": "filmcraft", "command": command}) }
    }

    #[test]
    fn an_hour_of_reports_is_one_line() {
        let mut events = vec![call("file.exportMedia")];
        for n in 0..780u64 {
            push(&mut events, progress(&format!("FilmCraft: file.exportMedia {}% (job 3, {} s)", n / 8, n * 5), Some(n / 8)));
        }
        assert_eq!(events.len(), 2);
        assert_eq!(steps(&events), 2);
        assert_eq!(job(&events).map(|j| (j.text, j.fraction)), Some(("FilmCraft: file.exportMedia 97% (job 3, 3895 s)".into(), Some(0.97))));
        // The job is over once anything else comes; a second job is a second line.
        push(&mut events, AgentEvent::Text { text: "Exported.".into() });
        assert_eq!(job(&events), None);
        push(&mut events, progress("SoundCraft: file.bounce_mix (5 s)", None));
        push(&mut events, progress("SoundCraft: file.bounce_mix (10 s)", None));
        assert_eq!(events.len(), 4);
        assert_eq!(job(&events), Some(Job { text: "SoundCraft: file.bounce_mix (10 s)".into(), fraction: None }));
        // What a daemon sends for a task that ran for an hour, as loaded.
        let mut loaded: Vec<AgentEvent> = (0..780u64).map(|n| progress("render", Some(n / 8))).collect();
        loaded.insert(400, AgentEvent::Text { text: "Half way.".into() });
        collapse(&mut loaded);
        assert_eq!(loaded.len(), 3);
        assert_eq!(lines(&loaded).len(), 3);
    }

    #[test]
    fn the_line_says_what_it_can() {
        // Nothing yet.
        let line = Line::of(&[], None, Some("3 s".into()));
        assert_eq!((line.doing.as_str(), line.facts().as_str(), line.fraction, line.working), ("Working…", "3 s", None, true));
        // Steps and time, the last step in words.
        let events = vec![call("file.new"), AgentEvent::Text { text: "Cutting the silences.".into() }];
        let line = Line::of(&events, None, Some("1 min 15 s".into()));
        assert_eq!((line.doing.as_str(), line.facts().as_str(), line.fraction), ("Cutting the silences.", "2 steps · 1 min 15 s", None));
        // A followed job: its text, its percentage first.
        let mut events = events;
        push(&mut events, progress("FilmCraft: file.exportMedia 42% (job 3, 35 s)", Some(42)));
        let line = Line::of(&events, None, Some("2 min 00 s".into()));
        assert_eq!(line.doing, "FilmCraft: file.exportMedia 42% (job 3, 35 s)");
        assert_eq!((line.facts().as_str(), line.fraction), ("42% · 3 steps · 2 min 00 s", Some(0.42)));
        // Waiting: said instead, and no bar.
        let line = Line::of(&events, Some("Waiting for your approval…"), None);
        assert_eq!((line.doing.as_str(), line.fraction, line.working), ("Waiting for your approval…", None, false));
        // A count that is no percentage, and one that cannot be a fraction.
        let odd = [AgentEvent::Progress { text: "frames".into(), done: Some(30), total: Some(120) }];
        assert_eq!(Line::of(&odd, None, None).percent().as_deref(), Some("25%"));
        let none = [AgentEvent::Progress { text: "frames".into(), done: Some(30), total: Some(0) }];
        assert_eq!(Line::of(&none, None, None).fraction, None);
    }
}
