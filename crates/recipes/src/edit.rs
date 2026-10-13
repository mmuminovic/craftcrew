//! What the Recipes screen needs of a recipe without running it: the apps it works in, and the
//! recipe with a mode written into some of its steps.

use std::collections::{BTreeMap, BTreeSet};

use craftcrew_proto::{CraftApp, PermissionMode};
use toml_edit::{DocumentMut, value};

use crate::model::{Foreach, Recipe};

/// The apps `recipe` works in, as far as it says: written names, a `foreach` list, and templates
/// of variables that have a default (`apps = ["{{vars.app}}"]` with `app = "vectorcraft"`).
pub fn apps_used(recipe: &Recipe) -> BTreeSet<CraftApp> {
    let named = |text: &str| -> Option<CraftApp> {
        if let Some(var) = text.trim().strip_prefix("{{").and_then(|t| t.strip_suffix("}}")).map(str::trim).and_then(|t| t.strip_prefix("vars.")) {
            return recipe.vars.get(var)?.default.as_deref()?.trim().parse().ok();
        }
        text.trim().parse().ok()
    };
    let mut out = BTreeSet::new();
    for s in &recipe.steps {
        let written = s.apps.iter().map(String::as_str).chain([&s.app, &s.from, &s.to].into_iter().flatten().map(String::as_str));
        out.extend(written.filter_map(named));
        if let Some(Foreach::Apps(list)) = &s.foreach {
            out.extend(list.iter().copied());
        }
    }
    out
}

/// `source` with `permission = "<mode>"` in each step of `modes` (by id); its other text stays
/// as it was. A step that is not there is an error.
pub fn with_step_permissions(source: &str, modes: &BTreeMap<String, PermissionMode>) -> Result<String, String> {
    if modes.is_empty() {
        return Ok(source.to_owned());
    }
    let mut doc: DocumentMut = source.parse().map_err(|e: toml_edit::TomlError| e.message().to_owned())?;
    let steps = doc.get_mut("steps").and_then(|s| s.as_array_of_tables_mut()).ok_or("the recipe has no `[[steps]]`")?;
    let mut left: BTreeSet<&String> = modes.keys().collect();
    for table in steps.iter_mut() {
        let Some(id) = table.get("id").and_then(|v| v.as_str()).map(str::to_owned) else { continue };
        if let Some(mode) = modes.get(&id) {
            table["permission"] = value(mode.as_str());
            left.remove(&id);
        }
    }
    match left.first() {
        Some(id) => Err(format!("the recipe has no step `{id}`")),
        None => Ok(doc.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::load;

    const R: &str = "# mine\nname = \"r\"\n[vars.app]\ndefault = \"photocraft\"\n\n[[steps]]\nid = \"a\" # first\nkind = \"agent\"\napps = [\"{{vars.app}}\"]\nprompt = \"x\"\n\n[[steps]]\nid = \"b\"\nkind = \"transfer\"\nfrom = \"vectorcraft\"\nto = \"lightcraft\"\nformat = \"png\"\npermission = \"read\"\n";

    #[test]
    fn the_apps_a_recipe_needs() {
        let r = load(R, None).unwrap().0;
        assert_eq!(apps_used(&r), [CraftApp::VectorCraft, CraftApp::PhotoCraft, CraftApp::LightCraft].into());
    }

    #[test]
    fn modes_written_into_steps() {
        let modes = [("a".to_owned(), PermissionMode::Dangerous), ("b".to_owned(), PermissionMode::Standard)].into();
        let edited = with_step_permissions(R, &modes).unwrap();
        let r = load(&edited, None).unwrap().0;
        assert_eq!((r.steps[0].permission, r.steps[1].permission), (Some(PermissionMode::Dangerous), Some(PermissionMode::Standard)));
        assert!(edited.starts_with("# mine\n") && edited.contains("id = \"a\" # first"), "the rest stays: {edited}");
        let none = BTreeMap::new();
        assert_eq!(with_step_permissions(R, &none).unwrap(), R);
        let wrong = [("c".to_owned(), PermissionMode::Read)].into();
        assert_eq!(with_step_permissions(R, &wrong).unwrap_err(), "the recipe has no step `c`");
    }
}
