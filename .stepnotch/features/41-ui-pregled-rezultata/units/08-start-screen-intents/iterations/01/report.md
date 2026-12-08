---
schema_version: 1
iteration: 1
intent: initial
summary: "New session starts from six intent cards that set the apps, the mode and a template and leave the keyboard in the composer; the intent's templates are listed under the cards, the whole list is one click away in the composer's row, and the two generating cards say what the agents on this computer can really make."
created_at: 2026-12-08T17:30:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Only Edit a photo chooses a template by itself (photo-single-fix). The other categories have no template that fits whatever is asked, so their templates are listed for one click instead; a general template per category (video editing, ads) would let those cards choose one too."
  - "Generate an image sends an ordinary work message to the agent that can make pictures; once the hub's generate_image tool exists (ai-generation, wave 2) nothing changes here, but the card's line could name the tool."
  - "The cards' categories are the built-in templates' category names; tests/start_screen.rs::the_cards_name_real_categories fails when a category or photo-single-fix is renamed, and it also pins the number of categories at seventeen."
---
## What was done

![The new start screen, Edit a photo chosen](start-screen.png)

- New module `crates/ui-egui/src/intents.rs`: `Intent` (Edit a photo, Edit a video, Generate an image, Generate a video, Make an ad, Just talk) with its apps, mode, template, template categories, the composer's hint and the card's line. `intents::choose` sets the composer: the installed ones of the intent's apps (every installed app for an ad, none for a picture, unchanged for talk), the mode (Work, Plan first for an ad, Talk), the template when the daemon lists it, and gives the composer the keyboard.
- `sessions_screen::new_session` is rebuilt: the title with the session's mode, skills and narrator beside it (under it on a narrow column; their choices open right under), the cards (three, two or one in a row), "Start from a template" (three of the intent's templates, the chosen one first, one click each; "All N templates" opens the composer's list on the intent's category), a drop zone (a click opens the file chooser; dropping anywhere on the window works as before), and "How sessions work", folded, with the five lines that used to fill the screen.
- Composer (`prompt_bar.rs`): a **Template** button in the row (after the mode switch), accented while a template is chosen; the Template row left the Options menu. The empty field's hint follows the chosen intent.
- `template_picker.rs`: one popover (`POPUP`), `open(ctx, category)` to open it from elsewhere; the list's height is what the window leaves, so with seventeen categories "Done" stays on screen at 1024 x 700 (before: it ended 52 px below the window); a template row's id is now relative to where it is drawn (the same template can be on the start screen and in the open list).
- Generating says the truth (`UiState.capabilities`, from `DoctorReport.capabilities`): "Generate an image" names the agent whose CLI has an image tool and switches the composer to it ("Codex makes it with its own image tool, on your subscription. The agent switches to Codex."), says "should … (not confirmed before the first run)" for an agent whose capability is only assumed (`agy`), and says that no agent can when none can (then the agent builds from code or writes prompts); the hover lists each agent's reason. "Generate a video" says no agent makes video on a subscription and describes the hand-off (prompts in handoff.md, clips into `assets/takes`) on hover.
- Icons `Film` and `Megaphone`. Demo: capabilities for the three agents, six photo and video templates.
- Docs: `docs/GUIDE.md` ("The start of a session", the prompt bar's list, section 6.9), `docs/ARCHITECTURE.md` (the start of a session, the composer's row, the picker).

## Decisions taken without asking

- A card chooses a template only where one fits the whole intent ("Fix one photo"). Choosing, say, "Talking head shortened and captioned" for every video would shape a different request into the wrong brief; the category's templates are listed under the cards instead.
- "Generate an image" asks for no app and so sets "One agent" for the new session: a session with an agent per app refuses a message that names no app.
- When none of an intent's apps is installed the apps stay as they are and the screen says so; for a video it says the agent still has the media tools (FFmpeg).
- The Template row was removed from Options (it would be the same control twice); `template_picker::popover_at` and `OPTIONS_POPUP` of the picker are gone.
- The session's mode, skills and narrator moved from under the title to beside it, so the cards are the first thing on the screen and the choices still open in sight.
- The screenshot is a file beside this report (`start-screen.png`), copied there by hand after the script wrote the report.
- The merge of media-studio (b806d5e) was done after this unit's first commit, as the manager asked; the second commit adapts to it (category "Overlays & titles").
- A test of unit 07 (`tests/media.rs`) depended on which of two `media.info` calls came first and failed once here; fixed in this unit's first commit.

## Files

- `crates/ui-egui/src/intents.rs` (new), `crates/ui-egui/tests/start_screen.rs` (new)
- `crates/ui-egui/src/sessions_screen.rs`, `prompt_bar.rs`, `template_picker.rs`, `state.rs`, `icons.rs`, `demo.rs`, `lib.rs`
- `crates/ui-egui/tests/sessions_screen.rs`, `crates/ui-egui/tests/media.rs`
- `docs/GUIDE.md`, `docs/ARCHITECTURE.md`

## How it was verified

- Criterion 1: `tests/start_screen.rs::a_card_sets_the_apps_the_mode_and_a_template_and_the_keyboard_is_in_the_composer` (fake daemon): "Edit a photo" gives PhotoCraft and LightCraft, Work, `photo-single-fix`, the composer's field has the focus, and `sessions.send` would carry those apps and that template; "Edit a video", "Make an ad" and "Just talk" give their apps, modes and no template. Unit tests in `intents.rs` (2).
- Criterion 2: `the_list_of_templates_opens_with_one_click_and_fits_a_small_window`: one click on "Template" shows the list with all seventeen category chips, the first row and "Done" inside a 1024 x 700 window; `tests/sessions_screen.rs::a_template_shapes_the_message` now opens the list without Options.
- Criterion 3: the screenshot above, from the demo on port 7991 with a temporary home (1440 x 900, "Edit a photo" clicked). Also looked at 1024 x 700 with the list open.
- `generating_says_what_the_agents_here_can_make`: Claude cannot, Codex can: the card says so, the click switches to Codex, no app, one agent.
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings`: clean. `cargo test -p craftcrew-ui-egui -p craftcrew-app`: 160 passed (the touched test files three times in a row). `cargo xtask layers`, `cargo xtask no-api`: OK.
- After the merge of media-studio: clippy for proto, daemon, ui-egui, app and craftcrew clean; `cargo test -p craftcrew-proto -p craftcrew-daemon -p craftcrew-ui-egui -p craftcrew-app`: 307 passed; `cargo test -p craftcrew --test media_play --test media --test tts`: 11 passed.

## Not done

- `cargo xtask check-windows` was not run.
- The whole `craftcrew` (CLI) test suite was not run after the merge, only the three media tests.
- The cards were not tried with a real daemon and real agents; no prompt was sent to any agent.
