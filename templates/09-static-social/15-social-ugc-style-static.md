---
name: UGC-style static (looks like a phone post)
category: Static social ads
description: A static ad that feels native in the feed, like a story or post from a real person: a real phone photo with story-style text, in an honest voice (a consenting customer, the team, or the brand), in 4:5 and 9:16 with the copy and a disclosure note. Built in PhotoCraft and FigCraft.
skills: ad-creative, graphic-design, typography, social-formats
plan_first: false
---
Make a UGC-style static ad for `{{PRODUCT}}` by `{{BRAND}}`: a real phone photo with text over it, as in a story or post. The voice is honest: a real customer who gave permission, someone from the team, or the brand itself, never an invented customer. Prepare the photo in PhotoCraft and set the text in FigCraft. Use the skills ad-creative, graphic-design, typography and social-formats.

## Inputs

- `{{PRODUCT}}` — what is advertised (required).
- `{{BRAND}}` — the brand (required).
- `{{SPEAKER}}` — who speaks (required): a real customer with written permission to be used in an ad; a named person from the team; or the brand, with no person shown.
- `{{KEY_MESSAGE}}` — the one moment or thing the post says (optional; default: from the speaker's own words in the material).
- `{{LANGUAGE}}` (default: the language of the user's words); `{{TONE}}` (optional; default: conversational).
- `{{BODY_FONT}}` — a plain sans close to a phone's story text (from `brand/` or a font installed in the apps; never named after a phone's system font).
- `{{SLUG}}` — the short name every file starts with.
- Material in `{{MATERIAL_FOLDER}}`:
  - `phone/` — real photos shot on a phone: vertical, natural light, imperfect (required).
  - `customer/` — for a customer: their photo, their words and the written permission (required in that case).
  - `product/` — the real product; `brand/` — the logo and fonts.

## Deliverables

1. `brief.md` — the speaker, the photo chosen, the text blocks.
2. `{{SLUG}}_ugc_1080x1350.png` and `{{SLUG}}_ugc_1080x1920.png`; the PhotoCraft and FigCraft files.
3. `ad-copy.md` — primary text and headline with character counts.
4. `disclosure.md` — who speaks, the permission and where it is recorded, and whether it is a paid partnership (then the platform's paid-partnership label is set when it is published).
5. `review.md` — the checks with their results.

## Work plan

1. Read the material. Write `brief.md`: every field filled, ASSUMPTION for each choice, MISSING for each gap. No real phone photo, or a customer speaker without written permission: stop and list what is needed. Never a generated person or a generated "phone photo" in place of one.
2. Choose the photo and crop it for 4:5 and 9:16 in PhotoCraft; edit lightly, exposure only.
3. Write the text: 1–3 short blocks in the speaker's first person; for a customer, only their own words.
4. Set the text in FigCraft (look below), 4:5 then 9:16.
5. Write `ad-copy.md` and `disclosure.md`. Review against **Checks**, fix, export, write `review.md`.

## Look

- The photo vertical, framing slightly uneven, natural light, no studio polish.
- Text as in a story: 1–3 short blocks at 48–60 px, white on a semi-transparent black bar or black on a white bar, left-aligned.
- No logo, or a very small one; no CTA button in the image (the platform's button carries it).
- 9:16: every text block inside y 250–1420.

## Ad copy

- Primary text in the first person, like a message to a friend; the hook in the first 125 characters; one concrete moment.
- Headline at most 40 characters.

## Craft rules

- It looks like a post, not a banner: one photo, plain text, no layout grid showing.
- A customer's words are quoted, never rewritten; the team's and the brand's words are theirs.
- No generated person shown as a customer, user or expert.
- No claims beyond what the speaker said and the material supports.

## Checks

- Side by side with a plain banner of the same message: this one reads as a post (no logo lockup, no button, no polished layout).
- The speaker is real and the permission is on record in `disclosure.md`.
- Text readable on a 375 px wide export; in 9:16 nothing important outside y 250–1420.
- Character counts within the limits; the missing-fonts check empty; exact pixel sizes.
