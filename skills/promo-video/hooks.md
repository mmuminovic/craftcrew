# Hooks

A hook has three parts that each do their own job in the first 1–3 s: **what is seen** (stops the
thumb), **what is said** (opens a question), **the text on screen** (carries it muted). The text
never just repeats the voice word for word; it is the shortest form of the promise.

Write at least five candidates of different types, score them, keep the best (two or three for
an ad, as separate cuts). The examples below are for a made-up budgeting app, "Ledgerly"; write
your own from the real product, the proof sheet (`proof.md`, skill `ad-creative`) and the
audience's own words.

## Types

| Type | What is seen (0–0.5 s) | Said | On screen |
|---|---|---|---|
| **Result first** (in medias res) | the end result already there: the finished thing, the number, the happy moment; how it got there comes next | "This is what my month looks like now." | "€640 saved. No spreadsheet." |
| **Contrarian claim** | a face to camera, close, or a bold word slamming in | "Budgeting apps make you spend more." | "Budget apps don't work" (then: "…unless") |
| **Curiosity gap** | something unexplained: a strange object, a detail out of context, a hand stopping mid-action | "I deleted every budgeting app. Except one." | "Except one →" |
| **Pattern interrupt** | something that does not belong in the feed: a fast zoom from far away, an object dropped into frame, the frame turned upside down, a hard color flash | (a sound hit, then the line) | one big word |
| **Before / after** | split screen or a wipe: the mess, then the clean result | "Same week. Same salary." | "Before / After" labels |
| **POV / relatable pain** | the pain as the viewer lives it: the overflowing inbox, the 2 a.m. scroll, the empty fridge | "POV: it's the 28th and you're checking your balance again." | "POV: it's the 28th" |
| **Number / list** | the number itself, big, or three objects lined up | "3 things I stopped paying for." | "3 subscriptions I cancelled" with "1/3" |
| **Stop doing X** | a hand stopping someone, a red cross over the habit | "Stop tracking every coffee." | "Stop tracking every coffee" |
| **Demo in hand** | the product working in the first frame: the phone in a hand, the tap, the result appearing | "Watch this." / "It does this in one tap." | the result in three words |
| **Social proof shock** | a real number or a real review on screen, a crowd, a sold-out shelf | "40,000 people switched last month." (only if `proof.md` says so) | "40,000 switched" |
| **Question** | a face asking the viewer, or the question over the problem | "Why is there never money left on the 25th?" | the question, 5–7 words |
| **Challenge / test** | a timer starting, a setup for a test | "Can I set up a budget before this coffee's ready?" | "Budget vs. coffee" with a timer |

Claims only from real proof: a social-proof or result hook with an invented number is never made.

## Scoring

Score each candidate 1–5 on each line; keep the highest total, and on a tie the one that is
easiest to understand muted. A hook with a 1 anywhere is dropped.

| Criterion | 5 means |
|---|---|
| **Thumb-stop** | frame 1 alone would make a stranger pause: motion, a face, something unexpected or a result |
| **Clear muted** | the on-screen text and the picture alone say what the video is about in under 2 s |
| **For this audience** | the person from the brief recognizes their own situation or wants the result; it would not stop the wrong people |
| **Leads into the product** | the next 3 s can pay it off with the real product; it is not a bait-and-switch |
| **Honest** | every claim, number and before/after is true and backed by the material |
| **Fits the brand** | the tone (funny, calm, premium, bold) is one the brand would sign |

Write the table of candidates and scores into `script.md`.

## The first frame

- Motion already on frame 1: start the shot in the middle of its move, never on a hold.
- The strongest picture of the whole video, not a lead-in to it.
- The hook text readable on frame 1 (or by 0.5 s), big, in the safe band, 3–7 words.
- High contrast against the feed: a bright or saturated frame, a face close up, or a clear
  product shape; not a dark, empty or busy frame.
- A sound on frame 1: the first word, an impact or the music's first hit; never a fade-in.

## Openings that kill the hook

- a logo animation, a brand intro or a black frame;
- "Hi, I'm…", "In this video…", "Introducing…", "Meet…";
- a title card with the product's name on a plain background;
- a slow fade-in, a slow push-in on an empty scene, music before anything happens;
- a stock shot of smiling people at a laptop;
- a hook that has nothing to do with the product (it stops the wrong people and they leave).

## Re-hooks (every 3–5 s)

Each opens a small loop the next shot closes:

- "But here's the part nobody tells you…"
- "And that's not even the best part."
- "Watch what happens when…"
- a number that counts ("1 of 3", "2 of 3");
- a sudden change of angle, pace or color; a speed ramp; a freeze frame with one word;
- the music dropping out for half a second before the reveal.

## Placement

- **Reels / TikTok / Shorts:** a face or hands, native-looking text (as a creator would type it),
  the hook spoken in the first 0.3 s; no letterbox, no TV look.
- **YouTube skippable:** the hook and the brand (the product in use, the logo small) before 5 s.
- **Feed (1:1, 4:5):** the hook must work muted: the text carries it.
- **Bumper (6 s):** the hook is half the video; the remembered moment and the end card are the rest.

## The price move (was → now)

For a sale, a discount or a promo code. One offer per video: two deals are two videos.

- **The numbers are computed, never typed twice.** The new price and the percentage come from
  the old price and the discount in the user's material; write all three into `script.md` and
  check that they agree (was 79.00, 40 % off, now 47.40). A wrong price is worse than no video.
- **The order:** the discount lands big (inside the first 1.5–4 s) → the old price is shown and
  a line strikes through it, drawn left to right in about 0.4 s (12 frames) → **then**, never
  at the same instant, the new price arrives: it counts down from the old value in 0.5–0.8 s,
  or lands in one move, with a small settle. Striking and counting together reads as a glitch.
- Figures in a font whose numerals all have the same width, so a counting price does not
  jitter sideways.
- A percentage for a higher price ("40 % off" beats "$32 off"), an amount for a low one ("$5
  off" beats "8 % off").
- **The code and the deadline stand completely still** for their reading time, large enough to
  screenshot. Urgency is only what is true: the user's real end date or stock, never an
  invented countdown.
- In EffectCraft the strike is a shape path (`shape.newPath`) with a trim on it
  (`layer.addShapeItem` with `kind: "trim"`) keyed from 0 to 100 %; the counting price is three
  or four keys of the text, or an expression on the text's source (`prop.setExpression`) when
  the installed version takes one. Check each with `app_commands` first.

## The loop seam

Reels, TikTok, Shorts, a website's hero video and a screen in a public place play again by
themselves; a video whose end runs into its start is watched past its length. An ad keeps its
end card: then the card's last frame is what leads into the hook.

- **Picture:** the last frame and frame 0 share the framing, the place of the main object and
  the ground's color; a move under way at the end continues at the start (the cut falls
  mid-move on both sides). Never a fade to black at the end or from black at the start.
- **Words:** the last line is finished by the first ("…and that is why" → the hook), or the
  hook's question comes back as the last thing on screen.
- **Sound:** the last bar of the music leads into the first (the same key and tempo, no
  fade-out, no tail cut off while it rings); the last hit is not on the very last frame.
- **Check:** export the last frame and frame 0 and look at them side by side; then place the
  export twice in a row in a FilmCraft sequence and export the two seconds around the join for
  the user to watch.
