//! Batch work on image files without an agent (`images.batch`, the hub's `images_batch`, the
//! recipe step `kind = "images"`, `craftcrew images …`): the daemon runs the installed official
//! command line program of PhotoCraft or LightCraft over a list of files and writes new files
//! into the task's folder. The rules are in `craftcrew-daemon` (`images.rs`).
//!
//! | `op` | what it does | program | its own parameters |
//! |---|---|---|---|
//! | `convert` | another file format | `photocraft-cli convert` | `format` (needed), `quality` |
//! | `resize` | another pixel size | `photocraft-cli run` | `long_edge`, or `width` and/or `height` with `fit`; `enlarge`; `format`, `quality` |
//! | `develop` | a photo developed with a preset | `lightcraft-cli render` | `preset` or `settings`; `long_edge`, `format`, `quality` |
//! | `actions` | a recorded action list played on each | `photocraft-cli batch --actions` | `actions` (needed), `action`; `format`, `quality` |

use serde::{Deserialize, Serialize};

use crate::CraftApp;

/// Most files in one batch.
pub const MAX_INPUTS: usize = 2000;
/// The largest side a resize may ask for, in pixels.
pub const MAX_SIDE: u32 = 30_000;

/// What a batch does to each file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BatchOp {
    Convert,
    Resize,
    Develop,
    Actions,
}

impl BatchOp {
    pub const ALL: [BatchOp; 4] = [BatchOp::Convert, BatchOp::Resize, BatchOp::Develop, BatchOp::Actions];
    pub const NAMES: [&'static str; 4] = ["convert", "resize", "develop", "actions"];

    pub const fn as_str(self) -> &'static str {
        match self {
            BatchOp::Convert => "convert",
            BatchOp::Resize => "resize",
            BatchOp::Develop => "develop",
            BatchOp::Actions => "actions",
        }
    }

    /// The app whose command line program does it.
    pub const fn app(self) -> CraftApp {
        match self {
            BatchOp::Convert | BatchOp::Resize | BatchOp::Actions => CraftApp::PhotoCraft,
            BatchOp::Develop => CraftApp::LightCraft,
        }
    }

    /// The folder the results go to, under the task's results, when none is named.
    pub const fn folder(self) -> &'static str {
        match self {
            BatchOp::Convert => "converted",
            BatchOp::Resize => "resized",
            BatchOp::Develop => "developed",
            BatchOp::Actions => "actions",
        }
    }
}

impl std::fmt::Display for BatchOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for BatchOp {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        Self::ALL.into_iter().find(|op| op.as_str() == s).ok_or_else(|| format!("unknown operation \"{s}\" (one of: {})", Self::NAMES.join(", ")))
    }
}

/// How a picture goes into a frame of `width` × `height`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResizeFit {
    /// Whole inside the frame, its proportions kept: one side may be shorter.
    #[default]
    Fit,
    /// The frame filled and what sticks out cut off, from the middle: exactly `width` × `height`.
    Fill,
}

impl ResizeFit {
    pub const fn as_str(self) -> &'static str {
        match self {
            ResizeFit::Fit => "fit",
            ResizeFit::Fill => "fill",
        }
    }
}

impl std::str::FromStr for ResizeFit {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "fit" => Ok(ResizeFit::Fit),
            "fill" => Ok(ResizeFit::Fill),
            other => Err(format!("unknown fit \"{other}\" (fit or fill)")),
        }
    }
}

/// One batch: what to do, to which files, and how. A field that does not belong to `op` is an
/// error ([`Self::check`]), so a mistaken call does nothing instead of something else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImagesBatch {
    pub op: BatchOp,
    /// Files, or folders (every image in a folder, not in its subfolders), at most
    /// [`MAX_INPUTS`] files in all.
    pub inputs: Vec<String>,
    /// The format written (`png`, `jpg`, `webp`, `tif`, …), as the program names it. Needed by
    /// `convert`; the others keep each file's own format without it (`develop`: `jpg`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// JPEG, WebP (and for `develop` AVIF, JPEG XL) quality, 1–100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<u8>,
    /// [resize, develop] The longer side in pixels, proportions kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_edge: Option<u32>,
    /// [resize] The frame's width in pixels; alone: that width, the height following.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// [resize] The frame's height in pixels; alone: that height, the width following.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// [resize] With both `width` and `height`: `fit` (the default) or `fill`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<ResizeFit>,
    /// [resize] Also make a smaller picture larger; without it a picture is never enlarged.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enlarge: bool,
    /// [develop] The id of a LightCraft preset (`presets.list`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// [develop] A file of develop settings: a `.lcpreset`, an XMP preset or a partial settings JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<String>,
    /// [actions] The action list: an `actions.json`, a droplet or a Photoshop Actions file (`.atn`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actions: Option<String>,
    /// [actions] Which action of a set to play (needed when the set holds more than one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The folder for the results, a name under the task's results folder (letters, digits, `-`,
    /// `_`, `.`); default: the operation's ([`BatchOp::folder`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<String>,
}

impl ImagesBatch {
    /// The names of the fields, as they are written (the tool's arguments, a recipe step's
    /// `command` as `op` and its `params`).
    pub const FIELDS: &'static [&'static str] =
        &["op", "inputs", "format", "quality", "long_edge", "width", "height", "fit", "enlarge", "preset", "settings", "actions", "action", "out"];

    /// A batch of `op` on `inputs` with nothing else set.
    pub fn new(op: BatchOp, inputs: Vec<String>) -> Self {
        Self {
            op,
            inputs,
            format: None,
            quality: None,
            long_edge: None,
            width: None,
            height: None,
            fit: None,
            enlarge: false,
            preset: None,
            settings: None,
            actions: None,
            action: None,
            out: None,
        }
    }

    /// The format as a file extension, lower case (`jpeg` → `jpg`, `tiff` → `tif`).
    pub fn extension(&self) -> Option<String> {
        let format = self.format.as_deref()?.trim().trim_start_matches('.').to_ascii_lowercase();
        Some(match format.as_str() {
            "jpeg" => "jpg".to_owned(),
            "tiff" => "tif".to_owned(),
            _ => format,
        })
    }

    /// The name of the results' folder.
    pub fn folder(&self) -> &str {
        self.out.as_deref().map(str::trim).filter(|o| !o.is_empty()).unwrap_or(self.op.folder())
    }

    /// Whether the batch says everything its operation needs and nothing that is another's.
    /// The error is for the one who asked (an agent, or the user at the command line).
    pub fn check(&self) -> Result<(), String> {
        let op = self.op;
        if self.inputs.iter().all(|i| i.trim().is_empty()) {
            return Err("`inputs` is empty: name the files, or the folder with them".into());
        }
        if self.inputs.len() > MAX_INPUTS {
            return Err(format!("at most {MAX_INPUTS} inputs in one batch; give their folder instead, or run several batches"));
        }
        if let Some(format) = self.extension()
            && (format.is_empty() || format.len() > 8 || !format.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            return Err(format!("`format` is a file format such as png, jpg, webp or tif, not \"{}\"", self.format.as_deref().unwrap_or_default()));
        }
        if self.quality.is_some_and(|q| !(1..=100).contains(&q)) {
            return Err("`quality` is 1 to 100".into());
        }
        for (name, side) in [("long_edge", self.long_edge), ("width", self.width), ("height", self.height)] {
            if side.is_some_and(|s| s == 0 || s > MAX_SIDE) {
                return Err(format!("`{name}` is 1 to {MAX_SIDE} pixels"));
            }
        }
        let out = self.folder();
        if out.starts_with('.') || out.len() > 80 || !out.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
            return Err(format!("`out` is a folder name of letters, digits, - and _ (the results go under the task's folder), not \"{out}\""));
        }
        // What belongs to which operation.
        let given = [
            ("long_edge", self.long_edge.is_some(), &[BatchOp::Resize, BatchOp::Develop][..]),
            ("width", self.width.is_some(), &[BatchOp::Resize][..]),
            ("height", self.height.is_some(), &[BatchOp::Resize][..]),
            ("fit", self.fit.is_some(), &[BatchOp::Resize][..]),
            ("enlarge", self.enlarge, &[BatchOp::Resize][..]),
            ("preset", self.preset.is_some(), &[BatchOp::Develop][..]),
            ("settings", self.settings.is_some(), &[BatchOp::Develop][..]),
            ("actions", self.actions.is_some(), &[BatchOp::Actions][..]),
            ("action", self.action.is_some(), &[BatchOp::Actions][..]),
        ];
        for (name, set, ops) in given {
            if set && !ops.contains(&op) {
                let ops: Vec<&str> = ops.iter().map(|o| o.as_str()).collect();
                return Err(format!("`{name}` belongs to `{}`, not to `{op}`", ops.join("` and `")));
            }
        }
        match op {
            BatchOp::Convert => {
                if self.format.is_none() {
                    return Err("`convert` needs `format`: png, jpg, webp, tif, …".into());
                }
            }
            BatchOp::Resize => {
                let frame = self.width.is_some() || self.height.is_some();
                match (self.long_edge.is_some(), frame) {
                    (false, false) => return Err("`resize` needs a size: `long_edge`, or `width` and/or `height`".into()),
                    (true, true) => return Err("`resize` takes `long_edge` or `width`/`height`, not both".into()),
                    _ => {}
                }
                if self.fit.is_some() && !(self.width.is_some() && self.height.is_some()) {
                    return Err("`fit` needs both `width` and `height` (the frame the picture goes into)".into());
                }
            }
            BatchOp::Develop => {
                if self.preset.is_some() && self.settings.is_some() {
                    return Err("`develop` takes `preset` (a LightCraft preset's id) or `settings` (a file), not both".into());
                }
            }
            BatchOp::Actions => {
                if self.actions.as_deref().is_none_or(|a| a.trim().is_empty()) {
                    return Err("`actions` needs `actions`: the path of an actions.json, a droplet or an .atn file".into());
                }
            }
        }
        Ok(())
    }

    /// The batch in a few words: "resize 12 inputs to 1600 px on the longer side as jpg".
    pub fn summary(&self) -> String {
        let n = self.inputs.len();
        let inputs = if n == 1 { "1 input".to_owned() } else { format!("{n} inputs") };
        let format = self.extension().map(|f| format!(" as {f}")).unwrap_or_default();
        match self.op {
            BatchOp::Convert => format!("convert {inputs} to {}", self.extension().unwrap_or_default()),
            BatchOp::Resize => {
                let size = match (self.long_edge, self.width, self.height) {
                    (Some(n), _, _) => format!("{n} px on the longer side"),
                    (None, Some(w), Some(h)) => format!("{w} × {h} px ({})", self.fit.unwrap_or_default().as_str()),
                    (None, Some(w), None) => format!("{w} px wide"),
                    (None, None, Some(h)) => format!("{h} px high"),
                    (None, None, None) => "?".to_owned(),
                };
                format!("resize {inputs} to {size}{format}")
            }
            BatchOp::Develop => {
                let with = match (&self.preset, &self.settings) {
                    (Some(p), _) => format!(" with the preset {p}"),
                    (None, Some(s)) => format!(" with the settings of {s}"),
                    (None, None) => String::new(),
                };
                format!("develop {inputs}{with}{format}")
            }
            BatchOp::Actions => format!("play {} on {inputs}{format}", self.actions.as_deref().unwrap_or("?")),
        }
    }
}

/// `images.batch`: the user's own batch (`craftcrew images …`). It runs as a task of its own
/// (`kind = app_command`, the app whose program does it), its results in that task's folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImagesBatchRequest {
    pub batch: ImagesBatch,
    /// The task's permission mode; without it the app's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission: Option<crate::PermissionMode>,
}

/// One file of a batch: what was written, or why not.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BatchItem {
    /// The file read (absolute).
    pub input: String,
    /// The file written (absolute); `None`: it failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// The written picture's pixels, where its header says them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Why it was not written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// How a batch ended (`images.batch`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImagesBatchDone {
    pub op: BatchOp,
    /// The task the batch ran as (its own, or the agent's that asked).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// Where the results are.
    pub out_dir: String,
    /// One per input, in the inputs' order.
    pub items: Vec<BatchItem>,
    pub done: usize,
    pub failed: usize,
    /// The failed inputs and their reasons as a text file in `out_dir`; none when all went well.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_log: Option<String>,
    /// The program that did it: `photocraft-cli 0.23.1`.
    pub program: String,
    pub ms: u64,
    /// The batch was stopped (its task cancelled) before every file was done.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cancelled: bool,
}

impl ImagesBatchDone {
    /// The results as a table for people: a row per input.
    pub fn table(&self) -> String {
        let name = |path: &str| path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned();
        let rows: Vec<[String; 4]> = self
            .items
            .iter()
            .map(|i| match (&i.output, &i.error) {
                (Some(out), _) => [
                    name(&i.input),
                    name(out),
                    i.width.zip(i.height).map(|(w, h)| format!("{w} × {h}")).unwrap_or_else(|| "-".to_owned()),
                    i.bytes.map(size_text).unwrap_or_else(|| "-".to_owned()),
                ],
                (None, error) => [name(&i.input), "FAILED".to_owned(), "-".to_owned(), error.clone().unwrap_or_default()],
            })
            .collect();
        let head = ["INPUT", "OUTPUT", "PIXELS", "SIZE"];
        let width = |col: usize| {
            rows.iter().map(|r| r.get(col).map_or(0, |c| c.chars().count())).chain([head.get(col).map_or(0, |h| h.len())]).max().unwrap_or(0)
        };
        let widths = [width(0), width(1), width(2)];
        let line = |cells: [&str; 4]| {
            let [a, b, c, d] = cells;
            let [wa, wb, wc] = widths;
            format!("{a:<wa$}  {b:<wb$}  {c:<wc$}  {d}").trim_end().to_owned()
        };
        let mut text = line(head);
        for [a, b, c, d] in &rows {
            text.push('\n');
            text.push_str(&line([a, b, c, d]));
        }
        text
    }

    /// "3 of 3 files resized into …/resized (photocraft-cli 0.23.1, 1.2 s)".
    pub fn headline(&self) -> String {
        let total = self.items.len();
        let verb = match self.op {
            BatchOp::Convert => "converted",
            BatchOp::Resize => "resized",
            BatchOp::Develop => "developed",
            BatchOp::Actions => "processed",
        };
        let stopped = if self.cancelled { ", stopped before the end" } else { "" };
        format!(
            "{} of {total} {} {verb} into {} ({}, {:.1} s{stopped})",
            self.done,
            if total == 1 { "file" } else { "files" },
            self.out_dir,
            self.program,
            self.ms as f64 / 1000.0
        )
    }
}

/// "2.4 MB", "310 kB", "512 B".
fn size_text(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1_000_000.0 {
        format!("{:.1} MB", b / 1_000_000.0)
    } else if b >= 1_000.0 {
        format!("{:.0} kB", b / 1_000.0)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(op: BatchOp) -> ImagesBatch {
        ImagesBatch::new(op, vec!["shoot".into()])
    }

    #[test]
    fn each_operation_needs_its_own_parameters_and_refuses_another_s() {
        // convert: a format.
        assert!(batch(BatchOp::Convert).check().unwrap_err().contains("needs `format`"));
        let mut convert = batch(BatchOp::Convert);
        convert.format = Some("JPEG".into());
        convert.quality = Some(85);
        assert_eq!((convert.check(), convert.extension().as_deref()), (Ok(()), Some("jpg")));
        convert.long_edge = Some(1600);
        assert_eq!(convert.check().unwrap_err(), "`long_edge` belongs to `resize` and `develop`, not to `convert`");
        // resize: one way to say the size.
        assert!(batch(BatchOp::Resize).check().unwrap_err().contains("needs a size"));
        let mut resize = batch(BatchOp::Resize);
        resize.long_edge = Some(1600);
        assert_eq!(resize.check(), Ok(()));
        resize.width = Some(800);
        assert!(resize.check().unwrap_err().contains("not both"));
        resize.long_edge = None;
        resize.fit = Some(ResizeFit::Fill);
        assert!(resize.check().unwrap_err().contains("`fit` needs both"));
        resize.height = Some(800);
        assert_eq!(resize.check(), Ok(()));
        resize.height = Some(0);
        assert!(resize.check().unwrap_err().contains("`height` is 1 to 30000"));
        // develop: a preset or a settings file; actions: the list.
        let mut develop = batch(BatchOp::Develop);
        assert_eq!(develop.check(), Ok(()));
        develop.preset = Some("bw-contrast".into());
        develop.settings = Some("look.lcpreset".into());
        assert!(develop.check().unwrap_err().contains("not both"));
        develop.settings = None;
        develop.actions = Some("a.json".into());
        assert!(develop.check().unwrap_err().contains("`actions` belongs to `actions`"));
        assert!(batch(BatchOp::Actions).check().unwrap_err().contains("needs `actions`"));
        // For all: inputs, quality, the format's and the folder's spelling.
        let mut none = batch(BatchOp::Convert);
        none.inputs = vec![" ".into()];
        assert!(none.check().unwrap_err().contains("`inputs` is empty"));
        none.inputs = vec!["a.png".into(); MAX_INPUTS + 1];
        assert!(none.check().unwrap_err().contains("at most 2000"));
        for (format, quality, out) in
            [("../x", None, None), ("jpg", Some(0), None), ("jpg", Some(101), None), ("jpg", None, Some("../up")), ("jpg", None, Some(".hidden"))]
        {
            let mut bad = batch(BatchOp::Convert);
            (bad.format, bad.quality, bad.out) = (Some(format.into()), quality, out.map(str::to_owned));
            assert!(bad.check().is_err(), "{format} {quality:?} {out:?}");
        }
    }

    #[test]
    fn a_batch_reads_from_json_and_refuses_a_field_it_does_not_know() {
        let b: ImagesBatch = serde_json::from_str(r#"{"op": "resize", "inputs": ["a.png"], "width": 1080, "height": 1350, "fit": "fill"}"#).unwrap();
        assert_eq!((b.op, b.width, b.height, b.fit, b.enlarge), (BatchOp::Resize, Some(1080), Some(1350), Some(ResizeFit::Fill), false));
        assert_eq!(b.summary(), "resize 1 input to 1080 × 1350 px (fill)");
        assert_eq!(b.folder(), "resized");
        assert_eq!(serde_json::to_string(&b).unwrap(), r#"{"op":"resize","inputs":["a.png"],"width":1080,"height":1350,"fit":"fill"}"#);
        let e = serde_json::from_str::<ImagesBatch>(r#"{"op": "resize", "inputs": [], "longEdge": 5}"#).unwrap_err().to_string();
        assert!(e.contains("unknown field `longEdge`"), "{e}");
        assert!(serde_json::from_str::<ImagesBatch>(r#"{"op": "sharpen", "inputs": []}"#).is_err());
        // `FIELDS` names every field, in order.
        let mut all = ImagesBatch::new(BatchOp::Resize, vec!["a".into()]);
        (all.format, all.quality, all.long_edge, all.width, all.height, all.fit, all.enlarge) =
            (Some("png".into()), Some(1), Some(1), Some(1), Some(1), Some(ResizeFit::Fit), true);
        (all.preset, all.settings, all.actions, all.action, all.out) =
            (Some("p".into()), Some("s".into()), Some("a".into()), Some("n".into()), Some("o".into()));
        let written = serde_json::to_value(&all).unwrap();
        let mut keys: Vec<&str> = written.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        let mut fields = ImagesBatch::FIELDS.to_vec();
        fields.sort_unstable();
        assert_eq!(keys, fields);
        assert_eq!("develop".parse::<BatchOp>(), Ok(BatchOp::Develop));
        assert!("sharpen".parse::<BatchOp>().unwrap_err().contains("convert, resize, develop, actions"));
        assert_eq!((BatchOp::Develop.app(), BatchOp::Actions.app()), (CraftApp::LightCraft, CraftApp::PhotoCraft));
    }

    #[test]
    fn the_result_is_a_table_with_a_row_per_input() {
        let done = ImagesBatchDone {
            op: BatchOp::Resize,
            task: None,
            out_dir: "/w/tasks/t1/resized".into(),
            items: vec![
                BatchItem {
                    input: "/p/a.png".into(),
                    output: Some("/w/tasks/t1/resized/a_1600x1067.png".into()),
                    width: Some(1600),
                    height: Some(1067),
                    bytes: Some(2_400_000),
                    error: None,
                },
                BatchItem { input: "/p/broken.png".into(), error: Some("not an image".into()), ..BatchItem::default() },
            ],
            done: 1,
            failed: 1,
            error_log: None,
            program: "photocraft-cli 0.23.1".into(),
            ms: 1234,
            cancelled: false,
        };
        assert_eq!(
            done.table(),
            "INPUT       OUTPUT           PIXELS       SIZE\na.png       a_1600x1067.png  1600 × 1067  2.4 MB\nbroken.png  FAILED           -            not an image"
        );
        assert_eq!(done.headline(), "1 of 2 files resized into /w/tasks/t1/resized (photocraft-cli 0.23.1, 1.2 s)");
    }
}
