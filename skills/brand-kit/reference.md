# brand.json

```json
{
  "name": "Mnamaz",
  "updated": "2026-10-16",
  "colors": {
    "primary": "#0E7C66",
    "secondary": "#F2C14E",
    "accent": "#E4572E",
    "background": "#FFFFFF",
    "text": "#1B1B1B"
  },
  "fonts": {
    "heading": {"family": "Inter", "weight": 700, "fallback": "Helvetica Neue"},
    "body": {"family": "Inter", "weight": 400, "fallback": "Helvetica Neue"}
  },
  "logo": {
    "full_light": "logo/mnamaz-full.svg",
    "full_dark": "logo/mnamaz-full-white.svg",
    "mark_light": "logo/mnamaz-mark.svg",
    "mark_dark": null
  },
  "tone": {
    "voice": "calm, warm, clear",
    "use": ["simple", "every day", "your time"],
    "avoid": ["revolutionary", "best ever", "!!!"],
    "cta": "Short verb first: \"Download the app\", \"Try it free\""
  },
  "rules": {
    "clearspace": "the height of the mark's dot on every side",
    "min_logo_px": 48,
    "never": ["stretch or skew the logo", "recolor the logo outside the palette", "put the logo on a busy photo without a panel"]
  },
  "assumptions": ["accent taken from the app's buttons in the screenshots; no style guide given"]
}
```

- Paths are relative to the session's folder (copy logos there from the material folder if needed).
- `null` for what does not exist; never leave a key out.
- Keep it short: this is what every later step reads.
