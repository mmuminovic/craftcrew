//! What one version of an app can do: its `engine.commands`, read from the app when CraftCrew
//! connects, with every command classified as reading, modifying or risky for the permission
//! policy (`docs/ARCHITECTURE.md` § Permission modes).
//!
//! CraftCrew keeps no list of what each version can do: the commands come from the app itself, so
//! the commands of a new release can be used at once. Only their classification is CraftCrew's,
//! first match wins:
//! 1. the commands `docs/APPS.md` names (§ Risky actions of each app), in [`documented`];
//! 2. name rules: `*.inspect`, `*.list`, `*.get…` read; quitting, closing or reverting a
//!    document, saving and exporting, deleting stored files, plug-ins and scripts are risky;
//! 3. anything else modifies.
//!
//! Storing the lists per version (`capabilities` table) is the daemon's: this crate sits below
//! the database.

use std::collections::BTreeMap;

use craftcrew_proto::ipc::{CommandChange, CommandInfo, CommandsDiff, CommandsSummary};
use craftcrew_proto::{CommandKind, CraftApp, Risk};
use serde_json::{Map, Value, json};

use crate::control::{ControlClient, ControlError};

/// Ask the app for its commands (`engine.commands`; a read, so retried once).
pub fn fetch(client: &mut ControlClient) -> Result<Value, ControlError> {
    client.call_read("engine.commands", json!({}))
}

/// How a command is classified, and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Class {
    pub kind: CommandKind,
    /// Set for `Risky`.
    pub risk: Option<Risk>,
    /// When or why, for people.
    pub note: Option<&'static str>,
    /// [`DOC`], the name rule that matched (`*.list`), or [`UNKNOWN`].
    pub basis: &'static str,
}

/// The basis of a classification taken from the document.
pub const DOC: &str = "docs/APPS.md";
/// The basis of the default classification.
pub const UNKNOWN: &str = "unknown → modify";

/// Classify a command (or control method) of `app` by its id.
pub fn classify(app: CraftApp, id: &str) -> Class {
    if let Some(d) = documented(app).iter().find(|d| matches_pattern(d.pattern, id)) {
        let kind = if d.risk.is_some() { CommandKind::Risky } else { CommandKind::Modify };
        return Class { kind, risk: d.risk, note: (!d.note.is_empty()).then_some(d.note), basis: DOC };
    }
    by_name(id).unwrap_or(Class { kind: CommandKind::Modify, risk: None, note: None, basis: UNKNOWN })
}

/// `pattern` is an id, or ends in `*` and is a prefix.
fn matches_pattern(pattern: &str, id: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => id.starts_with(prefix),
        None => pattern == id,
    }
}

// ---- name rules -------------------------------------------------------------------------------

/// Last segments (or their camelCase beginnings: `listLayers`, `getInfo`) of commands that only
/// read.
const READ_WORDS: &[&str] = &["inspect", "list", "get", "info", "query", "describe", "count", "stats", "status", "commands", "screenshot"];

/// Word stems of things kept as files (presets, models, libraries, …), matched inside the
/// segments before the last (`newPresets`, `mediaCache`): deleting one deletes a file, unlike
/// deleting a layer, a swatch or a shape, which the user can undo.
const STORED: &[&str] =
    &["librar", "preset", "template", "model", "profile", "cache", "recovery", "script", "lut", "transcript", "font", "workspace"];

/// First segments where saving or exporting stays inside the app: the clipboard, a saved
/// selection, objects of the document, the UI (which opens a dialog first).
const NOT_FILES: &[&str] = &["ui", "clipboard", "select", "selection", "view", "object"];

/// `word` alone, or as the camelCase beginning of `segment` (`close` in `closeAll`).
fn starts_word(segment: &str, word: &str) -> bool {
    segment.strip_prefix(word).is_some_and(|rest| rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit()))
}

fn rule(kind: CommandKind, risk: Option<Risk>, note: Option<&'static str>, basis: &'static str) -> Option<Class> {
    Some(Class { kind, risk, note, basis })
}

fn by_name(id: &str) -> Option<Class> {
    use CommandKind::{Read, Risky};
    let segments: Vec<&str> = id.split('.').collect();
    let first = segments.first().copied().unwrap_or_default();
    let last = segments.last().copied().unwrap_or_default();
    let earlier = segments.get(..segments.len().saturating_sub(1)).unwrap_or_default();
    let stored = earlier.iter().any(|s| {
        let s = s.to_ascii_lowercase();
        STORED.iter().any(|stem| s.contains(stem))
    });
    let document_level = matches!(first, "file" | "document" | "project" | "app");

    if let Some(word) = READ_WORDS.iter().find(|w| starts_word(last, w)) {
        return rule(Read, None, None, read_basis(word));
    }
    if last.ends_with("List") {
        return rule(Read, None, None, "*List");
    }
    // Opening a dialog is not the risky part; confirming it is.
    if last == "dialog" || last.ends_with("Dialog") {
        return None;
    }
    if last == "quit" {
        return rule(Risky, Some(Risk::Quit), None, "*.quit");
    }
    if document_level && (starts_word(last, "close") || starts_word(last, "discard")) {
        return rule(Risky, Some(Risk::Discard), Some("may close without saving"), "file.close*, file.discard*");
    }
    if starts_word(last, "revert") {
        return rule(Risky, Some(Risk::Discard), None, "*.revert");
    }
    if (starts_word(last, "save") || starts_word(last, "export")) && !NOT_FILES.contains(&first) && !last.ends_with("Settings") {
        return rule(Risky, Some(Risk::Overwrite), Some("writes a file and replaces an existing one without asking"), "*.save*, *.export*");
    }
    if (starts_word(last, "delete") || starts_word(last, "remove") || starts_word(last, "discard")) && stored {
        return rule(Risky, Some(Risk::Files), Some("deletes a stored file"), "<preset|model|…>.delete");
    }
    if starts_word(last, "uninstall") || starts_word(last, "deleteFiles") || ((starts_word(last, "purge") || starts_word(last, "clean")) && stored) {
        return rule(Risky, Some(Risk::Files), None, "*.uninstall*, <cache|…>.clean, <…>.purge");
    }
    if matches!(first, "plugin" | "plugins" | "script" | "scripts")
        || segments.contains(&"plugins")
        || ["install", "download", "runScript", "executeFile"].iter().any(|w| starts_word(last, w))
    {
        return rule(Risky, Some(Risk::Code), None, "plugin.*, script.*, *.install*, *.download*");
    }
    if (first == "prefs" && (starts_word(last, "set") || starts_word(last, "reset")))
        || (first == "shortcuts" && ["set", "reset", "import"].iter().any(|w| starts_word(last, w)))
        || (starts_word(last, "import") && earlier.iter().any(|s| s.to_ascii_lowercase().contains("preset")))
    {
        return rule(Risky, Some(Risk::Profile), None, "prefs.set, prefs.reset, shortcuts.*, <preset>.import");
    }
    if last == "print" || ["reveal", "openUrl", "editIn"].iter().any(|w| starts_word(last, w)) {
        return rule(Risky, Some(Risk::Outside), None, "*.print, *.reveal, *.openUrl, *.editIn*");
    }
    None
}

fn read_basis(word: &str) -> &'static str {
    match word {
        "inspect" => "*.inspect",
        "list" => "*.list*",
        "get" => "*.get*",
        "info" => "*.info*",
        "query" => "*.query*",
        "describe" => "*.describe*",
        "count" => "*.count*",
        "stats" => "*.stats*",
        "status" => "*.status*",
        "commands" => "*.commands",
        _ => "*.screenshot",
    }
}

// ---- tools of the official `<app>-cli mcp` ------------------------------------------------------

/// Tools of the official MCP servers that only read (`docs/APPS.md` › `<app>-cli mcp`, e.g.
/// PhotoCraft's read-only list): used when a tool has no `readOnlyHint`.
pub const READ_TOOLS: &[&str] = &[
    "command_list",
    "list_commands",
    "commands",
    "controls",
    "doc_inspect",
    "inspect_document",
    "session_list",
    "render_preview",
    "doc_render_preview",
    "ui_inspect",
    "inspect_ui",
    "ui_screenshot",
    "screenshot",
    "describe",
    "probe",
];

/// Official tools that work only in a headless session, per app, with what to call instead when
/// the app is used with its window. In bridge mode PhotoCraft's send `file.*` commands, which the
/// desktop's automation filter refuses because they read or write a path ("uses ambient
/// filesystem paths and is disabled"): every call of them in a window task failed
/// (`docs/APPS.md` › PhotoCraft › Official MCP).
const HEADLESS_ONLY_TOOLS: &[(CraftApp, &str, &str)] = &[
    (
        CraftApp::PhotoCraft,
        "doc_place",
        "`transfer` with `from_file`, `to_app: \"photocraft\"` and `as: \"place\"` places a file into the active document (or: `app_call` `app.open`, then `app_execute` `layer.copyToDocument {document, source, center: true}` and `file.close {document, save: \"discard\"}`)",
    ),
    (
        CraftApp::PhotoCraft,
        "doc_select",
        "`app_execute` `document.activate {document: <index>}` makes a document the active one; `app_inspect` lists them",
    ),
    (
        CraftApp::PhotoCraft,
        "doc_close",
        "`app_execute` `file.close {document: <index>, save: \"discard\"}` closes a document (it may need the user's approval)",
    ),
    (
        CraftApp::PhotoCraft,
        "doc_export_layers",
        "save each layer with `app_call` `app.save {path}` after showing only that layer, or do it in a headless task",
    ),
    (
        CraftApp::PhotoCraft,
        "doc_replace_smart_object",
        "place the new picture with `transfer` (`from_file`, `as: \"place\"`) and delete the old layer, or do it in a headless task",
    ),
];

/// Arguments of official tools that work only in a headless session: with the window the tool
/// itself works, these do not (PhotoCraft's `app.save` takes the format from the extension).
const HEADLESS_ONLY_ARGUMENTS: &[(CraftApp, &str, &[&str])] =
    &[(CraftApp::PhotoCraft, "doc_save", WINDOW_SAVE_LACKS), (CraftApp::PhotoCraft, "doc_export", WINDOW_SAVE_LACKS)];

/// What PhotoCraft's bridge does not forward of `doc_save` (`docs/APPS.md` › `photocraft-cli mcp`).
const WINDOW_SAVE_LACKS: &[&str] = &["format", "quality", "tiffLayers", "dpxBits", "index"];

/// What to call instead of the official tool `tool` of `app` when the app runs with its window:
/// `Some` for a tool that works only headless.
pub fn headless_only_tool(app: CraftApp, tool: &str) -> Option<&'static str> {
    HEADLESS_ONLY_TOOLS.iter().find(|(a, name, _)| *a == app && *name == tool).map(|(_, _, instead)| *instead)
}

/// The official tools of `app` as a task with the app's window is offered them: without the
/// tools that work only headless, and without the arguments that do.
pub fn tools_for_window(app: CraftApp, tools: Vec<Value>) -> Vec<Value> {
    let name = |t: &Value| t.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
    tools
        .into_iter()
        .filter(|t| headless_only_tool(app, &name(t)).is_none())
        .map(|mut t| {
            let tool = name(&t);
            if let Some((_, _, arguments)) = HEADLESS_ONLY_ARGUMENTS.iter().find(|(a, n, _)| *a == app && *n == tool)
                && let Some(schema) = t.get_mut("inputSchema")
            {
                if let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut) {
                    properties.retain(|key, _| !arguments.contains(&key.as_str()));
                }
                if let Some(required) = schema.get_mut("required").and_then(Value::as_array_mut) {
                    required.retain(|key| !key.as_str().is_some_and(|k| arguments.contains(&k)));
                }
            }
            t
        })
        .collect()
}

/// Classify a tool of an official MCP server for the permission policy, from its definition
/// (`{name, annotations}`):
/// 1. a risky word in its name (quit, close, discard, revert, delete, remove, save, export,
///    plugin, script, install, print, …), as for commands;
/// 2. `readOnlyHint: true`, or a name in [`READ_TOOLS`] or like `list_*`, `*_inspect`,
///    `*_info`, `*_preview`: reading;
/// 3. anything else, `destructiveHint` included, changes the document. The official servers
///    mark nearly every tool that changes something as destructive (`ui_click`, `command_run`),
///    so the hint alone does not make a tool risky.
///
/// Tools that run a command by id (`command_run`, `ui_control`, …) are decided by that command
/// (`craftcrew_core::hub`), not by this.
pub fn classify_tool(definition: &Value) -> Class {
    let name = definition.get("name").and_then(Value::as_str).unwrap_or_default();
    let words: Vec<&str> = name.split(['_', '.', '-']).collect();
    let has = |w: &[&str]| words.iter().any(|x| w.contains(x));
    let risky = |risk: Risk| Class { kind: CommandKind::Risky, risk: Some(risk), note: Some("an official MCP tool"), basis: "<app>-cli mcp" };
    if has(&["quit"]) {
        return risky(Risk::Quit);
    }
    if has(&["close", "discard", "revert"]) {
        return risky(Risk::Discard);
    }
    if has(&["delete", "remove", "uninstall", "purge", "clean"]) {
        return risky(Risk::Files);
    }
    if has(&["plugin", "plugins", "script", "install", "download"]) {
        return risky(Risk::Code);
    }
    if has(&["print", "reveal"]) || name.contains("open_url") {
        return risky(Risk::Outside);
    }
    if has(&["prefs", "preferences"]) {
        return risky(Risk::Profile);
    }
    if has(&["save", "export", "package"]) {
        // Writing to a new file or into ~/CraftCrew is a change: the policy checks the path.
        return risky(Risk::Overwrite);
    }
    let annotations = definition.get("annotations");
    let read_hint = annotations.and_then(|a| a.get("readOnlyHint")).and_then(Value::as_bool) == Some(true);
    let read_name = READ_TOOLS.contains(&name)
        || ["list_", "inspect_", "get_", "describe_"].iter().any(|p| name.starts_with(p))
        || ["_list", "_inspect", "_info", "_preview"].iter().any(|s| name.ends_with(s));
    if read_hint || read_name {
        return Class { kind: CommandKind::Read, risk: None, note: None, basis: "<app>-cli mcp" };
    }
    Class { kind: CommandKind::Modify, risk: None, note: None, basis: "<app>-cli mcp" }
}

// ---- real input: keys and clicks ---------------------------------------------------------------

/// The calls that press a key: the channel's method, and the official servers' tools for it.
const KEY_CALLS: &[&str] = &["ui.key", "ui_key", "key", "press_key", "key_press", "ui.keys", "ui.shortcut"];

/// The calls that click: the channel's methods, and the official servers' tools for them.
const CLICK_CALLS: &[&str] = &["ui.click", "ui_click", "click", "ui.clickWidget", "ui.dialog.confirm", "ui.dialog.click", "ui.dialog.set"];

/// Is `id` a key press ([`key_risk`] reads its parameters)?
pub fn is_key_call(id: &str) -> bool {
    KEY_CALLS.contains(&id)
}

/// Is `id` a click?
pub fn is_click_call(id: &str) -> bool {
    CLICK_CALLS.contains(&id)
}

/// Letters and digits of `text`, in lowercase: `Don't Save`, `dontSave` and `dont_save` are one.
fn squeezed(text: &str) -> String {
    text.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

/// The keys of a key press, in lowercase: the key and every modifier held. The apps take them
/// as `{key, modifiers: […]}`, `{key, cmd, ctrl, alt, shift}`, `{key, mods: {cmd: true}}` and as
/// one chord (`{key: "Cmd+Q"}`).
fn chord(params: &Value) -> Vec<String> {
    let mut keys = Vec::new();
    let mut words = |text: &str| {
        // `+` alone is the plus key; in a chord it joins the keys.
        if text.trim() == "+" {
            keys.push("+".to_owned());
        } else {
            keys.extend(text.split('+').map(|k| k.trim().to_ascii_lowercase()).filter(|k| !k.is_empty()));
        }
    };
    for name in ["key", "keys", "chord", "shortcut"] {
        if let Some(text) = params.get(name).and_then(Value::as_str) {
            words(text);
        }
    }
    let held = |holder: &Value, words: &mut dyn FnMut(&str)| match holder {
        Value::Object(flags) => flags.iter().filter(|(_, on)| on.as_bool() == Some(true)).for_each(|(name, _)| words(name)),
        Value::Array(names) => names.iter().filter_map(Value::as_str).for_each(&mut *words),
        Value::String(names) => words(names),
        _ => {}
    };
    // The flags beside the key, and the ones in a holder of their own.
    held(params, &mut words);
    for name in ["modifiers", "mods"] {
        if let Some(holder) = params.get(name) {
            held(holder, &mut words);
        }
    }
    keys
}

/// The risk of a key press, when it is a shortcut that quits the app or closes a window or a
/// document on every platform's convention: Cmd+Q, Ctrl+Q and Alt+F4 quit; Cmd+W, Ctrl+W and
/// Ctrl+F4 close (with Shift or Alt: all of them). As a command (`app.quit`, `file.close`) the
/// same is risky by its name; as real input only the keys say it.
pub fn key_risk(params: &Value) -> Option<(Risk, &'static str)> {
    let keys = chord(params);
    let has = |names: &[&str]| keys.iter().any(|k| names.contains(&k.as_str()));
    let command = has(&["cmd", "command", "meta", "super", "win", "windows", "ctrl", "control"]);
    let alt = has(&["alt", "option", "opt"]);
    if (command && has(&["q"])) || (alt && has(&["f4"])) {
        return Some((Risk::Quit, "the shortcut quits the app"));
    }
    if command && has(&["w", "f4"]) {
        return Some((Risk::Discard, "the shortcut closes the window or the document"));
    }
    None
}

/// The words by which a prompt about unsaved work, or its button that drops it, is named in the
/// apps (VectorCraft `saveChanges`, PhotoCraft `discard` / `unsavedChanges` / `dontSave`,
/// LightCraft `quitPrompt` / `button:quitAnyway`).
const UNSAVED_WORDS: &[&str] =
    &["savechanges", "unsaved", "unwritten", "discard", "dontsave", "donotsave", "withoutsaving", "quitprompt", "quitanyway"];

fn names_unsaved(text: &str) -> bool {
    let text = squeezed(text);
    UNSAVED_WORDS.iter().any(|w| text.contains(w))
}

/// The risk of a click that names what it clicks (`id`, `widget`, `button`, `choice`, `dialog`,
/// `field`), when that is the button that drops unsaved work, or anything on the prompt about
/// it but its Cancel and Save.
pub fn click_risk(params: &Value) -> Option<(Risk, &'static str)> {
    let text = |key: &str| params.get(key).and_then(Value::as_str);
    let choice = ["choice", "answer", "button", "id", "widget", "field", "value"].iter().filter_map(|k| text(k)).map(squeezed).collect::<Vec<_>>();
    let drops = |c: &String| ["dontsave", "donotsave", "discard", "withoutsaving", "quitanyway"].iter().any(|w| c.contains(w));
    if choice.iter().any(drops) && params.get("value").and_then(Value::as_bool) != Some(false) {
        return Some((Risk::Discard, "the button drops unsaved changes"));
    }
    None
}

/// The prompt about unsaved work that `ui.inspect` shows open, by its name: any dialog, modal,
/// sheet or prompt of the state whose id, kind, name or title says so. While it is open a click
/// by coordinates or a key press may answer it.
pub fn unsaved_dialog(inspect: &Value) -> Option<String> {
    fn named(value: &Value, depth: usize) -> Option<String> {
        match value {
            Value::String(text) if names_unsaved(text) => Some(text.clone()),
            Value::Array(items) if depth > 0 => items.iter().find_map(|item| named(item, depth - 1)),
            Value::Object(map) if depth > 0 => {
                ["id", "kind", "name", "type", "title", "dialog"].iter().find_map(|k| map.get(*k).and_then(|v| named(v, depth - 1)))
            }
            _ => None,
        }
    }
    const HOLDERS: &[&str] = &["dialog", "dialogs", "modal", "modals", "sheet", "sheets", "prompt", "prompts", "pending"];
    let within = |state: &Value| HOLDERS.iter().find_map(|k| state.get(*k).and_then(|v| named(v, 3)));
    within(inspect).or_else(|| ["ui", "window", "app"].iter().find_map(|k| inspect.get(*k).and_then(within)))
}

/// Does a key press answer nothing: Escape, which cancels a prompt?
pub fn key_cancels(params: &Value) -> bool {
    let keys = chord(params);
    !keys.is_empty() && keys.iter().all(|k| matches!(k.as_str(), "escape" | "esc"))
}

// ---- commands named by docs/APPS.md -----------------------------------------------------

/// A command `docs/APPS.md` names (`pattern`: an id, or a prefix ending in `*`). `risk:
/// None` marks one the document shows to be harmless although its name looks risky.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Documented {
    pub pattern: &'static str,
    pub risk: Option<Risk>,
    /// Empty for none.
    pub note: &'static str,
}

const fn r(pattern: &'static str, risk: Risk, note: &'static str) -> Documented {
    Documented { pattern, risk: Some(risk), note }
}

const fn safe(pattern: &'static str, note: &'static str) -> Documented {
    Documented { pattern, risk: None, note }
}

use Risk::{Code, Discard, Files, Outside, Overwrite, Profile, Quit};

/// `docs/APPS.md` › VectorCraft › Risky actions.
const VECTORCRAFT: &[Documented] = &[
    r("app.quit", Quit, "asks about changed documents (saveChanges)"),
    r("file.close", Discard, "asks in the app; in headless mode and in command.batch closes without asking"),
    r("file.closeAll", Discard, "asks in the app; in headless mode and in command.batch closes without asking"),
    r("file.revert", Discard, "with `confirmed: true` without asking"),
    r("library.delete", Files, "deletes the library file, without undo"),
    r("file.recovery.discard", Files, "deletes the recovery copies"),
    r("flattener.presets.delete", Files, "deletes a preset"),
    r("pdf.preset.delete", Files, "deletes a preset"),
    r("print.presets.delete", Files, "deletes a preset"),
    r("perspective.presets.delete", Files, "deletes a preset"),
    r("plugin.install", Code, "installs a plug-in that stays installed (0.13.1+: the profile's `Plug-ins`)"),
    r("ui.installPlugin", Code, "installs a plug-in"),
    r("plugin.remove", Code, ""),
    r("plugin.run", Code, "may delete objects"),
    r("script.run", Code, "runs JavaScript against the open documents; a file it wrote stays written"),
    r("ui.runScript", Code, "runs a JavaScript file against the open documents"),
    r("ui.runInstalledScript", Code, "runs a script of the Scripts folder without the warning"),
    r("file.print", Outside, "prints to a real printer without a dialog"),
    r("prefs.set", Profile, ""),
    r("prefs.reset", Profile, ""),
    r("text.addFontFiles", Profile, "copies fonts into the app's Fonts folder"),
    r("file.package", Overwrite, "writes a folder"),
    r("file.reveal", Outside, "opens Finder"),
    r("links.editOriginal", Outside, "opens another app"),
    r("links.reveal", Outside, "opens Finder"),
    r("attributes.openUrl", Outside, "opens the browser"),
    r("file.saveForWeb.browser", Outside, "opens the browser"),
    r("print.printerSetup", Outside, "opens the system printer dialog"),
];

/// `docs/APPS.md` › PhotoCraft › Risky actions.
const PHOTOCRAFT: &[Documented] = &[
    r("app.quit", Quit, "does not ask; unsaved documents are lost"),
    r("file.close", Discard, "does not ask through engine.execute"),
    r("file.closeAll", Discard, "does not ask through engine.execute"),
    r("file.closeOthers", Discard, "does not ask through engine.execute"),
    r("app.save", Overwrite, "with `path` silently replaces an existing file"),
    r("ui.screenshot", Overwrite, "with `path` silently replaces an existing file"),
    r("plugin.install", Code, "sandboxed WebAssembly, only for this process"),
    r("plugin.remove", Code, ""),
    r("plugin.run", Code, ""),
    r("prefs.set", Profile, ""),
    r("prefs.reset", Profile, "without `path` resets everything"),
    r("edit.keyboardShortcuts", Profile, "with `reset: true`"),
    r("actions.delete", Profile, ""),
    r("document.presets.delete", Profile, ""),
    // The user contour library (0.15+) is a preset set kept in the preferences document, not a
    // file of its own, and its changes are not in a document's history (`photocraft` v0.15.1
    // `crates/engine/src/contour_lib_cmds.rs:5-7`, `crates/engine/src/presets/mod.rs:19-20`,
    // `:94-95`, `:249-252`).
    r("layer.layerStyle.contours.delete", Profile, "deletes a saved contour, without undo"),
    r("layer.layerStyle.contours.load", Profile, "with `mode: \"replace\"` replaces all saved contours"),
];

/// `docs/APPS.md` › LightCraft › Risky actions.
const LIGHTCRAFT: &[Documented] = &[
    r("app.quit", Quit, "asks (quitPrompt) when there are unwritten changes"),
    r("app.export", Overwrite, "with an exact `path` replaces the file; with `dir`, `conflict` applies"),
    r("ui.screenshot", Overwrite, "with `path` replaces the file"),
    r("ui.render", Overwrite, "with `path` replaces the file"),
    r("export.contactSheet", Overwrite, "replaces the existing output"),
    r("photo.saveMetadataToFile", Overwrite, "writes XMP next to the original"),
    r("library.import", Files, "with `mode: \"move\"` deletes the source files"),
    r("photo.moveToFolder", Files, "moves the file"),
    r("folder.move", Files, "moves the folder"),
    r("folder.rename", Files, "renames the folder"),
    r("folder.create", Files, "creates a folder"),
    r("photo.rename", Files, "renames the file"),
    r("photo.convertToDng", Files, "writes a new file"),
    r("photo.duplicate", Files, "writes a new file"),
    r("denoise.clear", Files, "deletes files"),
    r("faces.models.remove", Files, "deletes a model"),
    r("denoise.models.remove", Files, "deletes a model"),
    r("profile.deleteImported", Files, "deletes a LUT file"),
    r("faces.models.install", Code, ""),
    r("faces.models.download", Code, "downloads a model"),
    r("denoise.models.install", Code, ""),
    r("denoise.models.download", Code, "downloads a model"),
    r("segment.model.download", Code, "downloads a model of about 3.4 GB"),
    r("lens.downloadDatabase", Profile, "downloads the lens database into the app's data folder"),
    r("preset.import", Code, "imports a preset"),
    r("profile.import", Code, "imports a profile"),
    r("photo.editInPhotoCraft", Outside, "starts another app"),
    r("photo.editInExternal", Outside, "starts another app"),
    r("export.addToPhotos", Outside, "imports into Apple Photos"),
    r("library.xmpPreferences", Profile, "with `autoWrite` writes XMP next to the original"),
    r("library.toggleAutoWriteXmp", Profile, "writes XMP next to the original"),
    r("library.autoImport", Profile, "watches a folder"),
    safe("photo.delete", "moves to Recently Deleted"),
    safe("photo.deletePermanently", "deletes only from the catalog, the file stays"),
    safe("library.emptyRecentlyDeleted", "deletes only from the catalog, the files stay"),
    safe("library.removeFolder", "does not touch files"),
    safe("album.delete", "changes only the catalog"),
    safe("history.clear", "changes only the catalog"),
    safe("keyword.purgeUnused", "changes only the catalog"),
];

/// `docs/APPS.md` › DesignCraft › Risky actions.
const DESIGNCRAFT: &[Documented] = &[
    r("app.quit", Quit, "does not ask; unsaved work stays only in Recovery"),
    r("file.close", Discard, "never asks through engine.execute"),
    r("file.revert", Discard, "cannot be undone"),
    r("file.save", Overwrite, "overwrites without asking"),
    r("file.saveAs", Overwrite, "overwrites without asking"),
    r("file.saveACopy", Overwrite, "overwrites without asking"),
    r("file.export*", Overwrite, "overwrites without asking"),
    r("file.package", Overwrite, "overwrites existing files"),
    r("book.paginate", Overwrite, "overwrites the book's documents"),
    r("book.syncStyles", Overwrite, "overwrites the book's documents"),
    r("links.copyTo", Overwrite, "writes files and relinks links"),
    r("links.unembed", Overwrite, "writes the embedded graphic as a file into `dir`"),
    r("layout.alternate.delete", Discard, "deletes the layout's pages and their objects"),
    r("file.recovery.save", Overwrite, "takes any folder"),
    r("file.print", Outside, "really prints; there is `dryRun`"),
    r("help.*", Outside, "opens the browser"),
    r("script.run", Code, "runs a series of commands"),
    r("prefs.set", Profile, "is written to prefs.json on quit"),
];

/// `docs/APPS.md` › EffectCraft › Risky actions.
const EFFECTCRAFT: &[Documented] = &[
    r("app.quit", Quit, "with `force: true` quits without asking"),
    r("file.open", Discard, "through engine.execute silently drops a changed project"),
    r("file.newProject", Discard, "through engine.execute silently drops a changed project"),
    r("file.closeProject", Discard, "through engine.execute silently drops a changed project"),
    r("file.revert", Discard, "through engine.execute silently drops a changed project"),
    r("file.openDemoProject", Discard, "through engine.execute silently drops a changed project"),
    r("file.save", Overwrite, "writes without checking"),
    r("file.saveAs", Overwrite, "writes without checking"),
    r("file.saveCopy", Overwrite, "writes without checking"),
    r("templates.saveAs", Overwrite, "`overwrite` is true by default"),
    r("renderQueue.render", Overwrite, "render outputs are not checked"),
    r("renderQueue.setOutput", Overwrite, "the render then writes `path` without checking"),
    r("roto.model.remove", Files, "deletes the model file"),
    r("face.model.remove", Files, "deletes the model file"),
    r("file.uninstallScript", Files, "deletes a script"),
    r("templates.delete", Files, "deletes a template"),
    r("renderQueue.deleteTemplate", Files, "deletes a template"),
    r("edit.purge", Files, "when `what` touches the disk"),
    r("effect.plugins.load", Code, "loads WASM"),
    r("effect.plugins.install", Code, "copies a WASM plug-in that is loaded on every start"),
    r("effect.helpers.load", Code, "starts a helper program"),
    r("effect.helpers.scan", Code, "starts helper programs"),
    r("library.install", Code, "downloads a plug-in release and loads its code"),
    r("library.update", Code, "downloads a plug-in release and loads its code"),
    r("library.preview", Code, "downloads a plug-in release and loads its code"),
    r("library.refresh", Outside, "fetches the catalog from a URL"),
    r("file.runStartupScripts", Code, "runs the scripts of the Scripts folder"),
    r("file.runShutdownScripts", Code, "runs the scripts of the Scripts folder"),
    r("file.installScript", Code, ""),
    r("file.installScriptUIPanel", Code, ""),
    r("roto.model.install", Code, ""),
    r("roto.model.download", Code, "downloads with curl"),
    r("face.model.install", Code, ""),
    r("face.model.download", Code, "downloads with curl"),
    r("file.runScript", Code, ""),
    r("script.run", Code, ""),
    r("file.executeFile", Code, "needs permission in the settings and a confirmation"),
    r("prefs.set", Profile, ""),
    r("prefs.reset", Profile, ""),
    safe("file.incrementAndSave", "picks a free name on its own"),
];

/// `docs/APPS.md` › FilmCraft › Risky actions.
const FILMCRAFT: &[Documented] = &[
    r("app.quit", Quit, "the method does not ask; the command asks"),
    r("file.closeProject", Discard, "with `force: true`"),
    r("file.closeAllProjects", Discard, "with `force: true`"),
    r("file.open", Discard, "replaces the project without checking"),
    r("file.newProject", Discard, "replaces the project without checking"),
    r("file.openDemoProject", Discard, "replaces the project without checking"),
    r("file.import", Discard, "with `replace: true` replaces the project without checking"),
    r("file.revert", Discard, "with non-empty parameters without checking"),
    r("file.newProjectFromTemplate", Discard, "with `force: true`"),
    r("file.save", Overwrite, "does not ask"),
    r("file.saveAs", Overwrite, "does not ask"),
    r("file.exportMedia", Overwrite, "has no `overwrite` and does not check whether the file exists"),
    r("export.queue.add", Overwrite, "the queue writes `path` without checking whether the file exists"),
    r("export.quick", Overwrite, "writes `path` without checking whether the file exists"),
    r("file.exportFrame", Overwrite, "with `path` overwrites"),
    r("graphics.template.thumbnail", Overwrite, "with `path` writes a PNG there"),
    r("lumetri.presetThumbnails", Overwrite, "with `path` writes a PNG there"),
    r("tts.preview", Overwrite, "with `path` writes the audio there"),
    r("clip.extractAudio", Overwrite, "with `dir` writes the audio files there"),
    r("file.projectManager", Overwrite, "with `overwrite: true`"),
    r("export.presets.save", Overwrite, "`overwrite` is true by default"),
    r("media.makeOffline", Files, "with `deleteFiles: true` deletes media files"),
    r("mediaCache.clean", Files, ""),
    r("file.discardRecovery", Files, ""),
    r("presets.delete", Files, ""),
    r("export.presets.delete", Files, ""),
    r("graphics.template.remove", Files, ""),
    r("lut.remove", Files, ""),
    r("transcript.delete", Files, ""),
    r("prefs.reset", Profile, ""),
    r("graphics.template.install", Code, ""),
    r("transcript.downloadModel", Code, "downloads a model"),
    r("tts.downloadVoices", Code, "downloads voices"),
];

/// `docs/APPS.md` › FigCraft › Risky actions.
const FIGCRAFT: &[Documented] = &[
    r("app.quit", Quit, "closes every window without asking about unsaved changes"),
    r("file.close", Discard, "with `force: true` drops unsaved changes"),
    r("file.revert", Discard, "drops the changes since the last save"),
    r("file.save", Overwrite, "with `path` writes there without asking"),
    r("file.saveAs", Overwrite, "does not ask"),
    r("file.export", Overwrite, "with `path` overwrites"),
    r("file.exportSvg", Overwrite, "with `path` overwrites"),
    r("file.exportFramesPdf", Overwrite, "with `path` overwrites"),
    r("file.exportLayers", Overwrite, "with `dir` overwrites"),
    r("plugin.run", Code, "runs a plug-in"),
    r("plugin.import", Code, "installs a plug-in"),
    r("plugins.runLast", Code, "runs a plug-in"),
    r("plugin.directory.install", Code, "downloads and installs a plug-in"),
    r("font.download", Profile, "downloads a font family into the Craft apps' shared font folder"),
    r("widget.insert", Code, "the plug-in draws the widget: runs its code"),
    r("plugin.event", Code, "calls a plug-in back"),
    r("plugin.remove", Files, "deletes a plug-in"),
    r("plugin.directory.publish", Outside, "publishes a plug-in"),
    r("plugin.directory.unpublish", Outside, ""),
    r("collab.host", Outside, "opens the file to others on the network"),
    r("collab.share", Outside, "shares the file with a join code"),
    r("collab.publish", Outside, "puts the file on a server"),
    r("collab.join", Outside, "joins someone else's session"),
    r("collab.removePerson", Outside, "disconnects a person and bans their address for the session"),
    r("library.publishToServer", Outside, "puts a library on a server"),
    r("collab.registerLinks", Profile, "registers figcraft:// links with the system"),
    r("app.preferences", Profile, ""),
    r("pref.autoSave", Profile, "files with a path then save themselves after each change"),
    r("pref.publishServer", Profile, "changes the server online sharing uses"),
    r("variable.export", Overwrite, "with `path` writes there"),
    r("codeConnect.export", Overwrite, "with `path` writes there"),
    r("component.playground", Overwrite, "with `path` writes a PNG there"),
];

/// `docs/APPS.md` › SoundCraft › Risky actions.
const SOUNDCRAFT: &[Documented] = &[
    r("app.quit", Quit, "does not ask: an unsaved session is lost"),
    r("session.close", Discard, "may drop unsaved changes"),
    r("session.revert", Discard, "drops the changes since the last save"),
    r("session.save", Overwrite, "with `replace: true` writes over another session"),
    r("session.save_as", Overwrite, "with `replace: true` writes over another session"),
    r("session.save_copy", Overwrite, "with `replace: true` writes over another session"),
    r("session.save_template", Overwrite, ""),
    r("file.bounce_mix", Overwrite, "writes the file at `path`"),
    r("file.bounce_stems", Overwrite, "writes into `dir`"),
    r("file.export_*", Overwrite, "writes the file at `path`"),
    r("track.save_preset", Overwrite, ""),
    r("track.bounce", Overwrite, ""),
    r("mix.record_arm", Outside, "arms recording: the microphone"),
    r("mix.input_monitor", Outside, "turns the microphone on"),
    r("transport.record", Outside, "records from the microphone"),
];

/// `docs/APPS.md` › DeckCraft › Risky actions.
const DECKCRAFT: &[Documented] = &[
    r("app.quit", Quit, "does not ask: unsaved changes are dropped"),
    r("file.close", Discard, "does not ask about unsaved changes"),
    r("file.revert", Discard, "drops the changes since the last save"),
    r("file.recovery.discard", Files, "deletes AutoRecover files"),
    r("file.save", Overwrite, "with `path` writes there without asking; to `.pdf` it moves the deck's path"),
    r("file.saveAs", Overwrite, "does not ask"),
    r("file.saveTemplate", Overwrite, "does not ask"),
    r("file.export", Overwrite, "writes over the file at `path`"),
    r("file.recovery.save", Overwrite, ""),
    r("review.addToDictionary", Profile, "adds to the user's dictionary"),
    r("app.preferences", Profile, ""),
    r("view.gridOptions", Profile, "kept in the preferences"),
    r("text.autocorrect", Profile, "kept in the preferences"),
    r("app.qat", Profile, "changes the Quick Access Toolbar for good"),
    r("app.print", Outside, "opens the system PDF viewer"),
    r("app.checkUpdates", Outside, "reaches the network"),
    r("show.start", Outside, "a link clicked in the show opens the browser"),
    r("font.add", Code, "loads a font file into the app"),
];

/// `docs/APPS.md` › GridCraft › Risky actions.
const GRIDCRAFT: &[Documented] = &[
    r("app.quit", Quit, "does not ask: unsaved work is lost, with no recovery copy"),
    r("file.close", Discard, "with `force: true` drops unsaved changes"),
    r("window.close", Discard, "with `force: true` drops unsaved changes"),
    r("file.save", Overwrite, "with `path` writes there without asking"),
    r("file.saveAs", Overwrite, "does not ask"),
    r("file.exportPdf", Overwrite, "with `path` overwrites"),
    r("file.exportCsv", Overwrite, "overwrites"),
    r("file.exportHtml", Overwrite, "overwrites"),
    r("file.print", Overwrite, "with `path` writes a PDF there"),
    r("macro.run", Code, "runs a macro: its approved file steps too"),
    r("macro.debug", Code, "runs a macro step by step"),
    r("control.press", Code, "runs the button's macro"),
    r("automate.runScript", Code, "runs a script"),
    r("automate.trustScripts", Code, "trusts the workbook's scripts"),
    r("ui.printSubmit", Outside, "prints on a real printer, without a dialog"),
    r("app.checkForUpdates", Outside, "reaches the network"),
];

/// `docs/APPS.md` › WordCraft › Risky actions.
const WORDCRAFT: &[Documented] = &[
    r("app.quit", Quit, "with `force: true` drops every unsaved document"),
    r("file.close", Discard, "with `force: true` drops unsaved changes"),
    r("file.closeDocument", Discard, "with `force: true` drops unsaved changes"),
    r("file.save", Overwrite, "with `path` writes there without asking"),
    r("file.saveAs", Overwrite, "does not ask"),
    r("file.saveTemplate", Overwrite, "does not ask"),
    r("file.exportPdf", Overwrite, "overwrites"),
    r("file.exportPng", Overwrite, "overwrites"),
    r("file.printPdf", Overwrite, "overwrites"),
    r("file.rename", Files, "renames the file on disk"),
    r("font.add", Profile, "installs a font into the user's font folder"),
    r("font.remove", Files, "deletes a font from the user's font folder"),
    r("proof.installPack", Outside, "downloads a dictionary"),
    r("ui.checkForUpdates", Outside, "reaches the network"),
    r("ui.printSubmit", Outside, "prints"),
    r("file.options", Profile, ""),
    r("file.setAuthor", Profile, ""),
];

/// `docs/APPS.md` › PdfCraft › Risky actions (the registry ids its headless `command_run` takes).
const PDFCRAFT: &[Documented] = &[
    r("file.save", Overwrite, "with `path` replaces any file there; without it rewrites the source"),
    r("file.close", Discard, "with `discard_changes: true` drops unsaved changes"),
    r("page.combine", Overwrite, "writes `out`"),
    r("export.*", Overwrite, "replaces files of the same name"),
    r("measure.export", Overwrite, ""),
    r("redact.apply", Discard, "removes the marked content for good once saved"),
    r("redact.sanitize", Discard, "removes hidden content for good once saved"),
    r("protect.remove_hidden", Discard, "removes hidden content for good once saved"),
    r("protect.remove", Discard, "removes the document's security"),
    r("tools.js_console", Code, "runs JavaScript"),
    r("tools.document_js", Code, "adds JavaScript that runs when the PDF opens"),
    r("print.dialog", Outside, "prints"),
    r("sign.digital", Outside, "uses a certificate from the system keychain"),
    r("help.check_updates", Outside, "reaches the network"),
];

/// `docs/APPS.md` › CADCraft › Risky actions.
const CADCRAFT: &[Documented] = &[
    r("app.quit", Quit, "does not ask: unsaved drawings are lost"),
    r("close", Discard, "from a request it does not ask"),
    r("closeall", Discard, "from a request it does not ask"),
    r("drawingrecovery", Files, "with `action: \"discard\"` deletes an autosave file"),
    r("qsave", Overwrite, "writes over the file"),
    r("saveas", Overwrite, "writes over the file (keeps a `.bak`)"),
    r("export", Overwrite, "writes over the file"),
    r("exportpdf", Overwrite, "writes over the file"),
    r("plot", Overwrite, "writes the plot file"),
    r("publish", Overwrite, "writes a PDF per sheet"),
    r("pdfbook", Overwrite, ""),
    r("wblock", Overwrite, ""),
    r("tableexport", Overwrite, ""),
    r("lisp", Code, "runs AutoLISP, which reads and writes any file"),
    r("appload", Code, "loads AutoLISP"),
    r("script", Code, "runs a script of commands"),
    r("cmdline.script", Code, "runs a script of commands"),
    r("reinit", Code, "runs the startup AutoLISP again"),
    r("ui.updates.check", Outside, "reaches the network"),
    r("options", Profile, ""),
    r("setvar", Profile, "profile variables are kept"),
    r("plottermanager", Profile, "changes plotter settings files"),
    r("stylesmanager", Profile, "changes plot style files"),
];

/// `docs/APPS.md` › SolidCraft › Risky actions.
const SOLIDCRAFT: &[Documented] = &[
    r("app.quit", Quit, "with `force: true` quits without asking"),
    r("ui.documents", Discard, "`close` with `force`, or `answer: \"dont_save\"`, drops changes"),
    r("file.new", Discard, "replaces the active design without asking"),
    r("doc.recover", Discard, "with `discard: true` deletes the recovery copy"),
    r("doc.recovery_discard", Files, "deletes recovery copies"),
    r("diagnostics.crash_reports.clear", Files, "deletes crash reports"),
    r("file.save", Overwrite, "with `path` or `overwrite: true` writes over the file"),
    r("file.save_as", Overwrite, "replaces the file (keeps a `.bak`)"),
    r("file.export*", Overwrite, "writes over the file"),
    r("file.save_mesh", Overwrite, "writes over the file; with `slicer` opens another program"),
    r("sketch.export_dxf", Overwrite, ""),
    r("file.export_view_dxf", Overwrite, ""),
    r("sheet.export_dxf", Overwrite, ""),
    r("parameters.export", Overwrite, ""),
    r("motion.export_animation", Overwrite, ""),
    r("file.open_in_easyprint", Outside, "uploads the model to Printables"),
    r("file.send_to_slicer", Outside, "opens another program"),
    r("ui.agent_chat", Outside, "starts AI agents or calls an AI service"),
    r("ui.prefs", Profile, ""),
    r("settings.profile.delete", Profile, ""),
];

/// `docs/APPS.md` › TextureCraft › Risky actions.
const TEXTURECRAFT: &[Documented] = &[
    r("ui.quit", Quit, "through `ui.menu.invoke`; asks about unsaved work"),
    r("file.close", Discard, "through `command.run` it does not ask"),
    r("file.open", Discard, "replaces the project without asking"),
    r("file.new", Discard, "replaces the project without asking"),
    r("project.new", Discard, "replaces the project without asking"),
    r("project.sample", Discard, "replaces the project without asking"),
    r("file.save", Overwrite, "writes over the file"),
    r("file.saveAs", Overwrite, "writes over the file"),
    r("file.saveCopy", Overwrite, "writes over the file"),
    r("file.exportTextures", Overwrite, "writes over the maps in `dir`"),
    r("file.exportMesh", Overwrite, "writes over the mesh and its textures"),
    r("material.save", Overwrite, ""),
    r("material.link.saveSource", Overwrite, ""),
    r("brush.preset.save", Overwrite, ""),
    r("project.template.save", Profile, "replaces a user template of that name"),
    r("export.preset.save", Profile, ""),
    r("export.preset.remove", Files, "deletes the preset's file"),
    r("material.link.set", Code, "runs materialcraft-cli"),
    r("material.link.preset", Code, "runs materialcraft-cli"),
    r("material.link.cook", Code, "runs materialcraft-cli"),
    r("material.load", Code, "a `.mcraft` material runs materialcraft-cli"),
];

/// `docs/APPS.md` › MaterialCraft › Risky actions.
const MATERIALCRAFT: &[Documented] = &[
    r("ui.quit", Quit, "through `ui.menu.invoke`; asks about unsaved work"),
    r("file.newPackage", Discard, "replaces the package without asking"),
    r("file.open", Discard, "replaces the package without asking"),
    r("file.save", Overwrite, "writes over the file"),
    r("file.saveAs", Overwrite, "writes over the file"),
    r("file.export", Overwrite, "writes over the maps in `dir`"),
    r("file.exportMaterial", Overwrite, "writes over the file"),
    r("file.sendToTextureCraft", Outside, "writes into TextureCraft's library, outside the task folder"),
    r("graph.preset.save", Profile, ""),
    r("graph.preset.delete", Profile, ""),
];

/// The commands `docs/APPS.md` names for `app`.
/// `docs/APPS.md` › AniCraft › Risky actions (the ids its headless `anicraft_run` takes). The app
/// itself refuses what would lose work or replace a file until the call says `confirm: true`;
/// the policy treats that flag as the risk (`craftcrew_core::policy`), so the rows here are what
/// the flag would do, plus what is risky without it.
const ANICRAFT: &[Documented] = &[
    r("file.save", Overwrite, "with `confirm: true` replaces a file that is there"),
    r("file.save_as", Overwrite, "with `confirm: true` replaces a file that is there"),
    r("file.export_*", Overwrite, "with `confirm: true` replaces files of the same name"),
    r("file.autosave", Overwrite, "writes a recovery copy into `dir`"),
    r("file.publish", Overwrite, "writes every format of the publish settings beside the document"),
    r("file.new", Discard, "with `confirm: true` drops unsaved changes"),
    r("file.new_sample", Discard, "with `confirm: true` drops unsaved changes"),
    r("file.open", Discard, "with `confirm: true` drops unsaved changes"),
    r("file.open_recent", Discard, "with `confirm: true` drops unsaved changes"),
    r("file.recover", Discard, "with `confirm: true` drops unsaved changes"),
    r("file.discard_recovery", Files, "deletes an autosaved document for good"),
    r("plugin.install", Code, "installs a WebAssembly plug-in into the user's plug-ins folder"),
    r("plugin.remove", Files, "deletes the plug-in's file from the user's plug-ins folder"),
    r("plugin.reload", Code, "loads the plug-ins of a folder"),
    r("plugin.run", Code, "runs a plug-in's code"),
    r("prefs.recent_clear", Profile, "empties the user's list of recent files"),
    r("prefs.recent_remove", Profile, "changes the user's list of recent files"),
];

pub fn documented(app: CraftApp) -> &'static [Documented] {
    match app {
        CraftApp::VectorCraft => VECTORCRAFT,
        CraftApp::PhotoCraft => PHOTOCRAFT,
        CraftApp::LightCraft => LIGHTCRAFT,
        CraftApp::DesignCraft => DESIGNCRAFT,
        CraftApp::EffectCraft => EFFECTCRAFT,
        CraftApp::FilmCraft => FILMCRAFT,
        CraftApp::FigCraft => FIGCRAFT,
        CraftApp::SoundCraft => SOUNDCRAFT,
        CraftApp::DeckCraft => DECKCRAFT,
        CraftApp::GridCraft => GRIDCRAFT,
        CraftApp::WordCraft => WORDCRAFT,
        CraftApp::PdfCraft => PDFCRAFT,
        CraftApp::CADCraft => CADCRAFT,
        CraftApp::SolidCraft => SOLIDCRAFT,
        CraftApp::TextureCraft => TEXTURECRAFT,
        CraftApp::MaterialCraft => MATERIALCRAFT,
        CraftApp::AniCraft => ANICRAFT,
    }
}

// ---- lists ------------------------------------------------------------------------------------

// ---- headless lists ---------------------------------------------------------------------------

/// How the commands of an installed version are read without its window, from the release's
/// `<app>-cli` (headless `mcp`, as `docs/APPS.md` › `<app>-cli mcp`). That list lacks the commands
/// only the window has (`ui: true`), so the app's own `engine.commands` replaces it later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadlessList {
    /// A tool of the headless MCP server whose text is the list as JSON.
    Tool(&'static str),
    /// `<app>-cli <args>`, printing the list as JSON.
    Cli(&'static [&'static str]),
}

/// The way for each app, and what comes back (the releases of 24 Oct 2026; CLI / window counts):
///
/// | app | way | shape |
/// |---|---|---|
/// | VectorCraft 0.16 | tool `command_list` | `[{id, label, menu, params, shortcut, enabled, disabled_reason, host}]`; 802 / 1121 |
/// | PhotoCraft 0.15 | tool `command_list` | `[{…, disabledReason, needsDocument, keywords}]`; 935 / 935 |
/// | LightCraft 0.13 | tool `command_list` | `[{…, disabled_reason}]`; 371 |
/// | DesignCraft 0.12 | tool `list_commands` | `{"commands": [{…, disabled_reason}]}`; 527 (`commands --json` takes `--json` as a filter: `[]`) |
/// | EffectCraft 0.16 | tool `list_commands` | `[{…, why}]`, `params` only where there are some; 731 |
/// | FilmCraft 0.12 | tool `command_list` | `[{…, defaultShortcut, shortcuts}]`; 701 |
/// | FigCraft 0.10 | `figcraft-cli commands --json` | `[{…, undoable}]`, `menu` a string (`"Edit/Select all with same"`) or null; 569 / 569 (its `list_commands` tool answers in prose) |
/// | SoundCraft 0.12 | tool `list_commands` | `[{…, disabled_reason}]`; 480 (`commands` prints only a text table) |
/// | DeckCraft 0.16 | tool `list_commands` | `[{…, disabled_reason}]`; 331 (`commands` has no `--json`; the window adds 52 `ui.*`) |
pub fn headless_list(app: CraftApp) -> HeadlessList {
    match app {
        // `[{id, label, menu, shortcut, params, …}]` with whether each changes the document.
        CraftApp::AniCraft => HeadlessList::Tool("anicraft_commands"),
        CraftApp::MaterialCraft => HeadlessList::Tool("command_list"),
        CraftApp::TextureCraft => HeadlessList::Tool("command_list"),
        CraftApp::SolidCraft => HeadlessList::Tool("list_commands"),
        CraftApp::CADCraft => HeadlessList::Tool("list_commands"),
        CraftApp::PdfCraft => HeadlessList::Tool("command_list"),
        CraftApp::WordCraft => HeadlessList::Tool("list_commands"),
        CraftApp::GridCraft => HeadlessList::Tool("list_commands"),
        CraftApp::VectorCraft | CraftApp::PhotoCraft | CraftApp::LightCraft | CraftApp::FilmCraft => HeadlessList::Tool("command_list"),
        CraftApp::DesignCraft | CraftApp::EffectCraft | CraftApp::SoundCraft | CraftApp::DeckCraft => HeadlessList::Tool("list_commands"),
        CraftApp::FigCraft => HeadlessList::Cli(&["commands", "--json"]),
    }
}

/// The command list in a headless answer (the tool's text or the CLI's output), as
/// `engine.commands` gives it: a list of `{id, label, menu: [..], params, shortcut, enabled}`
/// (other fields kept). An empty list is an error: no app has no commands.
pub fn headless_commands(text: &str) -> Result<Value, String> {
    let raw: Value = serde_json::from_str(text.trim()).map_err(|e| format!("the list is not JSON ({e})"))?;
    let list = match raw {
        Value::Array(list) => list,
        Value::Object(mut o) => match o.remove("commands") {
            Some(Value::Array(list)) => list,
            _ => return Err("the list has no `commands`".into()),
        },
        _ => return Err("the list is not a list".into()),
    };
    let list: Vec<Value> = list
        .into_iter()
        .map(|mut c| {
            if let Some(Value::String(path)) = c.get("menu") {
                c["menu"] = Value::Array(menu_path(path).into_iter().map(Value::String).collect());
            }
            // WordCraft names the menu `location`, with ` › ` between the levels.
            if c.get("menu").is_none()
                && let Some(Value::String(location)) = c.get("location")
            {
                let menu: Vec<Value> = location.split('›').map(str::trim).filter(|p| !p.is_empty()).map(|p| Value::String(p.to_owned())).collect();
                c["menu"] = Value::Array(menu);
            }
            c
        })
        .collect();
    if !list.iter().any(|c| c.get("id").and_then(Value::as_str).is_some()) {
        return Err("the list has no commands".into());
    }
    Ok(Value::Array(list))
}

/// A menu given as one string (`"Edit/Select all with same"`).
fn menu_path(path: &str) -> Vec<String> {
    path.split('/').map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned).collect()
}

/// The commands in an `engine.commands` reply, classified, sorted by id and without repeats.
/// Takes what every app sends today (a list of `{id, label, menu, shortcut, params, enabled,
/// ui?}`; `menu` may be one `/`-separated string), and also bare ids or `{"commands": […]}`.
pub fn parse(app: CraftApp, raw: &Value) -> Vec<CommandInfo> {
    let list = match raw {
        Value::Array(a) => a.as_slice(),
        Value::Object(o) => o.get("commands").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default(),
        _ => &[],
    };
    let mut commands: Vec<CommandInfo> = list.iter().filter_map(|c| command(app, c)).collect();
    commands.sort_by(|a, b| a.id.cmp(&b.id));
    commands.dedup_by(|a, b| a.id == b.id);
    commands
}

fn command(app: CraftApp, raw: &Value) -> Option<CommandInfo> {
    let empty = Map::new();
    let (id, fields) = match raw {
        Value::String(id) => (id.clone(), &empty),
        Value::Object(o) => (o.get("id")?.as_str()?.to_owned(), o),
        _ => return None,
    };
    let text = |key: &str| fields.get(key).and_then(Value::as_str).map(str::to_owned);
    let class = classify(app, &id);
    Some(CommandInfo {
        label: text("label"),
        menu: match fields.get("menu") {
            Some(Value::Array(m)) => m.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
            Some(Value::String(path)) => menu_path(path),
            _ => Vec::new(),
        },
        shortcut: text("shortcut"),
        params: fields.get("params").filter(|p| !p.is_null()).cloned(),
        enabled: fields.get("enabled").and_then(Value::as_bool),
        ui: fields.get("ui").and_then(Value::as_bool).unwrap_or(false),
        kind: class.kind,
        risk: class.risk,
        note: class.note.map(str::to_owned),
        basis: class.basis.to_owned(),
        id,
    })
}

// ---- new commands worth a look ---------------------------------------------------------------

/// Words that make a command new in a version worth the user's look when the rules know nothing
/// about it (`basis` [`UNKNOWN`]): it may delete, replace or send something although it is not
/// named like the risky ones. Matched as whole words of the id: its segments and their camelCase
/// or snake_case words (`loadLibrary` → `load`, `library`).
///
/// Calibrated on the updates of 24 Oct 2026 (new commands with an unknown basis → caught):
/// VectorCraft 0.14.0 → 0.16.0 31 → 3 (`variable.loadLibrary`, `type.ruby`, `effect.lightingPreset`),
/// PhotoCraft 0.12.0 → 0.15.1 7 → 0 (its `contours.delete` / `.load` are documented now; before,
/// both were caught), DesignCraft 0.11.0 → 0.12.0 6 → 0, the other five brought no new commands.
/// `move` is left out: in the design apps it moves guides, brushes and objects (`guide.moveBy`,
/// `brush.move`), edits that can be undone.
pub const SUSPICIOUS_WORDS: &[&str] = &[
    "delete",
    "remove",
    "replace",
    "reset",
    "clear",
    "wipe",
    "erase",
    "purge",
    "overwrite",
    "restore",
    "load",
    "import",
    "rename",
    "sync",
    "publish",
    "upload",
    "share",
    "send",
    "install",
    "run",
    "exec",
];

/// Of [`SUSPICIOUS_WORDS`], those that count in the parameters' text too (`"mode": "replace"`,
/// `remove?: bool`). The others are too common in its prose ("so small type does not run
/// together", "loads the library").
pub const SUSPICIOUS_PARAM_WORDS: &[&str] = &["delete", "remove", "replace", "reset", "clear", "wipe", "erase", "purge", "overwrite"];

/// The lowercase words of `text`: split at anything but letters and digits, and at camelCase.
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut previous_lower = false;
    for c in text.chars() {
        if !c.is_alphanumeric() {
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            previous_lower = false;
            continue;
        }
        if c.is_uppercase() && previous_lower && !word.is_empty() {
            out.push(std::mem::take(&mut word));
        }
        previous_lower = c.is_lowercase() || c.is_ascii_digit();
        word.extend(c.to_lowercase());
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

/// Why `info` is worth the user's look before an agent uses it: the suspicious word in its id or
/// parameters, when the rules classify it as an edit only by default. `None` for every command
/// the document or a name rule knows.
pub fn suspicious_word(info: &CommandInfo) -> Option<&'static str> {
    if info.basis != UNKNOWN || info.kind != CommandKind::Modify {
        return None;
    }
    let params = match &info.params {
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    suspicious_in(&info.id, &params)
}

/// The suspicious word of a command `id` with parameters described by `params`, whatever its
/// classification.
pub fn suspicious_in(id: &str, params: &str) -> Option<&'static str> {
    let find = |list: &[&'static str], text: &str| words(text).into_iter().find_map(|w| list.iter().find(|s| **s == w).copied());
    find(SUSPICIOUS_WORDS, id).or_else(|| find(SUSPICIOUS_PARAM_WORDS, params))
}

/// [`suspicious_word`] found one.
pub fn suspicious(info: &CommandInfo) -> bool {
    suspicious_word(info).is_some()
}

/// What `new` (at `new_version`) brought compared with `old` (at `old_version`): the ids of the
/// new, removed and changed commands, the new ones worth a review ([`suspicious`]; none when
/// `informative`, a rollback to an older version), and the removed ones that are documented risky
/// commands ([`documented`]) or in `also_documented` (the policy's parameter rules).
pub fn summarize(
    app: CraftApp,
    old_version: &str,
    old: &Value,
    new_version: &str,
    new: &Value,
    informative: bool,
    also_documented: &[&str],
) -> CommandsSummary {
    let d = diff(app, old_version, old, new_version, new);
    let documented_risky =
        |id: &str| also_documented.contains(&id) || documented(app).iter().any(|doc| doc.risk.is_some() && matches_pattern(doc.pattern, id));
    let ids = |list: &[CommandInfo]| list.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    CommandsSummary {
        previous: Some(old_version.to_owned()),
        informative,
        added: ids(&d.added),
        removed: ids(&d.removed),
        changed: d.changed.iter().map(|c| c.new.id.clone()).collect(),
        suspicious: if informative { Vec::new() } else { d.added.iter().filter(|c| suspicious(c)).map(|c| c.id.clone()).collect() },
        removed_documented: d.removed.iter().filter(|c| documented_risky(&c.id)).map(|c| c.id.clone()).collect(),
    }
}

/// `raw` (an `engine.commands` reply) without the commands of the app's window (`"ui": true`:
/// menus, dialogs), which a list read headless from `<app>-cli` does not have: two lists read
/// in different ways are compared without them.
pub fn without_ui(raw: &Value) -> Value {
    match raw {
        Value::Array(items) => Value::Array(items.iter().filter(|c| c.get("ui").and_then(Value::as_bool) != Some(true)).cloned().collect()),
        other => other.clone(),
    }
}

/// The commands whose id or label contains `pattern`, ignoring case.
pub fn filter(commands: Vec<CommandInfo>, pattern: &str) -> Vec<CommandInfo> {
    let pattern = pattern.to_lowercase();
    commands
        .into_iter()
        .filter(|c| c.id.to_lowercase().contains(&pattern) || c.label.as_deref().is_some_and(|l| l.to_lowercase().contains(&pattern)))
        .collect()
}

/// What `new` has that `old` had not, the other way around, and the commands whose parameters,
/// label or classification changed (`enabled` is left out: it follows the open document).
pub fn diff(app: CraftApp, old_version: &str, old: &Value, new_version: &str, new: &Value) -> CommandsDiff {
    let old: BTreeMap<String, CommandInfo> = parse(app, old).into_iter().map(|c| (c.id.clone(), c)).collect();
    let mut new: BTreeMap<String, CommandInfo> = parse(app, new).into_iter().map(|c| (c.id.clone(), c)).collect();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    for (id, before) in old {
        match new.remove(&id) {
            None => removed.push(before),
            Some(after) => {
                let same = (&before.params, &before.label, before.kind, before.risk) == (&after.params, &after.label, after.kind, after.risk);
                if !same {
                    changed.push(CommandChange { old: before, new: after });
                }
            }
        }
    }
    CommandsDiff { app, old: old_version.to_owned(), new: new_version.to_owned(), added: new.into_values().collect(), removed, changed }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window task is not offered PhotoCraft's tools that work only headless, nor the
    /// arguments of `doc_save` the bridge does not forward; other apps' lists are untouched.
    #[test]
    fn the_window_gets_no_headless_only_tools() {
        let tool = |name: &str, props: Value, required: Value| json!({"name": name, "inputSchema": {"type": "object", "properties": props, "required": required}});
        let all = vec![
            tool("command_run", json!({"id": {}}), json!(["id"])),
            tool("doc_place", json!({"path": {}}), json!(["path"])),
            tool("doc_select", json!({"index": {}}), json!(["index"])),
            tool("doc_close", json!({}), json!([])),
            tool("doc_export_layers", json!({"dir": {}}), json!(["dir"])),
            tool("doc_replace_smart_object", json!({"path": {}}), json!(["path"])),
            tool("doc_save", json!({"path": {}, "format": {}, "quality": {}, "index": {}, "tgaBits": {}}), json!(["path", "format"])),
        ];
        let window = tools_for_window(CraftApp::PhotoCraft, all.clone());
        let names: Vec<&str> = window.iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(names, ["command_run", "doc_save"]);
        assert_eq!(window[1]["inputSchema"], json!({"type": "object", "properties": {"path": {}, "tgaBits": {}}, "required": ["path"]}));
        assert_eq!(window[0], all[0]);
        // Only PhotoCraft's: a tool of that name in another app stays.
        assert_eq!(tools_for_window(CraftApp::PdfCraft, all.clone()), all);
        assert!(headless_only_tool(CraftApp::PhotoCraft, "doc_place").unwrap().contains("`transfer` with `from_file`"));
        assert_eq!((headless_only_tool(CraftApp::PhotoCraft, "doc_save"), headless_only_tool(CraftApp::PdfCraft, "doc_close")), (None, None));
    }

    #[test]
    fn quit_and_close_shortcuts_in_every_spelling() {
        use Risk::{Discard, Quit};
        let risk = |params: Value| key_risk(&params).map(|(risk, _)| risk);
        for (params, expected) in [
            (json!({"key": "q", "modifiers": ["cmd"]}), Some(Quit)),
            (json!({"key": "Q", "modifiers": ["Command"]}), Some(Quit)),
            (json!({"key": "q", "modifiers": ["ctrl", "shift"]}), Some(Quit)),
            (json!({"key": "q", "cmd": true}), Some(Quit)),
            (json!({"key": "q", "cmd": false, "shift": true}), None),
            (json!({"key": "Q", "mods": {"cmd": true}}), Some(Quit)),
            (json!({"key": "Cmd+Q"}), Some(Quit)),
            (json!({"key": "F4", "modifiers": ["alt"]}), Some(Quit)),
            (json!({"key": "Alt+F4"}), Some(Quit)),
            (json!({"key": "w", "modifiers": ["cmd"]}), Some(Discard)),
            (json!({"key": "Cmd+Shift+W"}), Some(Discard)),
            (json!({"key": "w", "ctrl": true, "alt": true}), Some(Discard)),
            (json!({"key": "F4", "ctrl": true}), Some(Discard)),
            // Typing and editing shortcuts are not it.
            (json!({"key": "q"}), None),
            (json!({"key": "w", "modifiers": ["shift"]}), None),
            (json!({"key": "s", "modifiers": ["cmd"]}), None),
            (json!({"key": "F4"}), None),
            (json!({"key": "+", "modifiers": ["cmd"]}), None),
            (json!({"key": "Enter"}), None),
            (json!({}), None),
        ] {
            assert_eq!(risk(params.clone()), expected, "{params}");
        }
        assert!(is_key_call("ui.key") && is_key_call("press_key") && !is_key_call("ui.click"));
        assert!(key_cancels(&json!({"key": "Escape"})) && !key_cancels(&json!({"key": "Enter"})) && !key_cancels(&json!({})));
    }

    #[test]
    fn the_prompt_about_unsaved_work_and_its_buttons() {
        // What each app's `ui.inspect` shows while it asks (docs/APPS.md).
        for (state, dialog) in [
            (json!({"dialogs": [{"id": "discard", "kind": "unsavedChanges"}]}), Some("discard")),
            (json!({"dialog": "saveChanges"}), Some("saveChanges")),
            (json!({"dialog": {"id": "saveChanges", "document": "poster.svg"}}), Some("saveChanges")),
            (json!({"pending": "saveChanges"}), Some("saveChanges")),
            (json!({"ui": {"modal": {"name": "quitPrompt"}}}), Some("quitPrompt")),
            (json!({"dialogs": [{"id": "export", "kind": "file"}], "document": {"title": "Unsaved poster"}}), None),
            (json!({"dialog": null, "dialogs": []}), None),
            (json!({"app": "vectorcraft"}), None),
        ] {
            assert_eq!(unsaved_dialog(&state).as_deref(), dialog, "{state}");
        }
        let risk = |params: Value| click_risk(&params).map(|(risk, _)| risk);
        assert_eq!(risk(json!({"id": "button:quitAnyway"})), Some(Risk::Discard));
        assert_eq!(risk(json!({"dialog": "discard", "choice": "dontSave"})), Some(Risk::Discard));
        assert_eq!(risk(json!({"widget": "Don't Save"})), Some(Risk::Discard));
        assert_eq!(risk(json!({"field": "discard", "value": true})), Some(Risk::Discard));
        assert_eq!(risk(json!({"field": "discard", "value": false})), None);
        assert_eq!(risk(json!({"dialog": "export", "choice": "save"})), None);
        assert_eq!(risk(json!({"x": 10, "y": 20})), None);
        assert!(is_click_call("ui.click") && is_click_call("click") && !is_click_call("ui.key"));
    }

    #[test]
    fn official_tools() {
        let kind = |def: Value| classify_tool(&def).kind;
        let risk = |def: Value| classify_tool(&def).risk;
        assert_eq!(kind(json!({"name": "command_list", "annotations": {"readOnlyHint": true}})), CommandKind::Read);
        assert_eq!(kind(json!({"name": "doc_inspect"})), CommandKind::Read, "the document's read-only list");
        assert_eq!(kind(json!({"name": "render_preview"})), CommandKind::Read);
        assert_eq!(kind(json!({"name": "ui_click", "annotations": {"destructiveHint": true}})), CommandKind::Modify);
        assert_eq!(kind(json!({"name": "draw_shape"})), CommandKind::Modify);
        assert_eq!(risk(json!({"name": "save_file"})), Some(Risk::Overwrite));
        assert_eq!(risk(json!({"name": "export"})), Some(Risk::Overwrite));
        assert_eq!(risk(json!({"name": "doc_close", "annotations": {"readOnlyHint": true}})), Some(Risk::Discard), "a risky name beats the hint");
        assert_eq!(risk(json!({"name": "plugin_install"})), Some(Risk::Code));
        assert_eq!(risk(json!({"name": "presets_delete"})), Some(Risk::Files));
        assert_eq!(risk(json!({"name": "app_quit"})), Some(Risk::Quit));
    }

    fn kind(app: CraftApp, id: &str) -> (CommandKind, Option<Risk>) {
        let c = classify(app, id);
        (c.kind, c.risk)
    }

    #[test]
    fn documented_commands_come_first() {
        use CraftApp::*;
        assert_eq!(kind(VectorCraft, "app.quit"), (CommandKind::Risky, Some(Quit)));
        assert_eq!(classify(VectorCraft, "app.quit").basis, DOC);
        assert_eq!(kind(PhotoCraft, "file.closeOthers"), (CommandKind::Risky, Some(Discard)));
        assert_eq!(kind(EffectCraft, "file.open"), (CommandKind::Risky, Some(Discard)), "EffectCraft drops the changed project");
        assert_eq!(kind(VectorCraft, "file.open"), (CommandKind::Modify, None), "VectorCraft opens another document");
        assert_eq!(kind(LightCraft, "library.import"), (CommandKind::Risky, Some(Files)));
        assert_eq!(classify(LightCraft, "library.import").note, Some("with `mode: \"move\"` deletes the source files"));
        assert_eq!(kind(DesignCraft, "file.exportPdf"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(classify(DesignCraft, "file.exportPdf").basis, DOC, "`file.export*`");
        assert_eq!(kind(DesignCraft, "help.about"), (CommandKind::Risky, Some(Outside)));
        assert_eq!(kind(FilmCraft, "media.makeOffline"), (CommandKind::Risky, Some(Files)));
        assert_eq!(kind(DeckCraft, "app.print"), (CommandKind::Risky, Some(Outside)), "opens the system PDF viewer");
        assert_eq!(kind(DeckCraft, "file.export"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(DeckCraft, "file.close"), (CommandKind::Risky, Some(Discard)));
        assert_eq!(kind(DeckCraft, "file.recovery.discard"), (CommandKind::Risky, Some(Files)));
        assert_eq!(kind(DeckCraft, "slide.new"), (CommandKind::Modify, None));
        assert_eq!(kind(GridCraft, "macro.run"), (CommandKind::Risky, Some(Code)));
        assert_eq!(kind(GridCraft, "file.exportPdf"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(GridCraft, "app.quit"), (CommandKind::Risky, Some(Quit)));
        assert_eq!(kind(GridCraft, "cell.set"), (CommandKind::Modify, None));
        assert_eq!(kind(WordCraft, "file.rename"), (CommandKind::Risky, Some(Files)));
        assert_eq!(kind(WordCraft, "file.exportPdf"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(WordCraft, "proof.installPack"), (CommandKind::Risky, Some(Outside)));
        assert_eq!(kind(WordCraft, "text.insert"), (CommandKind::Modify, None));
        assert_eq!(kind(PdfCraft, "export.docx"), (CommandKind::Risky, Some(Overwrite)), "`export.*`");
        assert_eq!(kind(PdfCraft, "redact.apply"), (CommandKind::Risky, Some(Discard)));
        assert_eq!(kind(PdfCraft, "tools.js_console"), (CommandKind::Risky, Some(Code)));
        assert_eq!(kind(PdfCraft, "page.rotate"), (CommandKind::Modify, None));
        assert_eq!(kind(CADCraft, "lisp"), (CommandKind::Risky, Some(Code)));
        assert_eq!(kind(CADCraft, "closeall"), (CommandKind::Risky, Some(Discard)));
        assert_eq!(kind(CADCraft, "exportpdf"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(CADCraft, "line"), (CommandKind::Modify, None));
        assert_eq!(kind(SolidCraft, "file.open_in_easyprint"), (CommandKind::Risky, Some(Outside)), "uploads the model");
        assert_eq!(kind(SolidCraft, "file.export_stl"), (CommandKind::Risky, Some(Overwrite)), "`file.export*`");
        assert_eq!(kind(SolidCraft, "file.new"), (CommandKind::Risky, Some(Discard)));
        assert_eq!(kind(SolidCraft, "sketch.line"), (CommandKind::Modify, None));
        assert_eq!(kind(TextureCraft, "project.new"), (CommandKind::Risky, Some(Discard)), "it does not ask");
        assert_eq!(kind(TextureCraft, "file.exportTextures"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(TextureCraft, "material.link.cook"), (CommandKind::Risky, Some(Code)), "runs materialcraft-cli");
        assert_eq!(kind(TextureCraft, "layer.add.fill"), (CommandKind::Modify, None));
        assert_eq!(kind(MaterialCraft, "file.newPackage"), (CommandKind::Risky, Some(Discard)), "it does not ask");
        assert_eq!(kind(MaterialCraft, "file.export"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(MaterialCraft, "file.sendToTextureCraft"), (CommandKind::Risky, Some(Outside)));
        assert_eq!(kind(MaterialCraft, "graph.node.add"), (CommandKind::Modify, None));
        // AniCraft: what its `confirm: true` would do, and what is risky without it.
        assert_eq!(kind(AniCraft, "file.export_gif"), (CommandKind::Risky, Some(Overwrite)), "`file.export_*`");
        assert_eq!(kind(AniCraft, "file.save"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(AniCraft, "file.open"), (CommandKind::Risky, Some(Discard)));
        assert_eq!(kind(AniCraft, "file.discard_recovery"), (CommandKind::Risky, Some(Files)));
        assert_eq!(kind(AniCraft, "plugin.install"), (CommandKind::Risky, Some(Code)));
        assert_eq!(kind(AniCraft, "plugin.run"), (CommandKind::Risky, Some(Code)));
        assert_eq!(kind(AniCraft, "draw.rect"), (CommandKind::Modify, None));
        assert_eq!(kind(AniCraft, "doc.info"), (CommandKind::Read, None));
        assert_eq!(kind(PhotoCraft, "ui.screenshot"), (CommandKind::Risky, Some(Overwrite)), "with a path it replaces the file");
        // PhotoCraft 0.15's contour library: deleting and replacing are permanent profile changes
        // (`load` only with `mode: "replace"`, in the policy); the rest follows the name rules.
        assert_eq!(kind(PhotoCraft, "layer.layerStyle.contours.delete"), (CommandKind::Risky, Some(Profile)));
        assert_eq!(kind(PhotoCraft, "layer.layerStyle.contours.load"), (CommandKind::Risky, Some(Profile)));
        assert_eq!(kind(PhotoCraft, "layer.layerStyle.contours.new"), (CommandKind::Modify, None));
        assert_eq!(kind(PhotoCraft, "layer.layerStyle.contours.list"), (CommandKind::Read, None));
        assert_eq!(kind(PhotoCraft, "layer.layerStyle.contours.save"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(classify(PhotoCraft, "layer.layerStyle.contours.save").basis, "*.save*, *.export*");
        // Other apps' contours stay as the name rules say.
        assert_eq!(kind(VectorCraft, "layer.layerStyle.contours.delete"), (CommandKind::Modify, None));
        // Harmless although the name looks risky: only the catalog changes.
        assert_eq!(kind(LightCraft, "photo.deletePermanently"), (CommandKind::Modify, None));
        assert_eq!(kind(LightCraft, "keyword.purgeUnused"), (CommandKind::Modify, None));
        assert_eq!(classify(LightCraft, "keyword.purgeUnused").basis, DOC);
        assert_eq!(kind(EffectCraft, "file.incrementAndSave"), (CommandKind::Modify, None));
        // SoundCraft: the microphone and writing files.
        assert_eq!(kind(SoundCraft, "mix.record_arm"), (CommandKind::Risky, Some(Outside)));
        assert_eq!(kind(SoundCraft, "transport.record"), (CommandKind::Risky, Some(Outside)));
        assert_eq!(kind(SoundCraft, "file.bounce_stems"), (CommandKind::Risky, Some(Overwrite)));
        assert_eq!(kind(SoundCraft, "file.export_midi"), (CommandKind::Risky, Some(Overwrite)), "`file.export_*`");
        assert_eq!(kind(SoundCraft, "midi.note_add"), (CommandKind::Modify, None));
        // FigCraft 0.10: plug-in code, settings that save files, and no `plugin.wasm` (it never existed).
        assert_eq!(kind(FigCraft, "widget.insert"), (CommandKind::Risky, Some(Code)));
        assert_eq!(kind(FigCraft, "pref.autoSave"), (CommandKind::Risky, Some(Profile)));
        assert_eq!(classify(FigCraft, "plugin.wasm").basis, "plugin.*, script.*, *.install*, *.download*", "only by name now");
        assert_eq!(classify(SoundCraft, "app.quit").note, Some("does not ask: an unsaved session is lost"));
    }

    #[test]
    fn name_rules() {
        let app = CraftApp::VectorCraft;
        let cases: &[(&str, CommandKind, Option<Risk>)] = &[
            ("document.inspect", CommandKind::Read, None),
            ("engine.commands", CommandKind::Read, None),
            ("layer.list", CommandKind::Read, None),
            ("file.newPresets.list", CommandKind::Read, None),
            ("export.presets.list", CommandKind::Read, None),
            ("prefs.get", CommandKind::Read, None),
            ("selection.getBounds", CommandKind::Read, None),
            ("document.info", CommandKind::Read, None),
            ("ui.screenshot", CommandKind::Read, None),
            ("text.listen", CommandKind::Modify, None),
            ("shape.rectangle", CommandKind::Modify, None),
            ("layer.delete", CommandKind::Modify, None),
            ("edit.clear", CommandKind::Modify, None),
            ("view.close", CommandKind::Modify, None),
            ("window.quit", CommandKind::Risky, Some(Quit)),
            ("document.closeOthers", CommandKind::Risky, Some(Discard)),
            ("project.revertToSaved", CommandKind::Risky, Some(Discard)),
            ("document.save", CommandKind::Risky, Some(Overwrite)),
            ("file.saveACopy", CommandKind::Risky, Some(Overwrite)),
            ("document.exportPdf", CommandKind::Risky, Some(Overwrite)),
            ("brushes.presets.delete", CommandKind::Risky, Some(Files)),
            ("file.newPresets.delete", CommandKind::Risky, Some(Files)),
            ("window.workspace.delete", CommandKind::Risky, Some(Files)),
            ("swatch.delete", CommandKind::Modify, None),
            ("mediaCache.clean", CommandKind::Risky, Some(Files)),
            ("object.path.cleanUp", CommandKind::Modify, None),
            ("text.discardEmpty", CommandKind::Modify, None),
            ("file.discardChanges", CommandKind::Risky, Some(Discard)),
            ("select.save", CommandKind::Modify, None),
            ("object.pattern.saveCopy", CommandKind::Modify, None),
            ("document.exportSettings", CommandKind::Modify, None),
            ("clipboard.exportPdf", CommandKind::Modify, None),
            ("ui.savePdfDialog", CommandKind::Modify, None),
            ("plugin.dialog", CommandKind::Modify, None),
            ("text.fontList", CommandKind::Read, None),
            ("select.savedList", CommandKind::Read, None),
            ("shortcuts.reset", CommandKind::Risky, Some(Profile)),
            ("pdf.preset.import", CommandKind::Risky, Some(Profile)),
            ("library.import", CommandKind::Modify, None),
            ("plugin.load", CommandKind::Risky, Some(Code)),
            ("effects.plugins.load", CommandKind::Risky, Some(Code)),
            ("models.download", CommandKind::Risky, Some(Code)),
            ("prefs.resetAll", CommandKind::Risky, Some(Profile)),
            ("document.print", CommandKind::Risky, Some(Outside)),
            ("photo.editInOther", CommandKind::Risky, Some(Outside)),
        ];
        for (id, k, risk) in cases {
            assert_eq!(kind(app, id), (*k, *risk), "{id}");
        }
        assert_eq!(classify(app, "shape.rectangle").basis, UNKNOWN);
        assert_eq!(classify(app, "layer.list").basis, "*.list*");
    }

    #[test]
    fn every_documented_command_is_risky_or_marked_harmless_on_purpose() {
        for app in CraftApp::ALL {
            for d in documented(*app) {
                let c = classify(*app, d.pattern.trim_end_matches('*'));
                assert_eq!(c.basis, DOC, "{app} {}: a pattern earlier in the list hides it", d.pattern);
                assert_eq!(c.risk, d.risk, "{app} {}", d.pattern);
            }
        }
    }

    /// Each listed command is in its app's section of `docs/APPS.md`, so the lists follow
    /// the document and the document stays the place to change them.
    #[test]
    fn documented_commands_are_in_the_document() {
        let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/APPS.md")).unwrap();
        for app in CraftApp::ALL {
            let heading = format!("\n## {}\n", app.display_name());
            let start = doc.find(&heading).unwrap_or_else(|| panic!("{heading:?}"));
            let rest = &doc[start + heading.len()..];
            let section = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
            for d in documented(*app) {
                let named = section.contains(&format!("`{}`", d.pattern)) || section.contains(&format!("`{} ", d.pattern));
                assert!(named, "{app}: `{}` is not in its section of docs/APPS.md", d.pattern);
            }
        }
    }

    /// Every app's headless list, in the shape its `<app>-cli` gives it
    /// (`crates/testkit/fixtures/craft/<app>/headless-commands.json`), reads like `engine.commands`.
    #[test]
    fn headless_lists_of_every_app() {
        use CraftApp::*;
        for app in CraftApp::ALL {
            let text = craftcrew_testkit::fixture_headless_commands(*app);
            let commands = headless_commands(text).unwrap_or_else(|e| panic!("{app}: {e}"));
            let list = commands.as_array().unwrap();
            let parsed = parse(*app, &commands);
            assert_eq!(parsed.len(), list.len(), "{app}");
            assert!(parsed.iter().all(|c| c.label.is_some() && !c.basis.is_empty()), "{app}: {parsed:?}");
            assert!(list.iter().all(|c| c.get("menu").is_none_or(|m| m.is_array() || m.is_null())), "{app}: menus are lists");
        }
        let way: Vec<HeadlessList> = CraftApp::ALL.iter().map(|a| headless_list(*a)).collect();
        assert_eq!(way.iter().filter(|w| matches!(w, HeadlessList::Cli(_))).count(), 1, "only FigCraft from `commands --json`");
        assert_eq!(headless_list(FigCraft), HeadlessList::Cli(&["commands", "--json"]));
        assert_eq!(headless_list(DesignCraft), HeadlessList::Tool("list_commands"));
        assert_eq!(headless_list(VectorCraft), HeadlessList::Tool("command_list"));

        // DesignCraft wraps the list; FigCraft's menu is one string; EffectCraft leaves out `params`.
        let design = parse(DesignCraft, &headless_commands(craftcrew_testkit::fixture_headless_commands(DesignCraft)).unwrap());
        assert_eq!(design.iter().find(|c| c.id == "file.new").unwrap().menu, ["File", "New"]);
        let fig = parse(FigCraft, &headless_commands(craftcrew_testkit::fixture_headless_commands(FigCraft)).unwrap());
        assert_eq!(fig.iter().find(|c| c.id == "select.children").unwrap().menu, ["Object", "Select layer"]);
        assert!(fig.iter().find(|c| c.id == "node.create").unwrap().menu.is_empty(), "menu: null");
        let effect = parse(EffectCraft, &headless_commands(craftcrew_testkit::fixture_headless_commands(EffectCraft)).unwrap());
        assert_eq!(effect.iter().find(|c| c.id == "file.newProject").unwrap().params, None);
        assert_eq!(effect.iter().find(|c| c.id == "file.save").unwrap().kind, CommandKind::Risky);
        let photo = parse(PhotoCraft, &headless_commands(craftcrew_testkit::fixture_headless_commands(PhotoCraft)).unwrap());
        assert_eq!(photo.iter().find(|c| c.id == "file.close").unwrap().risk, Some(Discard), "classified as the app's own list");

        // What is not a list.
        assert!(headless_commands("[]").unwrap_err().contains("no commands"), "DesignCraft's `commands --json`");
        assert!(headless_commands("569 commands (id — label [menu]): node.create* — Create layer").unwrap_err().contains("not JSON"));
        assert!(headless_commands(r#"{"error": "x"}"#).unwrap_err().contains("no `commands`"));
    }

    fn fixture(app: CraftApp, version: &str) -> Value {
        let file = format!("{}/../testkit/fixtures/craft/{}/capabilities-{version}.json", env!("CARGO_MANIFEST_DIR"), app.as_str());
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    #[test]
    fn suspicious_words() {
        let cases: &[(&str, &str, Option<&str>)] = &[
            ("variable.loadLibrary", "", Some("load")),
            ("layer.layerStyle.contours.delete", r#"{"name":str} → {deleted, count}"#, Some("delete")),
            ("tools.nextBrush", "{}", None),
            ("layerComp.reorder", r#"{"comp":id|name?,"index":integer (zero-based final position)}"#, None),
            ("clip.remove_sync_point", "", Some("remove")),
            ("guide.moveBy", "vertical guides move by dx", None),
            ("type.systemLayout", "so small type does not run together", None),
            ("contours.load", r#"{"mode":"append"|"replace"="append"}"#, Some("load")),
            ("layer.xmpMetadata", r#"null removes it"#, None),
            ("type.ruby", "remove?: bool", Some("remove")),
            ("app.unloadAll", "", None),
        ];
        for (id, params, word) in cases {
            assert_eq!(suspicious_in(id, params), *word, "{id}");
        }
        assert_eq!(words("loadLibrary.XMLData_v2"), ["load", "library", "xmldata", "v2"]);
    }

    /// The updates of 24 Oct 2026, from the stored lists (trimmed: the new commands, a few
    /// changed and unchanged ones).
    #[test]
    fn what_an_update_brought() {
        use CraftApp::*;
        let photo = summarize(PhotoCraft, "0.12.0", &fixture(PhotoCraft, "0.12.0"), "0.15.1", &fixture(PhotoCraft, "0.15.1"), false, &[]);
        assert_eq!(photo.previous.as_deref(), Some("0.12.0"));
        assert_eq!(photo.added.len(), 11);
        assert_eq!((photo.removed.len(), photo.changed.len()), (0, 2));
        // The contour commands the document names now are risky by it, the rest by name or edits.
        assert!(photo.suspicious.is_empty(), "{:?}", photo.suspicious);
        // Before `docs/APPS.md` named it, `contours.delete` was an edit by default, and suspicious.
        let list = parse(PhotoCraft, &fixture(PhotoCraft, "0.15.1"));
        let by_id = |id: &str| list.iter().find(|c| c.id == id).cloned().unwrap();
        let undocumented =
            CommandInfo { kind: CommandKind::Modify, risk: None, note: None, basis: UNKNOWN.to_owned(), ..by_id("layer.layerStyle.contours.delete") };
        assert_eq!(suspicious_word(&undocumented), Some("delete"));
        assert!(!suspicious(&by_id("tools.nextBrush")) && !suspicious(&by_id("layerComp.reorder")) && !suspicious(&by_id("layer.xmpMetadata")));

        let vector = summarize(VectorCraft, "0.14.0", &fixture(VectorCraft, "0.14.0"), "0.16.0", &fixture(VectorCraft, "0.16.0"), false, &[]);
        assert_eq!(vector.added.len(), 8);
        assert_eq!(vector.suspicious, ["effect.lightingPreset", "type.ruby", "variable.loadLibrary"]);

        // Back to the older one: for information; a documented risky command it lacks is named.
        let back =
            summarize(PhotoCraft, "0.15.1", &fixture(PhotoCraft, "0.15.1"), "0.12.0", &fixture(PhotoCraft, "0.12.0"), true, &["layerComp.reorder"]);
        assert!(back.informative && back.suspicious.is_empty());
        assert_eq!(back.removed.len(), 11);
        // (`contours.save` is risky by a name rule, not by the document.)
        assert_eq!(back.removed_documented, ["layer.layerStyle.contours.delete", "layer.layerStyle.contours.load", "layerComp.reorder"]);
    }

    #[test]
    fn a_headless_list_is_compared_without_the_window_commands() {
        let app = json!([{"id": "app.quit", "label": "Quit", "ui": true}, {"id": "file.new", "label": "New"}, "layer.list"]);
        let cli = json!([{"id": "file.new", "label": "New"}, "layer.list"]);
        assert_eq!(without_ui(&app), cli);
        // As read: `app.quit` looks gone, a documented risky command.
        let raw = summarize(CraftApp::VectorCraft, "0.17.0", &app, "0.18.0", &cli, false, &[]);
        assert_eq!(raw.removed_documented, ["app.quit"]);
        let fair = summarize(CraftApp::VectorCraft, "0.17.0", &without_ui(&app), "0.18.0", &without_ui(&cli), false, &[]);
        assert!(fair.removed.is_empty() && fair.removed_documented.is_empty() && fair.added.is_empty(), "{fair:?}");
    }

    #[test]
    fn parsing_and_filtering() {
        let raw = json!([
            {"id": "file.new", "label": "New…", "menu": ["File"], "shortcut": "Cmd+N", "params": "{width?}", "enabled": true},
            {"id": "app.quit", "label": "Quit", "menu": ["VectorCraft"], "shortcut": null, "params": null, "enabled": true, "ui": true},
            "layer.list",
            {"label": "no id"},
            {"id": "file.new"},
        ]);
        let cmds = parse(CraftApp::VectorCraft, &raw);
        let ids: Vec<&str> = cmds.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["app.quit", "file.new", "layer.list"]);
        let quit = &cmds[0];
        assert_eq!((quit.kind, quit.risk, quit.ui, quit.params.clone()), (CommandKind::Risky, Some(Quit), true, None));
        assert_eq!(cmds[1].menu, ["File"]);
        assert_eq!(cmds[1].shortcut.as_deref(), Some("Cmd+N"));
        assert_eq!(cmds[2].label, None);
        assert_eq!(parse(CraftApp::VectorCraft, &json!({"commands": ["a.b"]})).len(), 1);
        assert!(parse(CraftApp::VectorCraft, &json!("nope")).is_empty());

        assert_eq!(filter(cmds.clone(), "QUIT").len(), 1);
        assert_eq!(filter(cmds.clone(), "new…").len(), 1, "labels too");
        assert_eq!(filter(cmds, "").len(), 3);
    }

    #[test]
    fn differences_between_versions() {
        let old = json!([
            {"id": "file.new", "params": "{width?}"},
            {"id": "shape.rectangle", "label": "Rectangle"},
            {"id": "shape.gone"},
            {"id": "layer.new", "enabled": false},
        ]);
        let new = json!([
            {"id": "file.new", "params": "{width?, height?}"},
            {"id": "shape.rectangle", "label": "Rectangle"},
            {"id": "shape.star", "label": "Star"},
            {"id": "layer.new", "enabled": true},
        ]);
        let d = diff(CraftApp::VectorCraft, "0.8.0", &old, "0.9.0", &new);
        let ids = |v: &[CommandInfo]| v.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&d.added), ["shape.star"]);
        assert_eq!(ids(&d.removed), ["shape.gone"]);
        assert_eq!(d.changed.len(), 1, "`enabled` alone is no change");
        assert_eq!(d.changed[0].new.params, Some(json!("{width?, height?}")));
        assert_eq!((d.old.as_str(), d.new.as_str()), ("0.8.0", "0.9.0"));
    }
}
