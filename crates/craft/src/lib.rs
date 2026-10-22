//! `craftcrew-craft` (L1): everything CraftCrew knows about the official ArtCraft apps.
//!
//! Finding the installed `.app` bundles, launching them with a control channel, talking to
//! that channel (`engine.commands`, `engine.execute`, `ui.*`), reading what each version can
//! do, and following, downloading and installing official releases. CraftCrew never changes
//! the apps themselves: it only uses the doors they already have (control channel and MCP).
//!
//! - [`catalog`]: the eight apps as `docs/APPS.md` describes them.
//! - [`discover`]: installed bundles and their `Info.plist`.
//! - [`process`]: which apps are running.
//! - [`probe`]: does an app's control channel answer.
//! - [`scan`]: all of the above for every app, as `AppStatus`. Nothing is started or stopped.
//! - [`manage`]: start an app with its channel, quit it the regular way, restart, always-on.
//! - [`control`]: the control channel client the daemon keeps per app.
//! - [`source`]: building an app from its git repository at a release's tag.

pub mod adapters;
pub mod capabilities;
pub mod catalog;
pub mod control;
pub mod discover;
pub mod install;
pub mod manage;
pub mod probe;
pub mod process;
pub mod releases;
mod scan;
pub mod source;
pub mod windows;

pub use scan::{AppSettings, ScanConfig, scan, short_commit, status_of};
