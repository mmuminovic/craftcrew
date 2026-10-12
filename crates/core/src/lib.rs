//! `orkestar-core` (L2): the heart of Orkestar.
//!
//! Configuration (`~/.orkestar/config.toml`), the workspace (`~/Orkestar/`), SQLite storage,
//! the task runner and queue, the permission policy for app commands, the Orkestar MCP hub,
//! file transfers between apps and the audit log.

pub mod config;
pub mod db;
pub mod hub;
pub mod paths;
pub mod permissions;
pub mod policy;
pub mod repo;
pub mod runner;
pub mod time;
pub mod transfer;
