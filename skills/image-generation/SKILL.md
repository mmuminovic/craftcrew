---
name: image-generation
description: For a picture made from a prompt with generate_image (an AI image, generated photo, scene, background, texture, key frame or illustration) - when to generate and when to build it in the apps, the prompt and references, takes and choosing one, no text or logo in it, what to do without a generator.
---

# Image generation

CraftCrew makes a picture from a prompt with the tool `generate_image`: an agent CLI installed on
this computer makes it with its own image tool, on the user's own subscription. There is no key
and no image service of CraftCrew's behind it. Every picture uses some of the user's plan, so each
one is planned, looked at and either used or replaced for a reason.

Only stills. A video clip, music and a voice are never made from a prompt here: clips are the
user's to bring (skill `video-prompts` › The hand-off), the voice is the narrator's (skill
`voice-over`).

## Never a key

- Never ask the user for an API key or a token for an image or video service, and never read one
  from a file, the environment or the user's settings.
- Never call an image service yourself (a script, `curl`, an SDK, a command-line tool you
  install), and never sign in anywhere on the user's behalf.
- When `generate_image` cannot make the picture, the answer says why. Do what "Without a
  generator" says; do not look for another way to generate.

## Generate it, or build it

| The picture | How |
|---|---|
| a photo-like scene, a mood, a place, a background, a sky, a texture, a material | generate |
| a key frame of a storyboard, a concept picture to choose a direction from | generate |
| an illustration in a look the apps cannot draw (painted, 3D-rendered, collage) | generate |
| a fictional person | generate, and say so (skill `ai-commercial` › Honest people, honest claims) |
| anything with words, numbers or a logo in it: a headline, a price, a label, a screen, a chart | build it in the app, or as HTML with `render_html` |
| a logo, an icon, a diagram, flat shapes, a pattern from geometry | draw it in VectorCraft |
| **the user's real product** | their photo, cut out and placed; a generated scene around it is fine, a generated product never (skill `product-scenes`) |
| a real person, a real place as it is, a news or documentary photo | the user's material, or stock with `fetch_file` (source and license noted) |
| a picture the user already gave | use theirs |

When the brief leaves it open and both would do, build it: what is built can be edited, comes out
the same twice and costs the user nothing.

## The call

`generate_image {prompt, references?, size?, name?}` makes **one** picture and can take a minute
or two. Calls run one after another.

- **`prompt`**, in English, one picture only. In this order, each as plain description:
  1. the subject and what it is doing, at the moment the picture shows;
  2. the setting and the two or three things in it that tell the story;
  3. the shot: framing, angle, distance, lens feel (a 35 mm documentary look, a macro close-up);
  4. the light: where it comes from, hard or soft, time of day;
  5. the medium and style (a photograph, a watercolor, a 3D render) and the palette, from
     `brand.json` when there is one;
  6. where the picture stays empty for the text the app adds ("the upper third is plain sky");
  7. the clean state: "no text, letters, logo or watermark anywhere; packaging plain and
     unmarked".
  Describe what is there, not what is not: a thing named is a thing drawn. No brand names of
  others, no living artist's name as a style, no real person.
- **`references`**: up to 4 pictures of this task (PNG, JPEG or WebP, by path): the product
  cut-out, the approved key frame before this one, the person's reference, a style frame. Say in
  the prompt what each is, in the order given, and what to keep from it ("Image 1 is the product:
  keep its shape, proportions and colors. Image 2 is the look: keep its light and palette"). A
  picture on the web is saved with `fetch_file` first. One person, one product, one look: pass
  the same references in the same order to every picture of a set.
- **`size`**: `square`, `landscape`, `portrait` or a ratio (`16:9`, `4:5`). Only the shape is
  asked for: the generator chooses its own pixels (a square came as 1254 × 1254), so ask with
  room around the subject and make the exact size in the app (crop, extend, resize). The answer
  has the real `width` and `height`, and says so when the picture did not come in the shape you
  asked for; `image_info` reads it again later.
- **`name`**: the file's name without extension, by what it is (`hero`, `kf03-pour`,
  `bg-kitchen`). The picture is saved as `assets/generated/<name>.png` in the session's folder;
  a second one of the same name becomes `<name>-2`, nothing is ever replaced.

The answer has the path, the real size and the picture itself. `GENERATED.md` in the same folder
keeps every picture with its prompt, references and time: it is written for you, do not edit it.

## How many

A message may make a set number of pictures (8 unless the user chose otherwise; the answer says
how many are left). Past it each further picture asks the user, or is refused. So:

1. **List the pictures the work needs before the first call**: which frames, which shape, which
   references. Fewer and better: one hero and two backgrounds, not twelve tries.
2. **Two or three takes of what carries the piece** (the hero, a face), one of what does not (a
   texture, a sky).
3. **Change one thing between takes** and know which (the angle, the light, the distance), never
   the same prompt again hoping for luck.
4. When a further picture is refused, or the answer says the plan's limit is reached: stop
   generating in this message, finish with the pictures there are, and tell the user which ones
   are missing and why.

## No text and no logo in the picture

Generated letters come out warped and say something else each time. The headline, the copy, the
price, the badge and the logo are set in the app, in the brand's fonts, on top of the picture
(skill `typography`); a label on the product is the real packshot, composited (skill
`product-scenes`). In the prompt, ask for the clean state (plain packaging, a blank sign, an
empty screen) and for the empty space where the words will go. A picture that came back with
letters in it is retouched or made again, never used as it is.

## Look, choose, finish

- **Look at every picture** when it comes back, and again zoomed in, in the app: hands and
  fingers, eyes and teeth, the product's shape against the reference, letters on signs and
  packaging, objects melting into each other, the light's direction, whether the empty space is
  where the layout needs it.
- **Choose one per need** and say why in a line of your answer. The others stay in
  `assets/generated/`; do not delete them.
- **Finish it in the app** like any other picture of the session: the exact size and crop, the
  color toward the brand, the real product and logo placed, the text set. A picture that must be
  wider is extended, never stretched.
- **Say what is generated.** In your answer, name the pictures that were generated; where the
  piece goes to a platform that asks for an AI-content label, say which label.

## Without a generator

`generate_image` answers that no generator is available (no CLI with an image tool is installed
or signed in), that generating is turned off for this work, or that the task is read only. The
user decided that, or the computer has none: do not work around it. In this order:

1. **Build it**: as HTML or SVG turned into a picture with `render_html`, drawn in VectorCraft,
   or made in PhotoCraft from the user's material (gradients, textures, a cut-out on a
   background).
2. **Stock**, when a real photo does the job: `fetch_file` saves it with its source and license;
   only pictures the license lets the user use for this.
3. **Hand the prompt over**: write it into `handoff.md`, one section per still, as the skill
   `video-prompts` › The hand-off lays out (a heading that starts with the file's name, the
   settings and references, the whole prompt in a fenced block marked `prompt`). The user makes
   it in their own tool and puts it in `assets/takes/`. Build everything else meanwhile, with a
   placeholder that says it is one, and say in your answer what is still to come.

## Checklist

- [ ] No key asked for, read or used; no image service called by hand.
- [ ] Each generated picture was needed: nothing with words, a logo, a chart or the real product
      was generated.
- [ ] The pictures were listed first; takes changed one thing; the count stayed inside the limit
      or the user allowed more.
- [ ] References in the same order across a set, each named in the prompt.
- [ ] No text, logo or watermark in any picture; the words are set in the app.
- [ ] Every picture looked at zoomed in; one chosen per need, the reason given.
- [ ] Finished in the app at the exact size; nothing stretched.
- [ ] The answer names what was generated, and what is still missing when there was no generator.
