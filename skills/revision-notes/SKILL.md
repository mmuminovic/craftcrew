---
name: revision-notes
description: Use when a message is feedback on a delivered file ("make it pop", "the logo is too small", a list of changes). Sort each note into revision, new request or vague, turn a vague one into a choice between two concrete changes, change only what was asked in a new version, and log it in revisions.md.
---

# Revision notes

Feedback fails in three ways: a vague note is guessed at and the guess is wrong; a new piece of
work is slipped into a "small change" and breaks what was approved; a list of ten notes comes
back with eight done and nobody knows which. So before the file is opened, every note gets a
class, and after the work every note gets a line in `revisions.md`.

## Steps

1. **Do not open the file yet.** Read the whole message and split it into single notes: one
   thing to change each. "Bigger logo and maybe a warmer feel, also add a Spanish version" is
   three notes. Keep the user's words for each.
2. **What they are about.** Find the delivered file and its version (the session's folder;
   `workspace_info` says where; the newest `-vN` unless the note names another) and what was
   agreed for it: the user's first request, and where they exist `plan.md`, the brief,
   `concepts.md`, `copy.md`, `brand.json`. Look at the piece again before judging a note: open
   it, or take an `app_screenshot` or the frame at the time the note names.
3. **Classify every note.** One question decides between the first two: was this already decided
   and agreed?

   | Class | It is | Examples | What happens |
   |---|---|---|---|
   | **Revision** | a change to something that is in the agreed piece | timing, size, position, a color from the palette, a word in the copy, the order of two shots, a mistake | do it in this round |
   | **New request** | something that adds to, replaces or reverses what was agreed | a new scene or slide, a longer cut, another format or language, another concept or style, a decision taken back | say that it is new work and what it touches (step 5), then do it as its own version or file |
   | **Vague** | a feeling with no place and no change in it | "make it pop", "it feels off", "more premium", "I don't love it" | make it concrete first (step 4); only then is it a revision or a new request |

   A mistake of yours (a typo, a wrong color, a cut-off word, something the brief asked for and
   the piece lacks) is always a revision and is fixed first.
4. **A vague note becomes a choice between two concrete changes.** Name two readings that would
   look clearly different, each as a change you could make now and the place it applies to; the
   table below has starting pairs. Then:
   - when this message may ask (your instructions say so), put it in the quick quiz as a `choice`
     question (skill `craftcrew-basics` › Material, references and quick questions): "A: the
     headline 30% larger on a darker background. B: the same layout with the accent color on the
     button only." Add where it is felt, when the piece has time or pages: "which seconds?";
   - when it may not ask, make the likelier reading as the new version, describe the other in one
     line in the summary, and mark the note "assumed" in the log. Never apply both, and never a
     little of everything.
   Do not answer a feeling with a setting ("I raised the saturation by 12") without having
   offered the choice: the same words mean different things to different people.
5. **A new request is named, then done apart.** Say in one or two lines what it is, that it goes
   beyond the agreed piece, and what it touches: which apps, what must be rebuilt, which other
   formats or cuts follow, what may no longer match (the voice-over's length, the captions, the
   approved copy). Then carry it out as a new file or a new version line (`…_es-v1`,
   `…_concept-b-v1`), never by rewriting the agreed piece: that one stays as delivered. When a
   new request takes back a decision the user made earlier, say which one, in their words.
6. **Notes that pull against each other** ("more empty space" and "everything bigger") are named
   as a conflict, not averaged: say which one the brief favors and follow that, or ask when the
   message may ask.
7. **Order of work:** your own mistakes; then revisions from the largest to the smallest (a
   change of length before the captions are re-timed; a new headline before the text is
   re-fitted); new requests last.
8. **Change only what the notes ask.** Work on a new version (`-v2`, `-v3`: skill
   `craftcrew-basics` › Files), never over the delivered file. Everything no note mentions stays
   exactly as it was: no tidying, no second thoughts. If a change forces another (a longer
   headline pushes the button down), make the smallest one that keeps the layout whole and list
   it.
9. **Check each note against the result.** For every changed place take an `app_screenshot`, or
   the frame at that time, and compare it with the version before: is the note answered as the
   user meant it, and is everything around it still right (the safe area, the fonts, the sync
   with the sound)? A note that could not be done is not dropped: write why.
10. **The other formats.** A piece that exists in several sizes, cuts or languages gets the same
    change in each, or the log says which were left as they were.
11. **Write the round into `revisions.md`** in the session's folder (format below): add a round,
    never rewrite an earlier one.

## From a feeling to two changes

Starting pairs; choose the two that fit this piece and say where each applies.

| The note | Reading A | Reading B |
|---|---|---|
| "Make it pop" | more contrast: a larger headline on a darker or cleaner background | one strong accent: the brand's brightest color on the key element only |
| "It feels off" | the order or the pace: what comes first, how long each part stays | the look: the colors or the type do not match the brand |
| "More premium" | more empty space and fewer elements, smaller type | a restrained palette and slower, softer motion |
| "More dynamic" | faster cuts and shorter shots | more movement inside each shot (camera, type, elements) |
| "Bigger", "stronger" | the size of one element (which?) | the weight: bolder type, higher contrast |
| "Cleaner", "too busy" | remove elements (which can go?) | keep them and give them a grid and more space |
| "Something is missing" | a message or a proof (a number, a quote, the offer) | a brand element (the logo, the color, the product itself) |
| "More modern" | the type: another family or weight | the layout: more space, larger pictures, fewer boxes |
| "More fun", "too serious" | the words: a lighter line | the picture: color, illustration, motion |
| "I don't love it" | ask for one thing that works and one that does not | ask for a reference they do love, and what in it |

## `revisions.md`

```markdown
# Revisions: <piece>

Agreed: <what, for whom, which formats, in one line> (from <the first message | plan.md | concepts.md>)

## Round 2 · on `promo_9x16-v2.mp4`

| # | Note (the user's words) | Class | Change | Where | Version | Status |
|---|---|---|---|---|---|---|
| 2.1 | "the logo comes too late" | revision | the logo enters at 0:02 instead of 0:06 | 0:02–0:04 | `promo_9x16-v3.mp4` | done |
| 2.2 | "make it pop" | vague → revision | A: a larger hook line on a darker first shot (made). B: the accent color on the button only | 0:00–0:03 | `promo_9x16-v3.mp4` | assumed A |
| 2.3 | "can we have it in Spanish" | new request | a second cut with Spanish captions and voice; the length changes by 1 s | whole video | `promo_9x16_es-v1.mp4` | done |
| 2.4 | "shorter music intro" | revision | — | 0:00–0:02 | — | not done: the hook line needs the two seconds; cutting it means a new hook |

Also changed to fit: the CTA moved 40 px down for the longer headline (2.2).
Other formats: `promo_1x1-v3.mp4` got 2.1 and 2.2; `promo_16x9-v2.mp4` left as it was.
Open: 2.2 A or B; 2.4.
```

- **Round**: one message of feedback is one round, numbered from 1; the heading names the file
  the notes were given on.
- **Note**: the user's own words, in their language, never paraphrased.
- **Class**: `revision`, `new request`, or `vague → …` with what it became.
- **Change**: what was changed, in words a person can check against the file; for a vague note
  both readings and which was made.
- **Where**: the time, the page or slide, or the area of the frame.
- **Version**: the file that carries the change.
- **Status**: `done`, `assumed <which>`, `asked` (waiting for the answer) or `not done: <why>`.

## Checklist

- [ ] Every note of the message has a row, in the user's words; none merged, none dropped.
- [ ] Every row has a class; no vague note was acted on without two readings named.
- [ ] New requests are named as new work and live in their own version or file; the agreed piece
      is untouched.
- [ ] The change is in a new version; the delivered file was not written over.
- [ ] Nothing changed that no note asked for, except what is listed under "Also changed to fit".
- [ ] Every changed place was looked at after the change and compared with the version before.
- [ ] The other formats, cuts and languages got the change, or the log says they did not.
- [ ] `revisions.md` has the new round and the earlier rounds are as they were.

## At the end

The table of this round (note, class, what changed, the file), then separately: the choices you
need answered (A or B, with what each looks like), what you assumed, what was new work and what
it touched, what was not done and why, and the paths of the new versions.
