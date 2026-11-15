# Prompt templates

Ready briefs a message is shaped into: the user picks one in the composer (**Template**) or with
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
- `plan_first: true` only for work that needs phases (the full campaigns): the message then plans
  first unless it says not to (`--no-plan`, or Plan first turned off in the composer). A plan has
  at most 12 phases; the planner merges neighbours when a brief lists more.
- `generator: true` when the brief hands prompts to an AI image, video or music tool. CraftCrew
  makes no picture, video or music from a prompt: its agents write the prompts and build the rest
  in the apps. The picker says so on such a template, and the agent is told to hand the prompts to
  the user and to say what is still to generate. Left out, it is true when the brief has an
  `### AI generator prompt` section (a test checks that every template that needs it has it).
- The brief is read by an agent, not shown to the user: write it as instructions. Its product,
  brand, file names and sample copy are one job's examples, and the agent is told to replace them.
- Facts the ad states (prices, ratings, results, reviews) are always fields from the user's
  material, never written into a template. Text, logos and app screens are set in the apps, never
  generated inside an image.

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
| `12-campaigns` | Full campaigns | 10 |
