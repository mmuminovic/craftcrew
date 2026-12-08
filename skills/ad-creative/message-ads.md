# Message-style ads: the chat that reveals the product

A vertical video of 15–22 s that plays out as a chat between two people. One sends a picture of a
result; the other reacts and asks what it is; the answer names the product, usually with a code;
a still end card closes it. It works because a recommendation between friends looks like this, so
the pitch arrives as an answer to a question and not as a pitch.

This file is the concept and the script. The film is built with the skill `promo-video` (a
vertical cut, text appearing on the beat) and its fonts with `typography`.

## When it fits

- **Fits:** a product with something to show in one picture: a number, a summary screen, a
  receipt, a before and after, a small setup; an offer with a code; a product people really do
  recommend to each other.
- **Does not fit:** a considered business purchase (a casual chat undercuts it); a product with
  nothing to show (fix the hook, not the format); a brand in a regulated field whose review will
  not pass a dramatized conversation.

## Honest, and its own look

1. **It is a dramatization, and every fact in it is true.** The time, the saving, the "5 minutes
   a day" each trace to `proof.md`. The conversation is invented; the facts inside it are not.
2. **Never presented as a real conversation or a customer's testimonial.** No real customer's
   name, no "an actual text from a customer". It runs only as a labelled ad.
3. **A neutral chat skin, never a copy of a platform's interface.** Bubbles, a header and a text
   field in the brand's own colors and fonts. Do not reproduce a phone maker's or a messenger's
   screen, icons, sounds or name: they are someone else's design and marks, and a screen that
   looks exactly like the viewer's own app makes everyone stop, including people who will never
   buy.
4. A claim that needs a note on the landing page needs it here too.

## Choose the angle first

A script that reads fine and still feels off usually has the wrong angle. The strong ones hold a
specific number, a small act of trust in oneself, or something the product physically does.

| Angle | What is sent first | The reveal |
|---|---|---|
| The result | a number that speaks for itself: a time, a summary, a total | "X minutes a day. that's it." |
| The setup | a photo of the place: a small corner, a desk, a kit | "this is the whole setup" |
| The cancellation | the confirmation of what was cancelled | "from X a month to Y. do the math" |
| The feature | a short clip of the product doing its one thing | the thing it does is the brand |
| The friend asks first | the other person opens: "how are you doing this" | you answer with the product |
| The receipt | an ordinary bill or statement | a small decision that paid off |

## The script

```text
0:00  the picture lands (what the whole chat is about)
      short reactions, a quarter to half a second apart
0:06  the question: "what app is that??"
      a typing sign, then the reply with the product's name
0:12  the pitch in the way people text: one or two bubbles
0:15  the code, inside a bubble
0:17  a beat of silence, then the closer: "ok downloading"
0:18  a short crossfade to the still end card: logo, code, one line (about 3 s)
```

- **8–14 bubbles.** Fewer reads thin; more loses the viewer.
- **The way people text:** lowercase, fragments, at most one emoji a message, no marketing
  adjectives. Read it aloud as two friends: a bubble that sounds like an ad is cut. In the
  audience's language and its texting habits.
- **The product is named once, late**, after someone asks. Named in the second bubble, there is
  no reveal.
- **Rhythm, not a metronome:** one-word reactions 0.25–0.45 s apart; a sentence gets 0.6–0.9 s
  after it; about 0.6 s of silence before the last reaction.
- **The typing sign** before a sentence-long reply, and it makes no sound: the sound comes when
  the bubble lands.
- **What is typed is what is sent,** letter for letter, at the speed of thumbs.
- **The code** in a bubble and again on the end card. The exact code from the brief; never one
  made up.
- **The first picture is real or built, never generated:** the product's own screen (a real
  screenshot, or the screen laid out in FigCraft from the real interface), a real photo. A
  generated interface comes out garbled.
- **The end card is still:** the real logo file, the code, one line. No zoom, no drift.

Write it into `concepts.md` as a table, one row per bubble:

```markdown
| # | At | From | Text or picture | After it |
|---|---|---|---|---|
| 1 | 0.0 s | Sam | picture: this week's summary, 4 h 12 min saved | 0.4 s |
| 2 | 0.4 s | Mia | wait what | 0.3 s |
| 3 | 0.7 s | Mia | what app is that?? | typing sign, 0.9 s |
```

## Sound and build

- A quiet instrumental bed, lowered before the code so that it lands in near silence; one short
  neutral sound when a bubble is sent and another when one arrives (from the skill
  `music-for-video`, with their licence), never a phone maker's own sounds.
- One continuous take of the chat, then the only cut: a crossfade of about 0.3 s to the end card.
- The master is 1080 × 1920; a 1:1 version is a crop of the middle, so keep the bubbles inside
  it (safe zones: skill `social-formats`).

## Test in this order

1. **The first picture**: it is the thumbnail and the first two seconds.
2. **The angle**: it changes who the viewer sees themselves in.
3. **How the code is said.**
4. **The other person**: the name, the tone, the way they text.

One thing changed per variant (skill `ad-variants`), against a plain version of the same offer:
the format earns its place only when it beats that.

## Checks

- [ ] Every fact in the chat is in `proof.md`.
- [ ] It reads as texting when read aloud; the product is named only after the question.
- [ ] Not a copy of any platform's screen, icons or sounds; the brand's own skin.
- [ ] The typing sign is silent; each sound lands with its bubble.
- [ ] The code is in a bubble and on the end card; the end card is still, with the real logo.
- [ ] Nothing in it claims to be a real conversation.

Adapted from the `ad-creative` skill of marketingskills by Corey Haines (MIT; the license is in
NOTICE.md next to this file), which credits the format to Shiv Sakhuja and the Gooseworks team.
