---
name: YouTube thumbnail (three test variants)
category: Static social ads
description: The cover image of a video, which decides the click in recommendations and search — a real face or object, 3–5 words that open a question, three variants for YouTube's thumbnail test.
skills: graphic-design, typography, ad-creative
plan_first: false
---
Make a 1280×720 YouTube thumbnail for the video "{{VIDEO_TITLE}}" on the {{BRAND}} channel. The thumbnail and the video title work together: the thumbnail does not repeat the title, it opens a question.

=== MATERIAL (folder: {{MATERIAL_FOLDER}}) ===

- `face/` REAL photos of me / the host with a clear expression ({{EXPRESSION}}, e.g. surprise, doubt), sharp, well lit, looking toward the side where the text goes; shoot 10 variants
- `frames/` (optional) frames from the video
- `product/` (optional) the real product/object from the video
- `brand/` fonts/ (a strong, condensed headline font), colors {{COLORS}}

=== LAYOUT ===

- Face or product on one side, 40–50% of the frame height (face: from chin to top of the head, cut out from the background in PhotoCraft, a thin light edge for separation).
- The other side: 3–5 words, 110–180 px, max 2 lines, a heavy font, high contrast (light on dark or the reverse). The words do not repeat the video title.
- Simple background: one color, a blurred frame from the video, or a generated scene without detail.
- The bottom right corner (about 200×80 px) empty: the video duration goes there.
- At most one element in the accent color (an arrow, a circle around an object).

=== DELIVERY ===

3 variants (different facial expression or different words): {{CHANNEL}}_youtube-thumbnail_a_1280x720.jpg, _b_, _c_ (each < 2 MB); thumb-notes.md (which variant tests what).

=== CHECK ===

Shrink to 168×94 px (the thumbnail in recommendations on a phone): are the face/object and the words still clear? Grayscale test. The thumbnail promises only what the video actually shows.

### AI generator prompt

Background only (the face is a real photo). Run it in your image tool (e.g. ArtCraft); the generator never draws text, a logo or a face.

*Background:*

```text
Horizontal 16:9 background image for a video thumbnail.
Scene: a dim home workshop wall made of pegboard with a few hand tools hanging on the far right, completely out of focus; the left two thirds of the frame are smooth, softly glowing pegboard in deep teal, almost uniform.
Light: a single warm 3200 K practical light from the lower right corner, out of frame, throwing a soft glow across the right side; the left side falls into even deep teal.
Camera: 35 mm lens look, f/1.8, everything heavily defocused, no sharp details anywhere.
Mood: curious, a little dramatic. Palette: deep teal and warm amber, high contrast between the two.
Photorealistic, smooth bokeh, low noise.
Avoid: any text, letters, numbers, logos, signs or watermarks; people; sharp details; busy patterns; lens flares.
```

## Going further

- Shoot the face specifically for the thumbnail (not a frame from the video): a strong, slightly exaggerated emotion, light from the front.
- YouTube offers a thumbnail test: make 3 variants that differ in one thing.
- Never use another person's face without their permission, nor a generated face that resembles a real person.
