---
schema_version: 1
iteration: 1
intent: initial
summary: "The picture files of a message go to the agent with its prompt: Codex gets --image, Claude Code a stream-json message with the images inside, agy (which takes no pictures) the paths to open; a file that is not a PNG, JPEG or WebP picture, is too large or is past the fourth is not sent and the task's stream says which and why."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The desktop app has no way of its own to mark a file as a picture yet (out of scope here); a picture attached with + or dropped on the window is already shown, since pictures come from the attached files."
  - "The shape of Claude Code's stream-json user message with image blocks was checked against the installed CLI only as far as possible without a prompt (it accepts the arguments, ends quietly on empty stdin, refuses a line that is not a message); a real message with a picture has not been sent, because that spends the subscription. The first real task with a picture is the check."
  - "agy 1.5.25 takes text only; when a later version takes pictures, crates/agents/src/gemini.rs is the one place to change."
---

## What was done

- `AgentRunOptions::images: Vec<PromptImage>` (`PromptImage { file, source }`: the file handed over and the user's file it stands for). Limits in one place: `IMAGES_MAX = 4`, `IMAGE_MAX_SIDE = 1568`, `IMAGE_MAX_BYTES = 3_500_000`.
- Codex: `--image <file>` per picture on `exec` and `exec resume`; the prompt ends with a numbered list of which file each picture is.
- Claude Code: with pictures the prompt is one message of `--input-format stream-json` on stdin (`Picture 1: <file>`, the image as base64, ..., then the prompt). Without pictures nothing changes (plain text on stdin).
- Gemini (`agy`): no change of arguments; the prompt names the files and asks it to open each itself.
- Daemon, new module `attachments`: the pictures are the files among the message's material that are named like a picture; PNG, JPEG and WebP by their content are sent, the first four; one over 1568 px or 3.5 MB goes as a smaller copy in `<working folder>/.craftcrew/attachments/` (EXIF orientation applied; JPEG, or PNG when it has transparency); the user's file is never changed. What is not sent gives one `AgentEvent::Error` line in the stream.
- `tasks.enqueue` and `sessions.send` take `images: [path]`; CLI `--image <FILE>` on `run` and `session send`. Each must be a picture that can be sent, else the request is refused with the reason and nothing starts; then it is material, first in the list.
- `fake-agent` records the pictures it was handed (`images` in each `FAKE_ARGS_OUT` line).

Decisions:
- Pictures come from the attached files, so no database migration and no new task field: a picture attached with `--folder FILE` or in the app is shown the same way as one given with `--image`.
- agy gets paths, not pictures: its stream-json input documents `text` as the only supported block type and `--help` has no flag for a file.
- Pictures go with the message's own prompt only: not again when a task goes on after a limit or a restart, nor with `craftcrew continue`, whose resumed conversation has them.
- A picture of another kind (TIFF, GIF, HEIC), one over 40 MB or 100 megapixels, an unreadable one and every picture after the fourth are not sent but stay material the agent can open; this is said, never silent.
- With `--image` a file that is not a picture is an error at submit; the same file among `--folder` material is only named in the stream (it may be there for another reason).

## Files

- `crates/agents/src/adapter.rs`, `codex.rs`, `claude.rs`, `gemini.rs`, `crates/agents/Cargo.toml` (base64)
- `crates/daemon/src/attachments.rs` (new), `runner.rs`, `methods.rs`, `sessions.rs`, `lib.rs`, `crates/daemon/Cargo.toml` (image)
- `apps/craftcrew/src/lib.rs`, `run.rs` (`--image`)
- `crates/testkit/src/fake_agent_run.rs`, `crates/testkit/fixtures/README.md`
- Tests: `crates/agents/tests/{codex,claude,gemini}.rs`, `apps/craftcrew/tests/images.rs` (new)
- `docs/ARCHITECTURE.md` (Material folders: Pictures with the prompt), `docs/GUIDE.md` (6.4)

## How it was verified

- `crates/agents/tests`: `pictures_go_with_the_prompt` (Codex arguments, new and resumed; Claude arguments and the stdin message decoded back to the file's bytes), `pictures_are_named_in_the_prompt` (agy).
- Installed CLIs, no prompt sent: `the_installed_codex_accepts_every_combination` now builds with two `--image` files and still ends at "No prompt provided via stdin." for new and resumed runs; `the_installed_claude_reads_the_prompt_as_stream_json` runs the built arguments with empty stdin (exit 0, no output) and with a line that is not a message (exit 1, "Error parsing streaming input line").
- `crates/daemon` `attachments::tests`: a small picture as it is, a 3200 x 1200 JPEG and a 900 x 2400 transparent PNG as copies of 1568 px (the PNG still transparent), the user's file unchanged; a renamed text file, GIF, TIFF, a 108-megapixel header and a fifth picture not sent, each with its reason; `into_material` refuses a text file.
- `apps/craftcrew/tests/images.rs`, end to end with `fake-agent`: what each of the three agents was handed, the line in the stream for a TIFF, `continue` sends none again, `session send --image`, `--image` on a text file refused with nothing started, six pictures give four and name the other two.
- `cargo fmt --all -- --check`; clippy `-D warnings` and tests for `craftcrew-agents`, `craftcrew-testkit`, `craftcrew-daemon`, `craftcrew` (all test files, in two foreground parts); `cargo xtask layers`; `cargo xtask no-api`.

## Not done

- No UI for marking a picture (out of scope by the unit).
- No real request with a picture to Claude Code or Codex (would spend the subscription).
