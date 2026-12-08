//! Work in phases ("Plan first"): for a big request a session's agent first writes a plan of the
//! whole job (`plan.md`) without touching the apps, the user approves, corrects or declines it, and
//! then the phases run one by one. Each phase ends with a report and waits for Approve / Improve /
//! Decline. Both documents are Markdown for people with one fenced JSON block for the machine, so
//! the daemon, the desktop app and the CLI read them the same way.
//!
//! The plan holds one [`PLAN_FENCE`] block:
//!
//! ````text
//! ```craftcrew-plan
//! {"brief": "A 30-second promo video for the new running shoe, for Reels and TikTok.",
//!  "phases": [
//!    {"id": "brief", "title": "Creative brief", "deliverable": "brief.md: hook, message, tone, shot list",
//!     "review": "Read the hook and the shot list", "done": ["One hook", "6 to 8 shots"],
//!     "apps": ["wordcraft"], "preview": "brief.md"},
//!    {"id": "material", "title": "Key frames", "deliverable": "One still per shot",
//!     "review": "Look at the contact sheet", "done": ["Every shot has a still"],
//!     "apps": ["photocraft"], "preview": "contact-sheet.png"},
//!    {"id": "voice", "title": "Voice-over", "deliverable": "voice.wav from the brief's script",
//!     "review": "Listen to it", "done": ["Under 30 seconds"], "apps": ["soundcraft"], "needs": ["brief"]},
//!    {"id": "preview", "title": "Rough cut", "deliverable": "preview.mp4, low resolution",
//!     "review": "Watch the cut", "done": ["Pictures follow the voice"], "apps": ["filmcraft"],
//!     "needs": ["material", "voice"], "preview": "preview.mp4"},
//!    {"id": "finals", "title": "Final versions", "deliverable": "9:16 and 1:1 with captions",
//!     "review": "Watch both", "done": ["Both formats", "Captions readable"], "apps": ["filmcraft"]}],
//!  "missing": ["The product's logo as SVG"],
//!  "assumptions": ["English voice-over"]}
//! ```
//! ````
//!
//! An empty `needs` means "after the previous phase" (a straight line), so `material` follows
//! `brief` and `finals` follows `preview`; an empty `apps` means no app (the phase only writes). Phase
//! ids are kebab-case because they name the folder of the phase's reports (`phases/NN-<id>/`, which
//! CraftCrew writes; the results are in the apps' version folders, text in `work/`). A `preview` is
//! what the user looks at first: a picture, a clip, a sound or a document; a clip comes with a
//! poster frame (a PNG of one frame beside it, `preview.mp4` and `preview-poster.png`).
//!
//! Each phase ends with one [`REPORT_FENCE`] block (paths relative to the session's folder):
//!
//! ````text
//! ```craftcrew-phase
//! {"summary": "Six key frames, one per shot.",
//!  "done": ["Every shot has a still"], "not_done": ["Shot 4 has no product close-up yet"],
//!  "files": ["photocraft/v1/shot-1.png"], "previews": ["work/previews/phase-02/contact-sheet.png"],
//!  "notes": ["Shot 4 needs the real product photo"]}
//! ```
//! ````
//!
//! Unknown fields are ignored and missing ones are empty, so an older daemon still reads a newer
//! plan. [`parse_plan`] and [`parse_report`] read the last block of their fence, [`validate_plan`]
//! checks a plan, [`dependents`] says which phases must run again when one changes, and
//! [`plain_text_plan`] / [`plain_text_report`] print them in the terminal.

use serde::{Deserialize, Serialize};

use crate::CraftApp;

/// The plan block's info string.
pub const PLAN_FENCE: &str = "craftcrew-plan";
/// The phase report block's info string.
pub const REPORT_FENCE: &str = "craftcrew-phase";
/// Most phases in one plan (the full campaigns of the prompt templates have up to twelve).
pub const MAX_PHASES: usize = 12;
/// Fewest phases in one plan.
pub const MIN_PHASES: usize = 1;
/// Longest phase id (it is part of a folder name).
pub const MAX_ID_LEN: usize = 32;

/// The plan of the whole job.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    /// What the job is, in a sentence or two.
    pub brief: String,
    pub phases: Vec<PhaseSpec>,
    /// What the agent needs from the user and does not have (material, facts, decisions).
    pub missing: Vec<String>,
    /// What the agent assumed instead of asking.
    pub assumptions: Vec<String>,
}

/// One phase of a [`Plan`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PhaseSpec {
    /// Kebab-case, unique in the plan; names the folder `phases/NN-<id>/`.
    pub id: String,
    pub title: String,
    /// What the phase produces.
    pub deliverable: String,
    /// How the user checks it.
    pub review: String,
    /// When the phase is done: at least one criterion.
    pub done: Vec<String>,
    /// The apps the phase works in; empty: none (it only writes files).
    pub apps: Vec<CraftApp>,
    /// The earlier phases it builds on; empty: the previous phase.
    pub needs: Vec<String>,
    /// What the user looks at first (a file name), when there is one: a picture, a clip (the
    /// phase saves a poster frame beside it), a sound or a document.
    pub preview: String,
}

/// The report at the end of one phase. Paths are relative to the session's folder.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PhaseReport {
    pub summary: String,
    pub done: Vec<String>,
    /// What the phase was meant to do and did not.
    pub not_done: Vec<String>,
    pub files: Vec<String>,
    /// What the user looks at first: pictures, clips (each with its poster frame, a PNG beside
    /// it), sounds, or the document they read.
    pub previews: Vec<String>,
    pub notes: Vec<String>,
}

/// The bodies of the `fence` blocks of `text`, the last one first: an opening of exactly
/// ```` ```fence ```` up to the next ```` ``` ```` (or the end of the text, when the block is not
/// closed).
fn blocks<'a>(text: &'a str, fence: &str) -> Vec<&'a str> {
    let open = format!("```{fence}");
    text.rmatch_indices(&open)
        .filter_map(|(start, _)| {
            let body_start = start + open.len();
            let rest = text.get(body_start..)?;
            // `craftcrew-plan` must not match `craftcrew-planner`.
            if rest.chars().next().is_some_and(|c| !c.is_whitespace()) {
                return None;
            }
            Some(rest.find("```").and_then(|close| rest.get(..close)).unwrap_or(rest))
        })
        .collect()
}

/// Whether `text` has a `fence` block at all (valid or not).
pub fn has_block(text: &str, fence: &str) -> bool {
    !blocks(text, fence).is_empty()
}

/// The last `fence` block of `text` that is the JSON asked for. An agent that names the fence
/// again after its block ("the ```craftcrew-plan block above") does not hide the block; when none
/// reads, the error is the last one's.
fn block_json<T: for<'de> Deserialize<'de>>(text: &str, fence: &str) -> Result<T, String> {
    let mut first_error = None;
    for body in blocks(text, fence) {
        match serde_json::from_str(body.trim()) {
            Ok(value) => return Ok(value),
            Err(e) => {
                first_error.get_or_insert_with(|| format!("the ```{fence} block is not valid JSON: {e}"));
            }
        }
    }
    Err(first_error.unwrap_or_else(|| format!("no ```{fence} block found")))
}

fn clean(s: &mut String) {
    let trimmed = s.trim();
    if trimmed.len() != s.len() {
        *s = trimmed.to_owned();
    }
}

fn clean_list(list: &mut Vec<String>) {
    list.iter_mut().for_each(clean);
    list.retain(|s| !s.is_empty());
}

/// The plan in the last [`PLAN_FENCE`] block of `text`, with its text trimmed and empty list
/// entries left out. Not yet checked: see [`validate_plan`].
pub fn parse_plan(text: &str) -> Result<Plan, String> {
    let mut plan: Plan = block_json(text, PLAN_FENCE)?;
    clean(&mut plan.brief);
    clean_list(&mut plan.missing);
    clean_list(&mut plan.assumptions);
    for phase in &mut plan.phases {
        clean(&mut phase.id);
        clean(&mut phase.title);
        clean(&mut phase.deliverable);
        clean(&mut phase.review);
        clean(&mut phase.preview);
        clean_list(&mut phase.done);
        clean_list(&mut phase.needs);
        let mut apps = Vec::new();
        for app in phase.apps.drain(..) {
            if !apps.contains(&app) {
                apps.push(app);
            }
        }
        phase.apps = apps;
    }
    Ok(plan)
}

/// The report in the last [`REPORT_FENCE`] block of `text`, with its text trimmed and empty list
/// entries left out.
pub fn parse_report(text: &str) -> Result<PhaseReport, String> {
    let mut report: PhaseReport = block_json(text, REPORT_FENCE)?;
    clean(&mut report.summary);
    for list in [&mut report.done, &mut report.not_done, &mut report.files, &mut report.previews, &mut report.notes] {
        clean_list(list);
    }
    Ok(report)
}

/// Whether `id` can name a phase: `[a-z0-9-]`, 1 to [`MAX_ID_LEN`] characters, no `-` at either end.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_LEN
        && !id.starts_with('-')
        && !id.ends_with('-')
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Checks `plan`: [`MIN_PHASES`] to [`MAX_PHASES`] phases, each with a unique kebab-case id, a
/// title, a deliverable, a review and at least one `done` criterion, apps only from `allowed`, and
/// `needs` only on earlier phases (so there are no cycles). The error names the phase and the field.
pub fn validate_plan(plan: &Plan, allowed: &[CraftApp]) -> Result<(), String> {
    let count = plan.phases.len();
    if !(MIN_PHASES..=MAX_PHASES).contains(&count) {
        return Err(format!("the plan has {count} phases; it needs {MIN_PHASES} to {MAX_PHASES}"));
    }
    for (i, phase) in plan.phases.iter().enumerate() {
        let id = phase.id.trim();
        if id.is_empty() {
            return Err(format!("phase {}: id is empty", i + 1));
        }
        if !is_valid_id(id) {
            return Err(format!(
                "phase {}: id `{id}` must be kebab-case (lowercase letters, digits and `-`, at most {MAX_ID_LEN} characters)",
                i + 1
            ));
        }
        let earlier = plan.phases.get(..i).unwrap_or_default();
        if earlier.iter().any(|p| p.id.trim() == id) {
            return Err(format!("phase `{id}`: id is used by an earlier phase too"));
        }
        for (field, value) in [("title", &phase.title), ("deliverable", &phase.deliverable), ("review", &phase.review)] {
            if value.trim().is_empty() {
                return Err(format!("phase `{id}`: {field} is empty"));
            }
        }
        if phase.done.iter().all(|d| d.trim().is_empty()) {
            return Err(format!("phase `{id}`: done needs at least one criterion"));
        }
        if let Some(app) = phase.apps.iter().find(|a| !allowed.contains(a)) {
            let allowed = if allowed.is_empty() { "none".to_owned() } else { allowed.iter().map(|a| a.as_str()).collect::<Vec<_>>().join(", ") };
            return Err(format!("phase `{id}`: apps `{app}` is not one of the session's apps ({allowed})"));
        }
        for need in phase.needs.iter().map(|n| n.trim()) {
            if need == id {
                return Err(format!("phase `{id}`: needs itself"));
            }
            if earlier.iter().any(|p| p.id.trim() == need) {
                continue;
            }
            let later = plan.phases.get(i + 1..).unwrap_or_default();
            return Err(if later.iter().any(|p| p.id.trim() == need) {
                format!("phase `{id}`: needs `{need}`, which comes later")
            } else {
                format!("phase `{id}`: needs `{need}`, which is not in the plan")
            });
        }
    }
    Ok(())
}

/// The phases the phase at `index` builds on: its `needs`, or the previous phase when that is empty.
fn needs_at(plan: &Plan, index: usize) -> Vec<&str> {
    let Some(phase) = plan.phases.get(index) else {
        return Vec::new();
    };
    if phase.needs.is_empty() {
        index.checked_sub(1).and_then(|prev| plan.phases.get(prev)).map(|p| vec![p.id.as_str()]).unwrap_or_default()
    } else {
        phase.needs.iter().map(String::as_str).collect()
    }
}

/// The ids of the phases the phase `id` builds on directly: its `needs`, or the previous phase
/// when that is empty (none for the first phase or an unknown id).
pub fn needs_of(plan: &Plan, id: &str) -> Vec<String> {
    plan.phases.iter().position(|p| p.id == id).map(|i| needs_at(plan, i).into_iter().map(str::to_owned).collect()).unwrap_or_default()
}

/// Every phase that builds on `id`, directly or through others, in the plan's order (without `id`
/// itself): what must run again when the phase `id` is improved or declined.
pub fn dependents(plan: &Plan, id: &str) -> Vec<String> {
    if !plan.phases.iter().any(|p| p.id == id) {
        return Vec::new();
    }
    let mut affected = vec![id];
    // A valid plan needs one pass (needs point back); repeating until nothing changes also copes
    // with an unchecked one.
    loop {
        let before = affected.len();
        for (i, phase) in plan.phases.iter().enumerate() {
            if !affected.contains(&phase.id.as_str()) && needs_at(plan, i).iter().any(|n| affected.contains(n)) {
                affected.push(phase.id.as_str());
            }
        }
        if affected.len() == before {
            break;
        }
    }
    plan.phases.iter().filter(|p| p.id != id && affected.contains(&p.id.as_str())).map(|p| p.id.clone()).collect()
}

fn push_list(out: &mut String, heading: &str, items: &[String]) {
    if items.is_empty() {
        return;
    }
    out.push_str(&format!("\n{heading}:\n"));
    for item in items {
        out.push_str(&format!("- {item}\n"));
    }
}

/// The plan as plain text, for the terminal.
pub fn plain_text_plan(plan: &Plan) -> String {
    let mut out = String::new();
    if !plan.brief.is_empty() {
        out.push_str(&format!("Plan: {}\n", plan.brief));
    }
    for (i, phase) in plan.phases.iter().enumerate() {
        out.push_str(&format!("\n{}. {} ({})\n", i + 1, phase.title, phase.id));
        out.push_str(&format!("   Deliverable: {}\n", phase.deliverable));
        out.push_str(&format!("   Review: {}\n", phase.review));
        if !phase.done.is_empty() {
            out.push_str("   Done when:\n");
            for d in &phase.done {
                out.push_str(&format!("   - {d}\n"));
            }
        }
        let apps = if phase.apps.is_empty() {
            "none (it only writes)".to_owned()
        } else {
            phase.apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", ")
        };
        out.push_str(&format!("   Apps: {apps}\n"));
        let needs = needs_at(plan, i);
        if !needs.is_empty() {
            out.push_str(&format!("   After: {}\n", needs.join(", ")));
        }
        if !phase.preview.is_empty() {
            out.push_str(&format!("   Preview: {}\n", phase.preview));
        }
    }
    push_list(&mut out, "Missing", &plan.missing);
    push_list(&mut out, "Assumptions", &plan.assumptions);
    out
}

/// A phase report as plain text, for the terminal. "Not done" is always shown, so nothing left out
/// goes unnoticed.
pub fn plain_text_report(report: &PhaseReport) -> String {
    let mut out = String::new();
    if !report.summary.is_empty() {
        out.push_str(&report.summary);
        out.push('\n');
    }
    push_list(&mut out, "Done", &report.done);
    if report.not_done.is_empty() {
        out.push_str("\nNot done: nothing\n");
    } else {
        push_list(&mut out, "Not done", &report.not_done);
    }
    push_list(&mut out, "Files", &report.files);
    push_list(&mut out, "Previews", &report.previews);
    push_list(&mut out, "Notes", &report.notes);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = r#"Here is the plan.

```craftcrew-plan
{"brief": " A promo video. ",
 "phases": [
   {"id": "brief", "title": "Creative brief", "deliverable": "brief.md", "review": "Read it", "done": ["One hook", " "],
    "apps": ["wordcraft"], "preview": "brief.md", "future_field": 3},
   {"id": "material", "title": "Key frames", "deliverable": "Stills", "review": "Look", "done": ["Every shot"], "apps": ["photocraft"]},
   {"id": "voice", "title": "Voice-over", "deliverable": "voice.wav", "review": "Listen", "done": ["Under 30 s"], "needs": ["brief"]},
   {"id": "preview", "title": "Rough cut", "deliverable": "preview.mp4", "review": "Watch", "done": ["Synced"],
    "apps": ["filmcraft"], "needs": ["material", "voice"]},
   {"id": "finals", "title": "Final versions", "deliverable": "9:16 and 1:1", "review": "Watch both", "done": ["Both formats"],
    "apps": ["filmcraft"]}],
 "missing": ["The logo"], "assumptions": ["English voice-over"]}
```
"#;

    const APPS: &[CraftApp] = &[CraftApp::WordCraft, CraftApp::PhotoCraft, CraftApp::FilmCraft];

    fn plan() -> Plan {
        parse_plan(PLAN).unwrap()
    }

    fn rejected(edit: impl FnOnce(&mut Plan)) -> String {
        let mut p = plan();
        edit(&mut p);
        validate_plan(&p, APPS).unwrap_err()
    }

    #[test]
    fn a_plan_is_read_trimmed_and_valid() {
        let p = plan();
        assert_eq!(p.brief, "A promo video.");
        assert_eq!(p.phases.len(), 5);
        assert_eq!(p.phases[0].done, ["One hook"], "blank criteria are left out");
        assert_eq!(p.phases[0].apps, [CraftApp::WordCraft]);
        assert!(p.phases[2].apps.is_empty());
        assert_eq!(p.phases[3].needs, ["material", "voice"]);
        assert_eq!(p.missing, ["The logo"]);
        assert_eq!(validate_plan(&p, APPS), Ok(()));
    }

    #[test]
    fn the_last_block_is_read_and_missing_or_bad_blocks_are_errors() {
        let two = "```craftcrew-plan\n{\"brief\": \"old\"}\n```\nThen:\n```craftcrew-plan\n{\"brief\": \"new\"}\n```";
        assert_eq!(parse_plan(two).unwrap().brief, "new");
        // An unclosed block is read to the end; a longer info string is another fence.
        assert_eq!(parse_plan("```craftcrew-plan\n{\"brief\": \"open\"}").unwrap().brief, "open");
        let err = parse_plan("```craftcrew-planner\n{}\n```").unwrap_err();
        assert!(err.contains("no ```craftcrew-plan block"), "{err}");
        // The fence named again after the block does not hide the block.
        let named = "```craftcrew-plan\n{\"brief\": \"kept\"}\n```\nThe ```craftcrew-plan block above is the plan.";
        assert_eq!(parse_plan(named).unwrap().brief, "kept");
        assert!(has_block(named, PLAN_FENCE) && !has_block("Just words.", PLAN_FENCE) && !has_block("```craftcrew-planner\n{}\n```", PLAN_FENCE));
        let err = parse_plan("Just words.").unwrap_err();
        assert!(err.contains("no ```craftcrew-plan block"), "{err}");
        let err = parse_plan("```craftcrew-plan\nnot json\n```").unwrap_err();
        assert!(err.contains("not valid JSON"), "{err}");
        let err = parse_plan("```craftcrew-plan\n{\"phases\": [{\"id\": \"a\", \"apps\": [\"nocraft\"]}]}\n```").unwrap_err();
        assert!(err.contains("nocraft"), "{err}");
        // A report block is not a plan, and the other way round.
        assert!(parse_plan("```craftcrew-phase\n{}\n```").is_err());
        assert!(parse_report(PLAN).is_err());
        let err = parse_report("```craftcrew-phase\n{\"done\": 3}\n```").unwrap_err();
        assert!(err.contains("```craftcrew-phase block is not valid JSON"), "{err}");
    }

    #[test]
    fn phase_counts_outside_one_to_twelve_are_rejected() {
        let err = rejected(|p| p.phases.clear());
        assert!(err.contains("0 phases"), "{err}");
        let err = rejected(|p| {
            let extra: Vec<PhaseSpec> = (0..8).map(|i| PhaseSpec { id: format!("extra-{i}"), ..p.phases[1].clone() }).collect();
            p.phases.extend(extra);
        });
        assert!(err.contains("13 phases") && err.contains("1 to 12"), "{err}");
    }

    #[test]
    fn bad_ids_and_empty_fields_are_rejected() {
        assert_eq!(rejected(|p| p.phases[1].id = "brief".into()), "phase `brief`: id is used by an earlier phase too");
        assert_eq!(rejected(|p| p.phases[1].id = String::new()), "phase 2: id is empty");
        for bad in ["Voice", "voice over", "voice_over", "-voice", "voice-", "glas-č", &"a".repeat(33)] {
            let err = rejected(|p| p.phases[2].id = bad.to_owned());
            assert!(err.starts_with("phase 3: id `") && err.contains("kebab-case"), "{bad}: {err}");
        }
        assert!(is_valid_id("phase-2") && is_valid_id(&"a".repeat(32)));
        assert_eq!(rejected(|p| p.phases[0].title = " ".into()), "phase `brief`: title is empty");
        assert_eq!(rejected(|p| p.phases[1].deliverable.clear()), "phase `material`: deliverable is empty");
        assert_eq!(rejected(|p| p.phases[4].review.clear()), "phase `finals`: review is empty");
        assert_eq!(rejected(|p| p.phases[2].done = vec![" ".into()]), "phase `voice`: done needs at least one criterion");
    }

    #[test]
    fn apps_outside_the_session_are_rejected() {
        let p = plan();
        let err = validate_plan(&p, &[CraftApp::WordCraft, CraftApp::PhotoCraft]).unwrap_err();
        assert_eq!(err, "phase `preview`: apps `filmcraft` is not one of the session's apps (wordcraft, photocraft)");
        let err = validate_plan(&p, &[]).unwrap_err();
        assert!(err.contains("(none)"), "{err}");
    }

    #[test]
    fn needs_only_point_back() {
        assert_eq!(rejected(|p| p.phases[2].needs = vec!["preview".into()]), "phase `voice`: needs `preview`, which comes later");
        assert_eq!(rejected(|p| p.phases[2].needs = vec!["voice".into()]), "phase `voice`: needs itself");
        assert_eq!(rejected(|p| p.phases[2].needs = vec!["music".into()]), "phase `voice`: needs `music`, which is not in the plan");
    }

    #[test]
    fn dependents_follow_needs_and_the_straight_line() {
        let p = plan();
        // material follows brief (empty needs), voice needs brief, preview both, finals follows preview.
        assert_eq!(dependents(&p, "brief"), ["material", "voice", "preview", "finals"]);
        assert_eq!(dependents(&p, "material"), ["preview", "finals"]);
        assert_eq!(dependents(&p, "voice"), ["preview", "finals"]);
        assert_eq!(dependents(&p, "finals"), Vec::<String>::new());
        assert_eq!(dependents(&p, "nothing"), Vec::<String>::new());
        assert_eq!(needs_of(&p, "material"), ["brief"]);
        assert_eq!(needs_of(&p, "brief"), Vec::<String>::new());
        assert_eq!(needs_of(&p, "preview"), ["material", "voice"]);
        // Voice names its needs (brief only), so changing material leaves it alone.
        assert!(!dependents(&p, "material").contains(&"voice".to_owned()));
    }

    #[test]
    fn plain_text_plan_reads_well() {
        let text = plain_text_plan(&plan());
        assert!(text.starts_with("Plan: A promo video.\n"), "{text}");
        assert!(
            text.contains("\n1. Creative brief (brief)\n   Deliverable: brief.md\n   Review: Read it\n   Done when:\n   - One hook\n   Apps: WordCraft\n   Preview: brief.md\n"),
            "{text}"
        );
        assert!(text.contains("3. Voice-over (voice)\n") && text.contains("   Apps: none (it only writes)\n   After: brief\n"), "{text}");
        assert!(text.contains("   After: material, voice\n"), "{text}");
        assert!(text.ends_with("\nMissing:\n- The logo\n\nAssumptions:\n- English voice-over\n"), "{text}");
    }

    #[test]
    fn a_report_is_read_and_printed() {
        let answer = "Done with the key frames.\n\n```craftcrew-phase\n{\"summary\": \"Six key frames.\", \"done\": [\"Every shot\"], \
            \"not_done\": [\"Shot 4 close-up\"], \"files\": [\"phases/02-material/shot-1.png\", \"\"], \
            \"previews\": [\"phases/02-material/sheet.png\"], \"extra\": true}\n```";
        let r = parse_report(answer).unwrap();
        assert_eq!(r.files, ["phases/02-material/shot-1.png"]);
        assert!(r.notes.is_empty());
        let text = plain_text_report(&r);
        assert_eq!(
            text,
            "Six key frames.\n\nDone:\n- Every shot\n\nNot done:\n- Shot 4 close-up\n\nFiles:\n- phases/02-material/shot-1.png\n\nPreviews:\n- phases/02-material/sheet.png\n"
        );
        let empty = plain_text_report(&parse_report("```craftcrew-phase\n{\"summary\": \"All of it.\"}\n```").unwrap());
        assert_eq!(empty, "All of it.\n\nNot done: nothing\n");
    }
}
