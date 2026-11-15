//! The quick quiz an agent may ask before it works (`craftcrew_proto::questions`), as a card under
//! its answer: each choice question as options with "Not sure: do what you think is best" at the
//! end, each files question as "Add files…" (into the composer's material) or "I don't have it",
//! each text question as a field. "Send answers" turns the picks into the session's next message
//! through the composer (its apps, agent, permission and files), so it goes where any message
//! would; "Decide for me" answers "not sure" to everything. Only the last message of a session that
//! is not working can be answered; an earlier quiz is shown as what was asked.

use craftcrew_proto::questions::{Answer, QuestionKind, Questions, SKIP_FILES, UNSURE, answers_prompt};
use egui::{Margin, Sense};

use crate::icons::Icon;
use crate::kit::{self, Button};
use crate::shell::{Action, Pick};
use crate::state::UiState;
use crate::theme::{TOKENS, font};

/// The answers being picked for the quiz of one message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuizDraft {
    /// The task whose answer asked.
    pub task: String,
    /// By question id; a question without a pick is answered "not sure" (files: "I don't have it").
    pub picks: Vec<(String, QuizPick)>,
}

/// What the user picked for one question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuizPick {
    /// The chosen options, by index.
    Options(Vec<usize>),
    Unsure,
    Text(String),
    /// The files added to the composer go with the answer.
    Attach,
    Skip,
}

impl QuizDraft {
    fn pick(&self, id: &str) -> Option<&QuizPick> {
        self.picks.iter().find(|(q, _)| q == id).map(|(_, p)| p)
    }

    fn set(&mut self, id: &str, pick: QuizPick) {
        match self.picks.iter_mut().find(|(q, _)| q == id) {
            Some((_, p)) => *p = pick,
            None => self.picks.push((id.to_owned(), pick)),
        }
    }
}

/// The answers of `draft` for `quiz`; `attached`: the files in the composer.
pub fn answers(quiz: &Questions, draft: &QuizDraft, attached: &[String]) -> Vec<(String, Answer)> {
    quiz.questions
        .iter()
        .map(|q| {
            let answer = match draft.pick(&q.id) {
                Some(QuizPick::Options(chosen)) if !chosen.is_empty() => {
                    Answer::Chosen(chosen.iter().filter_map(|i| q.options.get(*i).cloned()).collect())
                }
                Some(QuizPick::Text(text)) if !text.trim().is_empty() => Answer::Text(text.trim().to_owned()),
                Some(QuizPick::Attach) if !attached.is_empty() => Answer::Files(attached.to_vec()),
                _ if q.kind == QuestionKind::Files => Answer::Skipped,
                _ => Answer::Unsure,
            };
            (q.id.clone(), answer)
        })
        .collect()
}

/// The next message for `answers`, with what the user wrote in the composer after it.
pub fn message(quiz: &Questions, answers: &[(String, Answer)], typed: &str) -> String {
    let mut text = answers_prompt(quiz, answers);
    if !typed.trim().is_empty() {
        text.push_str(&format!("\n\nAlso: {}", typed.trim()));
    }
    text
}

/// The quiz of task `task` under its answer. `answerable`: it is the session's last message and
/// nothing works, so it can be answered now.
pub fn show(ui: &mut egui::Ui, state: &mut UiState, task: &str, quiz: &Questions, answerable: bool, actions: &mut Vec<Action>) {
    let t = TOKENS;
    if !answerable {
        // An earlier quiz: what was asked; the next message has the answers.
        ui.label(kit::text("Asked before starting:", font::small(), t.muted));
        for (i, q) in quiz.questions.iter().enumerate() {
            ui.add(egui::Label::new(kit::text(format!("{}. {}", i + 1, q.question), font::body(), t.text)).wrap());
        }
        return;
    }
    if state.sessions.quiz.as_ref().is_none_or(|d| d.task != task) {
        state.sessions.quiz = Some(QuizDraft { task: task.to_owned(), picks: Vec::new() });
    }
    let attached = state.prompt.folders.clone();
    let mut send = None;
    kit::inset().inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            crate::icons::show(ui, Icon::Spark, 16.0, t.accent_hover);
            let title = quiz.intro.as_deref().unwrap_or("A few quick questions before I start:");
            ui.add(egui::Label::new(kit::text(title, font::body_strong(), t.text)).wrap());
        });
        let Some(draft) = state.sessions.quiz.as_mut() else { return };
        for (i, q) in quiz.questions.iter().enumerate() {
            ui.add_space(6.0);
            ui.add(egui::Label::new(kit::text(format!("{}. {}", i + 1, q.question), font::body_strong(), t.text)).wrap());
            if let Some(why) = &q.why {
                ui.add(egui::Label::new(kit::text(why, font::small(), t.muted)).wrap());
            }
            ui.push_id(("quiz-question", q.id.as_str()), |ui| question(ui, draft, q, &attached, actions));
        }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if ui
                .add(Button::primary("Send answers").icon(Icon::Send))
                .on_hover_text("Sends your answers as the next message; the agent then does the work.")
                .clicked()
            {
                send = Some(answers(quiz, draft, &attached));
            }
            let all_unsure = "Answers \"not sure\" to every question: the agent decides everything itself.";
            if ui.add(Button::ghost("Decide for me")).on_hover_text(all_unsure).clicked() {
                send = Some(answers(quiz, &QuizDraft { task: task.to_owned(), picks: Vec::new() }, &[]));
            }
        });
        ui.label(kit::text("Or just write your answer in the message box below.", font::small(), t.faint));
    });
    if let Some(answers) = send {
        let typed = std::mem::take(&mut state.prompt.text);
        state.prompt.text = message(quiz, &answers, &typed);
        // The answers go to who asked, whatever the composer is set to.
        state.prompt.reply_to = Some(task.to_owned());
        crate::prompt_bar::submit(state, actions);
        if state.prompt.error.is_some() {
            // Not sent (a reason shows under the composer): the picks and the words stay.
            state.prompt.text = typed;
            state.prompt.reply_to = None;
        } else if !state.prompt.confirming {
            state.sessions.quiz = None;
        }
    }
}

/// One question's choices.
fn question(ui: &mut egui::Ui, draft: &mut QuizDraft, q: &craftcrew_proto::questions::Question, attached: &[String], actions: &mut Vec<Action>) {
    let t = TOKENS;
    let pick = draft.pick(&q.id).cloned();
    match q.kind {
        QuestionKind::Choice => {
            let chosen = match &pick {
                Some(QuizPick::Options(c)) => c.clone(),
                _ => Vec::new(),
            };
            for (i, option) in q.options.iter().enumerate() {
                let on = chosen.contains(&i);
                if choice_row(ui, q.multiple, on, option, t.text) {
                    let next = if q.multiple {
                        let mut c: Vec<usize> = chosen.iter().copied().filter(|x| *x != i).collect();
                        if !on {
                            c.push(i);
                            c.sort_unstable();
                        }
                        c
                    } else {
                        vec![i]
                    };
                    draft.set(&q.id, QuizPick::Options(next));
                }
            }
            if choice_row(ui, false, pick == Some(QuizPick::Unsure), UNSURE, t.muted) {
                draft.set(&q.id, QuizPick::Unsure);
            }
        }
        QuestionKind::Files => {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui.add(Button::secondary("Add files…").icon(Icon::Clip).small()).clicked() {
                    actions.push(Action::PickMaterial(Pick::Files));
                    draft.set(&q.id, QuizPick::Attach);
                }
                if pick == Some(QuizPick::Attach) {
                    let note = match attached.len() {
                        0 => "Choose them in the window that opens.".to_owned(),
                        1 => "1 file goes with your answer (shown in the message box).".to_owned(),
                        n => format!("{n} files go with your answer (shown in the message box)."),
                    };
                    ui.label(kit::text(note, font::small(), t.muted));
                }
            });
            if choice_row(ui, false, pick == Some(QuizPick::Skip), SKIP_FILES, t.muted) {
                draft.set(&q.id, QuizPick::Skip);
            }
        }
        QuestionKind::Text => {
            let mut text = match &pick {
                Some(QuizPick::Text(s)) => s.clone(),
                _ => String::new(),
            };
            let r = ui.add(
                egui::TextEdit::singleline(&mut text)
                    .hint_text(kit::text("Your words, or leave it empty: not sure", font::body(), t.faint))
                    .desired_width(ui.available_width().min(420.0))
                    .margin(Margin::symmetric(8, 6)),
            );
            if r.changed() {
                draft.set(&q.id, QuizPick::Text(text));
            }
        }
    }
}

/// A radio (or, for `multiple`, a checkbox) with its label: the whole row is one control.
fn choice_row(ui: &mut egui::Ui, multiple: bool, on: bool, label: &str, color: egui::Color32) -> bool {
    let t = TOKENS;
    let row = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (mark, _) = ui.allocate_exact_size(egui::Vec2::splat(16.0), Sense::hover());
        let painter = ui.painter();
        match (multiple, on) {
            (false, true) => {
                painter.circle_filled(mark.center(), 8.0, t.accent);
                painter.circle_filled(mark.center(), 3.0, egui::Color32::WHITE);
            }
            (false, false) => {
                painter.circle_filled(mark.center(), 8.0, t.raised);
                painter.circle_stroke(mark.center(), 7.5, egui::Stroke::new(1.0, t.line_strong));
            }
            (true, true) => {
                painter.rect_filled(mark, egui::CornerRadius::same(4), t.accent);
                crate::icons::paint(painter, mark.shrink(2.0), Icon::Check, egui::Color32::WHITE, 2.2);
            }
            (true, false) => {
                painter.rect_filled(mark, egui::CornerRadius::same(4), t.raised);
                painter.rect_stroke(mark, egui::CornerRadius::same(4), egui::Stroke::new(1.0, t.line_strong), egui::StrokeKind::Inside);
            }
        }
        ui.add(egui::Label::new(kit::text(label, font::body(), color)).wrap().selectable(false));
    });
    let response = ui.interact(row.response.rect, ui.id().with(("choice", label)), Sense::click());
    let kind = if multiple { egui::WidgetType::Checkbox } else { egui::WidgetType::RadioButton };
    response.widget_info(|| egui::WidgetInfo::selected(kind, true, on, label));
    let clicked = response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
    if clicked {
        ui.ctx().request_repaint();
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiz() -> Questions {
        craftcrew_proto::questions::parse(
            "```craftcrew-questions\n{\"questions\": [{\"id\": \"look\", \"question\": \"Which look?\", \"options\": [\"Minimal\", \"Bold\"], \"multiple\": true},\
             {\"id\": \"logo\", \"kind\": \"files\", \"question\": \"Your logo?\"}, {\"id\": \"cta\", \"kind\": \"text\", \"question\": \"Last line?\"}]}\n```",
        )
        .unwrap()
    }

    #[test]
    fn picks_become_answers() {
        let q = quiz();
        let draft = QuizDraft {
            task: "t".into(),
            picks: vec![
                ("look".into(), QuizPick::Options(vec![1, 0])),
                ("logo".into(), QuizPick::Attach),
                ("cta".into(), QuizPick::Text(" Try it ".into())),
            ],
        };
        let a = answers(&q, &draft, &["/u/logo.svg".into()]);
        assert_eq!(
            a,
            [
                ("look".into(), Answer::Chosen(vec!["Bold".into(), "Minimal".into()])),
                ("logo".into(), Answer::Files(vec!["/u/logo.svg".into()])),
                ("cta".into(), Answer::Text("Try it".into()))
            ]
        );
        // Nothing picked (or "add files" with none added): not sure, and no files.
        let none = answers(&q, &QuizDraft { task: "t".into(), picks: vec![("logo".into(), QuizPick::Attach)] }, &[]);
        assert_eq!(none, [("look".into(), Answer::Unsure), ("logo".into(), Answer::Skipped), ("cta".into(), Answer::Unsure)]);
        let text = message(&q, &none, "  and make it blue ");
        assert!(text.starts_with("My answers to your questions:") && text.ends_with("Also: and make it blue"), "{text}");
    }
}
