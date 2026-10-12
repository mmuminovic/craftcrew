//! Dependency layering rules (docs/ARHITEKTURA.md › Struktura repoa i slojevi).
//!
//! - Only `orkestar-ui-egui` and the desktop app `orkestar` may depend on `egui` / `eframe`.
//! - `orkestar-ui-egui` must not depend on `orkestar-core`, and of the workspace's own crates it
//!   may reach only `orkestar-proto` and `orkestar-ipc` (the UI is thin: everything else goes
//!   through the daemon).
//!
//! Both rules follow the whole resolved graph: a crate that reaches egui through another crate
//! breaks them as surely as one that names it directly. They hold before the crates they name
//! exist. The rule engine works on a small, metadata-independent model so it can be
//! unit-tested; `from_metadata` builds that model from `cargo metadata --format-version 1`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde_json::Value;

/// The UI toolkit.
pub const UI_CRATES: &[&str] = &["egui", "eframe"];

/// The only workspace crates that may use the UI toolkit: the UI crate and the desktop app.
pub const UI_ALLOWED: &[&str] = &["orkestar-ui-egui", "orkestar"];

/// `(crate, dependency)` pairs that must never be connected.
pub const FORBIDDEN: &[(&str, &str)] = &[("orkestar-ui-egui", "orkestar-core")];

/// `(crate, the only workspace crates it may reach)`.
pub const ONLY: &[(&str, &[&str])] = &[("orkestar-ui-egui", &["orkestar-proto", "orkestar-ipc"])];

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
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Violation::Ui { krate, path } => {
                write!(f, "{krate} zavisi od UI biblioteke ({}); egui/eframe smeju da koriste samo {}", path.join(" → "), UI_ALLOWED.join(" i "))
            }
            Violation::Forbidden { krate, path } => {
                let dep = path.last().map(String::as_str).unwrap_or_default();
                write!(f, "{krate} ne sme da zavisi od {dep} ({})", path.join(" → "))
            }
            Violation::NotOnly { krate, path } => {
                let dep = path.last().map(String::as_str).unwrap_or_default();
                let allowed = ONLY.iter().find(|(k, _)| k == krate).map(|(_, a)| a.join(" i ")).unwrap_or_default();
                write!(f, "{krate} sme da zavisi samo od {allowed}, a zavisi od {dep} ({})", path.join(" → "))
            }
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
    out.sort_by_key(|v| v.to_string());
    out.dedup();
    out
}

/// Build the model from `cargo metadata --format-version 1` (with the resolved graph, i.e.
/// without `--no-deps`).
pub fn from_metadata(meta: &Value) -> Result<Graph, String> {
    let str_of = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for p in meta.get("packages").and_then(Value::as_array).ok_or("metadata: nema niza `packages`")? {
        let id = str_of(p, "id").ok_or("metadata: paket bez `id`")?;
        let name = str_of(p, "name").ok_or_else(|| format!("metadata: paket {id} bez imena"))?;
        names.insert(id, name);
    }
    let members: Vec<String> = meta
        .get("workspace_members")
        .and_then(Value::as_array)
        .ok_or("metadata: nema niza `workspace_members`")?
        .iter()
        .filter_map(|m| m.as_str().map(str::to_owned))
        .collect();
    let nodes = meta
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(Value::as_array)
        .ok_or("metadata: nema grafa zavisnosti (`resolve.nodes`); pokreni bez `--no-deps`")?;
    let mut packages = BTreeMap::new();
    for node in nodes {
        let id = str_of(node, "id").ok_or("metadata: čvor bez `id`")?;
        let name = names.get(&id).ok_or_else(|| format!("metadata: nepoznat paket {id}"))?.clone();
        let mut deps = Vec::new();
        for d in node.get("deps").and_then(Value::as_array).into_iter().flatten() {
            let to = str_of(d, "pkg").ok_or_else(|| format!("metadata: zavisnost paketa {name} bez `pkg`"))?;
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

    const ALL: &[&str] =
        &["orkestar-proto", "orkestar-craft", "orkestar-ipc", "orkestar-core", "orkestar-ui-egui", "orkestar-testkit", "ork", "orkestar", "xtask"];

    #[test]
    fn architecture_graph_passes() {
        let g = graph(
            ALL,
            &[
                ("orkestar-craft", "orkestar-proto", Normal),
                ("orkestar-core", "orkestar-craft", Normal),
                ("orkestar-core", "orkestar-testkit", Dev),
                ("orkestar-ui-egui", "orkestar-proto", Normal),
                ("orkestar-ui-egui", "orkestar-ipc", Normal),
                ("orkestar-ui-egui", "egui", Normal),
                ("orkestar-ui-egui", "egui_kittest", Dev),
                ("egui_kittest", "egui", Normal),
                ("orkestar", "orkestar-ui-egui", Normal),
                ("orkestar", "eframe", Normal),
                ("eframe", "egui", Normal),
                ("ork", "orkestar-core", Normal),
                ("ork", "clap", Normal),
                ("xtask", "serde_json", Normal),
            ],
        );
        assert!(check(&g).is_empty(), "{:?}", check(&g));
    }

    #[test]
    fn rules_hold_before_ui_crates_exist() {
        let g = graph(&["orkestar-proto", "orkestar-core", "ork", "xtask"], &[("ork", "orkestar-core", Normal)]);
        assert!(check(&g).is_empty());
        let g = graph(&["orkestar-core"], &[("orkestar-core", "eframe", Normal)]);
        assert_eq!(check(&g).len(), 1);
    }

    #[test]
    fn direct_ui_dependency_flagged() {
        for ui in UI_CRATES {
            let v = check(&graph(&["orkestar-core"], &[("orkestar-core", ui, Normal)]));
            assert!(matches!(&v[..], [Violation::Ui { krate, path }] if krate == "orkestar-core" && path.last().map(String::as_str) == Some(*ui)));
        }
    }

    #[test]
    fn transitive_ui_dependency_flagged_with_path() {
        let g = graph(&["orkestar-core"], &[("orkestar-core", "some-plot", Normal), ("some-plot", "egui", Normal)]);
        let v = check(&g);
        assert_eq!(v, [Violation::Ui { krate: "orkestar-core".into(), path: vec!["orkestar-core".into(), "some-plot".into(), "egui".into()] }]);
        assert!(v[0].to_string().contains("orkestar-core → some-plot → egui"));
    }

    #[test]
    fn using_the_ui_crate_counts_as_using_egui() {
        let g = graph(&["ork", "orkestar-ui-egui"], &[("ork", "orkestar-ui-egui", Normal), ("orkestar-ui-egui", "egui", Normal)]);
        let v = check(&g);
        assert!(matches!(&v[..], [Violation::Ui { krate, .. }] if krate == "ork"));
    }

    #[test]
    fn own_dev_and_build_dependencies_count() {
        for kind in [Dev, Build] {
            let v = check(&graph(&["orkestar-testkit"], &[("orkestar-testkit", "egui_kittest", kind), ("egui_kittest", "egui", Normal)]));
            assert_eq!(v.len(), 1, "{kind:?}");
        }
    }

    #[test]
    fn dev_dependencies_of_dependencies_ignored() {
        let g = graph(&["orkestar-core"], &[("orkestar-core", "plist", Normal), ("plist", "egui", Dev)]);
        assert!(check(&g).is_empty());
    }

    #[test]
    fn ui_egui_must_not_reach_core() {
        let v = check(&graph(&["orkestar-ui-egui", "orkestar-core"], &[("orkestar-ui-egui", "orkestar-core", Normal)]));
        assert!(matches!(&v[..], [Violation::Forbidden { krate, .. }] if krate == "orkestar-ui-egui"));
        assert!(v[0].to_string().contains("ne sme da zavisi od orkestar-core"));

        let g = graph(
            &["orkestar-ui-egui", "orkestar-daemon", "orkestar-core"],
            &[("orkestar-ui-egui", "orkestar-daemon", Normal), ("orkestar-daemon", "orkestar-core", Normal)],
        );
        // Core is forbidden; the daemon is outside proto + ipc.
        let v = check(&g);
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v.iter().any(|x| matches!(x, Violation::Forbidden { .. })) && v.iter().any(|x| matches!(x, Violation::NotOnly { .. })));

        let g = graph(&["orkestar-ui-egui", "orkestar-core"], &[("orkestar-ui-egui", "orkestar-core", Dev)]);
        assert_eq!(check(&g).len(), 1);
    }

    #[test]
    fn ui_egui_reaches_only_proto_and_ipc_of_the_workspace() {
        let members = ["orkestar-ui-egui", "orkestar-proto", "orkestar-ipc", "orkestar-craft", "orkestar-testkit"];
        let ok = graph(
            &members,
            &[("orkestar-ui-egui", "orkestar-ipc", Normal), ("orkestar-ipc", "orkestar-proto", Normal), ("orkestar-ui-egui", "serde_json", Normal)],
        );
        assert!(check(&ok).is_empty(), "{:?}", check(&ok));
        for kind in [Normal, Dev, Build] {
            let v = check(&graph(&members, &[("orkestar-ui-egui", "orkestar-testkit", kind)]));
            assert!(matches!(&v[..], [Violation::NotOnly { krate, .. }] if krate == "orkestar-ui-egui"), "{kind:?}: {v:?}");
            assert!(v[0].to_string().contains("sme da zavisi samo od orkestar-proto i orkestar-ipc, a zavisi od orkestar-testkit"), "{}", v[0]);
        }
        // Through a crate outside the workspace, too.
        let v = check(&graph(&members, &[("orkestar-ui-egui", "some-lib", Normal), ("some-lib", "orkestar-craft", Normal)]));
        assert_eq!(v.len(), 1, "{v:?}");
    }

    #[test]
    fn cycles_terminate() {
        let g = graph(&["a", "b"], &[("a", "b", Normal), ("b", "a", Normal)]);
        assert!(check(&g).is_empty());
        assert_eq!(g.reachable("a").into_keys().collect::<Vec<_>>(), ["b"]);
    }

    #[test]
    fn metadata_parsing() {
        let meta: Value = serde_json::from_str(
            r#"{
                "packages": [
                    {"id": "path+file:///w/crates/core#orkestar-core@0.1.0", "name": "orkestar-core"},
                    {"id": "path+file:///w/crates/ui-egui#orkestar-ui-egui@0.1.0", "name": "orkestar-ui-egui"},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#egui@0.36.0", "name": "egui"},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "name": "serde"}
                ],
                "workspace_members": [
                    "path+file:///w/crates/core#orkestar-core@0.1.0",
                    "path+file:///w/crates/ui-egui#orkestar-ui-egui@0.1.0"
                ],
                "resolve": {"nodes": [
                    {"id": "path+file:///w/crates/core#orkestar-core@0.1.0", "deps": [
                        {"name": "serde", "pkg": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0",
                         "dep_kinds": [{"kind": null, "target": null}, {"kind": "dev", "target": null}]}
                    ]},
                    {"id": "path+file:///w/crates/ui-egui#orkestar-ui-egui@0.1.0", "deps": [
                        {"name": "egui", "pkg": "registry+https://github.com/rust-lang/crates.io-index#egui@0.36.0",
                         "dep_kinds": [{"kind": null, "target": null}]},
                        {"name": "orkestar_core", "pkg": "path+file:///w/crates/core#orkestar-core@0.1.0",
                         "dep_kinds": [{"kind": "dev", "target": null}]}
                    ]},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#egui@0.36.0", "deps": []},
                    {"id": "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0", "deps": []}
                ]}
            }"#,
        )
        .unwrap();
        let g = from_metadata(&meta).unwrap();
        assert_eq!(g.member_names(), ["orkestar-core", "orkestar-ui-egui"]);
        let core = g.member_id("orkestar-core").unwrap();
        assert_eq!(g.packages[core].deps[0].kinds, [Normal, Dev]);
        let ui = g.member_id("orkestar-ui-egui").unwrap();
        assert_eq!(g.workspace_deps(ui), [("orkestar-core", &[Dev][..])]);
        let v = check(&g);
        assert!(matches!(&v[..], [Violation::Forbidden { krate, .. }] if krate == "orkestar-ui-egui"), "{v:?}");
    }

    #[test]
    fn metadata_without_resolve_is_error() {
        let meta: Value = serde_json::from_str(r#"{"packages": [], "workspace_members": [], "resolve": null}"#).unwrap();
        assert!(from_metadata(&meta).unwrap_err().contains("--no-deps"));
    }
}
