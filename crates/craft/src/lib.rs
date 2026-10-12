//! `orkestar-craft` (L1): everything Orkestar knows about the official ArtCraft apps.
//!
//! Finding the installed `.app` bundles, launching them with a control channel, talking to
//! that channel (`engine.commands`, `engine.execute`, `ui.*`), reading what each version can
//! do, and following, downloading and installing official releases. Orkestar never changes
//! the apps themselves: it only uses the doors they already have (control channel and MCP).
