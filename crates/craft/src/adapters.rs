//! Opening, exporting and importing in each official app, for transfers without AI
//! (`docs/APPS.md` › <app> › Document commands). Every app names these differently, so
//! each has a small adapter that turns an action into requests on its control channel:
//!
//! - an **engine command** (`engine.execute {command, params}`): checked, at work, against the
//!   `engine.commands` of the installed version ([`check`]); a command that version lacks makes the
//!   action unsupported, never an error;
//! - a **method** of the channel (`app.open`, `app.save`, `app.export`): part of the app's
//!   protocol, not listed in `engine.commands`; only those the document's summary table gives the
//!   app are used ([`METHODS`]);
//! - a **look at the open documents** (`ui.inspect`), for a plan that works with two of them:
//!   placing into PhotoCraft opens the file as a document of its own, copies its layers into the
//!   one that was active and closes it again, and each of those requests names a document by its
//!   index ([`Call::Documents`], [`Docs`]).
//!
//! | app | new | open | export | import / place | save as |
//! |---|---|---|---|---|---|
//! | VectorCraft | `file.new` | `document.open` | `document.export {format}` | `file.place` | `file.saveAs` |
//! | PhotoCraft | `file.new` | method `app.open` | method `app.save` (format by extension) | method `app.open`, `layer.copyToDocument`, `file.close` (automation refuses `file.place*`) | method `app.save` |
//! | LightCraft | `app.newLibrary {path}` | `app.openLibrary` | `app.export {path, format}` | `library.import {mode: copy}` | — (no save: every change is written at once) |
//! | DesignCraft | `file.new` | `file.open` | `file.exportPdf` / `exportEpub` / `exportIdml` / `exportHtml` / `exportText`, method `app.export` (PNG/JPEG) | `file.place` | `file.saveAs` |
//! | EffectCraft | `file.newProject` + `comp.new` | `file.open` | `comp.saveFrameAs*` (a frame), `renderQueue.add` + `renderQueue.render` (video), `file.exportLottie` | `file.import` | `file.saveAs` |
//! | FilmCraft | `file.newProject` | `file.open` | `file.exportFrame` (a frame), `file.exportMedia` (video, audio) | `file.import` | `file.saveAs` |
//! | FigCraft | `file.new` | `file.open` | `file.export {path, format}` (the selection, else the page) | `file.import` | `file.saveAs` |
//! | SoundCraft | `session.new` | `session.open` | `file.bounce_mix {path, format}` (wav, aiff, flac; the whole mix) | `file.import_audio` (a new track) | `session.save_as` (`.scraft`) |
//! | GridCraft | `file.new` | `file.open` | `file.exportPdf {path, sheets: "all"}`, `file.exportCsv` (the active sheet), `file.exportHtml`, `file.saveAs` to `.tsv`/`.json` (no image export) | `insert.picture` (PNG, JPEG), `data.getData` (CSV, TSV, JSON: a table on a new sheet) | `file.saveAs` (`.xlsx`) |
//! | WordCraft | `file.new {template: "blank"}` | `file.open` | `file.exportPdf`, `file.exportPng {page: 1}`, `file.saveAs` to docx/odt/rtf/html/md/txt (a copy) | `insert.picture` (no SVG), `insert.textFromFile` (text) | `file.saveAs` (`.docx`) |
//! | PdfCraft | — | — | — | — | — (used only headless: an agent opens, combines and exports with its tools in the task folder) |
//! | AniCraft | — | — | — | — | — (used only headless: an agent draws, animates and exports with its commands in the task folder) |
//! | CADCraft | `new {metric: true}` | `open` (DXF, DWG, SVG) | `exportpdf {paper: "A4", fit: true}`, `export {format}` (svg, png, dxf, dwg) | `import` (DXF, DWG), `imageattach` (PNG, JPEG, BMP, TIFF) | `saveas` (`.dxf`) |
//! | SolidCraft | `file.new {name}` | `doc.open` (`.sc`, STEP, IGES, meshes, DXF, SVG) | `file.export {path, format}` (stl, step, 3mf, obj) | `file.insert_step` (STEP, IGES), `file.insert_mesh` (STL, OBJ, 3MF, glTF), `sketch.insert_svg` (SVG) | `file.save_as` (`.sc`) |
//! | TextureCraft | `project.new` | `file.open` (`.tcraft`) | `file.exportMesh {path, format}` (glb, usdz, obj, usda, usdc), `file.exportTextures {dir, format}` (png, tga, exr: a folder of maps) | `resource.import` (an image as a resource) | `file.saveAs` (`.tcraft`) |
//! | MaterialCraft | `file.newPackage` + `file.new {template: "pbr"}` | `file.open` (`.sbs`) | `file.export {dir, format}` (png, jpg, tga, exr: one map per output), `file.exportMaterial` (`.mcmat`) | `file.importBitmap` (an image or SVG as a resource) | `file.saveAs` (`.sbs`) |
//! | DeckCraft | `file.new {size}` (points) | `file.open` | `file.export {path, format}` (pdf, pptx, png and jpeg of every slide, gif) | `insert.picture` / `insert.video` / `insert.audio` by extension, `slide.reuse` for a deck | `file.saveAs` (`.deckcraft`) |

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use craftcrew_proto::CraftApp;
use serde_json::{Value, json};

use crate::control::{ControlClient, ControlError};

/// What an adapter can be asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Operation {
    NewDoc,
    Open,
    Export,
    ImportOrPlace,
    SaveAs,
}

impl Operation {
    pub const ALL: [Operation; 5] = [Operation::NewDoc, Operation::Open, Operation::Export, Operation::ImportOrPlace, Operation::SaveAs];

    /// For people.
    pub const fn label(self) -> &'static str {
        match self {
            Operation::NewDoc => "new document",
            Operation::Open => "open file",
            Operation::Export => "export",
            Operation::ImportOrPlace => "import / place",
            Operation::SaveAs => "save as",
        }
    }
}

/// One request on the control channel.
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    /// `engine.execute {command, params}`.
    Command { id: &'static str, params: Value },
    /// A method of the channel (`app.open`, `app.save`, `app.export`).
    Method { name: &'static str, params: Value },
    /// `ui.inspect`, read for the open documents: the index of the active one is kept as `keep`
    /// for the requests after it, whose params name it with [`Doc::param`] ([`Docs`]). `file`:
    /// the file that document must be (the one the plan just opened), so that a document the
    /// user switched to meanwhile is never taken for it.
    Documents { keep: Doc, file: Option<String> },
    /// An engine command on the document the plan itself opened from a file and did not change
    /// (closing it loses nothing): decided as a change, whatever the app's risky list says.
    Own { id: &'static str, params: Value },
    /// An engine command sent only when the installed version has it ([`check`] leaves it out
    /// otherwise).
    Optional { id: &'static str, params: Value },
}

impl Call {
    fn command(id: &'static str, params: Value) -> Self {
        Call::Command { id, params }
    }

    fn method(name: &'static str, params: Value) -> Self {
        Call::Method { name, params }
    }

    /// The method and params as sent; a document kept while the plan runs is still its
    /// placeholder ([`Self::request_with`] fills it in).
    pub fn request(&self) -> (&'static str, Value) {
        match self {
            Call::Command { id, params } | Call::Own { id, params } | Call::Optional { id, params } => {
                ("engine.execute", json!({"command": id, "params": params}))
            }
            Call::Method { name, params } => (name, params.clone()),
            Call::Documents { .. } => ("ui.inspect", json!({})),
        }
    }

    /// The method and params as sent, with the documents `docs` has kept so far.
    pub fn request_with(&self, docs: &Docs) -> Result<(&'static str, Value), String> {
        let (method, params) = self.request();
        Ok((method, docs.fill(&params)?))
    }

    /// The engine command's id.
    pub fn command_id(&self) -> Option<&'static str> {
        match self {
            Call::Command { id, .. } | Call::Own { id, .. } | Call::Optional { id, .. } => Some(id),
            Call::Method { .. } | Call::Documents { .. } => None,
        }
    }

    /// For a message: the command's id or the method's name.
    pub fn name(&self) -> &'static str {
        match self {
            Call::Method { name, .. } => name,
            Call::Documents { .. } => "ui.inspect",
            Call::Command { id, .. } | Call::Own { id, .. } | Call::Optional { id, .. } => id,
        }
    }
}

/// A document a plan works with, known by its index only while the plan runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doc {
    /// The one that was active when the plan began: where the file is placed.
    Target,
    /// The one the plan opened from the file.
    Opened,
}

impl Doc {
    const KEY: &'static str = "$document";

    const fn word(self) -> &'static str {
        match self {
            Doc::Target => "target",
            Doc::Opened => "opened",
        }
    }

    /// What stands for this document's index in a request's params until it is known.
    pub fn param(self) -> Value {
        json!({Self::KEY: self.word()})
    }
}

/// The documents a plan has read so far ([`Call::Documents`]): indexes of the app's tabs, counted
/// from zero as the app's commands take them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Docs {
    target: Option<u64>,
    opened: Option<u64>,
    /// How many documents were open at the last look.
    count: usize,
}

impl Docs {
    /// Keep the active document of `inspect` (a `ui.inspect` reply of `app`) as `keep`. An error
    /// says why the plan cannot go on: no document to place into, the file did not open as a
    /// document of its own, or another document is active than the one just opened.
    pub fn keep(&mut self, app: CraftApp, keep: Doc, file: Option<&str>, inspect: &Value) -> Result<(), String> {
        let name = app.display_name();
        let (list, active) = open_documents(inspect);
        let active = active.filter(|a| (*a as usize) < list.len());
        match keep {
            Doc::Target => {
                let Some(active) = active else {
                    return Err(format!("{name} has no open document to place into: open or make one first"));
                };
                (self.target, self.count) = (Some(active), list.len());
            }
            Doc::Opened => {
                let what = file.unwrap_or("the file");
                let (Some(target), Some(active)) = (self.target, active) else {
                    return Err(format!("{name} did not open {what} as a document of its own; nothing was copied"));
                };
                if list.len() != self.count + 1 {
                    return Err(format!(
                        "{name} did not open {what} as a document of its own ({} open before, {} after); nothing was copied",
                        self.count,
                        list.len()
                    ));
                }
                // A tab that appeared at or before the target moved the target one up.
                let target = if active <= target { target + 1 } else { target };
                let entry = list.get(active as usize);
                if let (Some(entry), Some(file)) = (entry, file)
                    && !is_file(entry, file)
                {
                    let title = ["name", "title"].iter().find_map(|k| entry.get(*k).and_then(Value::as_str)).unwrap_or("another document");
                    return Err(format!(
                        "the active document of {name} is \"{title}\", not {file}, which was just opened: the documents were switched meanwhile. \
                         Nothing was copied and nothing closed; {file} may still be open as a document of its own"
                    ));
                }
                (self.target, self.opened, self.count) = (Some(target), Some(active), list.len());
            }
        }
        Ok(())
    }

    /// The index kept for `doc`.
    pub fn index(&self, doc: Doc) -> Option<u64> {
        match doc {
            Doc::Target => self.target,
            Doc::Opened => self.opened,
        }
    }

    /// `params` with every [`Doc::param`] replaced by its index. An error for one not kept yet.
    pub fn fill(&self, params: &Value) -> Result<Value, String> {
        match params {
            Value::Object(map) => {
                if map.len() == 1
                    && let Some(word) = map.get(Doc::KEY).and_then(Value::as_str)
                {
                    let doc = [Doc::Target, Doc::Opened].into_iter().find(|d| d.word() == word);
                    return doc.and_then(|d| self.index(d)).map(Value::from).ok_or_else(|| format!("the {word} document's index is not known yet"));
                }
                map.iter().map(|(k, v)| Ok((k.clone(), self.fill(v)?))).collect::<Result<serde_json::Map<_, _>, String>>().map(Value::Object)
            }
            Value::Array(items) => items.iter().map(|v| self.fill(v)).collect::<Result<Vec<_>, _>>().map(Value::Array),
            other => Ok(other.clone()),
        }
    }
}

/// The open documents of a `ui.inspect` reply and the index of the active one: PhotoCraft's
/// `session.documents` with `session.active`, the others' `documents` with `activeDocument`.
fn open_documents(inspect: &Value) -> (&[Value], Option<u64>) {
    let session = inspect.get("session");
    if let Some(list) = session.and_then(|s| s.get("documents")).and_then(Value::as_array) {
        return (list, session.and_then(|s| s.get("active")).and_then(Value::as_u64));
    }
    match inspect.get("documents").and_then(Value::as_array) {
        Some(list) => (list, inspect.get("activeDocument").and_then(Value::as_u64)),
        None => (&[], None),
    }
}

/// Is the document `entry` (of a `ui.inspect` reply) the file at `file`? By its `path` when it
/// says one, else by its name; an entry that says neither is taken for it.
fn is_file(entry: &Value, file: &str) -> bool {
    if let Some(path) = entry.get("path").and_then(Value::as_str) {
        return path == file;
    }
    let wanted = Path::new(file).file_name().and_then(|n| n.to_str()).unwrap_or(file);
    match ["name", "title"].iter().find_map(|k| entry.get(*k).and_then(Value::as_str)) {
        Some(name) => name == wanted || Path::new(name).file_stem() == Path::new(wanted).file_stem(),
        None => true,
    }
}

/// How an action is done, or why it cannot be.
#[derive(Debug, Clone, PartialEq)]
pub enum Plan {
    /// These requests, in order.
    Calls(Vec<Call>),
    /// Why not (for people); a transfer then goes through an agent.
    Unsupported(String),
}

impl Plan {
    pub fn is_supported(&self) -> bool {
        matches!(self, Plan::Calls(_))
    }

    /// The file the plan writes or reads: the first `path` / `output` / `paths[0]` among its
    /// requests' params.
    pub fn target(&self) -> Option<PathBuf> {
        let Plan::Calls(calls) = self else { return None };
        calls.iter().find_map(|call| {
            let params = match call {
                Call::Command { params, .. } | Call::Method { params, .. } | Call::Own { params, .. } | Call::Optional { params, .. } => params,
                Call::Documents { .. } => return None,
            };
            let path = params.get("path").or_else(|| params.get("output")).or_else(|| params.get("paths").and_then(|p| p.get(0)));
            path.and_then(Value::as_str).map(PathBuf::from)
        })
    }
}

/// A new document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewDoc {
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// Where it lives when the app needs a place for it (a LightCraft library: an empty folder).
    pub folder: Option<PathBuf>,
}

/// The channel methods each app has (`docs/APPS.md` › Common protocol, the summary
/// table): `app.open` / `app.save` for VectorCraft, PhotoCraft, DesignCraft; `app.export` for
/// VectorCraft and DesignCraft (in LightCraft it is a command).
pub const METHODS: &[(CraftApp, &[&str])] = &[
    (CraftApp::VectorCraft, &["app.open", "app.save", "app.export"]),
    (CraftApp::PhotoCraft, &["app.open", "app.save"]),
    (CraftApp::LightCraft, &[]),
    (CraftApp::DesignCraft, &["app.open", "app.save", "app.export"]),
    (CraftApp::EffectCraft, &[]),
    (CraftApp::FilmCraft, &[]),
    (CraftApp::FigCraft, &[]),
    (CraftApp::SoundCraft, &[]),
    // `app.open` / `app.save` / `app.export` exist, but the commands do the same with a path.
    (CraftApp::DeckCraft, &[]),
    // `app.open` / `app.save` exist; the commands take the same paths.
    (CraftApp::GridCraft, &[]),
    (CraftApp::WordCraft, &[]),
    (CraftApp::PdfCraft, &[]),
    // `app.open` exists; the commands take the same paths.
    (CraftApp::CADCraft, &[]),
    (CraftApp::SolidCraft, &[]),
    // The `command.run` channel has no `app.*` methods.
    (CraftApp::TextureCraft, &[]),
    (CraftApp::MaterialCraft, &[]),
    // No channel at all.
    (CraftApp::AniCraft, &[]),
];

fn has_method(app: CraftApp, name: &str) -> bool {
    METHODS.iter().any(|(a, methods)| *a == app && methods.contains(&name))
}

/// An app's adapter.
pub trait CraftAdapter: Sync {
    fn app(&self) -> CraftApp;
    /// What [`Self::export`] can write (lowercase, as the app names them).
    fn export_formats(&self) -> &'static [&'static str];
    fn new_doc(&self, doc: &NewDoc) -> Plan;
    fn open(&self, path: &Path) -> Plan;
    /// The active document as `format` at `path` (an app that takes the format from the extension
    /// gets `path` with that extension).
    fn export(&self, path: &Path, format: &str) -> Plan;
    fn import_or_place(&self, path: &Path) -> Plan;
    fn save_as(&self, path: &Path) -> Plan;

    /// The plan for `op` (`format` for [`Operation::Export`]).
    fn plan(&self, op: Operation, path: &Path, format: &str) -> Plan {
        match op {
            Operation::NewDoc => {
                let name = path.file_stem().and_then(|n| n.to_str()).unwrap_or("CraftCrew").to_owned();
                self.new_doc(&NewDoc { name, width: 1920, height: 1080, folder: Some(path.to_owned()) })
            }
            Operation::Open => self.open(path),
            Operation::Export => self.export(path, format),
            Operation::ImportOrPlace => self.import_or_place(path),
            Operation::SaveAs => self.save_as(path),
        }
    }
}

fn p(path: &Path) -> String {
    path.display().to_string()
}

fn unsupported_format(app: CraftApp, format: &str, formats: &[&str]) -> Plan {
    Plan::Unsupported(format!("{} does not export the format \"{format}\" (it can: {})", app.display_name(), formats.join(", ")))
}

/// `path` with the extension `ext`.
fn with_ext(path: &Path, ext: &str) -> PathBuf {
    path.with_extension(ext)
}

// ---- the apps ----------------------------------------------------------------------------------

struct VectorCraft;

impl CraftAdapter for VectorCraft {
    fn app(&self) -> CraftApp {
        CraftApp::VectorCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["svg", "svgz", "pdf", "png", "jpg", "webp", "gif", "tiff", "bmp", "eps", "dxf", "emf", "wmf", "psd"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("file.new", json!({"name": d.name, "width": d.width, "height": d.height, "units": "px"}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("document.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        // The document keeps its own path.
        let mut params = json!({"path": p(&with_ext(path, format)), "format": format});
        // A picture at one pixel per point, said outright: without `ppi` and `scale` a newer
        // VectorCraft (0.24+) renders at the document's raster effects resolution (often 300
        // ppi), and the next app would get a picture four times the size the document says.
        if VECTORCRAFT_RASTER.contains(&format) {
            params["scale"] = json!(1);
        }
        Plan::Calls(vec![Call::command("document.export", params)])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.place", json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(path)}))])
    }
}

/// VectorCraft's export formats that are pictures of pixels (`document.export {scale}` applies).
const VECTORCRAFT_RASTER: &[&str] = &["png", "jpg", "webp", "gif", "tiff", "bmp", "psd"];

struct PhotoCraft;

impl CraftAdapter for PhotoCraft {
    fn app(&self) -> CraftApp {
        CraftApp::PhotoCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["png", "jpg", "tiff", "psd", "psb", "webp", "gif", "bmp", "tga", "avif", "exr", "qoi", "ora", "pcraft"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("file.new", json!({"name": d.name, "width": d.width, "height": d.height}))])
    }
    fn open(&self, path: &Path) -> Plan {
        // `file.open` is refused by the automation filter; the method is the way.
        Plan::Calls(vec![Call::method("app.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        // The desktop channel has no `format`: the extension says it.
        Plan::Calls(vec![Call::method("app.save", json!({"path": p(&with_ext(path, format))}))])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        // Automation refuses `file.placeEmbedded`, `file.placeLinked` and `file.import.*` (they
        // read a path). What works: the file opened as a document of its own, its layers copied
        // into the document that was active (centred on its canvas), that document made active
        // again, and the opened one closed (unchanged, so nothing is lost; the file stays).
        Plan::Calls(vec![
            Call::Documents { keep: Doc::Target, file: None },
            Call::method("app.open", json!({"path": p(path)})),
            Call::Documents { keep: Doc::Opened, file: Some(p(path)) },
            Call::command("layer.copyToDocument", json!({"document": Doc::Target.param(), "source": Doc::Opened.param(), "center": true})),
            Call::Optional { id: "document.activate", params: json!({"document": Doc::Target.param()}) },
            Call::Own { id: "file.close", params: json!({"document": Doc::Opened.param(), "save": "discard"}) },
        ])
    }
    fn save_as(&self, path: &Path) -> Plan {
        // `app.save {path}` is Save As (`file.saveAs` is refused).
        Plan::Calls(vec![Call::method("app.save", json!({"path": p(path)}))])
    }
}

struct LightCraft;

impl CraftAdapter for LightCraft {
    fn app(&self) -> CraftApp {
        CraftApp::LightCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["jpeg", "jpg", "png", "tiff", "psd", "webp", "avif", "jxl", "dng"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        // A "document" is a library: a new one goes into an empty folder.
        match &d.folder {
            Some(folder) => Plan::Calls(vec![Call::command("app.newLibrary", json!({"path": p(folder), "name": d.name}))]),
            None => Plan::Unsupported("LightCraft makes a library in an empty folder: a path is needed".into()),
        }
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("app.openLibrary", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        let format = if format == "jpg" { "jpeg" } else { format };
        let ext = if format == "jpeg" { "jpg" } else { format };
        // An exact `path` (one photo) replaces a file there without asking: the transfer folder.
        Plan::Calls(vec![Call::command("app.export", json!({"path": p(&with_ext(path, ext)), "format": format}))])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        // `copy`: into the library, so the transfer folder can be emptied.
        Plan::Calls(vec![Call::command("library.import", json!({"paths": [p(path)], "mode": "copy"}))])
    }
    fn save_as(&self, _path: &Path) -> Plan {
        Plan::Unsupported("LightCraft has no saving: every change is written to the library at once".into())
    }
}

struct DesignCraft;

impl CraftAdapter for DesignCraft {
    fn app(&self) -> CraftApp {
        CraftApp::DesignCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["pdf", "png", "jpg", "epub", "idml", "html", "txt"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("file.new", json!({"title": d.name, "width": d.width, "height": d.height}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        let to = p(&with_ext(path, format));
        let call = match format {
            "pdf" => Call::command("file.exportPdf", json!({"path": to})),
            "epub" => Call::command("file.exportEpub", json!({"path": to})),
            "idml" => Call::command("file.exportIdml", json!({"path": to})),
            "html" => Call::command("file.exportHtml", json!({"path": to})),
            "txt" => Call::command("file.exportText", json!({"path": to, "format": "txt"})),
            // The method (pages from 0); PNG or JPEG by the extension.
            "png" | "jpg" => Call::method("app.export", json!({"path": to, "page": 0})),
            other => return unsupported_format(self.app(), other, self.export_formats()),
        };
        Plan::Calls(vec![call])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.place", json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(path)}))])
    }
}

/// EffectCraft's render formats (`renderQueue.add {format}`).
const EFFECTCRAFT_VIDEO: &[&str] = &["h264", "hevc", "av1", "prores", "webm", "gif", "wav", "aiff"];

struct EffectCraft;

impl CraftAdapter for EffectCraft {
    fn app(&self) -> CraftApp {
        CraftApp::EffectCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["png", "psd", "exr", "json", "h264", "hevc", "av1", "prores", "webm", "gif", "wav", "aiff"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        // A project, and a composition in it to work in.
        Plan::Calls(vec![
            Call::command("file.newProject", json!({})),
            Call::command("comp.new", json!({"name": d.name, "width": d.width, "height": d.height})),
        ])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        let to = p(&with_ext(
            path,
            if format == "h264" || format == "hevc" || format == "av1" {
                "mp4"
            } else if format == "prores" {
                "mov"
            } else {
                format
            },
        ));
        let calls = match format {
            "png" => vec![Call::command("comp.saveFrameAs", json!({"path": to}))],
            "psd" => vec![Call::command("comp.saveFrameAsPsd", json!({"path": to}))],
            "exr" => vec![Call::command("comp.saveFrameAsExr", json!({"path": to}))],
            "json" => vec![Call::command("file.exportLottie", json!({"path": to}))],
            video if EFFECTCRAFT_VIDEO.contains(&video) => vec![
                Call::command("renderQueue.add", json!({"format": video, "output": to})),
                // A long command: the control client starts it and follows the queue.
                Call::command("renderQueue.render", json!({})),
            ],
            other => return unsupported_format(self.app(), other, self.export_formats()),
        };
        Plan::Calls(calls)
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.import", json!({"paths": [p(path)]}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(path)}))])
    }
}

/// FilmCraft's single frames (`file.exportFrame {format}`).
const FILMCRAFT_FRAMES: &[&str] = &["png", "jpeg", "jpg", "tiff", "bmp"];
/// FilmCraft's media (`file.exportMedia {format}`).
const FILMCRAFT_MEDIA: &[&str] = &["h264", "hevc", "prores", "dnxhr", "gif", "wav", "aiff", "aac"];

struct FilmCraft;

impl CraftAdapter for FilmCraft {
    fn app(&self) -> CraftApp {
        CraftApp::FilmCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["png", "jpeg", "jpg", "tiff", "bmp", "h264", "hevc", "prores", "dnxhr", "gif", "wav", "aiff", "aac"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("file.newProject", json!({"name": d.name}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if FILMCRAFT_FRAMES.contains(&format) {
            let format = if format == "jpg" { "jpeg" } else { format };
            let ext = if format == "jpeg" { "jpg" } else { format };
            return Plan::Calls(vec![Call::command("file.exportFrame", json!({"path": p(&with_ext(path, ext)), "format": format}))]);
        }
        if FILMCRAFT_MEDIA.contains(&format) {
            let ext = match format {
                "h264" | "hevc" => "mp4",
                "prores" | "dnxhr" => "mov",
                "aac" => "m4a",
                other => other,
            };
            // A job: the control client follows it to its end (`jobs.list`).
            return Plan::Calls(vec![Call::command(
                "file.exportMedia",
                json!({"path": p(&with_ext(path, ext)), "format": format, "range": "entire"}),
            )]);
        }
        unsupported_format(self.app(), format, self.export_formats())
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.import", json!({"paths": [p(path)]}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(path)}))])
    }
}

struct FigCraft;

impl CraftAdapter for FigCraft {
    fn app(&self) -> CraftApp {
        CraftApp::FigCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["png", "jpg", "svg", "pdf", "webp", "fig"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        // A design file with one page; frames are the agent's.
        Plan::Calls(vec![Call::command("file.new", json!({"name": d.name}))])
    }
    fn open(&self, path: &Path) -> Plan {
        // .figcraft, .fig, .svg, images: each opens as its own tab.
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        // The selection, else the whole page; `fig` is the whole file.
        Plan::Calls(vec![Call::command("file.export", json!({"path": p(&with_ext(path, format)), "format": format}))])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        // SVG becomes an editable frame, an image an image layer, a design file its pages.
        Plan::Calls(vec![Call::command("file.import", json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(&with_ext(path, "figcraft"))}))])
    }
}

struct SoundCraft;

impl CraftAdapter for SoundCraft {
    fn app(&self) -> CraftApp {
        CraftApp::SoundCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["wav", "aiff", "flac"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("session.new", json!({"name": d.name}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("session.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        // The whole session's mix; the reply says its peak and loudness.
        Plan::Calls(vec![Call::command("file.bounce_mix", json!({"path": p(&with_ext(path, format)), "format": format, "bit_depth": 24}))])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        // Onto a new track at the start (audio, or the sound of a movie).
        Plan::Calls(vec![Call::command("file.import_audio", json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        // Never over another session: without `replace` it refuses.
        Plan::Calls(vec![Call::command("session.save_as", json!({"path": p(&with_ext(path, "scraft"))}))])
    }
}

struct DeckCraft;

/// What DeckCraft inserts as a movie or a sound (`deckcraft/apps/deckcraft/src/main.rs@v0.16.0:117-122`).
const DECK_VIDEO: &[&str] = &["mp4", "m4v", "mov", "webm", "mkv", "wmv"];
const DECK_AUDIO: &[&str] = &["wav", "mp3", "m4a", "aac", "flac", "ogg", "opus", "aiff", "caf", "wma", "mka"];
const DECK_DECKS: &[&str] = &["pptx", "deckcraft", "potx", "ppsx"];

impl CraftAdapter for DeckCraft {
    fn app(&self) -> CraftApp {
        CraftApp::DeckCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["pdf", "pptx", "png", "jpeg", "gif", "deckcraft"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        // Slides are measured in points: 1920 × 1080 px is 960 × 540 pt (16:9).
        let size = json!([f64::from(d.width) / 2.0, f64::from(d.height) / 2.0]);
        Plan::Calls(vec![Call::command("file.new", json!({"size": size})), Call::command("file.properties", json!({"title": d.name}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        let target = with_ext(path, if format == "jpeg" { "jpg" } else { format });
        // An image of every slide (`<name>1.png`, `<name>2.png`, …); the deck keeps its own path.
        let params = match format {
            "png" | "jpeg" => json!({"path": p(&target), "format": format, "all": true}),
            _ => json!({"path": p(&target), "format": format}),
        };
        Plan::Calls(vec![Call::command("file.export", params)])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
        let command = if DECK_VIDEO.contains(&ext.as_str()) {
            "insert.video"
        } else if DECK_AUDIO.contains(&ext.as_str()) {
            "insert.audio"
        } else if DECK_DECKS.contains(&ext.as_str()) {
            // The other deck's slides, after the current one.
            "slide.reuse"
        } else {
            "insert.picture"
        };
        Plan::Calls(vec![Call::command(command, json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        // Never `.pdf`: saving to it would move the deck's path there.
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(&with_ext(path, "deckcraft"))}))])
    }
}

struct GridCraft;

impl CraftAdapter for GridCraft {
    fn app(&self) -> CraftApp {
        CraftApp::GridCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        // No command renders a sheet or a chart as an image.
        &["pdf", "csv", "html", "tsv", "json", "xlsx"]
    }
    fn new_doc(&self, _: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("file.new", json!({}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        let target = p(&with_ext(path, format));
        let call = match format {
            "pdf" => Call::command("file.exportPdf", json!({"path": target, "sheets": "all"})),
            "csv" => Call::command("file.exportCsv", json!({"path": target})),
            "html" => Call::command("file.exportHtml", json!({"path": target})),
            // A copy in that format; the workbook keeps its own file only for `.xlsx`/`.json`.
            "tsv" | "json" | "xlsx" => Call::command("file.saveAs", json!({"path": target})),
            _ => return unsupported_format(self.app(), format, self.export_formats()),
        };
        Plan::Calls(vec![call])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
        match ext.as_str() {
            "png" | "jpg" | "jpeg" => Plan::Calls(vec![Call::command("insert.picture", json!({"path": p(path)}))]),
            // Rows of data become a table on a new sheet.
            "csv" | "tsv" | "json" | "txt" => Plan::Calls(vec![Call::command("data.getData", json!({"path": p(path)}))]),
            other => Plan::Unsupported(format!("GridCraft places only PNG and JPEG pictures and reads CSV, TSV or JSON data, not \"{other}\"")),
        }
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(&with_ext(path, "xlsx"))}))])
    }
}

struct WordCraft;

impl CraftAdapter for WordCraft {
    fn app(&self) -> CraftApp {
        CraftApp::WordCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        // No EPUB, PPTX, XLSX, SVG or JPEG.
        &["pdf", "png", "docx", "odt", "rtf", "html", "md", "txt"]
    }
    fn new_doc(&self, _: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("file.new", json!({"template": "blank"}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        let target = p(&with_ext(path, format));
        let call = match format {
            "pdf" => Call::command("file.exportPdf", json!({"path": target})),
            // The first page; a page is `page: n`.
            "png" => Call::command("file.exportPng", json!({"path": target, "page": 1})),
            // A copy in that format; the document keeps its own file unless it is native.
            "docx" | "odt" | "rtf" | "html" | "md" | "txt" => Call::command("file.saveAs", json!({"path": target})),
            _ => return unsupported_format(self.app(), format, self.export_formats()),
        };
        Plan::Calls(vec![call])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
        match ext.as_str() {
            "svg" => Plan::Unsupported("WordCraft does not place SVG; export a PNG first".into()),
            "txt" | "md" | "rtf" | "docx" | "odt" | "html" => Plan::Calls(vec![Call::command("insert.textFromFile", json!({"path": p(path)}))]),
            _ => Plan::Calls(vec![Call::command("insert.picture", json!({"path": p(path)}))]),
        }
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(&with_ext(path, "docx"))}))])
    }
}

struct PdfCraft;

/// Why PdfCraft has no transfers without AI: its window's channel has only `ui.*`, and every save
/// or export there opens the system's file panel; everything happens headless, in a task.
const PDF_HEADLESS: &str = "PdfCraft works without its window: an agent opens, combines and exports PDFs with its tools in the task folder (export a PDF from the other app there first)";

impl CraftAdapter for PdfCraft {
    fn app(&self) -> CraftApp {
        CraftApp::PdfCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &[]
    }
    fn new_doc(&self, _: &NewDoc) -> Plan {
        Plan::Unsupported(PDF_HEADLESS.into())
    }
    fn open(&self, _: &Path) -> Plan {
        Plan::Unsupported(PDF_HEADLESS.into())
    }
    fn export(&self, _: &Path, _: &str) -> Plan {
        Plan::Unsupported(PDF_HEADLESS.into())
    }
    fn import_or_place(&self, _: &Path) -> Plan {
        Plan::Unsupported(PDF_HEADLESS.into())
    }
    fn save_as(&self, _: &Path) -> Plan {
        Plan::Unsupported(PDF_HEADLESS.into())
    }
}

struct CADCraft;

impl CraftAdapter for CADCraft {
    fn app(&self) -> CraftApp {
        CraftApp::CADCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        // No JPEG.
        &["pdf", "svg", "png", "dxf", "dwg"]
    }
    fn new_doc(&self, _: &NewDoc) -> Plan {
        // Without `metric` a new drawing is in inches.
        Plan::Calls(vec![Call::command("new", json!({"metric": true}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        let target = p(&with_ext(path, format));
        let call = match format {
            "pdf" => Call::command("exportpdf", json!({"path": target, "paper": "A4", "fit": true})),
            // The drawing keeps its own name.
            _ => Call::command("export", json!({"path": target, "format": format})),
        };
        Plan::Calls(vec![call])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
        match ext.as_str() {
            // Another drawing's objects, merged in.
            "dxf" | "dwg" => Plan::Calls(vec![Call::command("import", json!({"path": p(path)}))]),
            // A linked raster image: the drawing keeps a link to the file.
            "png" | "jpg" | "jpeg" | "bmp" | "tif" | "tiff" => Plan::Calls(vec![Call::command("imageattach", json!({"path": p(path)}))]),
            other => Plan::Unsupported(format!("CADCraft imports DXF and DWG drawings and attaches PNG, JPEG, BMP or TIFF images, not \"{other}\"")),
        }
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("saveas", json!({"path": p(&with_ext(path, "dxf"))}))])
    }
}

struct SolidCraft;

impl CraftAdapter for SolidCraft {
    fn app(&self) -> CraftApp {
        CraftApp::SolidCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        // No PDF or SVG; pictures come from `render.*` or the screenshot.
        &["stl", "step", "3mf", "obj"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        // Replaces the active design (a new tab only in the window's own menu).
        Plan::Calls(vec![Call::command("file.new", json!({"name": d.name}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("doc.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        if !self.export_formats().contains(&format) {
            return unsupported_format(self.app(), format, self.export_formats());
        }
        Plan::Calls(vec![Call::command("file.export", json!({"path": p(&with_ext(path, format)), "format": format}))])
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        let ext = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
        let command = match ext.as_str() {
            "step" | "stp" | "igs" | "iges" | "fcstd" | "3dm" => "file.insert_step",
            "stl" | "obj" | "3mf" | "ply" | "glb" | "gltf" => "file.insert_mesh",
            // Into a sketch.
            "svg" => "sketch.insert_svg",
            other => return Plan::Unsupported(format!("SolidCraft inserts STEP/IGES, meshes (STL, OBJ, 3MF, glTF) and SVG, not \"{other}\"")),
        };
        Plan::Calls(vec![Call::command(command, json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.save_as", json!({"path": p(&with_ext(path, "sc"))}))])
    }
}

struct TextureCraft;

impl CraftAdapter for TextureCraft {
    fn app(&self) -> CraftApp {
        CraftApp::TextureCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["glb", "usdz", "obj", "usda", "usdc", "png", "tga", "exr"]
    }
    fn new_doc(&self, _: &NewDoc) -> Plan {
        Plan::Calls(vec![Call::command("project.new", json!({}))])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        match format {
            "glb" | "usdz" | "obj" | "usda" | "usdc" => {
                Plan::Calls(vec![Call::command("file.exportMesh", json!({"path": p(&with_ext(path, format)), "format": format}))])
            }
            // The maps of every texture set, into a folder named after `path`.
            "png" | "tga" | "exr" => {
                Plan::Calls(vec![Call::command("file.exportTextures", json!({"dir": p(&path.with_extension("")), "format": format}))])
            }
            _ => unsupported_format(self.app(), format, self.export_formats()),
        }
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("resource.import", json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(&with_ext(path, "tcraft"))}))])
    }
}

struct MaterialCraft;

impl CraftAdapter for MaterialCraft {
    fn app(&self) -> CraftApp {
        CraftApp::MaterialCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &["png", "jpg", "tga", "exr", "mcmat"]
    }
    fn new_doc(&self, d: &NewDoc) -> Plan {
        // A new package (it replaces the open one) with one PBR material graph.
        Plan::Calls(vec![
            Call::command("file.newPackage", json!({"name": d.name})),
            Call::command("file.new", json!({"name": d.name, "template": "pbr"})),
        ])
    }
    fn open(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.open", json!({"path": p(path)}))])
    }
    fn export(&self, path: &Path, format: &str) -> Plan {
        match format {
            // One file per output node, into a folder named after `path`.
            "png" | "jpg" | "tga" | "exr" => {
                Plan::Calls(vec![Call::command("file.export", json!({"dir": p(&path.with_extension("")), "format": format}))])
            }
            // A portable material TextureCraft opens.
            "mcmat" => Plan::Calls(vec![Call::command("file.exportMaterial", json!({"path": p(&with_ext(path, "mcmat"))}))]),
            _ => unsupported_format(self.app(), format, self.export_formats()),
        }
    }
    fn import_or_place(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.importBitmap", json!({"path": p(path)}))])
    }
    fn save_as(&self, path: &Path) -> Plan {
        Plan::Calls(vec![Call::command("file.saveAs", json!({"path": p(&with_ext(path, "sbs"))}))])
    }
}

struct AniCraft;

/// Why AniCraft has no transfers without AI: its window has no control channel; everything
/// happens headless, in a task.
const ANI_HEADLESS: &str = "AniCraft works without its window: an agent draws, animates and exports (GIF, video, PNG frames, SVG, Lottie) with its commands in the task folder (export a picture from the other app there first and import it)";

impl CraftAdapter for AniCraft {
    fn app(&self) -> CraftApp {
        CraftApp::AniCraft
    }
    fn export_formats(&self) -> &'static [&'static str] {
        &[]
    }
    fn new_doc(&self, _: &NewDoc) -> Plan {
        Plan::Unsupported(ANI_HEADLESS.into())
    }
    fn open(&self, _: &Path) -> Plan {
        Plan::Unsupported(ANI_HEADLESS.into())
    }
    fn export(&self, _: &Path, _: &str) -> Plan {
        Plan::Unsupported(ANI_HEADLESS.into())
    }
    fn import_or_place(&self, _: &Path) -> Plan {
        Plan::Unsupported(ANI_HEADLESS.into())
    }
    fn save_as(&self, _: &Path) -> Plan {
        Plan::Unsupported(ANI_HEADLESS.into())
    }
}

/// The adapter of `app`.
pub fn adapter(app: CraftApp) -> &'static dyn CraftAdapter {
    match app {
        CraftApp::VectorCraft => &VectorCraft,
        CraftApp::PhotoCraft => &PhotoCraft,
        CraftApp::LightCraft => &LightCraft,
        CraftApp::DesignCraft => &DesignCraft,
        CraftApp::EffectCraft => &EffectCraft,
        CraftApp::FilmCraft => &FilmCraft,
        CraftApp::FigCraft => &FigCraft,
        CraftApp::SoundCraft => &SoundCraft,
        CraftApp::DeckCraft => &DeckCraft,
        CraftApp::GridCraft => &GridCraft,
        CraftApp::WordCraft => &WordCraft,
        CraftApp::PdfCraft => &PdfCraft,
        CraftApp::CADCraft => &CADCraft,
        CraftApp::SolidCraft => &SolidCraft,
        CraftApp::TextureCraft => &TextureCraft,
        CraftApp::MaterialCraft => &MaterialCraft,
        CraftApp::AniCraft => &AniCraft,
    }
}

// ---- at work ------------------------------------------------------------------------------------

/// `plan` checked against what the installed version has: every engine command must be in its
/// `engine.commands` (`commands`: their ids), every method among the app's [`METHODS`]. What is
/// missing makes the action unsupported, with the reason.
pub fn check(app: CraftApp, plan: Plan, commands: &BTreeSet<String>) -> Plan {
    let Plan::Calls(calls) = plan else { return plan };
    for call in &calls {
        match call {
            Call::Command { id, .. } | Call::Own { id, .. } if !commands.contains(*id) => {
                return Plan::Unsupported(format!("{} has no command `{id}` in this version", app.display_name()));
            }
            Call::Method { name, .. } if !has_method(app, name) => {
                return Plan::Unsupported(format!("{} has no channel method `{name}`", app.display_name()));
            }
            _ => {}
        }
    }
    Plan::Calls(calls.into_iter().filter(|call| !matches!(call, Call::Optional { id, .. } if !commands.contains(*id))).collect())
}

/// What the installed version supports, action by action (export: each format), from its
/// `engine.commands` ids.
pub fn support(app: CraftApp, commands: &BTreeSet<String>) -> Vec<(Operation, Option<&'static str>, Plan)> {
    let a = adapter(app);
    let place = Path::new("/tmp/craftcrew-exchange/primer");
    let mut out = Vec::new();
    for op in Operation::ALL {
        if op == Operation::Export {
            for format in a.export_formats() {
                out.push((op, Some(*format), check(app, a.plan(op, place, format), commands)));
            }
        } else {
            out.push((op, None, check(app, a.plan(op, place, ""), commands)));
        }
    }
    out
}

#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    #[error("not supported: {0}")]
    Unsupported(String),
    #[error("{request}: {source}")]
    Call { request: String, source: ControlError },
}

/// Carry out `plan` on the app's channel, in order; the replies, one per request.
pub fn run(client: &mut ControlClient, plan: &Plan) -> Result<Vec<Value>, AdapterError> {
    let calls = match plan {
        Plan::Calls(calls) => calls,
        Plan::Unsupported(why) => return Err(AdapterError::Unsupported(why.clone())),
    };
    let mut replies = Vec::with_capacity(calls.len());
    let mut docs = Docs::default();
    for call in calls {
        let (method, params) = call.request_with(&docs).map_err(AdapterError::Unsupported)?;
        let reply = client.call(method, params).map_err(|source| AdapterError::Call { request: call.name().to_owned(), source })?;
        if let Call::Documents { keep, file } = call {
            docs.keep(client.app(), *keep, file.as_deref(), &reply).map_err(AdapterError::Unsupported)?;
        }
        replies.push(reply);
    }
    Ok(replies)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_missing_command_makes_it_unsupported() {
        let plan = adapter(CraftApp::DesignCraft).export(Path::new("/r/a"), "epub");
        assert!(plan.is_supported());
        let checked = check(CraftApp::DesignCraft, plan, &ids(&["file.exportPdf"]));
        assert_eq!(checked, Plan::Unsupported("DesignCraft has no command `file.exportEpub` in this version".into()));
        // A method is the app's own; one it does not have is unsupported too.
        let m = Plan::Calls(vec![Call::method("app.open", json!({}))]);
        assert!(check(CraftApp::PhotoCraft, m.clone(), &ids(&[])).is_supported());
        assert!(!check(CraftApp::FilmCraft, m, &ids(&[])).is_supported());
    }

    #[test]
    fn the_file_of_a_plan() {
        let target = |app, format| adapter(app).export(Path::new("/r/x"), format).target();
        assert_eq!(target(CraftApp::PhotoCraft, "png"), Some(PathBuf::from("/r/x.png")));
        assert_eq!(target(CraftApp::EffectCraft, "h264"), Some(PathBuf::from("/r/x.mp4")));
        assert_eq!(adapter(CraftApp::LightCraft).import_or_place(Path::new("/r/a.png")).target(), Some(PathBuf::from("/r/a.png")));
        assert_eq!(target(CraftApp::VectorCraft, "mp4"), None);
    }

    #[test]
    fn formats_and_extensions() {
        let vc = adapter(CraftApp::VectorCraft).export(Path::new("/r/logo"), "svg");
        assert_eq!(vc, Plan::Calls(vec![Call::command("document.export", json!({"path": "/r/logo.svg", "format": "svg"}))]));
        // A picture says its size: one pixel per point, whatever the document's raster effects resolution.
        let png = adapter(CraftApp::VectorCraft).export(Path::new("/r/logo"), "png");
        assert_eq!(png, Plan::Calls(vec![Call::command("document.export", json!({"path": "/r/logo.png", "format": "png", "scale": 1}))]));
        let pc = adapter(CraftApp::PhotoCraft).export(Path::new("/r/photo.png"), "jpg");
        assert_eq!(pc, Plan::Calls(vec![Call::method("app.save", json!({"path": "/r/photo.jpg"}))]));
        let lc = adapter(CraftApp::LightCraft).export(Path::new("/r/photo"), "jpg");
        assert_eq!(lc, Plan::Calls(vec![Call::command("app.export", json!({"path": "/r/photo.jpg", "format": "jpeg"}))]));
        let fc = adapter(CraftApp::FilmCraft).export(Path::new("/r/film"), "h264");
        assert!(
            matches!(&fc, Plan::Calls(c) if c[0] == Call::command("file.exportMedia", json!({"path": "/r/film.mp4", "format": "h264", "range": "entire"})))
        );
        assert!(matches!(adapter(CraftApp::EffectCraft).export(Path::new("/r/x"), "prores"), Plan::Calls(c) if c.len() == 2));
        assert!(!adapter(CraftApp::VectorCraft).export(Path::new("/r/x"), "mp4").is_supported());
        assert!(!adapter(CraftApp::LightCraft).new_doc(&NewDoc { name: "x".into(), width: 1, height: 1, folder: None }).is_supported());
    }
}
