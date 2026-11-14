---
name: Supplement problem-then-product, no miracles (20 s)
category: AI commercial
description: Supplements, protein, teas or vitamins where claims are legally sensitive; an everyday-friction hook, the product as a daily ritual, only approved claims and a mandatory disclaimer.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video
plan_first: false
---
Make a 20 s AI commercial (skill ai-commercial) for {{PRODUCT}} by {{BRAND}}. Angle: problem, then product: a small everyday friction ({{PROBLEM_SITUATION}}, e.g. the afternoon slump in the office at 3 pm), then the product as part of a daily ritual. The solution is a habit, not a miracle: no transformation, no "after".

=== CLAIMS (the most important part) ===

Use ONLY these claims, word for word: {{APPROVED_CLAIM_1}}, {{APPROVED_CLAIM_2}} (source: {{CLAIMS_SOURCE}}). If there are none, the spot carries no health claims: only taste, ingredients and ritual.
Mandatory disclaimer on the end card, legible for at least 3 s: "{{MANDATORY_DISCLAIMER}}" (e.g. that a food supplement is not a substitute for a varied diet).
The actor plays a role and is not a customer: no "I've been drinking this for a month", no ratings, numbers or results.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `product/` tegla-front.jpg, tegla-3-4.jpg, poklopac.jpg, prah-u-casi.jpg (the real color of the drink)
- `packshot/` packshot.png · `brand/` · `facts.md` (ingredients, flavor {{FLAVOR}}, dose, CTA "{{CTA}}")

=== PRESENTER ===

A fictional adult from the audience {{AUDIENCE}} who does not resemble anyone real: {{PRESENTER_DESCRIPTION}}, a plain shirt with no lettering. One approved reference.

=== LOOK BIBLE ===

A bright office with plants, a matte white desk, afternoon sun low from the left through blinds (soft stripes), fill bounced off the wall. Palette: warm white, the green of the plants, the drink color {{DRINK_COLOR}}. Natural saturation, gentle contrast. The laptop screen is always off, matte black. Never: legible text, "flying" pills, medical symbols, lab coats.

=== SHOT LIST 20 s (total = 20.0 s) ===

- 1) 0.0–2.0 medium close-up: the presenter at the desk rubs their eyes, head drops. Super: "{{HOOK_SUPER}}". VO1 at 0.2 s.
- 2) 2.0–4.0 wide: the office, the sun low, colleagues as soft silhouettes in the background.
- 3) 4.0–6.0 macro: a glass of water on the desk, droplets on the glass, light through the water.
- 4) 6.0–8.0 in hand: the jar lifted out of a drawer toward the light (label composited).
- 5) 8.0–10.5 SIGNATURE, top-down: the drink already stirred, the color swirling and settling in the glass.
- 6) 10.5–12.5 medium: the presenter drinks, shoulders relax.
- 7) 12.5–15.0 wide: steps out onto a terrace, stretches in the sun (a ritual pause, not a "result").
- 8) 15.0–17.0 REAL packshot of the jar + glass (EffectCraft, push-in).
- 9) 17.0–20.0 end card: logo, "{{CTA}}", mandatory disclaimer.

The jar is never opened on camera: from closed (4) to the stirred drink (5) is a cut.

=== NARRATION (about 40 words max) ===

A calm, friendly voice. Draft: VO1 "Three o'clock. Again." · VO2 (6.0–10.5) "{{INGREDIENTS_IN_ONE_SENTENCE}}. {{FLAVOR}} flavor." · VO3 (12.5–16.5) "Five minutes just for you. {{BRAND}}." No claims outside the list.

=== SOUND ===

Quiet warm music at 90 BPM, ducked under the voice. SFX: drawer (4), the drink in the glass (5), birds on the terrace (7).

=== DELIVERY ===

suplement_commercial_20s_1080x1920.mp4, _1080x1350.mp4, poster, stills + .psd, WAV + .srt, commercial.md with the list of claims and sources, prompts.md, projects.

=== CHECK ===

Every spoken and written claim has a source in commercial.md; the disclaimer legible for ≥ 3 s and inside the safe band; no "before/after" shown; the jar the same in every shot; the same presenter. In the summary: which shots were generated and which AI labels are required.

### AI generator prompt

*Key frame, shot 1 (hook):*

```text
Image 1 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; identical face, hair and plain shirt with no text. Scene: {{LOOK_BIBLE}}.
Medium close-up at desk height: the presenter sits at a matte white desk, one hand rubbing tired eyes, head tilting down, a closed matte black laptop beside them, low afternoon sun through blinds laying soft stripes across the desk and their shoulder. Natural saturation, gentle contrast, shallow depth of field, vertical 9:16. No text, numbers or logos anywhere, two well-formed hands, the laptop screen dark with no reflection.
```

*Motion, shot 5 (signature, 2.5 s, no person):*

```text
The drink in the glass is already mixed and still swirling; the {{DRINK_COLOR}} color spirals slowly inward and settles into an even tone, tiny bubbles rising along the glass. Camera: straight top-down, locked off, a very slow rotation of a few degrees. Calm pace. Audio: a faint fizz and the soft clink of the glass settling on the desk, quiet office room tone, no music. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Send the agent the exact wording of the approved claims from the label or from the regulator; it keeps them verbatim and deletes everything else.
- Keep shot 7 as a "pause", not a result: that way the spot also passes stricter ad reviews.
- For protein: replace shot 5 with a shaker that is already shaken and standing (shaking does not generate well).
