---
name: Product Hunt launch kit
category: Full campaigns
description: Everything a launch day on Product Hunt needs, planned first and made phase by phase with a review after each: the listing text with counted limits, the thumbnail, the gallery, a 45 s demo from real screen recordings, the link preview, announcement cards, posts and emails, and a run sheet for the day.
skills: copywriting, marketing-strategy, brand-kit, ad-creative, graphic-design, social-formats, web-images, promo-video, music-for-video, creative-review, delivery-handoff
plan_first: true
---
Prepare the Product Hunt launch of `{{PRODUCT}}` by `{{BRAND}}` on `{{LAUNCH_DATE}}`: one promise for `{{AUDIENCE}}`, said the same way in the listing, the gallery, the demo and every announcement, all built from the product's real screens and facts. Use copywriting for every line (and marketing-strategy for the position when none is given); brand-kit for the system; graphic-design and social-formats in FigCraft for the thumbnail, the gallery and the cards; web-images for the link preview of `{{URL}}`; promo-video and music-for-video in FilmCraft or EffectCraft and SoundCraft for the demo; creative-review and delivery-handoff for the review and the pack. You prepare the launch; the day itself is the user's, in `handoff.md`.

## Inputs

- `{{PRODUCT}}` — the product's name as it will be listed, and what it does in one sentence (required).
- `{{BRAND}}` — the company or the maker behind it (required).
- `{{MAKER}}` — who signs the first comment, and in two or three of their own sentences why they built it (required for the comment; without it the comment is a skeleton with MISSING where the story goes, never an invented story).
- `{{FEATURES}}` — up to four real things the product does today (required; only these appear).
- `{{AUDIENCE}}` — who it is for and the moment they need it (optional; default: from the material).
- `{{KEY_MESSAGE}}` — the one promise (optional; default: written in phase 1).
- `{{ALTERNATIVE}}` — what people use today instead (optional; it sharpens the tagline and one gallery image).
- `{{LAUNCH_DATE}}` — the launch day (required for the run sheet); `{{TIMEZONE}}` — the user's time zone (default: asked in phase 1, else the run sheet is in the platform's Pacific Time only).
- `{{OFFER}}` — a launch offer for the community, only if there really is one, with its terms and end date (optional).
- `{{CTA}}` and `{{URL}}` — the call to action and the product's page (`{{URL}}` only from the material).
- `{{CHANNELS}}` — where the user will announce it (default: their email list, X and LinkedIn; a channel they do not use gets no asset).
- `{{TONE}}` — three words (optional; default: from the brand).
- `{{LANGUAGE}}` — of the announcements on the user's own channels (default: the language of the user's words); `{{LISTING_LANGUAGE}}` — of the listing and the first comment (default: the language the platform's community reads; say which you used).
- `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}`, `{{HEADLINE_FONT}}`, `{{BODY_FONT}}` — from `brand/` or `brand.json`; never guessed when the brand has them.
- `{{SLUG}}` — the short name every delivered file starts with (default: from the product's name).
- Material in `{{MATERIAL_FOLDER}}`:
  - `recordings/` — screen recordings of the real product doing each of `{{FEATURES}}`, at native resolution, with demo data (required for the demo).
  - `screenshots/` — current screens (required for the gallery; frames from the recordings otherwise).
  - `brand/` — the logo or icon (SVG or PNG) and the fonts.
  - `proof.txt` — the facts the launch may state (users, ratings, results, quotes of people who agreed to be quoted, press), each with its source.

## Deliverables

1. `brief.md` — every field filled, ASSUMPTION for every choice you made, MISSING for every gap, and the proof sheet.
2. `launch-copy.md` — the listing: the name, three taglines of at most 60 characters with one recommended, the description of at most 260 characters, three topics; the maker's first comment (150–250 words); answers to the eight questions most likely in the comments; then the announcements: an email to the list, a reminder for the evening before and a thank-you, one post per channel in `{{CHANNELS}}`, and a short personal note the user adapts for each person they write to. Every line with its character count beside its limit.
3. The thumbnail `{{SLUG}}_ph-thumbnail_240x240.png` and `_480x480.png`: the logo or icon alone on the brand color.
4. The gallery: 5 images `{{SLUG}}_ph-gallery_<nn>_1270x760.png`, in the order of **Gallery**.
5. The demo `{{SLUG}}_ph-demo_45s_1920x1080.mp4` with a poster PNG, captions burned in and as SRT, the mix as WAV.
6. The link preview `og.jpg` at 1200×630 for `{{URL}}`, with `alt.md`.
7. Announcement cards, each as "launching" and "live now": `{{SLUG}}_launch-card_<state>_<w>x<h>.png` at 1600×900, 1200×627, 1080×1350 and 1080×1920, only for the channels in `{{CHANNELS}}`; one "thank you" card at 1600×900 with a blank for the result.
8. `review-<file>.md` for the gallery, the demo and the cards, and `review.md` with the results of **Checks**.
9. The pack: `deliverables/product-hunt/`, `deliverables/announcements/`, `deliverables/web/`, `source/`, `contact-sheet.pdf`, `README.md`.
10. `handoff.md` — what only the user does: scheduling the launch on the platform, uploading the files in the gallery's order and hosting the demo where the platform takes a link, posting the first comment in the first minutes, answering every comment through the day, sending the emails and posts at the times of the run sheet, writing to people one by one, adding the result to the thank-you card, and every MISSING item. The run sheet is in it.

## Phases

1. **Brief and listing text** — delivers `brief.md` and the listing part of `launch-copy.md`: the position against `{{ALTERNATIVE}}`, `{{KEY_MESSAGE}}`, the name, three taglines, the description and the first comment; review: the tagline says what it does and for whom in words a stranger understands; the comment is the maker's own story; every fact is on the proof sheet.
2. **Gallery plan and first image** — delivers the plan of the five images (one line each, the screen it shows) and image 1 finished, with `brand.json`; review: image 1 alone tells what the product is; the look fits the brand.
3. **Thumbnail and gallery** — delivers the thumbnail and all five gallery images; review: the thumbnail reads at the size of a list entry; each image has one line and one real screen; the five in order tell the story.
4. **Demo** — delivers the 45 s demo from the recordings with its poster and captions, after you reviewed a half-resolution preview; review: the product is on screen within 3 s; every claim is shown, not only said; it works muted.
5. **Announcements** — delivers the link preview, the cards and the rest of `launch-copy.md`: the comment answers, the emails, the posts and the personal note; review: each announcement asks for a visit and feedback; the cards and the gallery look like one launch.
6. **Review and handoff pack** — delivers `review-<file>.md` for every final, every criterion under 4 fixed as a new version, `review.md`, the pack and `handoff.md` with the run sheet; review: every README row has its file; the run sheet can be followed without asking.

Before a phase ends, run its part of **Checks**. A change asked at a review is a new version (`-v2`); nothing is overwritten or deleted. If the screenshots and recordings are missing, phase 1 lists them as MISSING and phases 2 to 4 do not start: the gallery and the demo are never drawn from imagination.

## Gallery

Each image is 1270×760, one line of at most 8 words at the top or the left, one real screen large enough to read, the brand's background, the same layout in all five.

| # | The image says | Shows |
|---|---|---|
| 1 | what the product is and for whom: `{{KEY_MESSAGE}}` | the product's main screen, the logo; it is also what is seen when the launch is shared |
| 2 | the first of `{{FEATURES}}`, as a benefit | that feature in use |
| 3 | the second | that feature in use |
| 4 | the difference from `{{ALTERNATIVE}}`, or the third feature | the difference, side by side or in one screen |
| 5 | the proof or the offer: a fact from `proof.txt`, or `{{OFFER}}` | the fact with its source in small print; without either, how to start in three steps |

## Demo structure

| Part | Time | Shows |
|---|---|---|
| Hook | 0–3 s | the result on screen, moving, with `{{KEY_MESSAGE}}` as text |
| Problem | 3–8 s | the moment `{{AUDIENCE}}` knows, in one line |
| Three features | 8–35 s | 9 s each: the real screen, one action, its result, a caption |
| Proof or difference | 35–40 s | one fact from `proof.txt`, or the step that `{{ALTERNATIVE}}` needs and this does not |
| End card | 40–45 s | the logo, `{{CTA}}`, `{{URL}}` |

Music under the whole length with a hit on the hook's result (skill music-for-video), −14 LUFS integrated, true peak at most −1 dBTP. No narration unless the user asks for one.

## Run sheet

Written into `handoff.md`, in Pacific Time and in `{{TIMEZONE}}`, as a plan the user carries out:

| When | What the user does | File or text |
|---|---|---|
| A week before | schedules the launch, checks the listing preview, tells the people closest to the product the date | the listing from `launch-copy.md` |
| The evening before | sends the reminder | the reminder email |
| 12:01 am Pacific Time, when the day's list opens | checks the listing is live, posts the first comment | the first comment |
| The first two hours | sends the email, publishes the first posts, writes to people one by one | the email, the "live now" cards, the personal note |
| Through the day | answers every comment within the hour, in their own words; posts once more at midday and in the evening of `{{TIMEZONE}}` | the comment answers as a starting point |
| The day after | thanks everyone, adds the result to the card, sends the thank-you email | the "thank you" card |

## Craft rules

- **One promise.** The tagline, image 1, the demo's hook and the first line of every announcement say `{{KEY_MESSAGE}}` in the same words.
- **The tagline** is what the product does and for whom, in plain words of `{{LISTING_LANGUAGE}}`, at most 60 characters, no emoji, no "best", "first", "revolutionary" or "AI-powered" standing in for what it does. The name is the product's name alone.
- **The first comment** is a person talking: why they built it, what it does today, what is not there yet, what they would like feedback on, and `{{OFFER}}` when there is one. No list of features, no press-release voice.
- **Ask for a visit and for feedback, never for votes.** No message, post or card says "upvote"; nothing is offered in exchange for a vote; no one is asked to make an account for the day. The platform removes launches for it, and the personal note says so to whoever forwards it.
- **Only the real product.** Every screen in the gallery and the demo is the product as it is on `{{LAUNCH_DATE}}`, with demo data and no private data; no feature that is not shipped.
- **Readable small.** The gallery is seen on phones and the thumbnail at the size of a list entry: one line per image, large type, one focal point (skill graphic-design).
- **The platform's own logo and badges** are used only as the official files the user downloads from it, unchanged; you never redraw them. The cards work without them.
- **Facts** (users, ratings, results, quotes, prices, the offer's terms) only from `proof.txt` or the user's words, each with its source; missing means MISSING and left out.
- **Limits are checked, not trusted.** The limits and sizes here are as of 2026-12; `handoff.md` tells the user to confirm them on the submission form, and `launch-copy.md` gives a shorter spare for the tagline and the description.
- No other company's logo, trademark or character; `{{ALTERNATIVE}}` is described, never mocked, and named only if the user's words name it.

## Checks

- Every line of `launch-copy.md` counted: the taglines at most 60 characters, the description at most 260, each with its count written beside it.
- No "upvote" and no request for votes in any text or image: search `launch-copy.md` and read every card.
- The thumbnail and image 1 rendered at 80 px and at 360 px wide and still read.
- Every gallery image exactly 1270×760, the thumbnail 240×240 and 480×480, the link preview 1200×630, the cards at their sizes: measured on the exports.
- The demo's length measured on the export: 45 s; the product on screen by 3.0 s; every part at its time in **Demo structure**; loudness and true peak of the mix measured.
- A frame of the demo at each part rendered at 360 px wide: the captions readable.
- The app's missing-fonts check on every project: no fallback font.
- Every fact in the listing, the gallery, the demo and the announcements found on the proof sheet; every screen found in `screenshots/` or `recordings/`.
- The run sheet has every time in both time zones and every row names its file or text.
- Every deliverable has a file or a MISSING line in the README.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
