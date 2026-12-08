---
name: A story told in messages (15–30 s, vertical)
category: Explainers & demos
description: A short story told as a chat on a phone screen: the user's own lines arriving as message bubbles with a typing pause before each, paced so every message can be read, ending on a closing card. A plain, unbranded chat design built in EffectCraft for vertical platforms, with quiet message sounds, clearly a dramatization and never shown as a real conversation.
skills: motion-direction, typography, social-formats, music-for-video
plan_first: false
---
Tell `{{STORY}}` as a conversation in messages between `{{SENDER_A}}` and `{{SENDER_B}}`, `{{TARGET_LENGTH}}` long at 1080 × 1920, built in EffectCraft. Use motion-direction for how the messages arrive, typography for the type and its sizes, social-formats for the safe area and music-for-video for the sounds. The lines are the user's; the conversation is a dramatization and is labelled so where the platform or the subject requires it.

## Inputs

- `{{STORY}}` — what the conversation is about and how it ends (required).
- `{{MESSAGES}}` — the lines in order, each with who sends it, exactly as written (required: no line is invented; a line may be split in two or shortened only where the user allows it).
- `{{SENDER_A}}`, `{{SENDER_B}}` — how the two are named on screen (default: no names, the two sides alone).
- `{{BRAND}}`, `{{PRODUCT}}` — whose story it is, for the closing card (optional).
- `{{CTA}}` — the closing card's line (optional; default: the brand's name alone).
- `{{TARGET_LENGTH}}` — 15 to 30 seconds (default: computed from the messages' reading times).
- `{{PLATFORM}}` — where it runs (default: Reels, Shorts and TikTok in one file).
- `{{LANGUAGE}}` — of the messages (default: as written).
- `{{BODY_FONT}}`, `{{PRIMARY_COLOR}}`, `{{ACCENT_COLOR}}` — from `brand/` (default: a plain system-style sans-serif, a neutral bubble and one accent bubble).
- `{{SLUG}}` — the short name every file starts with (default: from the brand or the story).
- Material in `{{MATERIAL_FOLDER}}`: `brand/` (logo, fonts, colors), `pictures/` (a picture sent inside the conversation, optional), `consent.txt` (when the lines are a real person's words: their agreement and how they may be named).

## Deliverables

1. `messages.md` — the table: number, sender, the line, its words, typing pause, arrival time, reading time; the total length.
2. `{{SLUG}}_messages_<length>s_1080x1920.mp4`, a half-size draft and a poster frame.
3. The saved EffectCraft project, with one text layer per message.
4. `review.md` — the checks below; `handoff.md` — the label the platform needs for a dramatized or sponsored conversation, and what the user must confirm (consent, any claim in the lines).

## Work plan

1. Write `messages.md` from `{{MESSAGES}}`: at most 12 words a bubble (split a longer line at a phrase when allowed), the typing pause and the reading time per message, the running total. If the total is over 30 s, list which lines could go and stop for the answer.
2. Design the chat as a still at the moment the most bubbles are on screen: a plain header, two bubble styles, the type size, all inside the safe area.
3. Build in EffectCraft: one layer per bubble; each arrives from its sender's side after its typing dots; the thread scrolls up as a whole when the next bubble needs room.
4. The closing card: the thread dims or slides away and the brand's line lands.
5. Sound: one quiet sound for sending and one for receiving, each on its bubble's frame; no music unless the tone asks for a low bed.
6. Render a half-size draft and a frame at each bubble's arrival and at the end of its reading time; fix; render the final; write `review.md` and `handoff.md`.

## Craft rules

- The chat design is plain and its own: no messaging app's interface, colors, icons, name or sounds are copied.
- A typing indicator runs 0.6–1.2 s before a reply, longer before the line the story turns on; never before every single bubble of a run by the same sender.
- A bubble arrives in 6–8 frames with a small rise from its sender's side and then does not move, except with the thread's scroll.
- Each bubble stays readable for words ÷ 3 + 0.5 s, at least 1.2 s, before the next arrives; the last line before the closing card rests longest.
- The text is at least 44 px at 1080 × 1920; the newest bubble sits in the middle band of the frame, clear of the platform's buttons and captions area.
- The turn of the story (the surprise, the answer, the result) comes in the last third; the closing card is at most 2.5 s.
- Fictional senders are never presented as real customers, experts or public figures; a real person's words need `consent.txt`. No invented results, prices or reviews in a bubble.

## Checks

- `messages.md` read against `{{MESSAGES}}`: every line is the user's, in order, letter for letter (splits marked).
- A frame at each bubble's arrival and at the end of its reading time: the whole bubble is inside the safe area, the text at least 44 px, no bubble cut by the header or the frame.
- The times in `messages.md` add up to the measured length; each bubble's time on screen before the next is at least its reading time.
- Each sound's frame equals its bubble's arrival frame.
- The design compared with the brief: no other company's interface, logo or name anywhere.
- The final measured: 1080 × 1920, the planned frame rate, about −14 LUFS when there is sound, true peak at most −1 dBTP; the missing-fonts check is empty.
- Every exported video read with CraftCrew's media tools, the readings in `review.md`: `media_run` with the tool `probe` (frame size, frame rate, length, codecs) and with the tool `check` (`platform`: where the file goes, or `custom` with this brief's own `lufs`, `tp` and `aspect`; `content: true`), which reads the loudness and the true peak and finds black, frozen and silent stretches. A FAIL is fixed and the file checked again; a WARN is fixed or explained. Without the media tools installed, `review.md` says the file was not measured, never a guessed number.
