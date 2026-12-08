//! `craftcrew-core` (L2): the heart of CraftCrew.
//!
//! Configuration (`~/.craftcrew/config.toml`), the workspace (`~/CraftCrew/`), SQLite storage,
//! the task runner and queue, the permission policy for app commands, the CraftCrew MCP hub,
//! file transfers between apps, the skills agents get, the prompt templates, the sessions' journals (`crew.md`) and
//! folders, and the audit log.

pub mod captions;
pub mod config;
pub mod db;
pub mod deps;
pub mod fetch;
pub mod generate;
pub mod handoff;
pub mod hub;
pub mod image_info;
pub mod journal;
pub mod layout;
pub mod legacy;
pub mod media;
pub mod paths;
pub mod permissions;
pub mod policy;
pub mod render;
pub mod repo;
pub mod results;
pub mod retention;
pub mod runner;
pub mod skill_check;
pub mod skill_sources;
pub mod skills;
pub mod templates;
pub mod time;
pub mod transcript;
pub mod transfer;
