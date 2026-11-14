---
name: AI tutorial in 3 steps — hand blender smoothie (30 s)
category: UGC video
description: A fictional AI presenter walks through a real 3-step how-to from your manual; the best-suited AI mode, for kitchen appliances, cosmetics with application steps, tools and kits.
skills: ugc-video, storyboard, video-prompts, ai-commercial, typography, voice-over
plan_first: false
---
Make a UGC tutorial (skill ugc-video, path: AI presenter, mode: tutorial) for {{PRODUCT}} (a hand blender) by {{BRAND}}: "{{RESULT}} in 3 steps" (e.g. a banana and strawberry smoothie). First derive the real order of steps from my instructions (facts.md › instructions); the steps are numbered through the whole video and never restart.

=== MATERIAL ===

- product/ blender-3-4.jpg, nastavak.jpg, casa.jpg, packshot.png · facts.md: step-by-step instructions, power {{WATTS}} W, CTA "{{CTA}}"
- If I have real footage of a step with a small mechanism (fitting the attachment, a button): put it in footage/ and use it instead of a generated shot.

=== PRESENTER ===

A fictional adult who does not resemble any real person: {{DESCRIPTION}}, plain apron with no text, a real kitchen (matte counter, morning light from the window). One reference. Face and product together in the first shot (hands only from the start = a demo, not a tutorial).

=== BEATS 30 s (total = 30.0 s) ===

SETUP (0.0–4.5)

- 1) 0.0–2.5 medium: the presenter at the counter, blender in hand, mid-sentence: "{{HOOK_LINE}}". Text: "{{RESULT}} in 3 steps".
- 2) 2.5–4.5 top-down: the ingredients lined up on a board (everything you need, nothing more).

STEPS (4.5–24.0; each ~6.5 s, equal share)

- 3) 4.5–7.5 "1" on screen: the fruit is already in the glass (cut to the state), a hand adds milk (one pour).
- 4) 7.5–11.0 close-up: the attachment is ALREADY fitted (cut), the blender goes into the glass.
- 5) 11.0–14.5 "2": the blender is running, the mixture swirls (close top-down, over the shoulder).
- 6) 14.5–17.5 the presenter to camera: "{{TIP_FROM_MANUAL}}" (e.g. "move it up and down").
- 7) 17.5–21.0 "3": the smoothie is poured into a serving glass (already finished in the container).
- 8) 21.0–24.0 close-up: the finished smoothie, a hand adds a straw.

RESULT (24.0–30.0)

- 9) 24.0–27.0 face + glass: a taste, then a reaction to what is visible ("look at the thickness"), not a taste claim like "best ever".
- 10) 27.0–29.0 the attachment under running water (cut: already detached), if it is washable under water per the instructions.
- 11) 29.0–30.0 CTA text "{{CTA}}" over shot 10, small logo.

No motor sounds that aren't real: SFX only if your tool renders them realistically or I add them from real footage.

=== SPEECH ===

Write the full script in ugc.md, broken per clip at natural pauses, ~2.3 words/s, true instructions only. Lip sync if my tool has it; otherwise VO (voice-over) and shots without lip movement.

=== EDIT, DELIVERY ===

Step numbers large, one style (typography), inside the safe band; word-by-word captions; punch-in on "1/2/3". Quiet kitchen ambience, very quiet music at 100 BPM.

blender_ugc-tutorial_30s_1080x1920.mp4, _1080x1080.mp4; poster (shot 8); prompts.md; ugc.md.

=== CHECK ===

Could someone repeat every step just by watching the video? Order = the instructions. No mechanism (attachment, button) is generated in motion. The same presenter, the blender the same as the photo. AI label noted.

### AI generator prompt

*Key frame, shot 1 (setup):*
```text
Image 1 = approved presenter reference: a fictional, non-identifiable person, not resembling any real individual; same face, hair and plain apron with no text. Image 2 = real product photo of {{PRODUCT}} (exact shape, colors, attachment).
Medium shot in a real home kitchen: the presenter stands behind a matte counter, holding {{PRODUCT}} loosely in one hand at chest height, mid-sentence with an open, friendly expression, morning daylight from a window on the right, ingredients softly visible on a board. Phone video look, handheld framing, natural grain, vertical 9:16. No text or logos anywhere (product label area plain), two well-formed hands, no mirrors or reflective appliances.
```
*Motion, shot 5 (step 2, 3.5 s):*
```text
The blender is already running inside the glass; the presenter's hand moves it slowly up and down twice while the fruit and milk swirl into a smooth pink mixture. Camera: top-down over-the-shoulder, a gentle handheld sway. Steady pace. Audio: the hum of a small blender motor and liquid swirling in a glass, kitchen room tone, no music. {{PRODUCT}} keeps its exact shape. Two well-formed hands. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Give the agent the real instructions from the box: it derives the steps from them and adds nothing.
- Film the small actions (fitting, buttons) on your phone in 2 minutes; let the rest be AI.
- The tutorial is the best AI mode: when you want to test an AI presenter, start here.
