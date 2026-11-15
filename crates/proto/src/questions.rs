//! A quick quiz before the work: when a request can be done in clearly different ways, or the
//! user's own material (a photo of the product, the logo, footage, a voice) would make the result
//! much better, a session's agent may end its answer with questions instead of guessing. The
//! answer then holds one fenced block:
//!
//! ````text
//! ```craftcrew-questions
//! {"intro": "Two quick choices before I start:",
//!  "questions": [
//!    {"id": "hook", "question": "Which hook opens the video?", "options": ["The result first", "The problem"]},
//!    {"id": "photo", "kind": "files", "question": "Do you have a photo of the product?",
//!     "why": "Your real product instead of a generic one."}]}
//! ```
//! ````
//!
//! The desktop app shows it as a short quiz (each choice question also gets [`UNSURE`], each files
//! question [`SKIP_FILES`]), and [`answers_prompt`] turns the answers into the next message. The
//! CLI prints it with [`plain_text`]. One place, so the daemon, the window and the CLI read it the
//! same way.

use serde::{Deserialize, Serialize};

/// The fence's info string.
pub const FENCE: &str = "craftcrew-questions";
/// Most questions in one quiz.
pub const MAX_QUESTIONS: usize = 5;
/// Most options of one question.
pub const MAX_OPTIONS: usize = 6;
/// Offered with every choice question: the agent decides.
pub const UNSURE: &str = "Not sure: do what you think is best";
/// Offered with every files question: the agent goes on without them.
pub const SKIP_FILES: &str = "I don't have it: do your best without it";

/// What kind of answer a question wants. Read leniently: an agent that writes `"file"` or
/// `"single"` still asked a question, and one word it got wrong must not turn the whole quiz into
/// raw text for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestionKind {
    /// One (or, with `multiple`, several) of the options.
    #[default]
    Choice,
    /// Files the user adds (photos, a logo, footage, a sound, a template).
    Files,
    /// A few words of the user's own (a name, a slogan, a price).
    Text,
}

impl<'de> Deserialize<'de> for QuestionKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let kind = String::deserialize(deserializer)?.trim().to_ascii_lowercase();
        Ok(match kind.as_str() {
            "files" | "file" | "upload" | "attachment" | "attachments" | "material" => Self::Files,
            "text" | "input" | "free" | "freetext" | "free_text" | "string" => Self::Text,
            // `choice`, and whatever else: a question with options is a choice.
            _ => Self::Choice,
        })
    }
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub question: String,
    #[serde(default)]
    pub kind: QuestionKind,
    #[serde(default)]
    pub options: Vec<String>,
    /// More than one option may be chosen.
    #[serde(default)]
    pub multiple: bool,
    /// Why it matters: what the answer changes in the result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// A quiz, checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Questions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intro: Option<String>,
    pub questions: Vec<Question>,
}

/// The user's answer to one question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The options chosen (with `Other`: the user's own words among them).
    Chosen(Vec<String>),
    /// The user's own words.
    Text(String),
    /// Files the user added (absolute paths).
    Files(Vec<String>),
    /// "Not sure": the agent decides.
    Unsure,
    /// "I don't have it": the agent goes on without.
    Skipped,
}

/// Where the block of `text` starts and ends (the whole fence), the last one when there are several.
fn block_span(text: &str) -> Option<(usize, usize, &str)> {
    let open = format!("```{FENCE}");
    let start = text.rfind(&open)?;
    let body_start = start + open.len();
    let rest = text.get(body_start..)?;
    let (body, end) = match rest.find("```") {
        Some(close) => (rest.get(..close)?, body_start + close + 3),
        None => (rest, text.len()),
    };
    Some((start, end, body))
}

/// The quiz at the end of an agent's answer, when it has a valid one: 1 to [`MAX_QUESTIONS`]
/// questions, each with an id and a question, a choice question with 2 to [`MAX_OPTIONS`]
/// options. Options the agent repeated, and "not sure" ones (the window adds its own), are left
/// out.
pub fn parse(text: &str) -> Option<Questions> {
    let (_, _, body) = block_span(text)?;
    let mut q: Questions = serde_json::from_str(body.trim()).ok()?;
    q.intro = q.intro.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let mut ids = Vec::new();
    let mut kept = Vec::new();
    for mut one in q.questions.into_iter().take(MAX_QUESTIONS) {
        one.id = one.id.trim().to_owned();
        one.question = one.question.trim().to_owned();
        if one.id.is_empty() || one.question.is_empty() || ids.contains(&one.id) {
            continue;
        }
        one.why = one.why.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        let mut options: Vec<String> = Vec::new();
        for o in one.options.iter().map(|o| o.trim()) {
            let lower = o.to_lowercase();
            let unsure = lower.starts_with("not sure") || lower.starts_with("i don't know") || lower.contains("you decide");
            if !o.is_empty() && !unsure && !options.iter().any(|x| x.eq_ignore_ascii_case(o)) {
                options.push(o.to_owned());
            }
        }
        options.truncate(MAX_OPTIONS);
        one.options = options;
        if one.kind == QuestionKind::Choice && one.options.len() < 2 {
            continue;
        }
        if one.kind != QuestionKind::Choice {
            one.options.clear();
            one.multiple = false;
        }
        ids.push(one.id.clone());
        kept.push(one);
    }
    (!kept.is_empty()).then_some(Questions { intro: q.intro, questions: kept })
}

/// `text` without its quiz block (what the answer says around it), trimmed.
pub fn without_block(text: &str) -> String {
    match block_span(text) {
        Some((start, end, _)) => {
            let before = text.get(..start).unwrap_or_default().trim_end();
            let after = text.get(end..).unwrap_or_default().trim_start();
            match (before.is_empty(), after.is_empty()) {
                (true, _) => after.to_owned(),
                (_, true) => before.to_owned(),
                _ => format!("{before}\n\n{after}"),
            }
        }
        None => text.trim().to_owned(),
    }
}

/// The quiz as plain text, for the terminal.
pub fn plain_text(q: &Questions) -> String {
    let mut out = String::new();
    if let Some(intro) = &q.intro {
        out.push_str(intro);
        out.push('\n');
    }
    for (i, one) in q.questions.iter().enumerate() {
        out.push_str(&format!("\n{}. {}\n", i + 1, one.question));
        if let Some(why) = &one.why {
            out.push_str(&format!("   ({why})\n"));
        }
        match one.kind {
            QuestionKind::Choice => {
                for (j, o) in one.options.iter().enumerate() {
                    out.push_str(&format!("   {}) {o}\n", letter(j)));
                }
                out.push_str(&format!("   {}) {UNSURE}\n", letter(one.options.len())));
                if one.multiple {
                    out.push_str("   (more than one may be chosen)\n");
                }
            }
            QuestionKind::Files => out.push_str(&format!("   Add the files (--folder PATH), or answer: {SKIP_FILES}\n")),
            QuestionKind::Text => out.push_str(&format!("   Your words, or: {UNSURE}\n")),
        }
    }
    out
}

fn letter(i: usize) -> char {
    u8::try_from(i).ok().and_then(|i| b"abcdefghij".get(usize::from(i))).map_or('?', |c| char::from(*c))
}

/// The next message, from the user's answers (`answers` by question id; a question without one is
/// left to the agent).
pub fn answers_prompt(q: &Questions, answers: &[(String, Answer)]) -> String {
    let mut out = String::from("My answers to your questions:\n");
    for one in &q.questions {
        let answer = answers.iter().find(|(id, _)| *id == one.id).map(|(_, a)| a);
        let said = match answer {
            Some(Answer::Chosen(chosen)) if !chosen.is_empty() => chosen.join("; "),
            Some(Answer::Text(text)) if !text.trim().is_empty() => text.trim().to_owned(),
            Some(Answer::Files(files)) if !files.is_empty() => {
                format!("here they are: {}", files.iter().map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", "))
            }
            Some(Answer::Skipped) => "I don't have it; do your best without it.".to_owned(),
            _ if one.kind == QuestionKind::Files => "I don't have it; do your best without it.".to_owned(),
            _ => "not sure; do what you think is best.".to_owned(),
        };
        out.push_str(&format!("- {}: {said}\n", one.question));
    }
    out.push_str("\nGo ahead with the work as we decided; do not ask again. (Keep answering in the language I wrote in before.)");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = "I can do this two ways.\n\n```craftcrew-questions\n{\"intro\": \"Two quick choices:\", \"questions\": [\
        {\"id\": \"hook\", \"question\": \"Which hook?\", \"options\": [\"Result first\", \"The problem\", \"Not sure — you decide\", \"result first\"]},\
        {\"id\": \"photo\", \"kind\": \"files\", \"question\": \"A photo of the product?\", \"why\": \"Your real product.\", \"options\": [\"x\"]},\
        {\"id\": \"bad\", \"question\": \"Only one option\", \"options\": [\"a\"]},\
        {\"id\": \"hook\", \"question\": \"Twice\", \"options\": [\"a\", \"b\"]}]}\n```\n";

    #[test]
    fn a_quiz_is_read_and_checked() {
        let q = parse(ANSWER).unwrap();
        assert_eq!(q.intro.as_deref(), Some("Two quick choices:"));
        assert_eq!(q.questions.len(), 2, "{q:?}");
        assert_eq!(q.questions[0].options, ["Result first", "The problem"], "not sure and the repeat are left out");
        assert_eq!(q.questions[1].kind, QuestionKind::Files);
        assert!(q.questions[1].options.is_empty());
        assert_eq!(q.questions[1].why.as_deref(), Some("Your real product."));
        assert_eq!(without_block(ANSWER), "I can do this two ways.");
    }

    #[test]
    fn no_block_or_a_bad_one_is_no_quiz() {
        assert!(parse("Done: logo.svg").is_none());
        assert!(parse("```craftcrew-questions\nnot json\n```").is_none());
        assert!(parse("```craftcrew-questions\n{\"questions\": []}\n```").is_none());
        assert_eq!(without_block("  Done.  "), "Done.");
        // An unclosed block is read to the end.
        assert!(parse("```craftcrew-questions\n{\"questions\": [{\"id\": \"a\", \"question\": \"Q?\", \"kind\": \"text\"}]}").is_some());
    }

    #[test]
    fn answers_become_the_next_message() {
        let q = parse(ANSWER).unwrap();
        let prompt = answers_prompt(
            &q,
            &[("hook".into(), Answer::Chosen(vec!["The problem".into()])), ("photo".into(), Answer::Files(vec!["/u/p.jpg".into()]))],
        );
        assert!(prompt.contains("- Which hook?: The problem\n"), "{prompt}");
        assert!(prompt.contains("- A photo of the product?: here they are: `/u/p.jpg`\n"), "{prompt}");
        assert!(prompt.contains("do not ask again.") && prompt.ends_with("(Keep answering in the language I wrote in before.)"));
        // A kind an agent got wrong is still a question.
        let loose = parse(
            "```craftcrew-questions\n{\"questions\": [{\"id\": \"logo\", \"kind\": \"file\", \"question\": \"Your logo?\"}, \
            {\"id\": \"look\", \"kind\": \"single\", \"question\": \"Which look?\", \"options\": [\"Calm\", \"Bold\"]}]}\n```",
        )
        .unwrap();
        assert_eq!((loose.questions[0].kind, loose.questions[1].kind), (QuestionKind::Files, QuestionKind::Choice));
        let unsure = answers_prompt(&q, &[("hook".into(), Answer::Unsure), ("photo".into(), Answer::Skipped)]);
        assert!(unsure.contains("Which hook?: not sure; do what you think is best."), "{unsure}");
        assert!(unsure.contains("A photo of the product?: I don't have it"), "{unsure}");
        // Nothing answered: the agent decides, and goes on without the files.
        let none = answers_prompt(&q, &[]);
        assert!(none.contains("Which hook?: not sure") && none.contains("A photo of the product?: I don't have it"), "{none}");
    }

    #[test]
    fn plain_text_lists_the_options_and_the_way_out() {
        let text = plain_text(&parse(ANSWER).unwrap());
        assert!(text.contains("1. Which hook?\n   a) Result first\n   b) The problem\n   c) Not sure"), "{text}");
        assert!(text.contains("2. A photo of the product?\n   (Your real product.)\n   Add the files"), "{text}");
    }
}
