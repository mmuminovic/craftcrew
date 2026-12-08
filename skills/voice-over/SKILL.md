---
name: voice-over
description: Only when the user asks for a narrator, voice-over, VO or spoken script, never on your own - write and record the narration for a promo, explainer or tutorial video with CraftCrew's narrator (ElevenLabs or Edge TTS) and lay it under the cut in FilmCraft or EffectCraft, with captions from its timing.
---

# Voice-over

CraftCrew speaks your text with the session's narrator and saves it as a WAV with an `.srt` of
its timing and a `.words.json` of when each word is heard in the session's folder: you write for the ear, record line by line with `narrate`, and
place the clips under the picture yourself. The narrator's service and its key are CraftCrew's
business: you never see or need a key.

## 1. A script for the ear

Write it as a table in the session's folder (`vo-script.md`): line, time in the cut, text, voice.
The video's script (skill `promo-video`) gives the times.

- **Pace:** about 2.5 words a second — a 15 s cut holds about 35 words, 30 s about 70. Leave
  0.3–0.5 s of air between lines and before the end card.
- **Short sentences**, one idea each; the most important words at the end of a sentence.
- Write **numbers and names as they are spoken**: "twenty-four seven", "three point five",
  the product's name as people say it (spell it the way it sounds if the voice gets it wrong).
- No abbreviations or symbols the voice would read letter by letter ("e.g.", "&", "%" → "for
  example", "and", "percent").
- **One line of the script = one clip.** A line is a sentence or two that belongs to one shot.
- Numbers, units, names and punctuation for the voice, pace per format, choosing a voice and fixing a bad take: see [directing.md](directing.md).

## 2. The voice

What makes it much better: the exact words the brand uses, how its name is said, and the kind of
voice the user hears for the brand. When this message may ask and the session has no narrator
chosen, the voice can be one `choice` question in the quick quiz (two or three voices from
`narration_voices` described in a few words, e.g. "warm female, calm" / "energetic male"), and
the pronunciation of an unusual name a `text` question (skill `craftcrew-basics` › Material,
references and quick questions). Otherwise choose as below.

- The **language** is the one the voice-over is in: what the user asks for ("na engleskom",
  "in Serbian"), otherwise the language they write in. Pass it as `language` on every clip
  (Edge: a locale such as `sr-RS` or `en-US`; ElevenLabs: a code such as `sr` or `en`).
- The **voice**: when the user chose one for the session (`## Narrator` says so), use it.
  Otherwise choose it yourself: `narration_voices` with the language lists the voices with gender
  and description; pick the one that fits the brand, the audience and the tone (warm and calm for
  a family product, energetic for an app launch, steady for a tutorial), say in the script which
  one and why, and pass it as `voice` on every clip. One voice for the whole video.
- Another voice only when the script asks for it — a customer's quote, a dialogue, a second
  speaker.

## 3. Recording

1. **One line first.** `narrate` with `text` (that line) and `name`
   `<campaign>_vo_01`. Listen to it in the editor (or look at its length): is the voice right,
   is the name pronounced right? Fix the text before recording the rest.
2. Then **each line**: `narrate` with `name` `<campaign>_vo_<nn>` (two digits, in script order).
3. **Check `duration_s`** against the line's time in the script. Too long:
   - shorten the text first (a word less is better than a faster voice);
   - otherwise a little faster: Edge `rate: "+10%"`, ElevenLabs `speed: 1.1`;
   - never faster than +20 % (`rate: "+20%"`, `speed: 1.2`): it stops sounding human.
4. A taken `name` gets `-2`, `-3`…: the answer's `audio` is the file to use (its `srt` and
   `words` are the files beside it).
5. **ElevenLabs spends the user's characters** (the answer says `provider`): record one line,
   make sure it is good, then the rest; never record the same text again without a reason. If
   `narrate` says the characters are used up or there is no key, tell the user (the message says
   what) and offer Edge TTS (`provider: "edge"`).

## 4. Under the picture

Check every command and its parameters with `app_commands` for the installed version first (the
names below are examples), and run them with `app_execute`.

- **FilmCraft:**
  - import the clips: `file.import` with `paths` (all the WAVs at once);
  - place each on a voice track at its line's time: `timeline.place` with `audioTrack` (e.g.
    `"A2"`) and the start;
  - captions: `captions.import` with `path` of a clip's `.srt` — or, for the whole cut, one
    `.srt` from all of them with the tool `captions_merge`: `clips` is a list of
    `{srt, at_s}` (each clip's `.srt` and where the clip starts on the timeline, in seconds),
    `name` the file's name (`<campaign>_captions_<length>s`). It moves, orders and numbers the
    subtitles and answers the new file's path: import that one. Never move the times by hand.
    When a clip is moved on the timeline afterwards, merge again with the new `at_s`;
  - a subtitle stays on screen at least a second and a moment after its last word, so a short
    line ("Yes!") can be read; when the answer of `captions_merge` has `shortened`, two clips
    are closer than their subtitles: move the later clip or accept the cut;
  - word-by-word captions (one word lit as it is heard) take their times from the clip's
    `.words.json` (`words`: `text`, `start_ms`, `end_ms`, from the clip's start; add the clip's
    start in the cut);
  - a voice that was recorded and not spoken with `narrate` (the user's own voice-over, an
    interview): the tool `transcribe` with its `path` writes the same `.srt` and `.words.json`
    beside a `.txt`, so everything above holds for it too. `transcript.set` with `item` (the
    clip's id in `project.inspect`) and `transcript` (the path of a `.words.json`) gives
    FilmCraft the words of either, for captions made there with `transcript.createCaptions`;
  - caption style: the `captions` font from `brand.json` (`fonts.captions.apps.filmcraft`), else
    the one chosen with the skill `typography`, set right after the import with
    `captions.setStyle` exactly as the skill `promo-video` does (Build › FilmCraft), the same for
    the whole cut; export with `burnCaptions: true`;
  - music on another audio track, **12–18 dB under the voice while it speaks** (ducked there, up
    again between lines): mark the clips with `essentialSound.setType` (`type: "dialogue"` for
    the voice, `"music"` for the music), then `essentialSound.generateDucking` with the music
    `clips` writes the volume keyframes; how far it drops is `essentialSound.set` with
    `key: "ducking.reduceDb"`;
  - the check export at half size: `file.exportMedia` with `path`, `format: "h264"`,
    `scale: 0.5`, `burnCaptions: true` and `loudnessLufs: -14`.
- **EffectCraft:** `file.import` with `paths` and `addToComp`, then move each layer to its line's
  time (find the command with `app_commands` filter `"layer time start"`). Captions as text layers
  timed from the `.srt`, all in the same `captions` font, style, size, color and outline or band
  as in the skill `promo-video` (`typography` › Captions).

## Phases

When the session works in phases, the plan takes its phases from this table: each one stops with what the user reviews and waits for their answer. Leave out a phase the job does not need.

| Phase | Deliverable | The user reviews | Done when |
|---|---|---|---|
| `script` | `vo-script.md`: line, time in the cut, text, voice and why | the script read against the times | about 2.5 words a second; every line fits its time; numbers and names written as spoken |
| `one-line` | the first line recorded (`<campaign>_vo_01.wav`) | that clip: the voice and the pronunciation | the voice and the names are right before anything else is recorded |
| `all-lines` | every line recorded, each `duration_s` checked | the table of lines and durations | every clip fits its time, none faster than +20 % |
| `placed` | the clips on the voice track, captions from the `.srt`, the music ducked under the voice | a half-resolution export of the cut and an `app_screenshot` of the timeline | the Check list passes |

## 5. Check

- [ ] Export the cut (or a range) and take an `app_screenshot` of the timeline: every clip at its
      line's time, none running into the next one or into the end card.
- [ ] The voice is clearly above the music everywhere; the music comes back up between lines.
- [ ] Captions match what is heard, word for word, and appear while it is heard.
- [ ] Captions in the `captions` font and one style in the whole cut, no fallback font (a frame
      looked at zoomed in, skill `typography`).
- [ ] Names, numbers and the product's name pronounced right.
- [ ] The video still works muted (the captions carry it).
- [ ] Every exported file was measured, not assumed: `media_run` with the media tool `probe`
      (frame size, frame rate, length, codecs) and with `check` (`platform`: where the file
      goes, or `custom` with the planned `lufs`; `content: true` for black, frozen and silent
      stretches). The readings are in the summary; a FAIL was fixed and the file checked again.

## Names

- Clips: `<campaign>_vo_<nn>.wav` with `<campaign>_vo_<nn>.srt` and `<campaign>_vo_<nn>.words.json`
  beside each (from `narrate`).
- The script: `vo-script.md`; one caption file for a cut: `<campaign>_captions_<length>s.srt`
  (from `captions_merge`).
- New takes get a new name (`narrate` adds `-2`); never write over an older file.

## At the end

A table: line, text, voice, duration, file; the captions' font (family, style); which provider spoke it (and that ElevenLabs used the
user's characters); what you would change (a line that runs tight, a word the voice says oddly).
