---
name: Podcast episode into short vertical clips
category: Video editing
description: A recorded podcast or interview episode: finds the strongest self-contained moments in its transcript, proposes them for approval, then cuts each in FilmCraft into a captioned 9:16 clip with the speaker framed, measured and ready to post.
skills: video-editing, typography, social-formats
plan_first: true
---
Turn the episode `{{SOURCE_VIDEO}}` of `{{SHOW}}` into `{{CLIP_COUNT}}` short vertical clips for `{{PLATFORM}}`, in FilmCraft: each clip one complete thought that makes sense without the episode, framed on who speaks, captioned in `{{LANGUAGE}}`. Use the video-editing skill for the method and the checks, typography for the captions and social-formats for the safe area.

## Inputs

- `{{SOURCE_VIDEO}}` — the episode's video, one file or one per camera (required). Measured from the file.
- `{{SHOW}}` — the show's name as it is written (required).
- `{{SPEAKERS}}` — who speaks, as they are named on the show (optional; default: Speaker 1, Speaker 2 from the transcript).
- `{{CLIP_COUNT}}` — how many clips (default: 5).
- `{{CLIP_LENGTH}}` — the length of each (default: 30–60 s).
- `{{PLATFORM}}` — where they are posted (default: 9:16 at 1080 × 1920 for Reels, Shorts and TikTok).
- `{{AUDIENCE}}` — who should stop scrolling (optional; default: from the show's topic).
- `{{LANGUAGE}}` — of the speech and captions (default: detected).
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — the captions font and colors (default: from `brand/`).
- `{{SLUG}}` — the short name every file starts with (default: from the show's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (fonts, colors, the show's logo), `consent.txt` (the guest's agreement to clips, when there is a guest).

## Deliverables

1. `edit-plan.md` — the episode as measured, the delivery's row, ASSUMPTION and MISSING lines.
2. `moments.md` — at least twice `{{CLIP_COUNT}}` candidate moments: from, to, length, speaker, the first sentence quoted, the last sentence quoted, why it stands alone, a score.
3. Per chosen clip: `{{SLUG}}_clip<nn>_1080x1920.mp4` with captions burned in, `{{SLUG}}_clip<nn>_<language>.srt` and a cover frame as PNG.
4. Half-size previews, the saved FilmCraft project with one sequence per clip.
5. `posts.md` — per clip: a title, a one-line description and the time in the episode it comes from.
6. `review.md` — the checks below with the readings per clip.

## Phases

1. **Moments** — `edit-plan.md` and `moments.md` from the transcript, nothing cut; review: which moments become clips, and in which order.
2. **Rough cuts** — each chosen moment cut and framed, with draft captions, as a half-size preview; review: the start and end of each clip, the framing.
3. **Fixes** — the review's notes, captions corrected and styled, the voices leveled; review: new previews of what changed.
4. **Finals** — every clip at full size with its `.srt` and cover frame, `posts.md`, the readings; review: the finished files.

## Craft rules

- A clip is one thought with a beginning and an end: it opens on its strongest sentence (move it to the front when it comes later, and say so), and it never ends on a question answered only in the episode.
- No setup: "as I said", "going back to", a name the viewer has not heard. Cut it or pick another moment.
- Tighten inside the clip (pauses, fillers), but never join words into a sentence that was not said.
- Framing: the speaker's eyes in the upper third; a two-person wide shot becomes a cut between two framings, never a stretched picture. Where the speaker cannot be framed, put the whole shot on a blurred, enlarged copy of itself.
- Captions for every word, one or two lines, large, inside the safe area; one color per speaker only when both stay legible.
- No clip of a guest without `consent.txt`; write MISSING and go on with the host's moments.

## Checks

- Each clip understood on its own: read its captions without the sound and without the episode.
- Each clip's first frame is a face mid-sentence, not black and not a pause.
- Every cut between words; the speaker stays in the frame for the whole clip (a frame every 5 s).
- Size 1080 × 1920, the source's rate, the length inside `{{CLIP_LENGTH}}`, loudness within 1 LU of −14 LUFS, true peak at most −1 dBTP, all measured.
- Captions match the words; names spelled as in `{{SPEAKERS}}`.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: clip, from–to in the episode, length, loudness, true peak, cover frame.
