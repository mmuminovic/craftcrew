---
name: Creator review with an on-camera test (30 s + 32 s ad)
category: UGC video
description: A real creator who uses your product reviews it and tests it on camera. The first message writes the creator brief (.docx and .pdf), the scored hooks and the shot list. Once the creator's clips are in raw/, it edits them in FilmCraft into a 30 s organic post and three 32 s ads, one per hook, in 9:16 and 4:5.
skills: ugc-video, promo-video, campaign-plan, business-documents, social-formats, typography, music-for-video
plan_first: false
generator: false
---
Make a UGC review of `{{PRODUCT}}` by `{{BRAND}}`, filmed by a real creator, `{{CREATOR}}`, who uses the product and tests it on camera to show `{{KEY_MESSAGE}}`. Use the skill ugc-video (path: real creator, mode: review). Write the creator brief with campaign-plan and business-documents in WordCraft, take the hooks from promo-video, and once the clips are in `raw/`, edit them in FilmCraft, with music from SoundCraft (music-for-video) if the cut uses any.

## Inputs

- `{{PRODUCT}}` — what is reviewed, as it is called on the pack (required).
- `{{BRAND}}` — the brand (required).
- `{{CREATOR}}` — who films: name or handle, their niche and usual style (required).
- `{{USE_TIME}}` — how long the creator has used the product, in their own words (optional; never estimated).
- `{{KEY_MESSAGE}}` — the one point the viewer keeps, which the test proves (optional; default: the product's main benefit from `facts.md`).
- `{{TEST}}` — what the creator does on camera that proves the key message (optional; default: written from the product's normal use).
- `{{AUDIENCE}}` — who the video is for, in one line (optional; default: from the brand and the product).
- `{{CTA}}`, `{{OFFER}}` and `{{URL}}` — the ad ending: the call to action, a discount code or offer, the address (`{{OFFER}}` and `{{URL}}` only from the material).
- `{{PLATFORM}}` — where it runs (default: Instagram Reels and TikTok).
- `{{MARKET}}` — the market whose ad-disclosure rules apply (default: from the brand).
- `{{LANGUAGE}}` — of the captions, the on-screen text and the creator brief (default: the language of the user's words).
- `{{USAGE_RIGHTS}}` — what the contract allows: organic, ads, for how long (only from the user's words; otherwise MISSING).
- `{{DEADLINE}}` — when the clips are due; `{{UPLOAD_LINK}}` and `{{CONTACT}}` — where the creator sends them and whom they ask (MISSING when not given).
- `{{SLUG}}` — the short name every file starts with (default: from the product).
- Material in `{{MATERIAL_FOLDER}}`:
  - `product/` — photos of the real product: the label straight on, a three-quarter view, the texture or the part that does the work (required).
  - `brand/` — the logo (SVG or PNG), `brand.json` or the fonts and colors.
  - `facts.md` — what the product does, what it contains, the claims it may make, each with its source.
  - `reference/` — one or two UGC videos whose tone the user likes (optional; describe the tone, never copy).
  - `raw/` — the creator's clips, straight from the phone (only once they have filmed).

## Deliverables

Always:

1. `brief.md` — the filled brief (the skill's `ugc.md`): fields, ASSUMPTION and MISSING, at least 5 hooks scored, the 3 chosen hook lines A, B and C, the beats with seconds, the talking points, every claim with its source.
2. `{{SLUG}}_creator-brief.docx` and `.pdf` — the creator brief (below), written in WordCraft.
3. `handoff.md` — what the user does next: send the brief, agree the rights and the disclosure in writing before filming, put the clips in `raw/`, then send this template again for the edit.

When the creator's clips are in `raw/`:

4. `{{SLUG}}_ugc-review_30s_1080x1920.mp4` — the organic cut, on hook A.
5. `{{SLUG}}_ugc-review_ad_32s_hookA_1080x1920.mp4`, `_hookB_` and `_hookC_`, and each of the four cuts again at `_1080x1350`.
6. A poster PNG per cut with the same name; the selects table added to `brief.md`; the saved FilmCraft project.
7. `review.md` — the checks below with their results.

## Work plan

1. Read the material in `{{MATERIAL_FOLDER}}`. Write `brief.md`: every field filled, ASSUMPTION for every choice you made, MISSING for every gap. If the product photos are missing, stop and list what is needed: never use stock or generated imagery in place of the product.
2. Write at least 5 hook candidates of different types (promo-video), score them, keep 3. Each is a line the creator can say truthfully about their own use; drop any that only works if it were true.
3. Lay out the beats (below) as a shot list with seconds, the talking point of each beat and the b-roll that covers it. Cut every claim that has no source.
4. Write the creator brief and lay it out in WordCraft (business-documents); export `.docx` and `.pdf`. Write `handoff.md`.
5. If `raw/` is empty, the job ends here. Otherwise log every clip in a selects table (file, in and out, what it shows, usable, best take of each hook).
6. Edit in FilmCraft as the skill ugc-video describes (The native edit): the 9:16 master on hook A first, then the hook B and C sequences into the same body, then the ad endings, then each cut reframed for 4:5 shot by shot.
7. Export frames at 0, 1, 2 and 3 s of every cut, review against **Checks**, fix, export the finals and the posters, write `review.md`.

## Beats

The review arc of the skill ugc-video. Organic cut 30.0 s; the ad adds a 2.0 s ending (32.0 s).

| # | Beat | Seconds | Share | What is seen and said |
|---|---|---|---|---|
| 1 | Claim | 0.0–4.5 | 15 % | The hook to camera, face mid-line, hook text from frame 1; then what the creator expected and how long they have used it (`{{USE_TIME}}`, only as they say it), specific and checkable. |
| 2 | Test | 4.5–15.0 | 35 % | `{{TEST}}` on camera; cut to the moment that decides it, not the fiddling before it; product and texture b-roll over the jump cuts. |
| 3 | Evidence | 15.0–22.5 | 25 % | The result fills the frame, the creator at its edge, the same light as the test. |
| 4 | Concession | 22.5–25.5 | 10 % | One honest limit from what the product is, in the creator's words, never about the key message. Dropped when the creator has none; its seconds go to the evidence. |
| 5 | Verdict | 25.5–30.0 | 15 % | The creator's own verdict, wider so the room shows, the product held loosely. The organic cut ends on this line. |
| 6 | Ad ending | 30.0–32.0 | | `{{CTA}}`, `{{OFFER}}` if there is one, the product and a small logo. |

The beats add up to 30.0 s (4.5 + 10.5 + 7.5 + 3.0 + 4.5), the ad to 32.0 s. About 2–2.5 spoken words per second: roughly 60–75 words in the organic cut.

## Creator brief

One or two pages in `{{LANGUAGE}}`, written to the creator:

- The ask: a review of `{{PRODUCT}}`, about 30 s, vertical, for `{{PLATFORM}}`, aimed at `{{AUDIENCE}}`; the deadline, `{{DEADLINE}}`; the disclosure the platform and the law of `{{MARKET}}` require; the usage rights, `{{USAGE_RIGHTS}}` (MISSING until agreed).
- The rule that the opinion is theirs: say only what they really think, and say if something does not work for them.
- The filming notes of the skill ugc-video (Path A), and for this test: the same light and framing for the test and the result, the result held still for 2 s, no filter.
- The shot list: each hook line A, B and C three times, starting on the first word, looking into the lens; the claim in their words; the test from two angles (over the shoulder and close on the result); the result held 2 s; the limitation, if there is one; the verdict, wider; the ad line (`{{CTA}}`, `{{OFFER}}`) two or three times.
- B-roll, 3–5 s each: the product on its surface, in hand with the label to camera, its texture, being put away.
- The two messages they may use if they agree with them, and what not to say: medical or legal claims, numbers they have not checked, other brands.
- `{{UPLOAD_LINK}}` and `{{CONTACT}}`.

## Craft rules

- Frame 1 is the creator's face mid-line with the hook text on screen, never a logo, a black frame or a product on white.
- The test is real and on camera; the edit never stages, repeats or improves its outcome, and claims and the concession stay on the creator's face, not under b-roll.
- The verdict is the creator's. You script the structure and the hook lines, never what they think; cut for length, never to change meaning.
- A cutaway at least every 5 s, a punch-in on the key word every 3–4 cuts; a phone look, no cinematic grade; music low or none.
- Captions on every spoken word, 1–2 lines, in a creator-style font (typography), clear of the platform's buttons and inside the safe band of social-formats.
- Two messages at most; every claim only from `facts.md` with its source. Health, finance or legal claims only as the material states them.

## Checks

- Every cut's length measured on the exported file: 30.0 s and 32.0 s.
- The frames at 0, 1, 2 and 3 s of every cut, looked at side by side: a face and the hook text on frame 0.
- The captions read against the transcript: the same words; no cut lands mid-word or changes what was meant.
- No gap between cutaways longer than 5 s, measured on the timeline.
- Text legible at phone size: a frame rendered 360 px wide and read.
- Every claim on screen or spoken found in `facts.md`; the test's outcome in the edit is the outcome in the raw clip.
- Loudness normalized to −14 LUFS at export, H.264 with AAC.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
- `review.md` ends with a table: cut, hook, length, size, file, poster, and the disclosure the upload needs.
