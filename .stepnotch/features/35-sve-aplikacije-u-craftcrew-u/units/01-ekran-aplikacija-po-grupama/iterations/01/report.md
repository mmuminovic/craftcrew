---
schema_version: 1
iteration: 1
intent: initial
summary: Apps screen in group sections with counts and a group filter; the app picker grouped and scrolling; headless card in the demo; kittest coverage
created_at: '2026-11-08T00:40:00.000Z'
criteria_met: [1, 2, 3, 5]
follow_ups:
  - "Criterion 4 only partly: kittest tests cover the groups, the filter, the picker and the headless card, but the real window's screenshot was not taken: the Mac's screen was locked (`ui.screenshot` → \"no frame was presented\"). Take it with `cargo run -p craftcrew-app -- --control 7990` and `{\"id\":1,\"method\":\"ui.screenshot\",\"params\":{\"path\":\"/tmp/craftcrew.png\"}}` when the screen is on."
  - "A sandboxed CRAFTCREW_HOME in the session scratchpad is too long a path for the daemon's Unix socket (\"socket path is too long\"); a short folder is needed for such UI runs."
  - "Colours and letters of the 8 new apps were set in their units; with groups they read well in the tests, but nobody has looked at them in a rendered picture yet."
---

- **Apps screen** (`crates/ui-egui/src/apps_screen.rs`): the cards stand in one section per `AppGroup` (catalog
  order), each with its title and "N of M installed · K running"; a group with nothing to show (after the
  All/Running/Updated filter) is left out. A second segmented control picks one group ("All groups", "Images",
  "Video & audio", "Documents", "3D & CAD"); the choice is kept like the first filter. Row heights are remembered
  per group.
- **App picker** (`prompt_bar.rs`): the list has group titles and scrolls (max 420 px), so 16 apps fit the popup;
  a search shows one list without titles.
- **Headless card**: shown by the demo — PdfCraft installed with its CLI: "Ready (headless)" and "Works without a
  window" instead of Start (the badge and footer came with unit 32/4).
- Tests: `apps_screen.rs` checks every group title, a group count ("1 of 5 installed"), the headless card, and the
  group filter hiding and showing cards; `prompt_bar.rs` checks the picker's group titles.
- `cargo xtask ci`: all checks passed.
