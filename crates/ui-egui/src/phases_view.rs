//! Work in phases ("Plan first") on the Sessions screen, from `SessionSummary.project` alone (the
//! daemon keeps the state; every button is a `phases.*` call, [`PhasesCall`]):
//!
//! - the phases' stepper on top of the session (after the FigCraft design): a step per phase
//!   (pending, running, waiting for review, approved, approved automatically, declined, failed,
//!   stale) joined by lines, a click scrolls to its card; "Review phase N" or "Start phase N" on
//!   the right; one status line under it ("4 phases, 3 approved automatically — review them"). The
//!   project's Auto-accept and Auto-next (`phases.set_auto`) are in the composer's Options, and
//!   "Cancel project" in the session's "More" menu;
//! - the plan's card under the plan's answer: the brief, every phase (its apps, what it delivers and
//!   what you review), the missing material and the assumptions, with "Approve plan", "Improve" (a
//!   comment) and "Decline";
//! - a phase's card under each of its runs: the summary, "Done", "Not done" (marked), the files
//!   (Show, Transfer to…), the previews (a click enlarges) and the notes, with "Approve", "Improve"
//!   (a comment is needed) and "Decline" on its latest run — also on an approved one, for a later
//!   look — and "Start next phase" when the next waits;
//! - in the composer: why an automatic run stopped, and "Big request — work in phases?". While a
//!   decision waits, a message is talk about the plan or the phase (the daemon answers it in that
//!   conversation and changes nothing): deciding is the cards' Approve / Improve / Decline. A change
//!   the agent offers in such talk shows as "Improve with this" (`crate::proposal_card`).

use std::path::Path;

use craftcrew_proto::ipc::{PhaseInfo, ProjectInfo, SessionMessage};
use craftcrew_proto::phases::{PLAN_FENCE, PhaseReport, Plan, REPORT_FENCE, parse_plan, parse_report};
use craftcrew_proto::{PhaseDecision, PhaseState, ProjectState};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2, vec2};
use serde_json::{Value, json};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Mark, Tone};
use crate::shell::Action;
use crate::state::UiState;
use crate::theme::{TOKENS, font, mix};
use crate::thumbs::Thumbnails;

/// What the hover of "Plan first" says.
pub const PLAN_FIRST_HINT: &str = "Plan first: the agent writes a plan of the whole job (plan.md) without touching the apps; you approve, improve or decline it, then the phases run one by one, each stopping with a report for your decision.";
/// What the hover of "Auto-accept" says.
pub const AUTO_ACCEPT_HINT: &str =
    "Auto-accept: the plan and every phase that ends well are approved by themselves (as Approve; locked by hashes the same way).";
/// What the hover of "Auto-next" says.
pub const AUTO_NEXT_HINT: &str =
    "Auto-next: after an approval (yours or automatic) the next phase starts by itself; without it, it waits for Start next phase.";
/// A prompt longer than this many words is a big request ("work in phases?").
pub const BIG_WORDS: usize = 40;

/// The Sessions screen's part of work in phases.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhasesUi {
    /// The comment of an Improve being written.
    pub improve: Option<ImproveDraft>,
    /// A `phases.*` call is on its way.
    pub busy: bool,
    /// Scroll to this phase's latest card (a click on the strip).
    pub scroll_to: Option<u32>,
    /// "Cancel project" was clicked: it asks first (it cannot be undone).
    pub confirm_cancel: bool,
    /// The open session works on a message now (said by the chat before it draws its messages:
    /// while it draws, the session's view is not in the state).
    pub working: bool,
    /// A decision of the open session's work in phases waits for the user (said the same way).
    pub waits: bool,
}

/// "Improve" opened on the plan or a phase, with what should change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImproveDraft {
    pub target: Target,
    pub text: String,
}

/// The plan, or a phase by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Plan,
    Phase(u32),
}

impl Target {
    fn value(self) -> Value {
        match self {
            Target::Plan => json!("plan"),
            Target::Phase(n) => json!(n),
        }
    }
}

/// A `phases.*` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhasesCall {
    /// `phases.decide`; `composer`: the comment is the composer's text.
    Decide {
        session: String,
        target: Target,
        decision: PhaseDecision,
        comment: Option<String>,
        composer: bool,
    },
    StartNext {
        session: String,
    },
    Cancel {
        session: String,
    },
    SetAuto {
        session: String,
        auto_accept: Option<bool>,
        auto_next: Option<bool>,
    },
}

impl PhasesCall {
    pub fn method(&self) -> &'static str {
        match self {
            PhasesCall::Decide { .. } => "phases.decide",
            PhasesCall::StartNext { .. } => "phases.start_next",
            PhasesCall::Cancel { .. } => "phases.cancel",
            PhasesCall::SetAuto { .. } => "phases.set_auto",
        }
    }

    pub fn params(&self) -> Value {
        match self {
            PhasesCall::Decide { session, target, decision, comment, .. } => {
                let mut p = json!({"session": session, "target": target.value(), "decision": decision});
                if let Some(c) = comment {
                    p["comment"] = json!(c);
                }
                p
            }
            PhasesCall::StartNext { session } | PhasesCall::Cancel { session } => json!({"session": session}),
            PhasesCall::SetAuto { session, auto_accept, auto_next } => {
                let mut p = json!({"session": session});
                if let Some(on) = auto_accept {
                    p["auto_accept"] = json!(on);
                }
                if let Some(on) = auto_next {
                    p["auto_next"] = json!(on);
                }
                p
            }
        }
    }

    pub fn session(&self) -> &str {
        match self {
            PhasesCall::Decide { session, .. }
            | PhasesCall::StartNext { session }
            | PhasesCall::Cancel { session }
            | PhasesCall::SetAuto { session, .. } => session,
        }
    }

    pub fn composer(&self) -> bool {
        matches!(self, PhasesCall::Decide { composer: true, .. })
    }
}

/// What waits for the user's decision: the plan, or the phase whose run ended (or failed, or was
/// declined).
pub fn waiting(p: &ProjectInfo) -> Option<Target> {
    match p.state {
        ProjectState::PlanReview => Some(Target::Plan),
        ProjectState::PhaseReview => p
            .phases
            .iter()
            .find(|ph| matches!(ph.state, PhaseState::Review | PhaseState::Failed | PhaseState::Declined))
            .map(|ph| Target::Phase(ph.n)),
        _ => None,
    }
}

/// What the composer says it is for while the work in phases is open: what a message does now.
pub fn composer_hint(p: &ProjectInfo) -> Option<String> {
    if !p.state.is_open() {
        return None;
    }
    Some(match (p.state, waiting(p)) {
        (ProjectState::Planning, _) if p.asking => "Answer the planner… It goes on with the plan when you have.".to_owned(),
        (ProjectState::Planning, _) => "The plan is being written…".to_owned(),
        (ProjectState::Running, _) => "A phase is working…".to_owned(),
        (_, Some(Target::Plan)) => "Ask about the plan, or say what you would change… Deciding is on its card: Approve, Improve, Decline.".to_owned(),
        (_, Some(Target::Phase(n))) => {
            format!("Ask about phase {n}, or say what you would change… Deciding is on its card: Approve, Improve, Decline.")
        }
        _ => "Ask about the work so far… The next phase starts with Start next phase.".to_owned(),
    })
}

/// The composer suggests Plan first for a big request: more than [`BIG_WORDS`] words, or two apps
/// or more.
pub fn big_request(text: &str, apps: usize) -> bool {
    let words = text.split_whitespace().count();
    words > 0 && (words > BIG_WORDS || apps >= 2)
}

/// What a message of the session is in its work in phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// An answer with a plan.
    Plan,
    /// Run `run` (from 1) of phase `n`.
    Phase { n: u32, run: u32 },
}

/// A message's part, and whether it is of the session's newest work in phases (an earlier one's
/// plan and reports are shown, with nothing to decide).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub part: Part,
    pub current: bool,
}

/// The phase a prompt is for: "This is phase N of M …".
fn phase_of_prompt(prompt: &str) -> Option<u32> {
    let rest = prompt.strip_prefix("This is phase ")?;
    rest.split_whitespace().next()?.parse().ok()
}

/// What `m` is in work in phases: what the daemon keeps with its task (`TaskSummary.phase`), so a
/// second project of the session, or a prompt that happens to start like a phase's, is never
/// mistaken. `project`: the session's newest one. A message from before that was kept (no part
/// on its task) is told by its prompt and its answer, as it was then.
pub fn part(messages: &[SessionMessage], m: &SessionMessage, project: Option<&ProjectInfo>) -> Option<Placed> {
    use craftcrew_proto::ipc::PhasePartKind;
    if let Some(kept) = &m.task.summary.phase {
        let current = project.is_some_and(|p| p.id == kept.project);
        return match kept.kind {
            PhasePartKind::Phase => Some(Placed { part: Part::Phase { n: kept.n, run: kept.run }, current }),
            // The plan's task: a plan only once its answer has one (it may have asked, or talked).
            PhasePartKind::Plan => {
                m.task.final_text.as_deref().is_some_and(|t| parse_plan(t).is_ok()).then_some(Placed { part: Part::Plan, current })
            }
            PhasePartKind::Talk => None,
        };
    }
    project?;
    if let Some(n) = phase_of_prompt(&m.task.prompt) {
        let before = messages
            .iter()
            .take_while(|x| !std::ptr::eq(*x, m))
            .filter(|x| x.task.summary.crew_role.as_deref().is_none_or(|r| r == "coordinator") && phase_of_prompt(&x.task.prompt) == Some(n))
            .count();
        return Some(Placed { part: Part::Phase { n, run: u32::try_from(before + 1).unwrap_or(u32::MAX) }, current: true });
    }
    let text = m.task.final_text.as_deref()?;
    parse_plan(text).is_ok().then_some(Placed { part: Part::Plan, current: true })
}

/// `text` without its last block of `fence` (what the agent said around it), trimmed.
pub fn without_block(text: &str, fence: &str) -> String {
    match text.rfind(&format!("```{fence}")) {
        Some(at) => {
            let before = text.get(..at).unwrap_or_default().trim_end();
            let after = text.get(at..).and_then(|rest| rest.get(3..)).and_then(|rest| rest.find("```").and_then(|end| rest.get(end + 3..)));
            match after.map(str::trim).filter(|a| !a.is_empty()) {
                Some(a) => format!("{before}\n\n{a}"),
                None => before.to_owned(),
            }
        }
        None => text.trim().to_owned(),
    }
}

/// The plan's text without its block, for the answer above the card.
pub fn plan_prose(text: &str) -> String {
    without_block(text, PLAN_FENCE)
}

/// A phase's answer without its report block.
pub fn report_prose(text: &str) -> String {
    without_block(text, REPORT_FENCE)
}

/// How a phase looks: its tone, mark and words.
pub fn look(ph: &PhaseInfo) -> (Tone, Icon, &'static str) {
    match ph.state {
        PhaseState::Pending => (Tone::Neutral, Icon::Clock, "pending"),
        PhaseState::Running => (Tone::Info, Icon::Play, "running"),
        PhaseState::Review => (Tone::Warning, Icon::Eye, "waits for your review"),
        PhaseState::Approved if ph.auto_approved => (Tone::Accent, Icon::Wand, "approved automatically"),
        PhaseState::Approved => (Tone::Success, Icon::Check, "approved"),
        PhaseState::Declined => (Tone::Danger, Icon::X, "declined"),
        PhaseState::Failed => (Tone::Danger, Icon::XCircle, "failed"),
        PhaseState::Stale => (Tone::Warning, Icon::Refresh, "stale: runs again"),
    }
}

/// The project in a few words, for the strip.
fn project_words(p: &ProjectInfo) -> String {
    match p.state {
        ProjectState::Planning if p.asking => "The planner waits for your answer".into(),
        ProjectState::Planning => "Writing the plan…".into(),
        ProjectState::PlanReview => "The plan waits for your decision".into(),
        ProjectState::Running => match p.current {
            Some(n) => format!("Phase {n} is working…"),
            None => "Working…".into(),
        },
        ProjectState::PhaseReview => match (waiting(p), p.next) {
            (Some(Target::Phase(n)), _) => format!("Phase {n} waits for your decision"),
            (_, Some(n)) => format!("Phase {n} is ready to start"),
            _ => "Waits for you".into(),
        },
        ProjectState::Done => "Done".into(),
        ProjectState::Declined => "The plan was declined".into(),
        ProjectState::Cancelled => "Cancelled".into(),
        ProjectState::Failed => "Failed".into(),
    }
}

/// "4 phases, 2 approved automatically — review them" once the work is done.
pub fn done_summary(p: &ProjectInfo) -> Option<String> {
    if p.state != ProjectState::Done {
        return None;
    }
    let n = p.phases.len();
    let phases = if n == 1 { "1 phase".to_owned() } else { format!("{n} phases") };
    Some(match p.auto_approved_count {
        0 => format!("{phases}, all approved."),
        m => format!("{phases}, {m} approved automatically — review them"),
    })
}

/// The stepper on top of a session that works (or worked) in phases: each phase with its state,
/// the lines between them coloured up to the last approved one, the next action on the right and
/// one status line.
pub fn strip(ui: &mut egui::Ui, state: &mut UiState, p: &ProjectInfo, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let busy = state.sessions.phases.busy;
    Frame::NONE
        .fill(t.panel)
        .stroke(Stroke::new(1.0, t.line_strong))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.horizontal(|ui| {
                // The steps take what the action on the right leaves.
                let action_w = if review_target(p).is_some() || p.next.is_some_and(|_| p.state == ProjectState::PhaseReview) { 150.0 } else { 0.0 };
                let room = (ui.available_width() - action_w - 16.0).max(80.0);
                steps(ui, state, p, room);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(target) = review_target(p) {
                        let r = ui.add_enabled(!busy, Button::secondary(format!("Review phase {target}")).small());
                        if r.on_hover_text("Scrolls to the phase's report and its decision.").clicked() {
                            state.sessions.phases.scroll_to = Some(target);
                        }
                    } else if let Some(next) = p.next.filter(|_| p.state == ProjectState::PhaseReview) {
                        let start = ui
                            .add_enabled(
                                !busy && !state.sessions.phases.working,
                                Button::primary(format!("Start phase {next}")).icon(Icon::Play).small(),
                            )
                            .on_hover_text(
                                "Starts the next phase. With Auto-next on (the composer's Options) it starts by itself after an approval.",
                            );
                        if start.clicked() {
                            state.sessions.phases.busy = true;
                            actions.push(Action::Phases(PhasesCall::StartNext { session: p.session.clone() }));
                        }
                    }
                });
            });
            // One status line: where the work is, why it failed, or the summary once done.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (icon, color, text) = match (done_summary(p), &p.error) {
                    (Some(summary), _) => (Icon::Check, t.ok, summary),
                    (None, Some(error)) if !p.state.is_open() => (Icon::Alert, t.danger, error.clone()),
                    _ => match p.state {
                        ProjectState::Running => (Icon::Play, t.accent_text, project_words(p)),
                        ProjectState::PlanReview | ProjectState::PhaseReview => (Icon::Eye, t.warn, project_words(p)),
                        _ => (Icon::Layers, t.faint, project_words(p)),
                    },
                };
                icons::show(ui, icon, 14.0, color);
                ui.add(egui::Label::new(kit::text(text, font::small(), t.muted)).wrap());
            });
        });
}

/// The phase "Review phase N" takes the user to: the one that waits for a decision, else (the
/// work done) the first one Auto-accept approved and the user has not looked at.
fn review_target(p: &ProjectInfo) -> Option<u32> {
    match waiting(p) {
        Some(Target::Phase(n)) => Some(n),
        _ if p.state == ProjectState::Done => p.phases.iter().find(|ph| ph.auto_approved && ph.state == PhaseState::Approved).map(|ph| ph.n),
        _ => None,
    }
}

/// The phases side by side in `room`: a mark, "Phase N" and its state, a line to the next one
/// (the accent up to the last approved). Too narrow for the words: the marks alone, their words on
/// hover.
fn steps(ui: &mut egui::Ui, state: &mut UiState, p: &ProjectInfo, room: f32) {
    let t = TOKENS;
    let n = p.phases.len().max(1) as f32;
    let words = room / n >= 130.0;
    let mark_w = if words { 96.0 } else { 26.0 };
    let gap = ((room - mark_w * n) / (n - 1.0).max(1.0)).clamp(8.0, 400.0);
    let (rect, _) = ui.allocate_exact_size(vec2(room, 34.0), Sense::hover());
    let mut x = rect.left();
    for (i, ph) in p.phases.iter().enumerate() {
        let step = Rect::from_min_size(egui::pos2(x, rect.top()), vec2(mark_w, rect.height()));
        let response = ui.scope_builder(egui::UiBuilder::new().max_rect(step), |ui| phase_mark(ui, ph, words)).inner;
        if response.clicked() {
            state.sessions.phases.scroll_to = Some(ph.n);
        }
        if i + 1 < p.phases.len() {
            let from = egui::pos2(x + if words { response.rect.width() + 10.0 } else { mark_w + 4.0 }, rect.center().y);
            let to = egui::pos2(x + mark_w + gap - 6.0, rect.center().y);
            if to.x > from.x {
                let color = if ph.state == PhaseState::Approved { t.accent } else { t.line_strong };
                ui.painter().line_segment([from, to], Stroke::new(2.0, color));
            }
        }
        x += mark_w + gap;
    }
}

/// One phase on the stepper: a round mark in its state's tone (a spinner while it runs), "Phase N"
/// and its state beside it (`words`), named "Phase N <id>: <state>" for people and tests.
fn phase_mark(ui: &mut egui::Ui, ph: &PhaseInfo, words: bool) -> egui::Response {
    let t = TOKENS;
    let (tone, icon, state_words) = look(ph);
    let label = format!("Phase {}", ph.n);
    let state_short = match ph.state {
        PhaseState::Approved if ph.auto_approved => "Approved · auto",
        PhaseState::Approved => "Approved",
        PhaseState::Running => "Running",
        PhaseState::Review => "Waits for you",
        PhaseState::Pending => "Pending",
        PhaseState::Declined => "Declined",
        PhaseState::Failed => "Did not finish",
        PhaseState::Stale => "Runs again",
    };
    let title = ui.painter().layout_no_wrap(label.clone(), font::small_strong(), t.text);
    let sub = ui.painter().layout_no_wrap(state_short.to_owned(), font::caption_regular(), Color32::PLACEHOLDER);
    let w = if words { 30.0 + title.size().x.max(sub.size().x) } else { 26.0 };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let name = format!("Phase {} {}: {state_words}", ph.n, ph.id);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let c = egui::pos2(rect.left() + 11.0, rect.center().y);
        let hovered = response.hovered();
        match ph.state {
            PhaseState::Approved => {
                painter.circle_filled(c, 10.0, if ph.auto_approved { mix(t.accent, t.panel, 0.55) } else { t.accent });
                icons::paint(painter, Rect::from_center_size(c, Vec2::splat(11.0)), Icon::Check, Color32::WHITE, 2.2);
            }
            PhaseState::Running => {
                painter.circle_stroke(c, 9.5, Stroke::new(1.6, t.accent_text));
                painter.circle_filled(c, 4.0, t.accent_text);
            }
            PhaseState::Pending => {
                painter.circle_stroke(c, 9.5, Stroke::new(1.2, t.line_strong));
                painter.text(c, egui::Align2::CENTER_CENTER, ph.n.to_string(), font::caption_regular(), t.faint);
            }
            _ => {
                painter.circle_filled(c, 10.0, tone.soft(t.panel));
                painter.circle_stroke(c, 9.5, Stroke::new(1.2, tone.color()));
                icons::paint(painter, Rect::from_center_size(c, Vec2::splat(11.0)), icon, tone.color(), 2.0);
            }
        }
        if hovered {
            painter.circle_stroke(c, 12.0, Stroke::new(1.0, t.line_strong));
        }
        if words {
            painter.galley(egui::pos2(rect.left() + 30.0, rect.top() + 1.0), title, t.text);
            let color = match ph.state {
                PhaseState::Running => t.accent_text,
                PhaseState::Review | PhaseState::Stale => t.warn_text,
                PhaseState::Failed | PhaseState::Declined => t.danger_text,
                _ => t.faint,
            };
            painter.galley(egui::pos2(rect.left() + 30.0, rect.bottom() - sub.size().y - 1.0), sub, color);
        }
    }
    let title = if ph.title.is_empty() { ph.id.clone() } else { ph.title.clone() };
    response.on_hover_text(format!(
        "Phase {} · {title}: {state_words}{}",
        ph.n,
        if ph.iteration > 1 { format!(" (run v{})", ph.iteration) } else { String::new() }
    ))
}

/// Above the composer: why an automatic run stopped.
pub fn stopped_banner(ui: &mut egui::Ui, p: &ProjectInfo) {
    // Only while the work is going: a project that is over has nothing to go on with.
    if let Some(reason) = p.stopped_reason.as_ref().filter(|_| p.state.is_open()) {
        kit::banner(ui, Tone::Warning, Icon::Alert, format!("The automatic run stopped: {reason}"), None);
    }
}

/// What can be decided on the plan or on a phase in its state: which buttons, and their words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decisions {
    /// "Approve" (or "Approve plan", "Keep as it is"); none: it cannot be approved now.
    pub approve: Option<&'static str>,
    /// A run that did not finish runs again as it was: "Run again" (Improve with no comment).
    pub again: bool,
    /// "Decline" is offered.
    pub decline: bool,
}

impl Decisions {
    /// The plan that waits for a decision.
    pub const PLAN: Self = Self { approve: Some("Approve plan"), again: false, decline: true };

    /// What the daemon takes for a phase in the state of `ph`; `None`: nothing to decide.
    pub fn of(ph: &PhaseInfo) -> Option<Self> {
        match ph.state {
            PhaseState::Review => Some(Self { approve: Some("Approve"), again: false, decline: true }),
            // A later look: still the user's to confirm when it was approved automatically.
            PhaseState::Approved => Some(Self { approve: ph.auto_approved.then_some("Approve"), again: false, decline: true }),
            PhaseState::Failed => Some(Self { approve: None, again: true, decline: true }),
            // Declined: only running it again goes on. Stale: keep it, or run it again.
            PhaseState::Declined => Some(Self { approve: None, again: false, decline: false }),
            PhaseState::Stale => Some(Self { approve: Some("Keep as it is"), again: false, decline: false }),
            PhaseState::Pending | PhaseState::Running => None,
        }
    }
}

/// The buttons of a decision (`what`): Approve, "Run again", Improve with its comment, Decline.
/// `enabled`: nothing else is on its way and nothing works.
fn decision_row(ui: &mut egui::Ui, state: &mut UiState, session: &str, target: Target, what: Decisions, enabled: bool, actions: &mut Vec<Action>) {
    let decide = |decision, comment: Option<String>| {
        Action::Phases(PhasesCall::Decide { session: session.to_owned(), target, decision, comment, composer: false })
    };
    let open = state.sessions.phases.improve.as_ref().is_some_and(|d| d.target == target);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        if let Some(label) = what.approve
            && ui.add_enabled(enabled, Button::primary(label).icon(Icon::Check).small()).clicked()
        {
            state.sessions.phases.busy = true;
            actions.push(decide(PhaseDecision::Approve, None));
        }
        if what.again
            && ui
                .add_enabled(enabled, Button::primary("Run again").icon(Icon::Refresh).small())
                .on_hover_text("Runs this phase again as it was, going on from what the run before already made.")
                .clicked()
        {
            state.sessions.phases.busy = true;
            actions.push(decide(PhaseDecision::Improve, None));
        }
        if ui
            .add_enabled(enabled && !open, Button::secondary("Improve").icon(Icon::Pencil).small())
            .on_hover_text("Runs it again with what you say should change.")
            .clicked()
        {
            state.sessions.phases.improve = Some(ImproveDraft { target, text: String::new() });
        }
        if what.decline {
            let decline_hint = match target {
                Target::Plan => "Declines the plan: plan.md goes to _declined/ and the work ends.",
                Target::Phase(_) => "Declines this run: its folders go to _declined/ (nothing is deleted); the phases that build on it wait.",
            };
            if ui.add_enabled(enabled, Button::danger("Decline").icon(Icon::X).small()).on_hover_text(decline_hint).clicked() {
                state.sessions.phases.busy = true;
                actions.push(decide(PhaseDecision::Decline, None));
            }
        }
    });
    if !open {
        return;
    }
    let mut send = false;
    let mut cancel = false;
    if let Some(draft) = state.sessions.phases.improve.as_mut() {
        ui.add(
            egui::TextEdit::multiline(&mut draft.text)
                .id_salt(("improve", format!("{target:?}")))
                .hint_text("What should change?")
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
        let written = !draft.text.trim().is_empty();
        ui.horizontal(|ui| {
            let go = ui
                .add_enabled(enabled && written, Button::primary("Send improvement").small())
                .on_disabled_hover_text("Write what should change first.");
            send = go.clicked();
            cancel = ui.add(Button::ghost("Cancel").small()).clicked();
        });
    }
    if send && let Some(draft) = state.sessions.phases.improve.clone() {
        state.sessions.phases.busy = true;
        actions.push(decide(PhaseDecision::Improve, Some(draft.text.trim().to_owned())));
    }
    if cancel {
        state.sessions.phases.improve = None;
    }
}

/// "Cancel project?" before it is cancelled: it cannot be undone (the files stay).
pub fn confirm_cancel(ctx: &egui::Context, state: &mut UiState, session: &str, actions: &mut Vec<Action>) {
    if !state.sessions.phases.confirm_cancel {
        return;
    }
    let mut open = true;
    let mut choice = None;
    egui::Window::new("Cancel the work in phases?").id(egui::Id::new("craftcrew-confirm-cancel-project")).collapsible(false).resizable(false).open(&mut open).show(
        ctx,
        |ui| {
            ui.set_max_width(380.0);
            ui.add(
                egui::Label::new(kit::text(
                    "A phase still working is stopped, and the plan cannot be gone on with afterwards. Everything made so far stays in the session's folder.",
                    font::body(),
                    TOKENS.text,
                ))
                .wrap(),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(Button::danger("Cancel project")).clicked() {
                    choice = Some(true);
                }
                if ui.add(Button::ghost("Keep working")).clicked() {
                    choice = Some(false);
                }
            });
        },
    );
    if choice == Some(true) {
        state.sessions.phases.busy = true;
        actions.push(Action::Phases(PhasesCall::Cancel { session: session.to_owned() }));
    }
    if choice.is_some() || !open {
        state.sessions.phases.confirm_cancel = false;
    }
}

/// A list under a small heading; nothing when empty.
fn list(ui: &mut egui::Ui, heading: &str, items: &[String]) {
    let t = TOKENS;
    if items.is_empty() {
        return;
    }
    ui.label(kit::text(heading, font::small_strong(), t.muted));
    for item in items {
        ui.horizontal_top(|ui| {
            ui.label(kit::text("•", font::body(), t.faint));
            ui.add(egui::Label::new(kit::text(item, font::body(), t.text)).wrap());
        });
    }
}

/// The plan's card: its brief, phases, missing material and assumptions; the decision when it is
/// the plan that waits (`current`).
pub fn plan_card(ui: &mut egui::Ui, state: &mut UiState, p: Option<&ProjectInfo>, plan: &Plan, current: bool, actions: &mut Vec<Action>) {
    let t = TOKENS;
    Frame::NONE.fill(t.raised).stroke(Stroke::new(1.0, t.line_strong)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Layers, 16.0, t.accent_text);
                let n = plan.phases.len();
                ui.label(kit::text(format!("Plan · {n} {}", if n == 1 { "phase" } else { "phases" }), font::body_strong(), t.text));
            });
            if !plan.brief.is_empty() {
                ui.add(egui::Label::new(kit::text(&plan.brief, font::body(), t.text)).wrap());
            }
            for (i, ph) in plan.phases.iter().enumerate() {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 11.0, mix(t.accent, t.bg, 0.25));
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, (i + 1).to_string(), font::small_strong(), t.text);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(kit::text(&ph.title, font::body_strong(), t.text));
                            if ph.apps.is_empty() {
                                ui.label(kit::text("· no app: it only writes", font::small(), t.faint));
                            }
                            for app in &ph.apps {
                                kit::app_tile(ui, *app, 16.0);
                                ui.label(kit::text(app.display_name(), font::small(), t.muted));
                            }
                        });
                        ui.add(egui::Label::new(kit::text(format!("Delivers: {}", ph.deliverable), font::small(), t.muted)).wrap());
                        ui.add(egui::Label::new(kit::text(format!("You review: {}", ph.review), font::small(), t.muted)).wrap());
                        if !ph.done.is_empty() {
                            ui.add(egui::Label::new(kit::text(format!("Done when: {}", ph.done.join("; ")), font::small(), t.muted)).wrap());
                        }
                        let mut more = Vec::new();
                        if !ph.needs.is_empty() {
                            more.push(format!("builds on {}", ph.needs.join(", ")));
                        }
                        if !ph.preview.is_empty() {
                            more.push(format!("you look first at {}", ph.preview));
                        }
                        if !more.is_empty() {
                            ui.add(egui::Label::new(kit::text(more.join(" · "), font::small(), t.faint)).wrap());
                        }
                    });
                });
            }
            list(ui, "Missing material", &plan.missing);
            list(ui, "Assumptions", &plan.assumptions);
            if current && let Some(p) = p {
                ui.add_space(4.0);
                let enabled = !state.sessions.phases.busy;
                decision_row(ui, state, &p.session, Target::Plan, Decisions::PLAN, enabled, actions);
            }
        },
    );
}

/// A phase run's card: its summary, Done, Not done (marked), files, previews and notes, and on the
/// phase's latest run its decision.
#[allow(clippy::too_many_arguments)]
pub fn phase_card(
    ui: &mut egui::Ui,
    state: &mut UiState,
    thumbs: &mut Thumbnails,
    p: &ProjectInfo,
    workdir: &str,
    n: u32,
    run: u32,
    report: Option<&PhaseReport>,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    let Some(ph) = p.phases.iter().find(|ph| ph.n == n) else { return };
    let latest = ph.iteration == run;
    let working = state.sessions.phases.working;
    // The phase's latest report (it has the daemon's notes), else this run's own.
    let report = if latest { ph.report.as_ref().or(report) } else { report };
    let frame =
        Frame::NONE.fill(t.raised).stroke(Stroke::new(1.0, t.line_strong)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12));
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let title = if ph.title.is_empty() { ph.id.clone() } else { ph.title.clone() };
            ui.label(kit::text(format!("Phase {n} · {title} (v{run})"), font::body_strong(), t.text));
            if latest {
                let (tone, icon, words) = look(ph);
                kit::badge_on(ui, tone, Mark::Icon(icon), words, t.raised);
            } else {
                kit::badge_on(ui, Tone::Neutral, Mark::None, "an earlier run", t.raised);
            }
        });
        if latest && ph.auto_approved && ph.state == PhaseState::Approved {
            ui.label(kit::text(
                "Approved automatically — still yours to review: approve it, improve it or decline it.",
                font::small(),
                t.accent_text,
            ));
        }
        let Some(r) = report else {
            if ph.state == PhaseState::Running && latest {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0).color(t.accent_text));
                    ui.label(kit::text("Working on this phase…", font::body(), t.muted));
                });
            }
            return;
        };
        if !r.summary.is_empty() {
            ui.add(egui::Label::new(kit::text(&r.summary, font::body(), t.text)).wrap());
        }
        list(ui, "Done", &r.done);
        // What it was meant to do and did not: never missed.
        let warn = Tone::Warning.color();
        Frame::NONE
            .fill(mix(warn, t.bg, 0.12))
            .stroke(Stroke::new(1.0, mix(warn, t.bg, 0.4)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if r.not_done.is_empty() {
                    ui.label(kit::text("Not done: nothing", font::small_strong(), t.muted));
                } else {
                    ui.horizontal(|ui| {
                        icons::show(ui, Icon::Alert, 14.0, warn);
                        ui.label(kit::text("Not done", font::small_strong(), warn));
                    });
                    for item in &r.not_done {
                        ui.add(egui::Label::new(kit::text(format!("• {item}"), font::body(), t.text)).wrap());
                    }
                }
            });
        if !r.files.is_empty() {
            ui.label(kit::text("Files", font::small_strong(), t.muted));
            for f in &r.files {
                let path = Path::new(workdir).join(f).display().to_string();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // A sound plays and stops here; a video plays in the system's player.
                    let entry = crate::files::FileEntry::new(workdir, f, 0, crate::files::FileRole::Result);
                    match entry.kind {
                        crate::files::FileKind::Audio => {
                            crate::media::sound_button(ui, state, &entry, 22.0, actions);
                        }
                        crate::files::FileKind::Video => crate::media::video_tile(ui, state, thumbs, &entry, 22.0, actions),
                        _ => {
                            kit::file_tile(ui, f, false, 20.0);
                        }
                    }
                    ui.label(kit::text(f, font::small(), t.text)).on_hover_text(&path);
                    if let Some(length) = crate::media::length_of(state, &entry) {
                        ui.label(kit::text(length, font::small(), t.faint));
                    }
                    if ui.add(crate::kit::IconButton::new(Icon::Reveal, crate::platform::in_file_manager("Show")).size(24.0)).clicked() {
                        actions.push(Action::Reveal(path.clone()));
                    }
                    if ui.add(crate::kit::IconButton::new(Icon::Swap, "Transfer to…").size(24.0)).clicked() {
                        crate::transfer_screen::open_with_file(state, &path);
                    }
                });
            }
        }
        if !r.previews.is_empty() {
            ui.label(kit::text("Previews", font::small_strong(), t.muted));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::splat(8.0);
                // The pictures among them, for the viewer's arrows.
                let previews: Vec<String> = r.previews.iter().map(|f| Path::new(workdir).join(f).display().to_string()).collect();
                for (i, f) in r.previews.iter().enumerate() {
                    // A preview may be a clip or a sound, not only a frame.
                    let entry = crate::files::FileEntry::new(workdir, f, 0, crate::files::FileRole::Preview);
                    match entry.kind {
                        crate::files::FileKind::Video => crate::media::video_card(ui, state, thumbs, &entry, actions),
                        crate::files::FileKind::Audio => crate::media::sound_row(ui, state, &entry, actions),
                        _ => {
                            if crate::sessions_screen::shot(ui, thumbs, &entry.path) {
                                crate::viewer::open(state, &previews, i);
                            }
                        }
                    }
                }
            });
        }
        list(ui, "Notes", &r.notes);
    });
    if latest && state.sessions.phases.scroll_to == Some(n) {
        shown.response.scroll_to_me(Some(Align::TOP));
        state.sessions.phases.scroll_to = None;
    }
    if !latest || !(p.state.is_open() || p.state == ProjectState::Done) {
        return;
    }
    // The decision, on the latest run; an approved phase keeps it for a later look. Not while the
    // session works on a message (an answer to talk, a plain message after the work was done).
    let enabled = !state.sessions.phases.busy && p.state != ProjectState::Running && !working;
    if let Some(what) = Decisions::of(ph) {
        ui.add_space(2.0);
        decision_row(ui, state, &p.session, Target::Phase(n), what, enabled, actions);
    }
    // The next phase waits to be started.
    if ph.state == PhaseState::Approved
        && !p.auto_next
        && p.next.is_some_and(|next| p.phases.iter().filter(|x| x.n < next && x.state == PhaseState::Approved).map(|x| x.n).max() == Some(n))
        && ui.add_enabled(enabled, Button::primary("Start next phase").icon(Icon::Play).small()).clicked()
    {
        state.sessions.phases.busy = true;
        actions.push(Action::Phases(PhasesCall::StartNext { session: p.session.clone() }));
    }
}

/// The line that stands for a phase's prompt in the chat (the prompt itself is CraftCrew's).
pub fn phase_divider(ui: &mut egui::Ui, p: Option<&ProjectInfo>, n: u32, run: u32) {
    let t = TOKENS;
    let title = p.and_then(|p| p.phases.iter().find(|ph| ph.n == n)).map(|ph| if ph.title.is_empty() { ph.id.clone() } else { ph.title.clone() });
    let total = p.map_or(0, |p| p.phases.len());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        icons::show(ui, Icon::Layers, 14.0, t.faint);
        let mut words = format!("Phase {n} of {total}");
        if let Some(title) = title {
            words.push_str(&format!(" · {title}"));
        }
        if run > 1 {
            words.push_str(&format!(" · run v{run}"));
        }
        ui.label(kit::text(words, font::small_strong(), t.muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, t.line));
        });
    });
}

/// A message's report: its block, if it has one.
pub fn report_of(m: &SessionMessage) -> Option<PhaseReport> {
    parse_report(m.task.final_text.as_deref()?).ok()
}
