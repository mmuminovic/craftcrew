---
name: UGC shot list and creator brief
category: Storyboard & motion
description: Writes the shot list, three hook variants, a b-roll list, rough sheets and a one-page PDF brief for a real creator (or the user) who will film a 15–30 s 9:16 UGC video on a phone. Everything is finished in one message; the edit is a later job once the footage exists.
skills: ugc-video, storyboard, broll-cutaways
plan_first: false
---
Write the brief and shot list for a `{{UGC_FORMAT}}` UGC video of `{{LENGTH}}` about `{{PRODUCT}}`, filmed on a phone by a real creator (`{{CREATOR}}`): three hooks to film, the main part shot by shot, a b-roll list, rough sheets in FigCraft and a one-page brief the user can send. Use the ugc-video skill (real-creator path) for the format and its honesty rules, storyboard for the shot table and sheets, and broll-cutaways for the cutaway list.

## Inputs

- `{{PRODUCT}}` — what is advertised, as it is called on the pack (required).
- `{{UGC_FORMAT}}` — review, unboxing, tutorial or try-on (optional; default: from the product).
- `{{CREATOR}}` — who films: the creator's name, or the user themself (optional; default: "creator not chosen yet").
- `{{LENGTH}}` — 15 to 30 s (default 20 s).
- `{{PLATFORM}}` — where it runs (default: TikTok and Instagram Reels, 9:16).
- `{{LANGUAGE}}` — of the brief and of the speech (default: the language of the user's words).
- `{{AUDIENCE}}` and `{{KEY_MESSAGE}}` — who it is for and the one thing to remember (optional; default: from the material).
- `{{CTA}}` — what the viewer should do (optional).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the product (for the rough frames and so the creator knows what to show).
  - `proof.txt` — the true claims the creator may mention, each with its source (required for any claim; without it, the brief lists no claims).
  - `reference/` — a UGC video whose rhythm the user likes (optional; described in the brief, never copied).

## Deliverables

1. `brief.md` — the filled brief, ASSUMPTION for each choice, MISSING for each gap.
2. `storyboard.md` — the shot list: three hook variants (first sentence and what is in frame on frame 0), the main part shot by shot (action, framing, which hand holds what, what is said in the creator's own words, seconds), the b-roll list, the safety shots; the main part's seconds add up to `{{LENGTH}}`.
3. `{{SLUG}}_ugc-shotlist.figcraft` and `storyboard/{{SLUG}}_sheet-01-v1.png` (rough frames, five 9:16 panels per sheet) with `storyboard/{{SLUG}}_storyboard-v1.pdf`.
4. `{{SLUG}}_creator-brief.pdf` — one A4 page: the idea, the hooks, the shots, the claims allowed, the disclosure, how to film, how to send the footage.
5. `handoff.md` — what the user sends the creator, where the footage goes (`{{MATERIAL_FOLDER}}/footage/`), and the later job: the edit and b-roll cutaways from the transcript.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap.
2. Write the three hooks and the main part in `storyboard.md`; count the seconds and the words of each spoken shot (about 2.5 words a second).
3. Write the b-roll list (8–10 shots of 3–5 s) and the safety shots.
4. Build the rough sheets in FigCraft, then the one-page brief as an A4 frame (595×842 pt) exported with `file.exportFramesPdf`; check every command with `app_commands` first.
5. Review against **Checks**, fix, export, write `handoff.md`.

## Filming spec (in the brief)

- Vertical 9:16, 1080×1920 or 4K, 30 fps; the phone at eye level or on a stand for two-handed shots.
- Window daylight from the front, a quiet room, no music playing while recording.
- A short pause before and after every line, so the edit can cut cleanly.
- All three hooks filmed; every b-roll shot held a little longer than listed.
- Safety shots: the product on the table, a hand picks it up, a hand puts it down.

## Craft rules

- The creator speaks in their own words about their real experience: no memorised review, no invented result, rating or before/after. The brief suggests what to cover, not a script to recite.
- Claims only from `proof.txt`, listed word for word with their source; nothing else is claimed.
- The paid partnership is disclosed as the platform requires (its own label and `#ad` or the local equivalent); the brief says where.
- Hooks: the product or the problem in frame on frame 0; the first sentence under about 3 s.
- One action per shot; say which hand does what (a selfie shot leaves one free hand).
- If the user wants a fictional AI presenter instead of a creator, this brief does not apply: write that in `brief.md` and stop.

## Checks

- The main part's seconds add up to `{{LENGTH}}` (the sum written under the table); every spoken shot within about 2.5 words a second.
- Three hooks, 8–10 b-roll shots of 3–5 s, the three safety shots, all in `storyboard.md` and in the brief.
- Every claim in the brief found in `proof.txt`; the disclosure named.
- `app_screenshot` of the sheet and the brief page: readable at 100 %, nothing cut off; the PDF is one page.
