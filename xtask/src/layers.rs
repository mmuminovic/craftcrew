//! Dependency layering rules (docs/ARCHITECTURE.md › Repo structure and layers).
//!
//! - Only `craftcrew-ui-egui` and the desktop app `craftcrew-app` may depend on `egui` / `eframe`.
//! - `craftcrew-ui-egui` must not depend on `craftcrew-core`, and of the workspace's own crates it
//!   may reach only `craftcrew-proto` and `craftcrew-ipc` (the UI is thin: everything else goes
//!   through the daemon).
//!
//! - Every workspace crate has a line in [`LAYERS`]: one that is not there fails the check, so a
//!   new crate cannot arrive unchecked. A shipped crate depends (normal and build dependencies)
//!   only on shipped crates of a lower layer; a crate for tests (`craftcrew-testkit`) is named
//!   only as a dev-dependency; nothing depends on a tool (`xtask`).
//!
//! The UI rules follow the whole resolved graph: a crate that reaches egui through another crate
//! breaks them as surely as one that names it directly. The layer rules look at each crate's own
//! dependencies (every crate is looked at, so a chain is caught at its first step). All of them
//! hold before the crates they name exist. The rule engine works on a small,
//! metadata-independent model so it can be unit-tested; `from_metadata` builds that model from
//! `cargo metadata --format-version 1`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde_json::Value;

/// The UI toolkit.
pub const UI_CRATES: &[&str] = &["egui", "eframe"];

/// The only workspace crates that may use the UI toolkit: the UI crate and the desktop app.
pub const UI_ALLOWED: &[&str] = &["craftcrew-ui-egui", "craftcrew-app"];

/// `(crate, dependency)` pairs that must never be connected.
pub const FORBIDDEN: &[(&str, &str)] = &[("craftcrew-ui-egui", "craftcrew-core")];

/// `(crate, the only workspace crates it may reach)`.
pub const ONLY: &[(&str, &[&str])] = &[("craftcrew-ui-egui", &["craftcrew-proto", "craftcrew-ipc"])];

/// Where a workspace crate stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Part of the programs. Its normal and build dependencies in the workspace are shipped
    /// crates of a lower number.
    Shipped(u8),
    /// For tests only: other crates name it only as a dev-dependency.
    Test,
    /// A tool of the repository, never shipped: nothing depends on it.
    Tool,
}

impl std::fmt::Display for Layer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Layer::Shipped(n) => write!(f, "L{n}"),
            Layer::Test => f.write_str("test"),
            Layer::Tool => f.write_str("tool"),
        }
    }
}

/// The layer of every workspace crate (docs/ARCHITECTURE.md › Repo structure and layers). A crate
/// of the workspace that is not here fails the check: give a new crate its line (and its line in
/// the document) when it is added.
pub const LAYERS: &[(&str, Layer)] = &[
    ("craftcrew-proto", Layer::Shipped(0)),
    ("craftcrew-craft", Layer::Shipped(1)),
    ("craftcrew-agents", Layer::Shipped(1)),
    ("craftcrew-ipc", Layer::Shipped(1)),
    ("craftcrew-mcp", Layer::Shipped(1)),
    ("craftcrew-tts", Layer::Shipped(1)),
    ("craftcrew-core", Layer::Shipped(2)),
    ("craftcrew-recipes", Layer::Shipped(3)),
    ("craftcrew-daemon", Layer::Shipped(4)),
    ("craftcrew-ui-egui", Layer::Shipped(5)),
    ("craftcrew", Layer::Shipped(6)),
    ("craftcrew-app", Layer::Shipped(7)),
    ("craftcrew-testkit", Layer::Test),
    ("xtask", Layer::Tool),
];

/// The layer of the workspace crate `name`.
pub fn layer_of(name: &str) -> Option<Layer> {
    LAYERS.iter().find(|(krate, _)| *krate == name).map(|(_, layer)| *layer)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepKind {
    Normal,
    Dev,
    Build,
}

/// One dependency edge in the resolved graph.
#[derive(Debug, Clone)]
pub struct Edge {
    /// Package id of the dependency.
    pub to: String,
    pub kinds: Vec<DepKind>,
}

#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub deps: Vec<Edge>,
}

#[derive(Debug, Clone, Default)]
pub struct Graph {
    /// Every package in the resolved graph, by package id.
    pub packages: BTreeMap<String, Package>,
    /// Package ids of the workspace members.
    pub members: Vec<String>,
}

impl Graph {
    fn name(&self, id: &str) -> Option<&str> {
        self.packages.get(id).map(|p| p.name.as_str())
    }

    /// Every package `member` is built against, by name, with the shortest chain of package
    /// names that leads to it (starting with `member`). The member's own dev- and
    /// build-dependencies count; dev-dependencies of its dependencies are never built and do not.
    pub fn reachable(&self, member: &str) -> BTreeMap<&str, Vec<&str>> {
        let mut out: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let Some(start) = self.packages.get(member) else {
            return out;
        };
        let mut seen: BTreeSet<&str> = BTreeSet::from([member]);
        let mut queue: VecDeque<(&Package, Vec<&str>)> = VecDeque::from([(start, vec![start.name.as_str()])]);
        let mut first = true;
        while let Some((pkg, path)) = queue.pop_front() {
            for edge in &pkg.deps {
                let built = first || edge.kinds.iter().any(|k| *k != DepKind::Dev);
                if !built || !seen.insert(edge.to.as_str()) {
                    continue;
                }
                let Some(dep) = self.packages.get(&edge.to) else {
                    continue;
                };
                let mut dep_path = path.clone();
                dep_path.push(dep.name.as_str());
                out.entry(dep.name.as_str()).or_insert_with(|| dep_path.clone());
                queue.push_back((dep, dep_path));
            }
            first = false;
        }
        out
    }

    /// Names of the workspace members, sorted.
    pub fn member_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.members.iter().filter_map(|id| self.name(id)).collect();
        names.sort_unstable();
        names
    }

    /// Direct dependencies of `member` that are workspace members, with their kinds.
    pub fn workspace_deps(&self, member: &str) -> Vec<(&str, &[DepKind])> {
        let Some(pkg) = self.packages.get(member) else {
            return Vec::new();
        };
        let mut deps: Vec<(&str, &[DepKind])> =
            pkg.deps.iter().filter(|e| self.members.contains(&e.to)).filter_map(|e| Some((self.name(&e.to)?, e.kinds.as_slice()))).collect();
        deps.sort_unstable_by_key(|(name, _)| *name);
        deps
    }

    /// Package id of the member called `name`.
    pub fn member_id(&self, name: &str) -> Option<&str> {
        self.members.iter().map(String::as_str).find(|id| self.name(id) == Some(name))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    /// `krate` reaches a UI toolkit crate but is not allowed to.
    Ui { krate: String, path: Vec<String> },
    /// `krate` reaches a dependency it must never have.
    Forbidden { krate: String, path: Vec<String> },
    /// `krate` reaches a workspace crate outside its [`ONLY`] list.
    NotOnly { krate: String, path: Vec<String> },
    /// `krate` is a workspace crate without a line in [`LAYERS`].
    NoLayer { krate: String },
    /// `krate` (a shipped crate of layer `layer`) depends on `dep`, which is not below it.
    NotBelow { krate: String, layer: u8, dep: String, dep_layer: u8 },
    /// `krate` (a shipped crate) names the test-only crate `dep` as a normal or build dependency.
    TestOnly { krate: String, dep: String },
    /// `krate` depends on the tool `dep`.
    OnTool { krate: String, dep: String },
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Violation::Ui { krate, path } => {
                write!(f, "{krate} depends on a UI library ({}); only {} may use egui/eframe", path.join(" → "), UI_ALLOWED.join(" and "))
            }
            Violation::Forbidden { krate, path } => {
                let dep = path.last().map(String::as_str).unwrap_or_default();
                write!(f, "{krate} must not depend on {dep} ({})", path.join(" → "))
            }
            Violation::NotOnly { krate, path } => {
                let dep = path.last().map(String::as_str).unwrap_or_default();
                let allowed = ONLY.iter().find(|(k, _)| k == krate).map(|(_, a)| a.join(" and ")).unwrap_or_default();
                write!(f, "{krate} may depend only on {allowed}, but depends on {dep} ({})", path.join(" → "))
            }
            Violation::NoLayer { krate } => write!(
                f,
                "{krate} has no layer: give it a line in LAYERS (xtask/src/layers.rs) and in docs/ARCHITECTURE.md › Repo structure and layers"
            ),
            Violation::NotBelow { krate, layer, dep, dep_layer } => {
                write!(f, "{krate} (L{layer}) depends on {dep} (L{dep_layer}): a crate depends only on crates of a lower layer")
            }
            Violation::TestOnly { krate, dep } => write!(f, "{krate} depends on {dep}, which is for tests: it may only be a dev-dependency"),
            Violation::OnTool { krate, dep } => write!(f, "{krate} depends on {dep}, a tool of the repository that is never shipped"),
        }
    }
}

/// Check all rules. Returns violations sorted for stable output.
pub fn check(graph: &Graph) -> Vec<Violation> {
    let mut out = Vec::new();
    for id in &graph.members {
        let Some(krate) = graph.name(id) else {
            continue;
        };
        let reach = graph.reachable(id);
        let owned = |path: &Vec<&str>| path.iter().map(|s| (*s).to_owned()).collect();
        if !UI_ALLOWED.contains(&krate) {
            for ui in UI_CRATES {
                if let Some(path) = reach.get(ui) {
                    out.push(Violation::Ui { krate: krate.to_owned(), path: owned(path) });
                }
            }
        }
        for (_, dep) in FORBIDDEN.iter().filter(|(k, _)| *k == krate) {
            if let Some(path) = reach.get(dep) {
                out.push(Violation::Forbidden { krate: krate.to_owned(), path: owned(path) });
            }
        }
        for (_, allowed) in ONLY.iter().filter(|(k, _)| *k == krate) {
            let members: Vec<&str> = graph.members.iter().filter_map(|m| graph.name(m)).collect();
            for (dep, path) in &reach {
                // A forbidden one is already reported as such.
                if members.contains(dep) && !allowed.contains(dep) && !FORBIDDEN.contains(&(krate, *dep)) {
                    out.push(Violation::NotOnly { krate: krate.to_owned(), path: owned(path) });
                }
            }
        }
    }
    out.extend(check_layers(graph));
    out.sort_by_key(|v| v.to_string());
    out.dedup();
    out
}

/// The layer rules ([`LAYERS`]), on each member's own dependencies.
fn check_layers(graph: &Graph) -> Vec<Violation> {
    let mut out = Vec::new();
    for id in &graph.members {
        let Some(krate) = graph.name(id) else {
            continue;
        };
        let Some(layer) = layer_of(krate) else {
            out.push(Violation::NoLayer { krate: krate.to_owned() });
            continue;
        };
        for (dep, kinds) in graph.workspace_deps(id) {
            // A dev-dependency is built for the crate's tests only: no order among those.
            let built_in = kinds.iter().any(|k| *k != DepKind::Dev);
            // A dependency without a layer is reported as its own crate.
            match (layer, layer_of(dep)) {
                (_, Some(Layer::Tool)) => out.push(Violation::OnTool { krate: krate.to_owned(), dep: dep.to_owned() }),
                (Layer::Shipped(_), Some(Layer::Test)) if built_in => out.push(Violation::TestOnly { krate: krate.to_owned(), dep: dep.to_owned() }),
                (Layer::Shipped(n), Some(Layer::Shipped(m))) if built_in && m >= n => {
                    out.push(Violation::NotBelow { krate: krate.to_owned(), layer: n, dep: dep.to_owned(), dep_layer: m });
                }
                _ => {}
            }
        }
    }
    out
}

/// Build the model from `cargo metadata --format-version 1` (with the resolved graph, i.e.
/// without `--no-deps`).
pub fn from_metadata(meta: &Value) -> Result<Graph, String> {
    let str_of = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for p in meta.get("packages").and_then(Value::as_array).ok_or("metadata: no `packages` array")? {
        let id = str_of(p, "id").ok_or("metadata: package without `id`")?;
        let name = str_of(p, "name").ok_or_else(|| format!("metadata: package {id} without a name"))?;
        names.insert(id, name);
    }
    let members: Vec<String> = meta
        .get("workspace_members")
        .and_then(Value::as_array)
        .ok_or("metadata: no `workspace_members` array")?
        .iter()
        .filter_map(|m| m.as_str().map(str::to_owned))
        .collect();
    let nodes = meta
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(Value::as_array)
        .ok_or("metadata: no dependency graph (`resolve.nodes`); run without `--no-deps`")?;
    let mut packages = BTreeMap::new();
    for node in nodes {
        let id = str_of(node, "id").ok_or("metadata: node without `id`")?;
        let name = names.get(&id).ok_or_else(|| format!("metadata: unknown package {id}"))?.clone();
        let mut deps = Vec::new();
        for d in node.get("deps").and_then(Value::as_array).into_iter().flatten() {
            let to = str_of(d, "pkg").ok_or_else(|| format!("metadata: dependency of package {name} without `pkg`"))?;
            let mut kinds: Vec<DepKind> = d
                .get("dep_kinds")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|k| match k.get("kind").and_then(Value::as_str) {
                    Some("dev") => DepKind::Dev,
                    Some("build") => DepKind::Build,
                    _ => DepKind::Normal,
                })
                .collect();
            if kinds.is_empty() {
                kinds.push(DepKind::Normal);
            }
            kinds.dedup();
            deps.push(Edge { to, kinds });
        }
        packages.insert(id, Package { name, deps });
    }
    Ok(Graph { packages, members })
}

#[cfg(test)]
mod tests {
    use super::*;
    use DepKind::*;

    /// A graph whose package ids are the package names.
    fn graph(members: &[&str], edges: &[(&str, &str, DepKind)]) -> Graph {
        let mut g = Graph { members: members.iter().map(|m| (*m).to_owned()).collect(), ..Graph::default() };
        let all = members.iter().copied().chain(edges.iter().flat_map(|(from, to, _)| [*from, *to]));
        for name in all {
            g.packages.entry(name.to_owned()).or_insert_with(|| Package { name: name.to_owned(), deps: Vec::new() });
        }
        for (from, to, kind) in edges {
            let pkg = g.packages.get_mut(*from).unwrap();
            pkg.deps.push(Edge { to: (*to).to_owned(), kinds: vec![*kind] });
        }
        g
    }

    const ALL: &[&str] = &[
        "craftcrew-proto",
        "craftcrew-craft",
        "craftcrew-ipc",
        "craftcrew-core",
        "craftcrew-ui-egui",
        "craftcrew-testkit",
        "craftcrew",
        "craftcrew-app",
        "xtask",
    ];

    #[test]
    fn architecture_graph_passes() {
        let g = graph(
            ALL,
            &[
                ("craftcrew-craft", "craftcrew-proto", Normal),
                ("craftcrew-core", "craftcrew-craft", Normal),
                ("craftcrew-core", "craftcrew-testkit", Dev),
                ("craftcrew-ui-egui", "craftcrew-proto", Normal),
                ("craftcrew-ui-egui", "craftcrew-ipc", Normal),
                ("craftcrew-ui-egui", "egui", Normal),
                ("craftcrew-ui-egui", "egui_kittest", Dev),
                ("egui_kittest", "egui", Normal),
                ("craftcrew-app", "craftcrew-ui-egui", Normal),
                ("craftcrew-app", "eframe", Normal),
                ("eframe", "egui", Normal),
                ("craftcrew", "craftcrew-core", Normal),
                ("craftcrew", "clap", Normal),
                ("xtask", "serde_json", Normal),
            ],
        );
        assert!(check(&g).is_empty(), "{:?}", check(&g));
    }

    #[test]
    fn rules_hold_before_ui_crates_exist() {
        let g = graph(&["craftcrew-proto", "craftcrew-core", "craftcrew", "xtask"], &[("craftcrew", "craftcrew-core", Normal)]);
        assert!(check(&g).is_empty());
        let g = graph(&["craftcrew-core"], &[("craftcrew-core", "eframe", Normal)]);
        assert_eq!(check(&g).len(), 1);
    }

    #[test]
    fn direct_ui_dependency_flagged() {
        for ui in UI_CRATES {
            let v = check(&graph(&["craftcrew-core"], &[("craftcrew-core", ui, Normal)]));
            assert!(matches!(&v[..], [Violation::Ui { krate, path }] if krate == "craftcrew-core" && path.last().map(String::as_str) == Some(*ui)));
        }
    }

    #[test]
    fn transitive_ui_dependency_flagged_with_path() {
        let g = graph(&["craftcrew-core"], &[("craftcrew-core", "some-plot", Normal), ("some-plot", "egui", Normal)]);
        let v = check(&g);
        assert_eq!(v, [Violation::Ui { krate: "craftcrew-core".into(), path: vec!["craftcrew-core".into(), "some-plot".into(), "egui".into()] }]);
        assert!(v[0].to_string().contains("craftcrew-core → some-plot → egui"));
    }

    #[test]
    fn using_the_ui_crate_counts_as_using_egui() {
        let g = graph(&["craftcrew", "craftcrew-ui-egui"], &[("craftcrew", "craftcrew-ui-egui", Normal), ("craftcrew-ui-egui", "egui", Normal)]);
        let v = check(&g);
        assert!(matches!(&v[..], [Violation::Ui { krate, .. }] if krate == "craftcrew"));
    }

    #[test]
    fn own_dev_and_build_dependencies_count() {
        for kind in [Dev, Build] {
            let v = check(&graph(&["craftcrew-testkit"], &[("craftcrew-testkit", "egui_kittest", kind), ("egui_kittest", "egui", Normal)]));
            assert_eq!(v.len(), 1, "{kind:?}");
        }
    }

    #[test]
    fn dev_dependencies_of_dependencies_ignored() {
        let g = graph(&["craftcrew-core"], &[("craftcrew-core", "plist", Normal), ("plist", "egui", Dev)]);
        assert!(check(&g).is_empty());
    }

    #[test]
    fn ui_egui_must_not_reach_core() {
        let v = check(&graph(&["craftcrew-ui-egui", "craftcrew-core"], &[("craftcrew-ui-egui", "craftcrew-core", Normal)]));
        assert!(matches!(&v[..], [Violation::Forbidden { krate, .. }] if krate == "craftcrew-ui-egui"));
        assert!(v[0].to_string().contains("must not depend on craftcrew-core"));

        let g = graph(
            &["craftcrew-ui-egui", "craftcrew-daemon", "craftcrew-core"],
            &[("craftcrew-ui-egui", "craftcrew-daemon", Normal), ("craftcrew-daemon", "craftcrew-core", Normal)],
        );
        // Core is forbidden; the daemon is outside proto + ipc.
        let v = check(&g);
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v.iter().any(|x| matches!(x, Violation::Forbidden { .. })) && v.iter().any(|x| matches!(x, Violation::NotOnly { .. })));

        let g = graph(&["craftcrew-ui-egui", "craftcrew-core"], &[("craftcrew-ui-egui", "craftcrew-core", Dev)]);
        assert_eq!(check(&g).len(), 1);
    }

    #[test]
    fn ui_egui_reaches_only_proto_and_ipc_of_the_workspace() {
        let members = ["craftcrew-ui-egui", "craftcrew-proto", "craftcrew-ipc", "craftcrew-craft", "craftcrew-testkit"];
        let ok = graph(
            &members,
            &[
                ("craftcrew-ui-egui", "craftcrew-ipc", Normal),
                ("craftcrew-ipc", "craftcrew-proto", Normal),
                ("craftcrew-ui-egui", "serde_json", Normal),
            ],
        );
        assert!(check(&ok).is_empty(), "{:?}", check(&ok));
        for kind in [Normal, Dev, Build] {
            let v = check(&graph(&members, &[("craftcrew-ui-egui", "craftcrew-testkit", kind)]));
            let only: Vec<&Violation> = v.iter().filter(|x| matches!(x, Violation::NotOnly { krate, .. } if krate == "craftcrew-ui-egui")).collect();
            assert_eq!(only.len(), 1, "{kind:?}: {v:?}");
            assert!(
                only[0].to_string().contains("may depend only on craftcrew-proto and craftcrew-ipc, but depends on craftcrew-testkit"),
                "{}",
                only[0]
            );
            // Built into the crate, the test kit also breaks its own rule.
            assert_eq!(v.len(), if kind == Dev { 1 } else { 2 }, "{kind:?}: {v:?}");
        }
        // Through a crate outside the workspace, too.
        let v = check(&graph(&members, &[("craftcrew-ui-egui", "some-lib", Normal), ("some-lib", "craftcrew-craft", Normal)]));
        assert_eq!(v.len(), 1, "{v:?}");
    }

    #[test]
    fn cycles_terminate() {
        let g = graph(&["a", "b"], &[("a", "b", Normal), ("b", "a", Normal)]);
        assert_eq!(g.reachable("a").into_keys().collect::<Vec<_>>(), ["b"]);
        // Through tests a cycle is legal, and the check ends on it too.
        let g = graph(
            &["craftcrew-core", "craftcrew-craft"],
            &[("craftcrew-core", "craftcrew-craft", Normal), ("craftcrew-craft", "craftcrew-core", Dev)],
        );
        assert!(check(&g).is_empty(), "{:?}", check(&g));
    }

    /// Every crate of the workspace has a layer: a new one without a line fails the check.
    #[test]
    fn a_crate_that_is_not_in_the_table_fails() {
        let v = check(&graph(&["craftcrew-proto", "craftcrew-media"], &[("craftcrew-media", "craftcrew-proto", Normal)]));
        assert_eq!(v, [Violation::NoLayer { krate: "craftcrew-media".into() }]);
        assert!(v[0].to_string().starts_with("craftcrew-media has no layer: give it a line in LAYERS (xtask/src/layers.rs)"), "{}", v[0]);
        // Also one that depends on nothing and that nothing depends on.
        assert_eq!(check(&graph(&["helper"], &[])), [Violation::NoLayer { krate: "helper".into() }]);
        // A crate outside the workspace needs none.
        assert!(check(&graph(&["craftcrew-proto"], &[("craftcrew-proto", "serde", Normal)])).is_empty());
    }

    #[test]
    fn the_table_has_each_crate_once_and_knows_its_kinds() {
        let mut names: Vec<&str> = LAYERS.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(names.len(), before, "a crate is in LAYERS twice");
        assert_eq!(layer_of("craftcrew-proto"), Some(Layer::Shipped(0)));
        assert_eq!((layer_of("craftcrew-testkit"), layer_of("xtask"), layer_of("serde")), (Some(Layer::Test), Some(Layer::Tool), None));
        assert_eq!(
            (Layer::Shipped(4).to_string(), Layer::Test.to_string(), Layer::Tool.to_string()),
            ("L4".to_owned(), "test".to_owned(), "tool".to_owned())
        );
    }

    #[test]
    fn a_shipped_crate_depends_only_on_lower_layers() {
        // Up: the core must not know the daemon.
        let v = check(&graph(&["craftcrew-core", "craftcrew-daemon"], &[("craftcrew-core", "craftcrew-daemon", Normal)]));
        assert_eq!(v, [Violation::NotBelow { krate: "craftcrew-core".into(), layer: 2, dep: "craftcrew-daemon".into(), dep_layer: 4 }]);
        assert_eq!(v[0].to_string(), "craftcrew-core (L2) depends on craftcrew-daemon (L4): a crate depends only on crates of a lower layer");
        // Sideways, and as a build dependency.
        for kind in [Normal, Build] {
            let v = check(&graph(&["craftcrew-agents", "craftcrew-craft"], &[("craftcrew-agents", "craftcrew-craft", kind)]));
            assert!(matches!(&v[..], [Violation::NotBelow { layer: 1, dep_layer: 1, .. }]), "{kind:?}: {v:?}");
        }
        // Down is the rule; in tests anything of the programs may be used.
        let ok = graph(
            &["craftcrew-daemon", "craftcrew-core", "craftcrew-recipes", "craftcrew-craft"],
            &[
                ("craftcrew-daemon", "craftcrew-core", Normal),
                ("craftcrew-daemon", "craftcrew-recipes", Normal),
                ("craftcrew-craft", "craftcrew-daemon", Dev),
            ],
        );
        assert!(check(&ok).is_empty(), "{:?}", check(&ok));
    }

    #[test]
    fn the_test_kit_is_a_dev_dependency_only_and_nothing_depends_on_a_tool() {
        for kind in [Normal, Build] {
            let v = check(&graph(&["craftcrew-daemon", "craftcrew-testkit"], &[("craftcrew-daemon", "craftcrew-testkit", kind)]));
            assert_eq!(v, [Violation::TestOnly { krate: "craftcrew-daemon".into(), dep: "craftcrew-testkit".into() }], "{kind:?}");
            assert!(v[0].to_string().contains("it may only be a dev-dependency"), "{}", v[0]);
        }
        assert!(check(&graph(&["craftcrew-daemon", "craftcrew-testkit"], &[("craftcrew-daemon", "craftcrew-testkit", Dev)])).is_empty());
        // The test kit and the tool may use the programs' crates; the tool may use the test kit.
        let ok = graph(
            &["xtask", "craftcrew-testkit", "craftcrew-proto", "craftcrew-agents"],
            &[("craftcrew-testkit", "craftcrew-proto", Normal), ("xtask", "craftcrew-agents", Normal), ("xtask", "craftcrew-testkit", Normal)],
        );
        assert!(check(&ok).is_empty(), "{:?}", check(&ok));
        for kind in [Normal, Dev, Build] {
            let v = check(&graph(&["craftcrew", "xtask"], &[("craftcrew", "xtask", kind)]));
            assert_eq!(v, [Violation::OnTool { krate: "craftcrew".into(), dep: "xtask".into() }], "{kind:?}");
        }
    }

    #[test]
    fn metadata_parsing() {
        let meta: Value = serde_json::from_str(
            r#"{
                "packages": [
                    {"id": "path+file:///w/crates/core#craftcrew-core@0.1.0", "name": "craftcrew-core"},
                    {"id": "path+file:///w/crates/ui-egui#craftcrew-ui-egui@0.1.0", "name": "craftcrew-ui-egui"},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#egui@0.36.0", "name": "egui"},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "name": "serde"}
                ],
                "workspace_members": [
                    "path+file:///w/crates/core#craftcrew-core@0.1.0",
                    "path+file:///w/crates/ui-egui#craftcrew-ui-egui@0.1.0"
                ],
                "resolve": {"nodes": [
                    {"id": "path+file:///w/crates/core#craftcrew-core@0.1.0", "deps": [
                        {"name": "serde", "pkg": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0",
                         "dep_kinds": [{"kind": null, "target": null}, {"kind": "dev", "target": null}]}
                    ]},
                    {"id": "path+file:///w/crates/ui-egui#craftcrew-ui-egui@0.1.0", "deps": [
                        {"name": "egui", "pkg": "registry+https://github.com/rust-lang/crates.io-index#egui@0.36.0",
                         "dep_kinds": [{"kind": null, "target": null}]},
                        {"name": "craftcrew_core", "pkg": "path+file:///w/crates/core#craftcrew-core@0.1.0",
                         "dep_kinds": [{"kind": "dev", "target": null}]}
                    ]},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#egui@0.36.0", "deps": []},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "deps": []}
                ]}
            }"#,
        )
        .unwrap();
        let g = from_metadata(&meta).unwrap();
        assert_eq!(g.member_names(), ["craftcrew-core", "craftcrew-ui-egui"]);
        let core = g.member_id("craftcrew-core").unwrap();
        assert_eq!(g.packages[core].deps[0].kinds, [Normal, Dev]);
        let ui = g.member_id("craftcrew-ui-egui").unwrap();
        assert_eq!(g.workspace_deps(ui), [("craftcrew-core", &[Dev][..])]);
        let v = check(&g);
        assert!(matches!(&v[..], [Violation::Forbidden { krate, .. }] if krate == "craftcrew-ui-egui"), "{v:?}");
    }

    #[test]
    fn metadata_without_resolve_is_error() {
        let meta: Value = serde_json::from_str(r#"{"packages": [], "workspace_members": [], "resolve": null}"#).unwrap();
        assert!(from_metadata(&meta).unwrap_err().contains("--no-deps"));
    }
}
