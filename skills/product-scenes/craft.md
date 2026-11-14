# Craft

Shared by every mode: the fixed prompt blocks, how to write light, shadow, material, color and
optics, how to judge a take, and how to put the real product back.

## Fixed blocks

Every prompt has the fidelity block first and the quality line and the avoid block last, word for
word. Everywhere else, ask for what you want instead of banning things.

**Fidelity** (whenever a product photo is attached):

    Image 1 is a photo of the real product. Put this exact object into the scene unchanged: the
    same silhouette and proportions, the same colors and finish, the same label and printing, and
    the same state (what is closed stays closed). Create only the surroundings, the light and the
    shadows around it.

With more than one image, name each one ("Image 2 is a close-up of the label") and refer to them
by number afterwards.

**Quality:**

    Professional commercial product photograph, editorial quality, crisp and true to life,
    natural response of every material to the light, photorealistic.

**Avoid**, the common line plus each extra that applies:

    Avoid: a plastic, waxy sheen on surfaces; invented or smeared lettering; melted, bent or
    doubled shapes; halos and oversharpened edges; flat on-camera flash; catalogue-style staging;
    watermarks, signatures and stray logos; large flat areas of dead color.

- A person in frame: *also avoid warped faces or hands, wrong numbers of fingers, skin without
  pores, lifeless eyes, impossible poses.*
- Printing on the product: *also avoid bent, smudged or dissolving letters, words that are not on
  the reference, a mark repeated where there is one.*
- Hero, lifestyle or seasonal: *also avoid rooms tidier than anyone lives in, staging that looks
  arranged, a background that looks pasted behind the subject.*

## The product's state

The product leaves the shoot as it came: closed, sealed, full, assembled. No cap set beside the
bottle, no lid off, nothing poured out, unless the user asks ("show it open" is a request; "show
it in use" is not). A frame shows use without changing the product: a hand reaching for it, a
cloth beside it, a drop on the counter.

## One look per set

Before the first prompt, write the set's look in physical terms and paste it unchanged into every
prompt: the surface, two or three tones of the palette in words, the key light (position, size,
Kelvin), the camera height and focal length, the grade (contrast, saturation). Rephrased between
frames, it reads as a new instruction. To find a look, picture two contrasting photographic
approaches that suit the product (sculptural and dark, bright and graphic, soft and natural) and
describe the frame where they meet; never write a photographer's name or "in the style of".

## Light

One sentence a source, two sources at most, five decisions in it:

- **Direction:** where the key sits against the lens and the product; it decides whether a round
  object looks round.
- **Size:** how big the source is next to the product; small gives hard edges and tight
  highlights, large wraps and flatters.
- **Temperature:** a number: 2000 K candle, 3200 K tungsten, 5500 K daylight and studio, 6500 K
  and up for overcast and shade.
- **Contrast:** how much detail stays on the shadow side.
- **Separation:** what lifts the product's edge off the background.

Write where the light comes from and how it behaves, never what it shows on the product (a ridge,
a grain, a sheen): that describes the product, and it gets redrawn. Name position and size, never
the equipment: a softbox in the prompt is drawn in the frame. A source that belongs to the scene
(a window, a lamp, a candle) may be named and sets the temperature for everything.

## Shadow

- Every shadow falls away from the key; one leaning toward it looks wrong at once.
- Ask for the **contact shadow** by name: the dark line where the object meets its surface.
  Without it the product looks pasted on.
- Give each shadow a direction, a length and an edge; a soft key never has a crisp shadow.

## Material

- **Reflective** surfaces show their surroundings: describe what they reflect as a field from
  bright to dark; one flat value looks like plastic.
- **Matte** surfaces show their structure only under light raking across them.
- **Transparent** ones read by what passes through and by their edges: light from behind or the
  side.
- The surface under the product is a material too: it shapes the contact shadow and, under gloss,
  half of what the product reflects.

## Color and optics

- Choose the scene's colors against the product's: harmonize, complement or contrast, and say
  which. Tie every color to the object that carries it ("a terracotta tile"), or it drifts.
- Focal length is a look: short takes in the room and bends the edges, long compresses and lifts
  the subject. Aperture: wide holds one plane, stopped down holds front to back. Name the sharpest
  point and what may blur.
- For paid feeds: a little more contrast and saturation, one subject, one brightest value, one
  accent color.
- Praise words ("stunning", "premium") draw nothing: write the light, finish or contrast that
  would make someone say them.

## Room for text

Never ask for "empty space": it comes back as a dead flat block. Describe the region where text
will go as part of the scene: which side, how much of the frame, and its tone ("the upper third
is soft out-of-focus wall in pale warm grey"), the same region in every crop it ships in. Ask for
no text at all in the picture.

## Judging a take

Zoom in before keeping a take: hands and fingers, eyes and teeth, objects melting into each other,
doubled edges, fake letters on props, signs and packaging, a prop floating where it should rest,
a shadow against the light, a product whose angle or perspective no real photo matches. Fixable
in PhotoCraft (a stray letter, a small prop): retouch. Wrong at the core (the angle, the light,
a hand holding it in a way nobody holds it): reject and change one thing in the prompt.

## Compositing

The real cut-out replaces the generated product; the scene then has to accept it.

- **Fit:** the same angle, size and perspective as the generated stand-in (half opacity or
  Difference to line it up); a perspective nudge only on the whole object and only a few degrees.
- **Light:** match brightness, contrast and the light's direction with clipped adjustment layers
  (a curve through a gradient mask darker on the side away from the key); a tint of the scene's
  light (warm window, cool shade) at low opacity. Never shift the product's own hue: check the
  label colors against the original photo.
- **Shadows:** a contact shadow on a Multiply layer under the product (dark, a few pixels,
  slightly blurred), the cast shadow from its real silhouette in the scene's direction and
  softness; under gloss, a faded, blurred, flipped reflection.
- **Edges and texture:** no halo (contract the mask a pixel, decontaminate colors); a thin wrap of
  background light on the edge against a bright background; the take's grain and sharpness on the
  product (a little noise, clipped) so it is not cleaner than its scene.
- **Depth:** if the plane the product stands on is soft, the product's far edge may soften too;
  the label stays sharp.

Parts adapted from superCMO-skills by SupercmoHQ (Apache 2.0; the license is in NOTICE.md next to this file).
