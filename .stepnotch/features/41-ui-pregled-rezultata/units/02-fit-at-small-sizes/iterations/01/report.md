---
schema_version: 1
iteration: 1
intent: initial
summary: "The composer, the top bar, the Tasks history and the Transfer screen fit windows from 1024×640 up; tests/layout.rs checks 1024×640, 1280×800 and every composer width between 1024 and 1440; commit bfa4a73 on crew/ui"
created_at: 2026-12-08T00:49:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Composer: the brief asked for controls that wrap under themselves and never under Send; done differently (see What was done) because a column left of Send gave four rows at 1024"
  - "At 640 high the Tasks history scrolls as a whole (the pages are below the fold); the five stat cards still take two rows there"
  - "The session's title in the chat header is cut early at 1024 ('Sarajevo J…'); not part of this unit"
---

## What was done

- **Composer** (`prompt_bar.rs`). The row of controls is now one wrapping block as wide as the card; Send is placed after
  it: at the right of the last row when there is room for it, else on a row of its own right under the controls. Nothing
  can be laid out under Send any more (UI-05). This differs from the brief's wording ("wraps under itself, never under
  Send"): with the controls kept in a column left of Send, the 480 px chat column of a 1024 window needed four rows; this
  way it needs two. `options()` now returns its response (the row's end is measured from it); `send_width()` is shared by
  the button and the layout.
- **Top bar** (`shell.rs`). The right side (Stop all, permission mode, agents, update) is laid out first and the search
  takes what is left (180–360 px), so the search shrinks instead of being covered (UI-06). Below 940 px of bar width the
  update button is only its icon (same name "Update to 0.2.0", the words on hover).
- **Tasks history** (`history_view.rs`). The stat cards and the filters wrap onto more rows (each is a block of known
  width: new `kit::wrap_block`; egui does not wrap frames and combo boxes by itself). The table picks its columns by its
  width (`Columns::for_width`): all nine from 1060 px; without Turns and Tokens below that (both stay on hover of the
  prompt and of Duration: `usage_line`); below 840 px the apps are tiles and the dangerous mode is the same red badge with
  the short word "Skip" (full name and meaning on hover). The note under the table goes to its own line when narrow. The
  screen is in a vertical scroll area, so a 640 px high window reaches the pages (UI-07).
- **Transfer** (`transfer_screen.rs`). Below 840 px of screen width (a window about 1100 wide with the menu open) "From",
  the way and "To" stack, each card as wide as the screen and as tall as its content; the arrow points down (UI-08).
- **`tests/layout.rs`** (new, 5 tests): on the demo's state at 1024×640 and 1280×800, for Sessions (an open session and a
  new one), Tasks and Transfer, the named controls do not overlap and are not cut by the window; what is not in a scrolling
  part is wholly inside it. `the_composer_fits_at_every_width` sweeps 1024–1440 in steps of 16 and requires Send to be both
  beside the last row and on its own row somewhere in that range.

## Files

`crates/ui-egui/src/prompt_bar.rs`, `shell.rs`, `history_view.rs`, `transfer_screen.rs`, `kit.rs` (`wrap_block`),
`crates/ui-egui/tests/layout.rs` (new).

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ui`, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-ui-egui --test layout`: 5 passed (criterion 1).
- `cargo test -p craftcrew-ui-egui`: everything passes (43 unit tests, 20 integration files). On the way
  `prompt_bar::choices_and_reasons_not_to_send` caught a real bug in my first version (Send on its own row took all the
  height left and the composer grew every frame); fixed, and the sweep test now asserts Send stays right under the controls.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- Looked at the result (criterion 2): `target/debug/craftcrew-app --demo --control 7991` with `CRAFTCREW_HOME` and
  `CRAFTCREW_WORKSPACE` in the scratchpad, `ui.resize` to 1024×640, `ui.screenshot`:
  `/private/tmp/claude-501/s/181451958278/scratchpad/ui/shots2/w1-1024-sessions.png` (the same view as the audit's
  `small-sessions.png`: Send and the mode switch no longer overlap, the search is whole),
  `…/shots2/w1-1024-new.png` (new session), `…/shots2/w1-1024-tasks.png` (cards and filters wrapped, seven columns, "Skip"
  badge), `…/shots2/w1-1024-transfer.png` (stacked), and `…/shots2/w1-1280-tasks.png` (1280×800: seven columns, nothing cut).
  The demo app was stopped afterwards.

## Not done

- No picture (snapshot) tests; the layout is asserted through the controls' rectangles.
- Sizes other than the two in the brief are covered only for the composer (the sweep).
