---
name: Name straps for a roster (lower thirds with alpha)
category: Overlays & titles
description: Lower thirds for everyone who speaks in a video or a series: one design built in EffectCraft and tested with the longest name, a clip with an alpha channel per person, empty on its first and last frame and still while it is read, checked over a dark and a bright picture, and laid over the cut in FilmCraft when the cut is given.
skills: lower-thirds, typography, motion-direction, brand-kit
plan_first: false
---
Make the lower thirds for `{{SHOW}}`: one design, one clip per name in `{{ROSTER}}`, built in EffectCraft with an alpha channel and, when `{{SOURCE_VIDEO}}` is given, laid over it in FilmCraft. Use the lower-thirds skill for the design, the timing, the build and the checks, typography for the type, motion-direction for the way in and out, and brand-kit for the brand's values.

## Inputs

- `{{SHOW}}` — the video, series or event the straps are for (required).
- `{{ROSTER}}` — the names with their second lines (role, place or handle), exactly as they are to be written (required: no title or surname is invented; a missing second line is left out).
- `{{SOURCE_VIDEO}}` — the cut the straps go over, and when each person first speaks (optional; without it the clips are delivered alone).
- `{{PLATFORM}}` — the size and frame rate (default: the source's, else 1920 × 1080 at 30 fps; a vertical version when asked).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{HEADLINE_FONT}}`, `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` or `brand.json`.
- `{{SLUG}}` — the short name every file starts with (default: from the show's name).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (logo, fonts, colors, `brand.json`), `frames/` (a dark and a bright still from the footage to test over, optional; default: frames exported from the source, else a near-black and a near-white still).

## Deliverables

1. `names.md` — the roster as a table: line 1, line 2, when it appears, the file; the design's font, sizes, place and timing.
2. `{{SLUG}}_lower-third_<name>_<width>x<height>.mov` per person, ProRes 4444 with alpha; the same as WebM with alpha when a stream tool or a web page is named.
3. A hold still of every strap over the dark and over the bright test picture.
4. With a source: the FilmCraft project with every strap placed, and a frame of each over the footage.
5. The saved EffectCraft project (the master and a composition per name) and `review.md`.

## Work plan

1. Write `names.md` from `{{ROSTER}}`, letter for letter. Find the longest line 1 and the longest line 2.
2. Design the master in EffectCraft with those two longest lines: the backing, the two lines, the place inside title-safe. Export a hold still over the dark and the bright test picture.
3. Animate the way in (0.4–0.8 s), the still hold (4–6 s) and the way out (0.3–0.5 s); export the first, the middle and the last frame.
4. Duplicate the master per name and set its two lines; export a hold still of each.
5. Render every composition with an alpha channel.
6. With a source: import the clips into FilmCraft, place each on a track above the picture at the person's first sentence, away from any cut, and export a frame at each hold.
7. Review against **Checks**, fix, write `review.md`.

## Craft rules

- The words are the roster's, letter for letter. Setting a line in capitals is styling; the spelling stays.
- The longest name decides the design; nothing is squeezed, cut or shrunk for one person.
- Text sits on its own backing: the strap cannot know what is behind it.
- Two lines at most, small, inside title-safe (every pixel at least 5 % in from each edge), clear of the face and of captions.
- Nothing moves while the strap is read; the hold is at least 3 s and at least the reading time of both lines.
- The first and the last frame of every clip are empty.
- The same design, place and timing for everyone.

## Checks

- Every strap's two lines read against `{{ROSTER}}`, letter for letter.
- The strap with the longest name: both lines complete and inside title-safe (its bounds in pixels written in `review.md`); the strap with the shortest: not lost.
- The first and the last frame of every clip exported: completely transparent.
- The hold still over the dark and over the bright picture: every word reads.
- A clip placed over footage: the picture shows around the strap, no black box and no dark fringe.
- Each file's size, frame rate and length measured; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
