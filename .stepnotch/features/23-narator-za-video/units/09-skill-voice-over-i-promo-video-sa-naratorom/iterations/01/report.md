---
schema_version: 1
iteration: 1
intent: initial
summary: New built-in skill voice-over (script for the ear, voice, line-by-line narrate with length checks, FilmCraft/EffectCraft placement, captions from .srt, ducked music); promo-video and music-for-video point to it (voice before music, voice only a muted reference in the music's bounce); skills README, GUIDE and README mention the narrator
created_at: 2026-10-18T14:23:49Z
criteria_met: [1, 2, 3, 4]
follow_ups: []
---

## What was done

**`skills/voice-over/SKILL.md`** (new) has the frontmatter `name: voice-over` and the brief's description on one line. It is in `BUILTIN` (`crates/core/src/skills.rs`, after `promo-video`). Contents:
1. **A script for the ear**, as a table in `vo-script.md`:
   - about 2.5 words a second (15 s ≈ 35 words, 30 s ≈ 70), with 0.3–0.5 s of air;
   - short sentences, numbers and names as they are spoken, no abbreviations or symbols;
   - one line = one clip.
2. **The voice**: the session's narrator (`## Narrator` in the instructions), so `narrate` is called without `voice`. Another voice only for a quote, a dialogue or a second speaker, chosen with `narration_voices` and `language`. `language` is passed when the narrator's default differs.
3. **Recording**:
   - one line first (`<campaign>_vo_01`) to check the voice and pronunciation, then each line as `<campaign>_vo_<nn>`;
   - check `duration_s` against the script; if too long, shorten the text first, then Edge `rate: "+10%"` or ElevenLabs `speed: 1.1`, never faster than +20 %;
   - a taken name gets `-2`;
   - ElevenLabs spends the user's characters: one line first, never the same text twice without a reason. If there is no key or the characters are used up, tell the user and offer `provider: "edge"`.
4. **Under the picture** (commands checked with `app_commands`, run with `app_execute`):
   - FilmCraft: `file.import` with `paths`; `timeline.place` with `audioTrack` (`"A2"`) at the line's time; `captions.import` with a clip's `.srt`, or one `.srt` for the cut merged from all clips with shifted times and renumbered; music on another track 12–18 dB under the voice while it speaks (`app_commands` filter `"gain volume duck"`).
   - EffectCraft: `file.import` with `paths` and `addToComp`, then each layer moved to its time (filter `"layer time start"`); captions as timed text layers.
5. **Check**: export and an `app_screenshot` of the timeline; no clip runs into the next or into the end card; the voice above the music; captions word for word and in time; pronunciation; the video works muted.
6. **Names** and **At the end**: a table of line, text, voice, duration and file; the provider (and that ElevenLabs used the user's characters); what to change.

It names no program, no speech service API and no key. The only tool names in backticks are `narrate`, `narration_voices`, `app_commands`, `app_execute` and `app_screenshot`.

**`promo-video`**:
- The script's "voice/music" column points to the skill `voice-over`.
- "Build" has a voice-over step before the music: record line by line with `narrate` and place it, so the music is made once the voice is locked and its peak doesn't fight the voice. Captions come from the clips' `.srt`.
- The checklist has "Voice-over recorded with narrate, captions from its .srt."

**`music-for-video`** (the mix step):
- With a voice-over from `narrate`, its WAVs are imported with `file.import_audio` (`paths`, `at`) only as a reference, to lower the music where the voice speaks.
- The voice track is then muted (command found with `app_commands` filter `"mute"`) before bouncing.
- It says plainly that the bounce is the music alone, and the voice stays its own clip on the editor's voice track.
- The checklist has "A reference voice-over from `narrate` is muted (not in the bounce)."

**Docs:**
- `skills/README.md`: the tools list includes `narrate` and `narration_voices`, plus a sentence that a voice-over is spoken by CraftCrew's narrator (skill `voice-over`) and a skill never names a speech service, a program or a key.
- `docs/GUIDE.md` › 6.8 Skills: a `voice-over` entry; `promo-video` (voice-over, then music) and `music-for-video` (the voice only a muted reference) updated.
- `docs/GUIDE.md` › 10 Settings: rows for `narration.provider`, `narration.edge.voice` / `language` and `narration.elevenlabs.voice` / `model`.
- `README.md`: a "Narrator" paragraph (free Edge TTS, or ElevenLabs with your own key in Settings › Narrator or `craftcrew tts key set`, never shown to agents; voice per Settings, per session or from the CLI).

**Tests**: `cargo test -p craftcrew-core --lib skills` passes, including `every_built_in_skill_is_valid` for `voice-over` (frontmatter, files it points to, only existing tools). No other test counts the built-in skills. The full `cargo xtask ci` is left to stepnotch's check.
