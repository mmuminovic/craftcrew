//! `craftcrew skills check`: every app command a skill, a template or a recipe names, against the
//! command lists of the installed versions. A command that was renamed or never existed stays in
//! a text for as long as nobody looks; this looks.
//!
//! What counts as a command name: the id a code span starts with (`` `file.export {path}` ``),
//! lowercase first, with a dot, not a file name, not a method of the control channel (`ui.…`,
//! `engine.…`) and not a field of `brand.json`; and the `command` of a recipe's app step, which
//! is checked against that step's app alone. A name in a text cannot be tied to one app for
//! certain (the text says which in words), so it is an error only when no installed app has it,
//! when it belongs to other apps than every app the skill names, or when the text names an app
//! right beside it ("VectorCraft with `file.import`", "`text.fonts` in EffectCraft") and that app
//! does not have it. Where an app it may belong to has no whole list, the finding is a note.

use std::collections::{BTreeMap, BTreeSet};

use craftcrew_proto::CraftApp;
use craftcrew_proto::skills::{CheckFinding, FindingKind};

/// The commands of one installed version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppList {
    pub app: CraftApp,
    pub version: String,
    /// Every command agents can reach is in it (not a list read without the window's commands).
    pub whole: bool,
    pub ids: BTreeSet<String>,
    /// The channel methods the app has besides its commands (`app.open`, `app.save`).
    pub methods: Vec<String>,
}

impl AppList {
    fn has(&self, id: &str) -> bool {
        self.ids.contains(id) || self.methods.iter().any(|m| m == id)
    }

    /// Whether it has a command that starts with `space` and a dot.
    fn has_space(&self, space: &str) -> bool {
        let prefix = format!("{space}.");
        self.ids.range(prefix.clone()..).next().is_some_and(|id| id.starts_with(&prefix))
    }
}

/// One file to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
    /// What it is part of: `skill promo-video`, `template print-event-poster`, `recipe raw-to-pdf`.
    /// The files of one group name its apps together.
    pub group: String,
    /// As a finding shows it.
    pub file: String,
    pub text: String,
    /// A recipe (TOML): the `command` of its app steps is read too.
    pub recipe: bool,
    /// Apps the group is for, besides the ones its text names.
    pub apps: Vec<CraftApp>,
}

/// What the check found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checked {
    pub findings: Vec<CheckFinding>,
    /// Command names found.
    pub names: usize,
    /// The ones some list has.
    pub known: usize,
    /// The ones no list says anything of.
    pub unchecked: usize,
}

/// Last parts that make a dotted name a file's.
const EXTENSIONS: &[&str] = &[
    "md", "json", "txt", "csv", "toml", "yaml", "yml", "xml", "html", "css", "js", "py", "sh", "log", "png", "jpg", "jpeg", "gif", "webp", "svg",
    "tif", "tiff", "heic", "raw", "dng", "cr3", "exr", "tga", "ico", "icns", "pdf", "psd", "ai", "eps", "indd", "idml", "fig", "mp4", "mov", "webm",
    "mkv", "wav", "mp3", "m4a", "aac", "flac", "srt", "vtt", "ass", "ttf", "otf", "ttc", "woff", "zip", "docx", "xlsx", "pptx", "key", "aep",
    "prproj", "dxf", "dwg", "step", "stl", "obj", "glb", "gltf", "usdz", "cube", "lut", "ase", "icc", "sbs", "sbsar", "spp", "plist", "db", "lock",
    "token", "sock",
];
/// The control channel's own methods: every app has them, no list names them.
const CHANNEL: &[&str] = &["ui", "engine"];
/// Fields of `brand.json` (skill `brand-kit`), written in the skills the way commands are. A
/// test holds the list to the file's example.
const BRAND_FIELDS: &[&str] = &[
    "colors.primary",
    "colors.secondary",
    "colors.accent",
    "colors.background",
    "colors.text",
    "fonts.heading",
    "fonts.body",
    "fonts.captions",
    "logo.full_light",
    "logo.full_dark",
    "logo.mark_light",
    "logo.mark_dark",
    "tone.voice",
    "tone.means",
    "tone.rules",
    "tone.use",
    "tone.avoid",
    "tone.cta",
    "tone.samples",
    "tone.channels",
    "tone.source",
    "rules.clearspace",
    "rules.min_logo_px",
    "rules.never",
    "motion.character",
    "motion.durations_ms",
    "motion.ease",
    "motion.overshoot",
    "motion.logo",
    "motion.sound",
    "motion.source",
];

/// A command name in a text.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mention {
    line: usize,
    id: String,
    /// The app of the recipe step it is the `command` of.
    app: Option<CraftApp>,
    /// The app the text names right beside it.
    beside: Option<CraftApp>,
}

/// The app whose name `text` ends with.
fn app_at_end(text: &str) -> Option<CraftApp> {
    let lower = text.to_lowercase();
    CraftApp::ALL
        .iter()
        .copied()
        .find(|app| lower.strip_suffix(app.as_str()).is_some_and(|rest| !rest.chars().next_back().is_some_and(char::is_alphanumeric)))
}

/// The app named right before a code span: "VectorCraft `x`", "VectorCraft (`x`", "VectorCraft:
/// `x`", "VectorCraft's `x`", "VectorCraft with `x`".
fn app_before(before: &str) -> Option<CraftApp> {
    let mut rest = before.trim_end();
    rest = rest.strip_suffix('(').unwrap_or(rest).trim_end();
    for word in ["with", "has", "use", "uses", "through", "command", "commands"] {
        if let Some(cut) = rest.strip_suffix(word).filter(|cut| cut.ends_with(' ')) {
            rest = cut.trim_end();
            break;
        }
    }
    let rest = rest.trim_end_matches([':', '*']);
    app_at_end(rest.strip_suffix("'s").or_else(|| rest.strip_suffix("’s")).unwrap_or(rest))
}

/// The app named right after a code span: "`x` in EffectCraft", "`x` of FilmCraft".
fn app_after(after: &str) -> Option<CraftApp> {
    let rest = ["in ", "of ", "from "].iter().find_map(|word| after.trim_start().strip_prefix(word))?;
    let lower = rest.to_lowercase();
    CraftApp::ALL
        .iter()
        .copied()
        .find(|app| lower.strip_prefix(app.as_str()).is_some_and(|rest| !rest.chars().next().is_some_and(char::is_alphanumeric)))
}

/// The command id a code span starts with: `file.export` of `file.export {path}`.
fn leading_id(span: &str) -> Option<&str> {
    let end = span.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')).unwrap_or(span.len());
    let id = span.get(..end)?;
    let after = span.get(end..)?.chars().next();
    if !matches!(after, None | Some(' ' | '{' | '(' | ',' | ':')) {
        return None;
    }
    let mut parts = id.split('.');
    let first = parts.next()?;
    if !first.chars().next()?.is_ascii_lowercase() {
        return None;
    }
    let mut rest = 0;
    for part in parts {
        if !part.chars().next()?.is_ascii_alphabetic() {
            return None;
        }
        rest += 1;
    }
    let last = id.rsplit('.').next()?.to_ascii_lowercase();
    (rest > 0 && !EXTENSIONS.contains(&last.as_str()) && !CHANNEL.contains(&first)).then_some(id)
}

/// `value` of a TOML line `key = "value"`.
fn toml_text<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.trim().strip_prefix(key)?.trim_start().strip_prefix('=')?.trim();
    rest.strip_prefix('"')?.split('"').next()
}

/// The command names of `text`: the ones code spans start with (not in a fenced block), and for
/// a recipe the `command` of each step that has an `app`.
fn mentions(text: &str, recipe: bool) -> Vec<Mention> {
    let mut out = Vec::new();
    let mut fenced = false;
    // The commands of the recipe step being read, until its end says which app they are for.
    let mut step: (Option<CraftApp>, Vec<(usize, String)>) = (None, Vec::new());
    let flush = |step: &mut (Option<CraftApp>, Vec<(usize, String)>), out: &mut Vec<Mention>| {
        if let Some(app) = step.0 {
            out.extend(step.1.drain(..).map(|(line, id)| Mention { line, id, app: Some(app), beside: None }));
        }
        *step = (None, Vec::new());
    };
    for (n, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if recipe {
            if line.trim_start().starts_with('[') {
                flush(&mut step, &mut out);
            }
            if let Some(app) = toml_text(line, "app") {
                step.0 = app.parse().ok();
            }
            if let Some(id) = toml_text(line, "command").filter(|id| !id.is_empty() && !id.contains("{{")) {
                step.1.push((n + 1, id.to_owned()));
            }
        }
        let pieces: Vec<&str> = line.split('`').collect();
        for (i, span) in pieces.iter().enumerate() {
            // Inside a span: after an odd number of backticks, with one more to close it.
            if i % 2 == 1
                && i + 1 < pieces.len()
                && let Some(id) = leading_id(span)
            {
                let beside = pieces.get(i + 1).and_then(|after| app_after(after)).or_else(|| pieces.get(i - 1).and_then(|before| app_before(before)));
                out.push(Mention { line: n + 1, id: id.to_owned(), app: None, beside });
            }
        }
    }
    flush(&mut step, &mut out);
    out.sort_by_key(|m| m.line);
    out
}

/// The apps `text` names.
fn apps_named(text: &str) -> BTreeSet<CraftApp> {
    let lower = text.to_lowercase();
    CraftApp::ALL.iter().copied().filter(|app| lower.contains(app.as_str())).collect()
}

/// How far two words are apart, in letters changed, added or removed.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.to_lowercase().chars().collect(), b.to_lowercase().chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut last = row.first().copied().unwrap_or(0);
        if let Some(first) = row.first_mut() {
            *first = i + 1;
        }
        for (j, y) in b.iter().enumerate() {
            let above = row.get(j + 1).copied().unwrap_or(0);
            let left = row.get(j).copied().unwrap_or(0);
            let value = if x == y { last } else { 1 + last.min(above).min(left) };
            last = above;
            if let Some(cell) = row.get_mut(j + 1) {
                *cell = value;
            }
        }
    }
    row.last().copied().unwrap_or(0)
}

/// The commands of `list` nearest `id`: the same first part, and a rest that is close to its
/// rest, holds it (or the other way around) or starts with the same five letters. At most two.
fn nearest<'a>(id: &str, list: &'a AppList) -> Vec<&'a str> {
    let Some((space, rest)) = id.split_once('.') else { return Vec::new() };
    let prefix = format!("{space}.");
    let lower = rest.to_lowercase();
    let mut close: Vec<(usize, &str)> = list
        .ids
        .range(prefix.clone()..)
        .take_while(|other| other.starts_with(&prefix))
        .filter_map(|other| {
            let theirs = other.get(prefix.len()..)?;
            let far = distance(rest, theirs);
            let other_lower = theirs.to_lowercase();
            let within = theirs.len() >= 4 && lower.contains(&other_lower) || rest.len() >= 4 && other_lower.contains(&lower);
            let same_start = lower.chars().zip(other_lower.chars()).take_while(|(a, b)| a == b).count() >= 5;
            (far <= (rest.len() / 3).max(2) || within || same_start).then_some((far, other.as_str()))
        })
        .collect();
    close.sort();
    close.into_iter().take(2).map(|(_, id)| id).collect()
}

/// " (PhotoCraft has `file.place`)": the nearest commands of the first of `lists` that has any.
fn near(id: &str, lists: &[&AppList]) -> String {
    lists
        .iter()
        .find_map(|list| {
            let ids = nearest(id, list);
            (!ids.is_empty()).then(|| {
                let ids: Vec<String> = ids.iter().map(|i| format!("`{i}`")).collect();
                format!(" ({} has {})", list.app.display_name(), ids.join(" and "))
            })
        })
        .unwrap_or_default()
}

fn names(apps: impl IntoIterator<Item = CraftApp>) -> String {
    apps.into_iter().map(CraftApp::display_name).collect::<Vec<_>>().join(", ")
}

/// `fonts.heading`, `fonts.captions.apps.filmcraft`, `rules.min_logo_px`: a place in `brand.json`.
fn is_brand_field(id: &str) -> bool {
    BRAND_FIELDS.iter().any(|field| id == *field || id.strip_prefix(field).is_some_and(|rest| rest.starts_with('.')))
}

/// What a name turned out to be.
enum Verdict {
    Known,
    Unchecked,
    /// Not a command at all (a field of `brand.json`).
    NotACommand,
    Finding(FindingKind, bool, String),
}

fn judge(m: &Mention, what: &str, named: &BTreeSet<CraftApp>, lists: &[AppList]) -> Verdict {
    let id = m.id.as_str();
    let list_of = |app: CraftApp| lists.iter().find(|l| l.app == app);
    // A recipe's app step: its app is the one that must have the command.
    if let Some(app) = m.app {
        let Some(list) = list_of(app) else { return Verdict::Unchecked };
        if list.has(id) {
            return Verdict::Known;
        }
        let mut text = format!("`{id}` is not a command of {} {}{}", app.display_name(), list.version, near(id, &[list]));
        if !list.whole {
            text.push_str(" (not certain: its list was read without its window)");
        }
        return Verdict::Finding(FindingKind::NotInApp, list.whole, text);
    }
    let have: Vec<&AppList> = lists.iter().filter(|l| l.has(id)).collect();
    let all_listed = !named.is_empty() && named.iter().all(|app| list_of(*app).is_some());
    // Named with an app that does not have it, though others do.
    if let Some(list) = m.beside.and_then(list_of).filter(|list| !have.is_empty() && !list.has(id)) {
        let mut text = format!(
            "`{id}` is not a command of {} {}, the app it is named with{}; it is one of {}",
            list.app.display_name(),
            list.version,
            near(id, &[list]),
            names(have.iter().map(|l| l.app))
        );
        if !list.whole {
            text.push_str(" (not certain: its list was read without its window)");
        }
        return Verdict::Finding(FindingKind::NotInApp, list.whole, text);
    }
    if !have.is_empty() {
        if all_listed && !have.iter().any(|l| named.contains(&l.app)) {
            let theirs: Vec<&AppList> = named.iter().filter_map(|app| list_of(*app)).collect();
            let text = format!(
                "`{id}` is a command of {}, but of none of the apps this {what} names ({}){}",
                names(have.iter().map(|l| l.app)),
                names(named.iter().copied()),
                near(id, &theirs)
            );
            return Verdict::Finding(FindingKind::OtherApps, true, text);
        }
        return Verdict::Known;
    }
    if is_brand_field(id) {
        return Verdict::NotACommand;
    }
    let space = id.split('.').next().unwrap_or(id);
    if !lists.iter().any(|l| l.has_space(space)) {
        return Verdict::Unchecked;
    }
    // Whose it may still be: an app the text names that has no list, or one whose list was read
    // without its window and has commands that start the same.
    let mut unsure: Vec<String> = Vec::new();
    if named.is_empty() {
        unsure.push(format!("the {what} names no app"));
    }
    for app in named {
        match list_of(*app) {
            None => unsure.push(format!("{} has no command list here", app.display_name())),
            Some(list) if !list.whole && list.has_space(space) => unsure.push(format!("{}'s list was read without its window", app.display_name())),
            Some(_) => {}
        }
    }
    // The nearest commands: of the apps it names first.
    let mut order: Vec<&AppList> = named.iter().filter_map(|app| list_of(*app)).collect();
    order.extend(lists.iter().filter(|l| !named.contains(&l.app)));
    let mut text = format!("`{id}` is not a command of any installed app{}", near(id, &order));
    if !unsure.is_empty() {
        text.push_str(&format!(" (not certain: {})", unsure.join("; ")));
    }
    Verdict::Finding(FindingKind::Unknown, unsure.is_empty(), text)
}

/// Every command name of `docs` against `lists`.
pub fn check(docs: &[Doc], lists: &[AppList]) -> Checked {
    // The apps of a group: the ones any of its files names, and the ones it is for.
    let mut named: BTreeMap<&str, BTreeSet<CraftApp>> = BTreeMap::new();
    for doc in docs {
        let apps = named.entry(doc.group.as_str()).or_default();
        apps.extend(doc.apps.iter().copied());
        apps.extend(apps_named(&doc.text));
    }
    let none = BTreeSet::new();
    let mut out = Checked::default();
    for doc in docs {
        let apps = named.get(doc.group.as_str()).unwrap_or(&none);
        let what = doc.group.split(' ').next().unwrap_or("text");
        for m in mentions(&doc.text, doc.recipe) {
            match judge(&m, what, apps, lists) {
                Verdict::NotACommand => continue,
                Verdict::Known => out.known += 1,
                Verdict::Unchecked => out.unchecked += 1,
                Verdict::Finding(kind, certain, text) => {
                    out.findings.push(CheckFinding {
                        group: doc.group.clone(),
                        file: doc.file.clone(),
                        line: m.line,
                        command: m.id.clone(),
                        kind,
                        certain,
                        text,
                    });
                }
            }
            out.names += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(app: CraftApp, whole: bool, ids: &[&str]) -> AppList {
        let methods = if app == CraftApp::PhotoCraft { vec!["app.open".to_owned(), "app.save".to_owned()] } else { Vec::new() };
        AppList { app, version: "1.2.0".into(), whole, ids: ids.iter().map(|i| (*i).to_owned()).collect(), methods }
    }

    fn doc(group: &str, file: &str, text: &str) -> Doc {
        Doc { group: group.into(), file: file.into(), text: text.into(), recipe: file.ends_with(".toml"), apps: Vec::new() }
    }

    fn lists() -> Vec<AppList> {
        vec![
            list(CraftApp::PhotoCraft, true, &["file.new", "file.open", "file.place", "file.placeLinked", "layer.copyToDocument", "edit.transform"]),
            list(CraftApp::FilmCraft, true, &["file.import", "timeline.place", "fonts.list", "colors.list"]),
            list(CraftApp::TextureCraft, false, &["viewport.frame", "file.open"]),
        ]
    }

    #[test]
    fn a_command_span_starts_with_its_id() {
        assert_eq!(leading_id("file.export {path}"), Some("file.export"));
        assert_eq!(leading_id("graphics.fonts.used"), Some("graphics.fonts.used"));
        assert_eq!(leading_id("essentialSound.set"), Some("essentialSound.set"));
        for not in [
            "brand.json",
            "script.md",
            "SOURCES.md",
            "og.JPG",
            "ui.screenshot",
            "engine.execute",
            "file.export*",
            "a.b/c",
            "x.y=1",
            "{{steps.x.files}}",
            "app_call",
            "0.9.0",
            "v1.2",
            "craftcrew config set skills.sources",
            "file.",
            ".claude",
            "Info.plist",
        ] {
            assert_eq!(leading_id(not), None, "{not}");
        }
    }

    #[test]
    fn a_name_no_installed_app_has_is_found_with_its_file_and_line() {
        let text = "# Place\n\nIn PhotoCraft: `file.open`, then `file.placeEmbedded {path}` and `edit.transform`.\n\
                    Fonts from `brand.json` (`fonts.heading`, `colors.text`, `fonts.captions.apps.filmcraft`); look with `ui.render {width}`.\n\
                    ```\n`file.nothing` in a block is an example\n```\nSave with `app.save` and `detail.sharpen`.\n";
        let checked = check(&[doc("skill place", "skills/place/SKILL.md", text)], &lists());
        assert_eq!(checked.findings.len(), 1, "{:#?}", checked.findings);
        let f = &checked.findings[0];
        assert_eq!(
            (f.file.as_str(), f.line, f.command.as_str(), f.kind, f.certain),
            ("skills/place/SKILL.md", 3, "file.placeEmbedded", FindingKind::Unknown, true)
        );
        assert_eq!(f.text, "`file.placeEmbedded` is not a command of any installed app (PhotoCraft has `file.placeLinked` and `file.place`)");
        // `file.open`, `edit.transform` and the method `app.save` are there; `detail.sharpen` is of no list.
        assert_eq!((checked.names, checked.known, checked.unchecked), (5, 3, 1));
    }

    #[test]
    fn what_cannot_be_decided_is_a_note() {
        // FigCraft is named and has no list: the name may be its command.
        let fig = check(&[doc("skill a", "a.md", "FigCraft or PhotoCraft: `file.exportFrames`.")], &lists());
        assert_eq!(fig.findings.len(), 1);
        assert!(!fig.findings[0].certain);
        assert_eq!(
            fig.findings[0].text,
            "`file.exportFrames` is not a command of any installed app (not certain: FigCraft has no command list here)"
        );
        // A list read without the window, with commands that start the same.
        let window = check(&[doc("skill b", "b.md", "TextureCraft: `viewport.screenshot` in the window.")], &lists());
        assert_eq!(
            window.findings[0].text,
            "`viewport.screenshot` is not a command of any installed app (not certain: TextureCraft's list was read without its window)"
        );
        assert!(!window.findings[0].certain);
        // No app named at all.
        let nobody = check(&[doc("template t", "t.md", "Then `timeline.plaec`.")], &lists());
        assert!(
            nobody.findings[0].text.ends_with("(FilmCraft has `timeline.place`) (not certain: the template names no app)"),
            "{}",
            nobody.findings[0].text
        );
        // The apps of a group are the ones any of its files names.
        let both = [doc("skill c", "skills/c/SKILL.md", "For FilmCraft."), doc("skill c", "skills/c/reference.md", "`timeline.plaec`")];
        let found = check(&both, &lists());
        assert!(found.findings[0].certain && found.findings[0].file == "skills/c/reference.md" && found.findings[0].line == 1);
    }

    #[test]
    fn a_command_of_other_apps_than_the_ones_named() {
        let text = "Work in PhotoCraft.\n\nBring it in with `file.import`, then `file.open`.";
        let checked = check(&[doc("skill d", "d.md", text)], &lists());
        assert_eq!(checked.findings.len(), 1);
        let f = &checked.findings[0];
        assert_eq!((f.line, f.kind, f.certain), (3, FindingKind::OtherApps, true));
        assert_eq!(f.text, "`file.import` is a command of FilmCraft, but of none of the apps this skill names (PhotoCraft)");
        // Named, or for it: fine.
        assert!(check(&[doc("skill d", "d.md", &format!("{text} Cut in FilmCraft."))], &lists()).findings.is_empty());
        let mut for_film = doc("skill d", "d.md", text);
        for_film.apps = vec![CraftApp::FilmCraft];
        assert!(check(&[for_film], &lists()).findings.is_empty());
        // An app it names has no list: the command may be that one's too.
        assert!(check(&[doc("skill d", "d.md", &format!("{text} Or FigCraft."))], &lists()).findings.is_empty());
    }

    #[test]
    fn a_command_named_right_beside_an_app_that_does_not_have_it() {
        let found = |text: &str| check(&[doc("skill e", "e.md", text)], &lists()).findings;
        let with = found("Cut in FilmCraft. Place it in PhotoCraft with `file.import` when it is one piece.");
        assert_eq!(with.len(), 1);
        assert_eq!((with[0].kind, with[0].certain), (FindingKind::NotInApp, true));
        assert_eq!(with[0].text, "`file.import` is not a command of PhotoCraft 1.2.0, the app it is named with; it is one of FilmCraft");
        for text in [
            "PhotoCraft (`timeline.place {at}`) and FilmCraft.",
            "**PhotoCraft:** `timeline.place`, FilmCraft.",
            "FilmCraft. Then `timeline.place` in PhotoCraft.",
        ] {
            assert_eq!(found(text).len(), 1, "{text}");
        }
        // The app after the span counts before the one in front; an app further away is not "beside".
        for text in [
            "PhotoCraft: `timeline.place` in FilmCraft.",
            "In PhotoCraft the layer, then `timeline.place` (FilmCraft).",
            "`file.open` in PhotoCraft, `timeline.place` and FilmCraft.",
            "FilmCraft `timeline.place`, PhotoCraft `file.open`.",
        ] {
            assert!(found(text).is_empty(), "{text}");
        }
        assert_eq!(
            (app_before("in VectorCraft's "), app_before("NotPhotoCraft "), app_after(" in filmcraft.")),
            (Some(CraftApp::VectorCraft), None, Some(CraftApp::FilmCraft))
        );
    }

    #[test]
    fn a_recipes_app_step_is_checked_against_its_app() {
        let recipe = "name = \"x\"\n\n[[steps]]\nid = \"new\"\nkind = \"app\"\ncommand = \"file.nwe\"\napp = \"photocraft\"\n\n[[steps]]\nid = \"cut\"\nkind = \"app\"\n\
                      app = \"filmcraft\"\ncommand = \"file.import\"\nparams = { path = \"{{vars.in}}\" }\n\n[[steps]]\nid = \"draw\"\nkind = \"app\"\napp = \"cadcraft\"\n\
                      command = \"line\"\n\n[[steps]]\nid = \"look\"\nkind = \"agent\"\napps = [\"photocraft\"]\nprompt = \"\"\"\nUse `file.open` and `file.opne`.\"\"\"\n";
        let checked = check(&[doc("recipe x", "recipes/x.toml", recipe)], &lists());
        let found: Vec<(usize, &str, FindingKind, bool)> = checked.findings.iter().map(|f| (f.line, f.command.as_str(), f.kind, f.certain)).collect();
        // CADCraft has no list here, so its step is not checked and the prompt's name is a note.
        assert_eq!(found, [(6, "file.nwe", FindingKind::NotInApp, true), (27, "file.opne", FindingKind::Unknown, false)]);
        assert_eq!(checked.findings[0].text, "`file.nwe` is not a command of PhotoCraft 1.2.0 (PhotoCraft has `file.new`)");
        assert_eq!((checked.names, checked.known, checked.unchecked), (5, 2, 1));
        // The command of a step is its app's: FilmCraft's `file.import` in a PhotoCraft step is wrong.
        let wrong = "[[steps]]\nid = \"a\"\nkind = \"app\"\napp = \"photocraft\"\ncommand = \"file.import\"\n";
        assert_eq!(check(&[doc("recipe y", "y.toml", wrong)], &lists()).findings[0].kind, FindingKind::NotInApp);
    }

    /// The fields of `brand.json` are the ones its skill shows: a new block there is added here,
    /// or its fields are taken for commands that do not exist.
    #[test]
    fn the_fields_of_the_brand_file_are_the_ones_its_skill_shows() {
        let (_, files) = crate::skills::BUILTIN.iter().find(|(name, _)| *name == "brand-kit").unwrap();
        let (_, reference) = files.iter().find(|(path, _)| *path == "reference.md").unwrap();
        let example = reference.split("```json\n").nth(1).and_then(|rest| rest.split("\n```").next()).unwrap();
        let brand: serde_json::Value = serde_json::from_str(example).unwrap();
        let mut seen = 0;
        for (block, value) in brand.as_object().unwrap() {
            for field in value.as_object().map(|o| o.keys().collect::<Vec<_>>()).unwrap_or_default() {
                assert!(is_brand_field(&format!("{block}.{field}")), "{block}.{field} is not in BRAND_FIELDS");
                seen += 1;
            }
        }
        assert_eq!(seen, BRAND_FIELDS.len(), "BRAND_FIELDS names a field the example does not have");
        assert!(is_brand_field("fonts.captions.apps.filmcraft") && !is_brand_field("fonts.list") && !is_brand_field("motion.sketch"));
    }

    #[test]
    fn near_names_are_few_and_close() {
        let l = list(CraftApp::PhotoCraft, true, &["file.new", "file.newFromClipboard", "file.open", "file.close", "layer.new"]);
        assert_eq!(nearest("file.nwe", &l), ["file.new"]);
        assert_eq!(nearest("file.newFromClip", &l), ["file.newFromClipboard"]);
        assert!(nearest("file.exportEverything", &l).is_empty());
        assert!(nearest("nodot", &l).is_empty());
        assert_eq!((distance("place", "plaec"), distance("", "abc"), distance("New", "new")), (2, 3, 0));
    }
}
