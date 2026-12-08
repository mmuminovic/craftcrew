//! `craftcrew images convert|resize|develop|actions <INPUT…>`: one operation on many image files
//! without an agent (`images.batch`). The daemon runs PhotoCraft's or LightCraft's installed
//! command line program over the files, as a task of its own; every result is a new file in that
//! task's folder. The command waits for the batch and prints a row per file.

use std::io::IsTerminal as _;
use std::time::Duration;

use clap::{ArgAction, Args, Subcommand};
use craftcrew_ipc::Client;
use craftcrew_proto::images::{BatchOp, ImagesBatch, ImagesBatchDone, ImagesBatchRequest, ResizeFit};

use crate::exit::{self, Exit};
use crate::permission_args::PermissionArgs;

/// A batch of two thousand large files takes its time; the daemon gives up on a single file
/// after ten minutes.
const BATCH_TIMEOUT: Duration = Duration::from_secs(12 * 60 * 60);

pub const HELP: &str = "Every result is a new file in the batch's own task folder (~/CraftCrew/tasks/<id>/<out>/), named\n\
                        <name>_<width>x<height>.<format>; a name that is taken gets -2, -3, …: nothing is written over and the\n\
                        originals are not touched. A file that fails does not stop the others: it is a row of the table and a line\n\
                        of errors.txt there, and the exit code is 5 (with --json the one answer says which: failed, cancelled, each\n\
                        item's error). The inputs are read inside ~/CraftCrew only (with --dangerously-skip-permissions:\n\
                        anywhere); a folder gives its images, not those of its subfolders.\n\
                        convert, resize and actions are done by photocraft-cli, develop by lightcraft-cli: without the program\n\
                        nothing runs and the error says how to install it (`craftcrew install-cli photocraft`). In the Read only\n\
                        mode nothing is written; an action list can run any PhotoCraft command, so `actions` asks for your approval\n\
                        in the standard mode. The same batch is the agents' tool images_batch and the recipe step kind \"images\"\n\
                        (recipes convert-folder and resize-folder).";

/// What every operation takes.
#[derive(Debug, Clone, Args)]
pub struct Common {
    /// Image files, or folders (every image in a folder)
    #[arg(value_name = "INPUT", required = true, help_heading = "Arguments")]
    pub inputs: Vec<String>,
    /// The format to write: png, jpg, webp, tif, … (convert needs it; the others keep each file's own, develop writes jpg)
    #[arg(long, value_name = "EXT")]
    pub format: Option<String>,
    /// JPEG or WebP quality, 1-100
    #[arg(long, value_name = "1-100")]
    pub quality: Option<u8>,
    /// The results' folder in the task folder (default: converted, resized, developed or actions)
    #[arg(long, value_name = "NAME")]
    pub out: Option<String>,
    #[command(flatten)]
    pub permission: PermissionArgs,
    /// Print the result as JSON
    #[arg(long)]
    pub json: bool,
    /// Show help
    #[arg(short = 'h', long = "help", action = ArgAction::Help)]
    pub help: Option<bool>,
}

#[derive(Debug, Subcommand)]
pub enum ImagesCommand {
    /// Write every image in another format
    #[command(
        help_template = crate::HELP_TEMPLATE,
        override_usage = "craftcrew images convert <INPUT…> --format <EXT> [--quality <1-100>] [--out <NAME>] [PERMISSION MODE] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Convert {
        #[command(flatten)]
        common: Common,
    },
    /// Write every image at another pixel size
    #[command(
        help_template = crate::HELP_TEMPLATE,
        override_usage = "craftcrew images resize <INPUT…> (--long-edge <PX> | --width <PX> [--height <PX>] [--fit fit|fill]) [--enlarge] [--format <EXT>] [--quality <1-100>] [--out <NAME>] [PERMISSION MODE] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "--long-edge 1600: the longer side 1600 px, proportions kept. --width 1080: 1080 px wide, the height follows\n\
                      (--height alone likewise). --width 1080 --height 1350: the whole picture inside that frame (--fit fit, the\n\
                      default), or exactly 1080 × 1350 with what sticks out cut off evenly (--fit fill). A smaller picture is\n\
                      not enlarged unless --enlarge is given: it stays as it is, and with --fit fill it is only cut to the\n\
                      frame's proportions."
    )]
    Resize {
        #[command(flatten)]
        common: Common,
        /// The longer side in pixels
        #[arg(long, value_name = "PX", conflicts_with_all = ["width", "height"])]
        long_edge: Option<u32>,
        /// The frame's width in pixels
        #[arg(long, value_name = "PX")]
        width: Option<u32>,
        /// The frame's height in pixels
        #[arg(long, value_name = "PX")]
        height: Option<u32>,
        /// With --width and --height: fit (inside the frame) or fill (the frame filled, the rest cut off)
        #[arg(long, value_name = "HOW")]
        fit: Option<String>,
        /// Also make smaller pictures larger
        #[arg(long)]
        enlarge: bool,
    },
    /// Develop every photo (camera raw files too) with a LightCraft preset or settings file
    #[command(
        help_template = crate::HELP_TEMPLATE,
        override_usage = "craftcrew images develop <INPUT…> [--preset <ID> | --settings <FILE>] [--long-edge <PX>] [--format <EXT>] [--quality <1-100>] [--out <NAME>] [PERMISSION MODE] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Develop {
        #[command(flatten)]
        common: Common,
        /// The id of a LightCraft preset
        #[arg(long, value_name = "ID", conflicts_with = "settings")]
        preset: Option<String>,
        /// A file of develop settings: a .lcpreset, an XMP preset or a partial settings JSON
        #[arg(long, value_name = "FILE")]
        settings: Option<String>,
        /// The longer side of each result in pixels (default: full size)
        #[arg(long, value_name = "PX")]
        long_edge: Option<u32>,
    },
    /// Play a recorded action list on every image
    #[command(
        help_template = crate::HELP_TEMPLATE,
        override_usage = "craftcrew images actions <INPUT…> --actions <FILE> [--action <NAME>] [--format <EXT>] [--quality <1-100>] [--out <NAME>] [PERMISSION MODE] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Actions {
        #[command(flatten)]
        common: Common,
        /// The action list: an actions.json, a droplet or a Photoshop Actions file (.atn)
        #[arg(long, value_name = "FILE")]
        actions: String,
        /// Which action of a set to play
        #[arg(long, value_name = "NAME")]
        action: Option<String>,
    },
}

/// `path` from the folder the command was typed in.
fn absolute(path: &str) -> String {
    std::path::absolute(path.trim()).map_or_else(|_| path.to_owned(), |p| p.display().to_string())
}

/// The batch a command asks for, and what else it said: `(batch, permission, json)`.
pub fn batch_of(command: ImagesCommand) -> Result<(ImagesBatch, PermissionArgs, bool), String> {
    let (op, common) = match &command {
        ImagesCommand::Convert { common } => (BatchOp::Convert, common),
        ImagesCommand::Resize { common, .. } => (BatchOp::Resize, common),
        ImagesCommand::Develop { common, .. } => (BatchOp::Develop, common),
        ImagesCommand::Actions { common, .. } => (BatchOp::Actions, common),
    };
    let mut batch = ImagesBatch::new(op, common.inputs.iter().map(|i| absolute(i)).collect());
    (batch.format, batch.quality, batch.out) = (common.format.clone(), common.quality, common.out.clone());
    let (permission, json) = (common.permission.clone(), common.json);
    match command {
        ImagesCommand::Convert { .. } => {}
        ImagesCommand::Resize { long_edge, width, height, fit, enlarge, .. } => {
            let fit = fit.map(|f| f.trim().to_ascii_lowercase().parse::<ResizeFit>()).transpose().map_err(|e| exit::with(Exit::Usage, e))?;
            (batch.long_edge, batch.width, batch.height, batch.fit, batch.enlarge) = (long_edge, width, height, fit, enlarge);
        }
        ImagesCommand::Develop { preset, settings, long_edge, .. } => {
            (batch.preset, batch.settings, batch.long_edge) = (preset, settings.as_deref().map(absolute), long_edge);
        }
        ImagesCommand::Actions { actions, action, .. } => (batch.actions, batch.action) = (Some(absolute(&actions)), action),
    }
    batch.check().map_err(|e| exit::with(Exit::Usage, e.replace('`', "")))?;
    Ok((batch, permission, json))
}

/// What a batch that ended is, for people: the table, then where the files are.
pub fn describe(done: &ImagesBatchDone) -> String {
    let mut text = format!("{}\n\n{}\n", done.table(), done.headline());
    if let Some(log) = &done.error_log {
        text.push_str(&format!("{} failed; the reasons are in {log}\n", done.failed));
    }
    if let Some(task) = &done.task {
        text.push_str(&format!("task {task}\n"));
    }
    text
}

pub fn run(client: Client, command: ImagesCommand) -> Result<(), String> {
    let (batch, permission, json) = batch_of(command)?;
    // An action list is asked about in the standard mode: answered here, on a connection of its own.
    if batch.op == BatchOp::Actions && !json && std::io::stdin().is_terminal() {
        std::thread::spawn(move || {
            if let Ok(paths) = craftcrew_core::paths::Paths::from_env()
                && let Ok((c, _, _)) = crate::daemon_client::connect_or_start(&paths)
                && let Err(e) = crate::approval_prompt::watch(&c, None)
            {
                eprintln!("approvals: {e}");
            }
        });
    }
    let request = ImagesBatchRequest { batch, permission: permission.explicit() };
    let done: ImagesBatchDone = client.with_timeout(BATCH_TIMEOUT).call("images.batch", &request).map_err(|e| e.to_string())?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&done).map_err(|e| e.to_string())?);
    } else {
        out!("{}", describe(&done));
    }
    let total = done.items.len();
    let failed = if done.cancelled {
        format!("the batch was stopped: {} of {total} files were written", done.done)
    } else if done.failed > 0 {
        format!("{} of {total} files failed", done.failed)
    } else {
        return Ok(());
    };
    // With `--json` the answer printed above is the one document on stdout: it says what failed
    // (`cancelled`, `failed`, each item), and only the exit code is added.
    Err(if json { exit::said(Exit::TaskFailed) } else { exit::with(Exit::TaskFailed, failed) })
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Debug, Parser)]
    struct Cli {
        #[command(subcommand)]
        command: ImagesCommand,
    }

    fn batch(line: &str) -> Result<ImagesBatch, String> {
        let cli = Cli::try_parse_from(std::iter::once("images").chain(line.split_whitespace())).map_err(|e| e.to_string())?;
        batch_of(cli.command).map(|(batch, _, _)| batch)
    }

    #[test]
    fn each_command_is_its_batch() {
        let convert = batch("convert /w/shoot /w/extra.png --format webp --quality 82 --out web").unwrap();
        assert_eq!(
            (convert.op, convert.inputs.len(), convert.format.as_deref(), convert.quality, convert.folder()),
            (BatchOp::Convert, 2, Some("webp"), Some(82), "web")
        );
        let resize = batch("resize /w/shoot --width 1080 --height 1350 --fit FILL --enlarge").unwrap();
        assert_eq!((resize.width, resize.height, resize.fit, resize.enlarge), (Some(1080), Some(1350), Some(ResizeFit::Fill), true));
        assert_eq!(batch("resize /w/shoot --long-edge 1600").unwrap().long_edge, Some(1600));
        let develop = batch("develop /w/shoot --preset bw-contrast --long-edge 2048").unwrap();
        assert_eq!((develop.op, develop.preset.as_deref(), develop.long_edge), (BatchOp::Develop, Some("bw-contrast"), Some(2048)));
        let actions = batch("actions /w/shoot --actions /w/border.json --action Border").unwrap();
        assert_eq!((actions.actions.as_deref(), actions.action.as_deref()), (Some("/w/border.json"), Some("Border")));
        // A relative input is taken from the folder the command was typed in.
        let here = std::env::current_dir().unwrap();
        assert_eq!(batch("convert shoot --format png").unwrap().inputs, [here.join("shoot").display().to_string()]);
    }

    #[test]
    fn a_batch_that_says_too_little_or_too_much_is_wrong_usage() {
        for line in [
            "convert /w/shoot",
            "convert --format png",
            "resize /w/shoot",
            "resize /w/shoot --long-edge 1600 --width 800",
            "resize /w/shoot --width 800 --fit fill",
            "resize /w/shoot --width 800 --height 800 --fit cover",
            "develop /w/shoot --preset a --settings b.json",
            "actions /w/shoot",
            "convert /w/shoot --format png --quality 0",
            "convert /w/shoot --format png --out ../up",
        ] {
            assert!(batch(line).is_err(), "{line}");
        }
        let e = batch("convert /w/shoot").unwrap_err();
        assert_eq!((e.as_str(), exit::of(&e)), ("convert needs format: png, jpg, webp, tif, …", Exit::Usage));
    }
}
