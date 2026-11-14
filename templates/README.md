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

- `skills`: built-in skills only (`skills/`); the tests check them.
- `plan_first: true` only for work that needs phases (the full campaigns).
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
