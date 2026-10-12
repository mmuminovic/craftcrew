//! `orkestar-testkit`: test helpers that never spend a subscription or touch real apps.
//!
//! Home for `fake-agent` (a stand-in `claude` / `codex` CLI), `fake-craft` (a stand-in
//! ArtCraft app with a control channel) and shared fixtures. Other crates use it only as a
//! dev-dependency, with `ORKESTAR_HOME` and `ORKESTAR_WORKSPACE` pointed at temporary folders.
