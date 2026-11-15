//! "Shall I start?" under an answer (`craftcrew_proto::proposal`): the agent was not sure whether
//! the user wants to talk or wants the work done, so it answered, said what it would make and made
//! nothing. The card says so, with **Start working**: the session's next message is then the yes
//! (with what was proposed and anything typed in the composer), sent through the composer like any
//! message, so it goes on in the same conversation. Writing anything else below simply goes on with
//! the talk. Only the session's last message can be started, and only while nothing works; an
//! earlier proposal is shown as what was offered.

use craftcrew_proto::proposal::{Proposal, go_prompt};
use egui::Margin;

use crate::icons::Icon;
use crate::kit::{self, Button};
use crate::shell::Action;
use crate::state::UiState;
use crate::theme::{TOKENS, font};

/// The button's words.
pub const START: &str = "Start working";
/// What the card says first: nothing happened yet.
pub const NOTHING_STARTED: &str = "Nothing was started yet. If you say go, I will:";
/// Under the button.
pub const KEEP_TALKING: &str = "Or keep talking: write below.";

/// The button's words while a plan or a phase of work in phases waits for a decision: the yes is
/// Improve, with what the agent offered as its comment.
pub const IMPROVE: &str = "Improve with this";

/// The proposal in the answer of `task`. `answerable`: it is the session's last message and
/// nothing works.
pub fn show(ui: &mut egui::Ui, state: &mut UiState, task: &str, proposal: &Proposal, answerable: bool, actions: &mut Vec<Action>) {
    let t = TOKENS;
    // While a decision of work in phases waits, the agent changed nothing and offers a change.
    let improves = state.sessions.phases.waits;
    if !answerable {
        ui.add(egui::Label::new(kit::text(format!("Offered to start: {}", proposal.work), font::small(), t.muted)).wrap());
        return;
    }
    let mut go = false;
    kit::inset().inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            crate::icons::show(ui, Icon::Spark, 16.0, t.accent_hover);
            let head = if improves { "Nothing was changed. If you say so, it runs again with:" } else { NOTHING_STARTED };
            ui.add(egui::Label::new(kit::text(head, font::body_strong(), t.text)).wrap());
        });
        ui.add(egui::Label::new(kit::text(&proposal.work, font::body(), t.text)).wrap());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let enabled = !state.prompt.sending;
            let hint = "Says yes to the agent that offered it, as the next message; anything you wrote below goes with it.";
            let (label, icon) = if improves { (IMPROVE, Icon::Pencil) } else { (START, Icon::Play) };
            go = ui.add_enabled(enabled, Button::primary(label).icon(icon)).on_hover_text(hint).clicked();
            ui.label(kit::text(KEEP_TALKING, font::small(), t.faint));
        });
    });
    if go {
        let typed = std::mem::take(&mut state.prompt.text);
        state.prompt.text = go_prompt(proposal, &typed);
        // The yes goes to who offered, whatever the composer is set to.
        state.prompt.reply_to = Some(task.to_owned());
        crate::prompt_bar::submit(state, actions);
        // Not sent (a reason shows under the composer): what the user wrote is theirs again.
        if state.prompt.error.is_some() {
            state.prompt.text = typed;
            state.prompt.reply_to = None;
        }
    }
}
