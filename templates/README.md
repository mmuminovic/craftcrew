# Prompt templates

Ready briefs a message is shaped into: the user picks one in the composer (Options › **Template**) or with
`craftcrew session send --template <id>`, writes what they want in their own words, and the agent
fills the template's `{{FIELDS}}` from that request and the material (`docs/GUIDE.md` › 6.9).

Every `.md` file here is compiled into CraftCrew by `crates/core/build.rs`; a new file needs no
code. The layout is `<NN-category>/<NN>-<id>.md`: the numbers only order the list, the id is the
rest of the file name (unique, lowercase letters, digits and hyphens).

```markdown
---
name: Hero product reveal (15 s, one-take 2.5D)
category: Spec ad
description: One line on when to pick it.
skills: spec-ad, music-for-video, typography
plan_first: false
---
The brief, with {{FIELDS}} in UPPER_SNAKE …
```

- `skills`: built-in skills only (`skills/`); the tests check them. They go with the message's
  own tasks, not into the session's choice of skills.
- `plan_first: true` only for work that needs phases: the message then plans first unless it
  says not to (`--no-plan`, or Plan first turned off in the composer).
- `generator: true` when the brief hands prompts to an AI image, video or music tool (below).

## Writing a template

A template is a reusable brief for **one kind of work**, for any product, brand, language or
market. It is read by an agent, never shown to the user, and the agent fills it from the user's
words and material. The tests (`crates/core/src/templates.rs`) check the rules marked *(test)*.

### Nothing fixed: everything specific is a field

- **No fixed content.** No product, brand, app, person, company, city, country, market,
  language, currency, holiday, religion, date, price, claim, quote, script line, headline, file
  path or file name of one job. Each is a `{{FIELD}}`. A template about an occasion (a holiday, a
  religious or cultural season, a national day) names it `{{OCCASION}}` and tells the agent how
  to research and respect it; it never assumes one.
- **What a template does fix** is the format and the craft: durations, frame counts, sizes,
  aspect ratios, safe zones, structure (beats, stations, sections), loudness targets, export
  specs, and the rules of good work for that format.
- **Fields** are `{{UPPER_SNAKE}}` only *(test)*: no hints, examples, slashes or spaces inside
  the braces, no nesting, no `{{...}}`. Describe a field in **Inputs** instead. Use the shared
  names: `BRAND`, `PRODUCT` (what is advertised: a product, service or app), `AUDIENCE`,
  `KEY_MESSAGE`, `BENEFIT`, `OFFER`, `CTA`, `URL`, `LANGUAGE` (of the copy and voice),
  `MARKET`, `PLATFORM`, `TONE`, `PRIMARY_COLOR`, `ACCENT_COLOR`, `HEADLINE_FONT`, `BODY_FONT`,
  `MATERIAL_FOLDER`, `SLUG` (the short name every delivered file starts with), `DEADLINE`,
  `OCCASION`. A template adds its own only for what these do not cover.
- **Facts** the work states — prices, discounts, ratings, results, numbers, awards, quotes,
  reviews, dates, times, addresses, phone numbers, web addresses, people's names — come only from
  the user's words or material, each with its source. Missing: the agent writes MISSING and
  leaves it out; it never invents one.

### Shape

```markdown
---
name: Hero product reveal (15 s, one-take 2.5D)
category: Spec ad
description: What it makes and when to pick it; for `generator`, that it writes prompts for an AI tool.
skills: spec-ad, music-for-video, typography
plan_first: false
---
One paragraph: the goal, with fields, and the skills and apps it uses.

## Inputs
- `{{PRODUCT}}` — what is advertised (required).
- `{{TONE}}` — three words (optional; default: from the brand).
- Material in `{{MATERIAL_FOLDER}}`: what is expected, by kind (`product/` cut-out PNGs, `brand/`
  logo and fonts, `proof.txt` facts with sources).

## Deliverables
1. `{{SLUG}}_<what>_<variant>.<ext>`, with sizes and formats.

## Work plan
1. Write `brief.md`: every field filled, ASSUMPTION for each choice made, MISSING for each gap.
2. … the work, in order, in the apps …
3. Review against **Checks**, fix, export.

## Craft rules
The best practices of this format.

## Checks
What the agent verifies itself before it hands over, with how.
```

- Sections in that order: **Inputs**, **Deliverables**, **Work plan** (or **Phases** for
  `plan_first`), **Craft rules**, **Checks** *(test)*; a template may add its own sections
  (`## Stations`, `## Sound`, `## Layout`, `## AI generator prompt` …) between them.
- Write to the agent ("you"), in English *(test)*. Nothing addressed to the user: no "Going
  further", no follow-up messages, no tips *(test)*. What only the user can do (print a proof,
  film, publish, measure results) goes into a `handoff.md` deliverable.
- Self-contained: no references to other templates or their numbers *(test)*; a skill holds the
  shared how-to, and the template says which skill to use instead of copying it.
- Only steps the agent can do in the apps and the session folder; checks it can verify (a render
  at phone size, measured loudness, frame numbers, contrast, a file's size and format).
- A template that exports a video or a sound file and asks for anything measured names the step
  that measures it in **Checks**: `media_run` with the media tools `probe` (size, frame rate,
  length, codecs) and `check` (`platform`, or `custom` with the brief's own `lufs`, `tp` and
  `aspect`; `content: true` for black, frozen and silent stretches). "Measured loudness" alone
  is not a check: nothing in the apps reads it for a finished file.
- The numbers add up: durations sum to the length, frames = seconds × fps, a grid fits its
  canvas, a beat grid matches its tempo.

### Questions, approvals and phases

- `plan_first: false`: one message does the whole job. No "stop and wait for approval" in the
  middle; the session's questions before starting cover what is unclear. If required material is
  missing (the product's own photos, the logo, facts), the agent stops before building and lists
  it; it never substitutes stock or generated imagery for the user's product, logo or people.
- `plan_first: true` for work that needs the user's review between stages (a campaign, a long
  film): a `## Phases` section *(test)* with 2 to 12 numbered phases *(test)*, each
  `N. **Title** — what it delivers; review: what the user checks`. A phase never waits for the
  real world (a shoot, a launch, weeks of data); that is a later job, named in the handoff.

### AI generators and the apps

- CraftCrew makes no video or music from a prompt, and a picture only where a generator is
  installed: the agent's `generate_image` tool has one made by an agent CLI's own image tool, on
  the user's subscription (Codex on a ChatGPT plan), a set number per message. `generator: true`
  when the brief has prompts for an AI image, video or music tool: the prompts go to a
  `prompts.md` deliverable, everything else is built in the apps, and `handoff.md` says what the
  user still has to generate, with which prompt, and where to put the takes (`assets/takes/`).
  The description says so in plain words.
- Write a brief so that it holds both ways. Say "generate the still" or "the key frame is
  generated", not "the user generates it in their own tool": with a generator the agent makes the
  stills itself and hands over only the clips and the music; without one it hands over the
  stills too. The note every `generator` template gets tells the agent which of the two it is.
- A brief never asks for an API key and never names a service to call.
- Voice-overs are CraftCrew's own (the narrator), not a generator.

### Responsible work

- Generated people are fictional, never shown as customers, users or experts, and labelled as
  the platform requires. No generated tests, results, before/after or reviews. Real people only
  with their consent, as material.
- No other company's logo, trademark, character or promotion name.
- Health, finance, legal and children's claims only as the user's material states them, with
  the source; no promise of results.
- Occasions and beliefs: the agent confirms dates from an official source given by the user,
  uses the community's own terms, generates no sacred text, script or symbol (they come from a
  verified source the user gives), and never uses worship as a prop.

| Folder | Category | Templates |
|---|---|---|
| `01-spec-ad` | Spec ad | 16 |
| `02-promo-video` | Promo video | 18 |
| `03-app-ads` | App ads | 15 |
| `04-ai-commercial` | AI commercial | 18 |
| `05-ugc-video` | UGC video | 17 |
| `06-broll` | B-roll | 15 |
| `07-product-scenes` | Product scenes | 19 |
| `08-print` | Posters & print | 19 |
| `09-static-social` | Static social ads | 24 |
| `10-storyboard-motion` | Storyboard & motion | 29 |
| `11-voice-music` | Voice-over & music | 18 |
| `12-campaigns` | Full campaigns | 11 |
| `13-photo` | Photo editing | 6 |
| `14-video-editing` | Video editing | 13 |
| `15-youtube` | YouTube | 6 |
| `16-explainers-demos` | Explainers & demos | 7 |
| `17-overlays` | Overlays & titles | 6 |
