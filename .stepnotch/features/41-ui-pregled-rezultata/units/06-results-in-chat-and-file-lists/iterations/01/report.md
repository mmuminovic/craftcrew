---
schema_version: 1
iteration: 1
intent: initial
summary: "An answer shows the pictures its message made as thumbnails with their names (results first, six at most, then +N more), the Files panel and a task's file list show thumbnails and files in subfolders, the session's header has a Files · N button, and no folder is read on the window's thread any more."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "A click on a picture still opens the old zoom: viewer.rs was not in the tree at commit 449a930. The one place to change is sessions_screen::open_picture (and the zoom call in the task's file list)."
  - "Video and audio results are still chips here; their cards come with unit 07."
  - "The panel's order of files without a manifest uses a small copy of the folder rules (files::role_of: <app>/v<K>/ is a result, assets/, work/); if core's layout::place changes, this follows by hand."
---
## What was done

- New module `crates/ui-egui/src/files.rs`: `FileEntry` (name, path, folder below the session's, size, kind, role), `scan(dir)` (the folder with what is below it, nothing hidden, `screenshots/` apart, links not followed, at most 2,000 files listed and the rest counted), `Listing` (what each message made from the daemon's manifests, best first, plus everything else in the folder; the results' folders first) and `of_task` (what one task made).
- The link reads folders, on threads of its own: `DaemonLink::scan_session` (calls `sessions.results`, then reads the folder; answers `LinkEvent::SessionFiles`) and `DaemonLink::scan_task` (`LinkEvent::TaskFiles`); `load_task` reads the task's files on its thread too. `SessionView::rescan`, `TaskDetail::rescan`, `list_files` and `list_shots` are gone; a view or a task detail is only marked `stale`, and `CraftCrewApp::scan_folders` asks the link, one reading at a time and at most every 700 ms.
- Answers (`sessions_screen.rs`): `made()` takes a message's files from its manifest (results, then previews, then what the agent named, assets, the rest, work last); pictures are drawn as thumbnails (168 × 112, the whole picture, its name under it, a click enlarges), the other files as chips; six at most, then "+N more", which opens the session's files. A crew's answer shows the whole message's files. A message without a manifest (an older daemon or session) falls back to what it reported writing or names in its answer, now also in subfolders. A message that is a phase shows only its phase report, as before.
- Files panel: built from the listing, only the rows in sight are drawn (`show_rows`), pictures are thumbnails (a click enlarges), each file says its folder and size; "Reading the folder…" until the first answer. On a window too small for the panel beside the chat it opens over the chat.
- Header: a visible "Files · N" button (accent while the files are shown). "Show files" left the More menu. In a narrow chat "Open folder" becomes its icon so the title keeps room.
- Tasks screen: the task's file list has thumbnails, shows paths below the folder, and takes the task's own files from its message's manifest when it is a session's.
- Demo: the two sample sessions have manifests and pictures in memory, so `--demo` shows all of this.
- `docs/GUIDE.md`: the Sessions row and the "Files on the right" bullet say what the window does now.

Decisions taken without asking:
- The cap of six counts all of a message's files, pictures and others together, as the acceptance says ("ten results give six and +4 more").
- A result picture is shown whole (fitted), not cropped; small tiles and screenshots stay cropped.
- `.svg`, `.heic`, `.psd` and other formats the window cannot decode stay chips.
- "Show files" was removed from the More menu instead of keeping two entries for one thing.
- On a small window the files open as a sheet over the chat instead of doing nothing.

## Files

- `crates/ui-egui/src/files.rs` (new), `lib.rs`, `link.rs`, `state.rs`, `sessions_screen.rs`, `task_detail.rs`, `tasks_screen.rs`, `kit.rs` (`paint_file_tile`), `thumbs.rs` (`loaded_sized`), `demo.rs`
- `crates/ui-egui/tests/sessions_screen.rs`, `crates/ui-egui/tests/task_screen.rs`
- `docs/GUIDE.md`

## How it was verified

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-ui-egui -p craftcrew-app`: 146 passed, 0 failed. New: `a_message_s_picture_is_shown_in_its_answer_by_name` (a fake daemon answers `sessions.results` with `photocraft/v1/poster.png`; the answer has a picture button named `poster.png`, its thumbnail was decoded, a click enlarges it, the panel lists it with its folder), `ten_results_show_six_and_the_rest_behind_more`, `on_a_small_window_the_files_open_over_the_chat`, six unit tests in `files.rs` including `only_the_link_reads_folders` (no source outside `files.rs` has `read_dir`, and every reading in `link.rs` is after a `std::thread::spawn`).
- `cargo xtask layers`, `cargo xtask no-api`: OK.
- Looked at it in `craftcrew-app --demo --control 7991` with a temporary home: the answers of the sample crew session, the panel at 1440 × 900 and the sheet at 960 × 640 (screenshots `w6-b` … `w6-f` in the scratchpad).

## Not done

- The viewer is not called: it does not exist in this tree yet (see follow-ups).
- `cargo xtask check-windows` was not run for this unit.
