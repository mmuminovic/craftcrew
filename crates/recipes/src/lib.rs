//! `craftcrew-recipes` (L3): recipes, the "combinations" across apps. A recipe is a TOML file of
//! steps (an agent in one or more apps, one command of an app without AI, a transfer, one call
//! of a media tool on files), their dependencies (`needs`), conditions (`when`) and what they
//! pass on (templates), with a permission mode per step,
//! "Dangerously skip permissions" included. Built-in recipes are in `recipes/`, the user's in
//! `~/.craftcrew/recipes/`; the daemon runs them (later).
//!
//! ```toml
//! #:schema ./schema.json
//! name = "RAW to PDF"
//! description = "Develop the RAW in LightCraft, retouch it in PhotoCraft, lay it out in DesignCraft."
//! permission = "standard"
//!
//! [vars.photo]
//! description = "RAW photo"
//!
//! [[steps]]
//! id = "develop"
//! kind = "agent"
//! apps = ["lightcraft"]
//! prompt = "Develop {{vars.photo}} and export a JPG to the exchange folder."
//!
//! [[steps]]
//! id = "retouch"
//! kind = "agent"
//! apps = ["photocraft"]
//! needs = ["develop"]
//! permission = "dangerous"
//! prompt = "Retouch {{steps.develop.files}}."
//! ```
//!
//! - [`edit`]: the apps a recipe needs, modes written into its steps;
//! - [`catalog`]: the built-in recipes and the user's, by name;
//! - [`model`]: the serde structures (and their JSON Schema, [`schema_json`]);
//! - [`template`]: `{{vars.x}}`, `{{steps.<id>.output}}`, `{{steps.<id>.files}}`, `{{app}}`,
//!   `{{item}}`;
//! - [`plan`]: the order of a run, what is ready and what is skipped;
//! - [`files`]: the files a `foreach = { files = "…" }` names;
//! - [`resolve`]: variables, `foreach` instances, `when` and filled-in texts of a step;
//! - [`validate`]: errors and warnings with line and column ([`check`], [`load`]).

pub mod catalog;
pub mod edit;
pub mod files;
pub mod model;
pub mod plan;
pub mod resolve;
pub mod template;
pub mod validate;

pub use model::{FilesOf, Foreach, OnFail, Recipe, STEP_TOOLS, Step, StepKind, Var, VarKind};
pub use validate::{Checked, Problem, Skip, check, foreach_apps, load, skips};

/// The JSON Schema of a recipe, as `recipes/schema.json` holds it (`cargo xtask recipe-schema`
/// writes it): editors complete and check recipes with it (`#:schema ./schema.json` at the top
/// of a recipe, or the editor's TOML schema settings).
pub fn schema_json() -> String {
    let schema = schemars::schema_for!(Recipe);
    let mut text = serde_json::to_string_pretty(&schema).unwrap_or_default();
    text.push('\n');
    text
}
