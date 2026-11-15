//! "Shall I start?": a message of a session may be talk (a question, an idea to think through) or
//! an order to work, and the agent tells them apart. When it cannot, it does not work: it answers
//! what was asked, says what it would make, and ends its answer with one fenced block:
//!
//! ````text
//! ```craftcrew-proposal
//! {"work": "A 1080 × 1350 poster for the spring sale in PhotoCraft, with your logo on top."}
//! ```
//! ````
//!
//! The desktop app shows it as a card with **Start working**: the session's next message is then
//! [`GO`], in the same conversation, and the agent does the work. Any other next message simply
//! goes on with the talk. While a plan or a phase of work in phases waits for the user's decision,
//! the same block is how the agent hands a change the user asked for to **Improve**. The CLI prints
//! the block with [`plain_text`]. One place, so the daemon, the window and the CLI read it the same
//! way.

use serde::Deserialize;

/// The fence's info string.
pub const FENCE: &str = "craftcrew-proposal";
/// The next message when the user says yes ("Start working").
pub const GO: &str = "Yes, go ahead: do what you proposed. (Keep answering in the language I wrote in before.)";
/// The most characters of a proposal that are kept.
pub const MAX_WORK: usize = 600;

/// What the agent would make if the user says go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub work: String,
}

#[derive(Deserialize)]
struct Raw {
    #[serde(default)]
    work: String,
}

/// Where the last block of `text` starts and ends (the whole fence), and its body.
fn block_span(text: &str) -> Option<(usize, usize, &str)> {
    let open = format!("```{FENCE}");
    let start = text.rfind(&open)?;
    let body_start = start + open.len();
    let rest = text.get(body_start..)?;
    // A longer info string is another fence.
    if rest.chars().next().is_some_and(|c| !c.is_whitespace()) {
        return None;
    }
    let (body, end) = match rest.find("```") {
        Some(close) => (rest.get(..close)?, body_start + close + 3),
        None => (rest, text.len()),
    };
    Some((start, end, body))
}

/// The proposal at the end of an agent's answer, when it has one: the block's `work`, or (a block
/// that is not JSON) its text. An empty one is none.
pub fn parse(text: &str) -> Option<Proposal> {
    let (_, _, body) = block_span(text)?;
    let body = body.trim();
    let work = match serde_json::from_str::<Raw>(body) {
        Ok(raw) => raw.work,
        // Words instead of JSON still say what it would do.
        Err(_) if !body.starts_with('{') => body.to_owned(),
        Err(_) => String::new(),
    };
    let work = work.split_whitespace().collect::<Vec<_>>().join(" ");
    if work.is_empty() {
        return None;
    }
    let work = if work.chars().count() > MAX_WORK { format!("{}…", work.chars().take(MAX_WORK).collect::<String>()) } else { work };
    Some(Proposal { work })
}

/// `text` without its proposal block (what the answer says around it), trimmed.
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

/// The next message for "Start working": the yes, what was proposed (so an agent that does not
/// remember the proposal — another agent, a fresh conversation — still knows the work), and what
/// the user wrote in the composer after it.
pub fn go_prompt(p: &Proposal, typed: &str) -> String {
    let typed = typed.trim();
    let mut text = format!("{GO}\n\nWhat you proposed: {}", p.work);
    if !typed.is_empty() {
        text.push_str(&format!("\n\nAlso: {typed}"));
    }
    text
}

/// What a "Start working" message ([`go_prompt`]) says yes to: the work proposed (none when the
/// yes was typed by hand, without it) and what the user added. `None`: not such a message.
pub fn from_go(prompt: &str) -> Option<(Option<String>, Option<String>)> {
    let rest = prompt.trim().strip_prefix(GO)?;
    let (rest, also) = match rest.split_once("\n\nAlso: ") {
        Some((rest, also)) => (rest, Some(also.trim().to_owned()).filter(|a| !a.is_empty())),
        None => (rest, None),
    };
    let work = rest.trim().strip_prefix("What you proposed: ").map(|w| w.trim().to_owned()).filter(|w| !w.is_empty());
    // Anything else after the yes is not this message.
    (work.is_some() || rest.trim().is_empty()).then_some((work, also))
}

/// A coordinator's answer that is words for the user rather than a plan of steps: it ends with a
/// proposal, or it has no ```json block and is not bare JSON. (A quiz is asked first: see
/// [`crate::questions`].)
pub fn is_talk(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty() && (parse(text).is_some() || (!text.contains("```json") && !text.starts_with('{')))
}

/// The proposal as plain text, for the terminal.
pub fn plain_text(p: &Proposal) -> String {
    format!("Proposed: {}\nNothing was started. Answer \"go\" to start the work, or go on with the talk.\n", p.work)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = "A poster would work well for that.\n\nShall I start?\n\n```craftcrew-proposal\n{\"work\": \"A 1080 × 1350 poster\\nfor the spring sale.\"}\n```\n";

    #[test]
    fn a_proposal_is_read() {
        let p = parse(ANSWER).unwrap();
        assert_eq!(p.work, "A 1080 × 1350 poster for the spring sale.");
        assert_eq!(without_block(ANSWER), "A poster would work well for that.\n\nShall I start?");
        assert_eq!(
            plain_text(&p),
            "Proposed: A 1080 × 1350 poster for the spring sale.\nNothing was started. Answer \"go\" to start the work, or go on with the talk.\n"
        );
    }

    #[test]
    fn words_instead_of_json_and_what_is_no_proposal() {
        assert_eq!(parse("```craftcrew-proposal\nA logo in VectorCraft.\n```").unwrap().work, "A logo in VectorCraft.");
        // An unclosed block is read to the end.
        assert_eq!(parse("Sure.\n```craftcrew-proposal\n{\"work\": \"A logo\"}").unwrap().work, "A logo");
        assert!(parse("Just an answer.").is_none());
        assert!(parse("```craftcrew-proposal\n{\"work\": \" \"}\n```").is_none());
        assert!(parse("```craftcrew-proposal\n{\"work\": 3}\n```").is_none(), "broken JSON is not shown as words");
        assert!(parse("```craftcrew-proposals\n{\"work\": \"x\"}\n```").is_none());
        assert_eq!(without_block("  Just an answer.  "), "Just an answer.");
        let long = format!("```craftcrew-proposal\n{{\"work\": \"{}\"}}\n```", "a".repeat(MAX_WORK + 50));
        assert_eq!(parse(&long).unwrap().work.chars().count(), MAX_WORK + 1);
    }

    #[test]
    fn the_go_message() {
        let p = parse(ANSWER).unwrap();
        assert_eq!(go_prompt(&p, "  "), format!("{GO}\n\nWhat you proposed: A 1080 × 1350 poster for the spring sale."));
        assert!(go_prompt(&p, " in blue ").ends_with("for the spring sale.\n\nAlso: in blue"));
    }

    #[test]
    fn the_go_message_is_read_back() {
        let p = parse(ANSWER).unwrap();
        assert_eq!(from_go(&go_prompt(&p, "")), Some((Some("A 1080 × 1350 poster for the spring sale.".into()), None)));
        assert_eq!(from_go(&go_prompt(&p, "in blue")), Some((Some("A 1080 × 1350 poster for the spring sale.".into()), Some("in blue".into()))));
        assert_eq!(from_go(GO), Some((None, None)));
        assert_eq!(from_go(&format!("{GO}\n\nAlso: larger")), Some((None, Some("larger".into()))));
        assert_eq!(from_go("Yes, go ahead"), None);
        assert_eq!(from_go(&format!("{GO} But first tell me why.")), None);
    }

    #[test]
    fn a_coordinator_that_talks() {
        assert!(is_talk("A poster fits that best, because it is one message."));
        assert!(is_talk(ANSWER));
        // A proposal wins over a JSON example in the words.
        assert!(is_talk(&format!("Like this:\n```json\n{{\"a\": 1}}\n```\n{ANSWER}")));
        assert!(!is_talk("```json\n{\"steps\": []}\n```"));
        assert!(!is_talk("{\"steps\": [{\"id\": \"a\"}]}"));
        assert!(!is_talk("  "));
    }
}
