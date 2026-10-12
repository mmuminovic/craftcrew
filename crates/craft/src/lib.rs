//! `orkestar-craft` (L1): everything Orkestar knows about the official ArtCraft apps.
//!
//! Finding the installed `.app` bundles, launching them with a control channel, talking to
//! that channel (`engine.commands`, `engine.execute`, `ui.*`), reading what each version can
//! do, and following, downloading and installing official releases. Orkestar never changes
//! the apps themselves: it only uses the doors they already have (control channel and MCP).
//!
//! - [`catalog`]: the six apps as `docs/APLIKACIJE.md` describes them.
//! - [`discover`]: installed bundles and their `Info.plist`.
//! - [`process`]: which apps are running.
//! - [`probe`]: does an app's control channel answer.
//! - [`scan`]: all of the above for every app, as `AppStatus`. Nothing is started or stopped.
//! - [`manage`]: start an app with its channel, quit it the regular way, restart, always-on.
//! - [`control`]: the control channel client the daemon keeps per app.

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

pub use scan::{AppSettings, ScanConfig, scan, status_of};
