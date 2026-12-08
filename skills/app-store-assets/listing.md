# The listing's text

The words of a store page: the name, the short lines, the description, the release notes and the
line on each screenshot. Limits and rules as of 2026-12; the stores change them, and what App
Store Connect and Play Console accept today wins. Write with the skill `copywriting`, in the
language of each store page, and deliver `listing.md` in the session's folder (format below).

Every fact in a listing (a rating, a number of users, an award, a price, "free", what the app
does) comes from the user's material. Never promise a feature the app does not have: both stores
reject it and users return it in reviews.

## Limits

**Apple App Store**

| Field | Limit | Found by search | Notes |
|---|---|---|---|
| App name | 30 characters | yes | the brand and, where it fits, the main thing it does |
| Subtitle | 30 characters | yes | the benefit; no words already in the name |
| Keywords | 100 **bytes** | yes, hidden | commas, no spaces; no words from the name or subtitle; letters outside Latin take 2–3 bytes each |
| Promotional text | 170 characters | no | can change without a new version: news, an offer, a season |
| Description | 4,000 characters | no | plain text; written to convince, not for search |
| What's New | 4,000 characters | no | from the second version on |
| In-app purchase name / description | 35 / 55 characters | name: yes | |
| Screenshots | up to 10 per device size and language | their text is read | the first three show in search results |

**Google Play**

| Field | Limit | Found by search | Notes |
|---|---|---|---|
| App title | 30 characters | yes, the strongest | |
| Short description | 80 characters | yes | shown before the page is opened: the one-line promise |
| Full description | 4,000 characters | yes, all of it | there is no hidden keyword field: the words people search for belong in natural sentences |
| Developer name | 64 characters | partly | |
| Screenshots | 2–8 per device type | no | |
| Feature graphic | 1024 × 500 | no | needed to be featured |

Count the characters of every line, in the language it is written in, and write the count beside
it.

## What goes where

- **Name / title:** the brand first when it is known, the function first when it is not: "Brand:
  what it does" in 30 characters. One idea; no list of features.
- **Subtitle / short description:** the outcome for the user, in their words. It never repeats
  the name's words (Apple counts each word once; on Play it wastes the space).
- **The first three lines of the description** are what is read before "more": the promise, who
  it is for, the proof. Then short blocks, each a benefit with its feature; then what is free and
  what is paid; then the contact. No walls of text, no keyword lists.
- **Play's full description** uses the words people search for where they are the natural words,
  a few times, not in every sentence: stuffing is detected and lowers the ranking.
- **Apple's keywords:** single words separated by commas, no spaces, no plurals of a word already
  there, no names of other apps or brands, nothing that is in the name or the subtitle.
- **What's New:** what changed for the user, the most useful first, in a sentence or three. Not
  "Bug fixes and improvements" when something real changed.
- **Promotional text (Apple):** the timely line: a new feature, an event, an offer with its real
  dates.

## One message per screenshot

The set is read as a story in the first three frames; many people never swipe past them.

| # | The frame says | Shows |
|---|---|---|
| 1 | the main promise: what the app does for them | the screen where that happens |
| 2 | the feature people choose it for | that feature in use |
| 3 | what makes it different, or the proof | the difference; a real rating or number |
| 4–6 | the next benefits, one each | their screens |
| 7–8 | trust and reach: privacy, sync, devices, languages | |
| last | what to do or what is free | the start screen |

- **One line per frame**, 3–6 words, a benefit and not a feature's name ("Never miss a payment",
  not "Reminders"); an optional second line of up to ~8 words.
- The line is readable at the size of a search result: check the frame at about 200 px wide.
- The lines read in order make sense alone, and no two say the same thing.
- On Apple the text in screenshots is read for search: use the user's words for what the app
  does, once, where they fit.
- A localized set translates the lines **and** shows the app in that language.
- Only real screens of the app; a frame that is only a title, a splash or a login screen fails
  review.

## What gets a listing rejected or demoted

| Store | Not allowed |
|---|---|
| Both | features, content or prices the app does not have; screenshots that do not show the app in use; claims that cannot be checked ("the best", "#1", "the fastest"); other companies' names, apps or trademarks; testimonials without a real, named source |
| Apple | another platform's name or pictures in the text or screenshots; prices in the name, subtitle or screenshots (they differ by country); keywords that are other apps' names or unrelated to the app; in-app purchases not said to be purchases; a preview video with footage that is not the app; a generic What's New for a real change; content not suitable for all ages in the listing |
| Google Play | in the title, icon and developer name: emoji, ALL CAPS (unless it is the brand), repeated symbols, "free", "no ads", "top", "best", "#1", "new", "sale", "download now"; in screenshots, the feature graphic and the video: calls to action ("Download now", "Install"), time-limited lines ("50% off this week"), rankings and awards without their source; in the short description: the same claims and calls to action |

Also kept out of every listing: a real person's face or name without consent, medical, financial
or legal promises of a result, and anything addressed to children unless the app is for them and
the user says how it complies.

## `listing.md`

```markdown
# Store listing: <app> · <language>

## Apple App Store

| Field | Text | Count / limit |
|---|---|---|
| Name | … | 24 / 30 |
| Subtitle | … | 28 / 30 |
| Keywords | word,word,word | 96 / 100 bytes |
| Promotional text | … | 141 / 170 |

Description (… / 4,000):
…

What's New (… / 4,000):
…

## Google Play

| Field | Text | Count / limit |
|---|---|---|
| Title | … | 27 / 30 |
| Short description | … | 74 / 80 |

Full description (… / 4,000):
…

## Screenshot lines

| # | Line | Second line | Screen shown | File |
|---|---|---|---|---|
| 1 | … | … | … | `appstore_iphone-6.9_01.png` |

## Sources and gaps

- <each fact used> → <where it comes from in the material>
- [NEED: …] <a claim that was wanted and has no source>
```

One file per language: `listing-<language code>.md` beside the first.

## Checks

- [ ] Every field counted, in characters (Apple's keywords in bytes), within its limit.
- [ ] No word of the name repeated in the subtitle or the keywords (Apple).
- [ ] The first three lines of the description work alone.
- [ ] One line per screenshot, 3–6 words, readable at 200 px; the first three tell the story.
- [ ] Nothing from the rejection table: no "best", "#1", "free" in a Play title, no price in an
      Apple name or screenshot, no other platform or brand named.
- [ ] Every fact has its source; every gap is `[NEED: …]`.
- [ ] Each language written in that language, with screens in that language.

Adapted from the `aso` skill of marketingskills by Corey Haines (MIT; the license is in NOTICE.md
next to this file).
