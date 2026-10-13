//! The order of a run, without I/O: which steps may start now, which are skipped because a step
//! they need did not succeed, and how the run ended. The daemon's runner asks these after every
//! change (`orkestar_daemon::recipes`).
//!
//! A step a later one needs is **satisfied** when it is done, or failed with
//! `on_fail = "continue"` (its output is then empty). It **blocks** when it failed with
//! `on_fail = "stop"`, was skipped or cancelled: the later step is skipped too, and so on down.

use std::collections::BTreeMap;

use orkestar_proto::{RecipeStepState, TaskState};

use crate::model::{OnFail, Recipe, Step};

/// What may happen now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Next {
    /// Pending steps whose `needs` are all satisfied, in [`order`].
    pub ready: Vec<String>,
    /// Pending steps that will not run, and why (Serbian).
    pub skip: Vec<(String, String)>,
}

/// The steps in an order they can run: each after what it needs, otherwise as written.
pub fn order(recipe: &Recipe) -> Vec<String> {
    let mut placed: Vec<String> = Vec::new();
    let mut left: Vec<&Step> = recipe.steps.iter().collect();
    while !left.is_empty() {
        let before = left.len();
        let mut i = 0;
        while let Some(step) = left.get(i) {
            let known = |n: &String| recipe.steps.iter().any(|s| &s.id == n);
            if step.needs.iter().all(|n| placed.contains(n) || !known(n)) {
                placed.push(step.id.clone());
                left.remove(i);
            } else {
                i += 1;
            }
        }
        // A circle (validation refuses those): the rest as written.
        if left.len() == before {
            placed.extend(left.iter().map(|s| s.id.clone()));
            break;
        }
    }
    placed
}

fn on_fail(recipe: &Recipe, id: &str) -> OnFail {
    recipe.steps.iter().find(|s| s.id == id).map_or(OnFail::Stop, |s| s.on_fail)
}

/// Why `need` keeps a later step from running, if it does.
fn blocks(recipe: &Recipe, need: &str, state: Option<RecipeStepState>) -> Option<String> {
    match state? {
        RecipeStepState::Failed if on_fail(recipe, need) == OnFail::Stop => Some(format!("korak `{need}` nije uspeo")),
        RecipeStepState::Skipped => Some(format!("korak `{need}` je preskočen")),
        RecipeStepState::Cancelled => Some(format!("korak `{need}` je otkazan")),
        _ => None,
    }
}

fn satisfied(state: Option<RecipeStepState>, continues: bool) -> bool {
    match state {
        Some(RecipeStepState::Done) => true,
        Some(RecipeStepState::Failed) => continues,
        _ => false,
    }
}

/// What may start and what is skipped, given each step's state (a step not in `states` counts
/// as pending).
pub fn next(recipe: &Recipe, states: &BTreeMap<String, RecipeStepState>) -> Next {
    let mut out = Next::default();
    for id in order(recipe) {
        if states.get(&id).copied().unwrap_or(RecipeStepState::Pending) != RecipeStepState::Pending {
            continue;
        }
        let Some(step) = recipe.steps.iter().find(|s| s.id == id) else { continue };
        if let Some(why) = step.needs.iter().find_map(|n| blocks(recipe, n, states.get(n).copied())) {
            out.skip.push((id, format!("Preskočen: {why}")));
            continue;
        }
        if step.needs.iter().all(|n| satisfied(states.get(n).copied(), on_fail(recipe, n) == OnFail::Continue)) {
            out.ready.push(id);
        }
    }
    out
}

/// How the run stands: `Running` while a step has not ended; then `Cancelled` if one was
/// cancelled, `Failed` if one failed with `on_fail = "stop"`, otherwise `Done` (a step skipped
/// because its app is not installed does not fail the run).
pub fn outcome(recipe: &Recipe, states: &BTreeMap<String, RecipeStepState>) -> TaskState {
    let state = |id: &str| states.get(id).copied().unwrap_or(RecipeStepState::Pending);
    if recipe.steps.iter().any(|s| !state(&s.id).is_terminal()) {
        return TaskState::Running;
    }
    if recipe.steps.iter().any(|s| state(&s.id) == RecipeStepState::Cancelled) {
        TaskState::Cancelled
    } else if recipe.steps.iter().any(|s| state(&s.id) == RecipeStepState::Failed && s.on_fail == OnFail::Stop) {
        TaskState::Failed
    } else {
        TaskState::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::load;

    fn recipe(steps: &[(&str, &[&str], &str)]) -> Recipe {
        let mut text = String::from("name = \"r\"\n");
        for (id, needs, on_fail) in steps {
            let needs: Vec<String> = needs.iter().map(|n| format!("\"{n}\"")).collect();
            text.push_str(&format!(
                "[[steps]]\nid = \"{id}\"\nkind = \"app\"\napp = \"vectorcraft\"\ncommand = \"x\"\nneeds = [{}]\non_fail = \"{on_fail}\"\n",
                needs.join(", ")
            ));
        }
        load(&text, None).unwrap().0
    }

    fn states(list: &[(&str, RecipeStepState)]) -> BTreeMap<String, RecipeStepState> {
        list.iter().map(|(id, s)| ((*id).to_owned(), *s)).collect()
    }

    use RecipeStepState::{Done, Failed, Pending, Running, Skipped};

    #[test]
    fn a_diamond_in_order() {
        // Written out of order: d first.
        let r = recipe(&[("d", &["b", "c"], "stop"), ("b", &["a"], "stop"), ("c", &["a"], "stop"), ("a", &[], "stop")]);
        assert_eq!(order(&r), ["a", "b", "c", "d"]);
        assert_eq!(next(&r, &states(&[])).ready, ["a"]);
        assert_eq!(next(&r, &states(&[("a", Running)])).ready, Vec::<String>::new());
        assert_eq!(next(&r, &states(&[("a", Done)])).ready, ["b", "c"]);
        assert_eq!(next(&r, &states(&[("a", Done), ("b", Done), ("c", Running)])).ready, Vec::<String>::new());
        assert_eq!(next(&r, &states(&[("a", Done), ("b", Done), ("c", Done)])).ready, ["d"]);
        let all = states(&[("a", Done), ("b", Done), ("c", Done), ("d", Done)]);
        assert_eq!(outcome(&r, &all), TaskState::Done);
        assert_eq!(outcome(&r, &states(&[("a", Done), ("b", Pending)])), TaskState::Running);
    }

    #[test]
    fn failures_skip_or_continue() {
        let r = recipe(&[("a", &[], "stop"), ("b", &["a"], "stop"), ("c", &["b"], "stop"), ("x", &[], "continue"), ("y", &["x"], "stop")]);
        let n = next(&r, &states(&[("a", Failed), ("x", Failed)]));
        assert_eq!(n.skip, [("b".to_owned(), "Preskočen: korak `a` nije uspeo".to_owned())]);
        assert_eq!(n.ready, ["y"], "x continues");
        // Down the line.
        let n = next(&r, &states(&[("a", Failed), ("b", Skipped), ("x", Failed), ("y", Done)]));
        assert_eq!(n.skip, [("c".to_owned(), "Preskočen: korak `b` je preskočen".to_owned())]);
        let end = states(&[("a", Failed), ("b", Skipped), ("c", Skipped), ("x", Failed), ("y", Done)]);
        assert_eq!(outcome(&r, &end), TaskState::Failed);
        // Only the one that continues failed: the run is done.
        let ok = states(&[("a", Done), ("b", Done), ("c", Done), ("x", Failed), ("y", Done)]);
        assert_eq!(outcome(&r, &ok), TaskState::Done);
        // Skipped for a missing app: done, its dependants skipped.
        let skipped = states(&[("a", Skipped), ("b", Skipped), ("c", Skipped), ("x", Done), ("y", Done)]);
        assert_eq!(outcome(&r, &skipped), TaskState::Done);
        let cancelled = states(&[("a", RecipeStepState::Cancelled), ("b", Skipped), ("c", Skipped), ("x", Done), ("y", Done)]);
        assert_eq!(outcome(&r, &cancelled), TaskState::Cancelled);
    }
}
