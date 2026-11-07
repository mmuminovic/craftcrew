---
schema_version: 1
iteration: 1
intent: initial
summary: Catalog owner + {owner} in release URLs, AppGroup in proto, no hard-coded count of apps
created_at: '2026-11-07T14:20:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups: []
---

- `craftcrew-proto`: `CraftApp::group()` and a new `AppGroup` (`images`, `video-audio`, `documents`, `3d`) with
  `label()` and `apps()`; test `every_app_has_a_group`.
- `catalog.rs`: `owner` field (`OFFICIAL = "storytold"` for all eight); `names_follow_the_pattern` allows a
  bundle id outside `ai.storyteller.<id>` only when `owner` is not `storytold`.
- `releases::release_url` replaces `{owner}` and `{app}`. A template written before `{owner}` existed
  (`…/storytold/{app}/…`) is read with the app's own account for a community app, so an old `config.toml` still
  finds SolidCraft later. `daemon/src/install.rs` builds the tag URL through the same function. Defaults and the
  config template in `core/src/config.rs` use `{owner}`. Test `the_owner_goes_into_the_url`.
- `source::default_repo` → `https://github.com/<owner>/<app>`.
- Counts: tests use `CraftApp::ALL.len()` (scan, daemon, apps, doctor, updates incl. `2 * …`, demo, config's
  allowed-names message); `craftcrew apps --help` builds its list from `CraftApp::NAMES`; the `APP` argument help
  no longer lists eight names; doc comments say "every app".
- Docs: `docs/APPS.md` (intro, Summary table explains owner and group, release checking with `{owner}`, source
  repo default), `docs/ARCHITECTURE.md` (releases at `github.com/<owner>/<app>`), `docs/GUIDE.md` (Apps screen).
- `capabilities.rs:1015` (`vector.added.len(), 8`) is the number of commands added between two VectorCraft
  versions, not a count of apps; left as it is.
- Targeted tests ran (`cargo test -p craftcrew-proto -p craftcrew-craft -p craftcrew-core`: all pass); the full
  `cargo xtask ci` is StepNotch's check.
