---
name: typography
description: Choose and check the fonts for any image, video or screen - text roles, font pairing, size hierarchy per format, text over footage and captions - and check that every app really used the font (the apps silently draw a missing font in a fallback). Use it whenever you put text on an image, a video or a UI screen, together with the skill for the piece itself.
---

# Typography

Pairs, sizes, captions and the font commands of each app are in [reference.md](reference.md).
Every ArtCraft app accepts a font name it does not have and quietly draws the text in a fallback
(Source Sans 3 or Inter): a wrong name never fails, it only looks wrong. That is why every step
below ends in a check.

## Steps

1. **Roles.** List the text the piece needs and give each a role: headline, subhead, body,
   caption or subtitle, CTA, labels and numbers (prices, stats, dates). Every role gets one
   family, one style and one size per format; nothing else.
2. **Fonts.** If `brand.json` is in the session's folder (skill `brand-kit`), use its
   `fonts.heading` and `fonts.body`, and their `fallback` where it says so. Without a brand, take
   a pair for the tone from the reference (the "likely installed" ones first) and say in the
   summary that it is your choice. At most two families; a third only for numbers or code.
3. **Check in every app you use.** Each app has its own font list (reference › Per app):
   - list the fonts with that app's command (`app_commands`, filter `"font"`, for the installed
     version) and use the family and style exactly as that app names them;
   - an app without a font list (DesignCraft) or without a font choice (LightCraft) is in the
     reference: follow what it says there;
   - if a font is not there: add it only where the app can and the user gave the font file
     (reference › Per app); otherwise take the closest font that is there, and say so. Never use
     a font from anywhere else.
4. **Hierarchy.** Sizes, line height and letter spacing per format from the reference (images and
   video). The headline is the one thing seen first; the subhead clearly smaller; body and labels
   never under the smallest size for the format. If text needs a smaller size to fit, shorten it.
5. **Text over a picture or footage.** Never rely on luck: a panel, an outline or a soft shadow
   behind the text (reference › Text over footage), and Regular or heavier over moving video,
   never Light or Thin. Keep it inside the format's safe area (skill `social-formats`).
6. **Captions.** One or two lines, the same font, style, size and position in the whole video and
   in every cut of the campaign (reference › Captions). Word-by-word highlighting only when the
   user or the brand asks for it.
7. **Check after export.**
   - Run the app's missing-fonts check (reference › Per app) on the final document: it must
     report nothing.
   - Look at the text itself: `app_screenshot` of the document, or open the exported file, zoomed
     in on the text. Compare the letter shapes with the font you chose: one- or two-storey "a" and
     "g", the leg of "R", the tail of "Q", the figures "1", "4" and "7". Inter or Source Sans 3
     where you set something else means a fallback.
   - Every app of the campaign shows the same font for the same role.
   - Fix what is wrong, export again, look again.

## Checklist

- [ ] No fallback font anywhere: the missing-fonts check is clean and the letter shapes match.
- [ ] At most two families; every role in one family, style and size per format.
- [ ] The hierarchy reads at phone size: headline first, nothing under the format's smallest size.
- [ ] No text cut off or outside the safe area.
- [ ] Text over footage on a panel, outline or shadow; Regular or heavier.
- [ ] Captions in the same font, style and place in every part and every cut.
- [ ] All-caps text with added letter spacing (reference).
- [ ] Figures that are compared (prices, tables, timers) in tabular figures where the app has them.

## At the end

A table: file → fonts (family, style, size per role) → app. Then, separately: every font you
assumed (no brand), every font you replaced with a closer one and why, and any app that had no
font choice (e.g. LightCraft draws all text in Inter SemiBold).
