---
name: Local service with real before/after results (20 s)
category: AI commercial
description: Local services (upholstery cleaning, car detailing, repairs, salons) where the result is the proof and must be real; AI only stages the opening problem, every before/after is your own consented photo.
skills: ai-commercial, storyboard, video-prompts, voice-over, music-for-video, social-formats
plan_first: false
---
Make a 20 s AI commercial (skill ai-commercial) for {{BRAND}}, a deep upholstery cleaning service in {{CITY}}. Angle: problem→product. RULE: every "before" and "after" is a REAL photo or clip from our actual job (with the client's consent to publish), never generated or retouched. Only the opening problem (juice spilled on a sofa), the atmosphere and the hands of a fictional person are generated; every generated shot is clearly a situation, not a result.

=== MATERIAL ({{MATERIAL_FOLDER}}) ===

- `posao/` prije-01.jpg + poslije-01.jpg (same angle!), prije-02 / poslije-02, snimak-masina.mp4 (our team at work, with consent)
- `brand/` logo, colors · `facts.md`: services, price from {{PRICE}}, service area {{SERVICE_AREA}}, phone {{PHONE}}, CTA "{{CTA}}", client consents (yes/no per photo)

No before/after pair from the same angle? Then there is no comparison: only "after" photos and footage of the work.

=== LOOK BIBLE (generated shots) ===

An ordinary family living room, a light grey fabric sofa, daylight from a window on the right, honest colors, a slightly "phone-like" realistic look so it sits with the real photos. The grade of every shot matched to the real "after" photo. Never: text, logos, a perfect "catalog" interior.

=== SHOT LIST 20 s (total = 20.0 s) ===

- 1) 0.0–2.0 G close-up: a glass of juice tips and the juice is already running over the rim onto the sofa (hook). Super: "{{HOOK_SUPER}}". VO1 at 0.2 s.
- 2) 2.0–4.0 G medium: the hands of a fictional person dab the stain with a paper tissue (one action).
- 3) 4.0–7.0 R the real photo "prije-01" (before), push-in 100→106 %.
- 4) 7.0–10.0 R footage of our machine at work ({{IN}} → {{OUT}}), never sped up beyond 1.5x.
- 5) 10.0–13.0 R SIGNATURE: "prije-01" → "poslije-01" (before → after), same angle, a left-to-right wipe over 0.8 s; label "Real result, {{CITY}}, {{MONTH}}".
- 6) 13.0–15.0 R "poslije-02" (after) Ken Burns.
- 7) 15.0–17.5 price and service area as kinetic text: "from {{PRICE}} · {{SERVICE_AREA}}".
- 8) 17.5–20.0 end card: logo, "{{CTA}}", {{PHONE}}.

(G generated, R real.)

=== NARRATION (~40 words) ===

A friendly local voice. VO1 "It's happened to everyone." · VO2 (4.0–10.0) "{{BRAND}} comes to you and {{WHAT_WE_DO}}." · VO3 (10.0–15.0) "This is our real work, from {{CITY}}." · VO4 (15.0–19.5) "From {{PRICE}}. Call {{PHONE_SPOKEN}}."

=== SOUND, DELIVERY, CHECK ===

Music: upbeat acoustic at 104 BPM, ducked. SFX: the glass (1), the machine (4), a "swish" on the wipe (5).
ciscenje_commercial_20s_1080x1920.mp4, _1080x1350.mp4; poster; prompts.md; commercial.md (G/R table and consents).
Check: not a single result generated or touched up; before/after from the same angle and the same exposure; all prices and areas from facts.md; the phone number legible for ≥ 2 s; in the summary, the AI label for shots 1–2.

### AI generator prompt

*Key frame, shot 1 (hook):*

```text
Scene: {{LOOK_BIBLE}}. Reference: Image 1 = real "after" photo of our work, for color, light and realism only.
Close-up of the seat cushion of a light gray fabric sofa in an ordinary family living room, a glass of orange juice tipped over at the edge, juice already running down its rim onto the fabric and spreading into a small dark patch, daylight from a window on the right, honest everyday colors, slightly phone-like realism, vertical 9:16. No people, no text or logos anywhere, no reflections in the glass beyond soft highlights.
```

*Motion, shot 1 (2 s):*

```text
The juice keeps running from the tipped glass and the dark patch spreads slowly across the fabric; a last drop falls from the rim. Camera: handheld feel, one small push-in. Natural, real-time pace. Audio: a soft splash and trickle on fabric, quiet living room tone, no music, no speech. No on-screen text, subtitles, captions, logo or watermark.
```

## Going further

- Shoot the "before" and "after" on a phone from the same spot and the same height: that is the whole commercial.
- Ask the client for written consent to publish photos of their home; record it in facts.md.
- For car detailing or a salon: the same pattern, only the opening problem is generated.
