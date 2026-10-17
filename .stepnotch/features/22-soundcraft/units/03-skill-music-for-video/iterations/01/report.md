---
schema_version: 1
iteration: 1
intent: initial
summary: Skill music-for-video - propratna muzika u SoundCraft-u (brief, uvoz videa, tempo i markeri na rezove, instrument trake, MIDI note, miks, bounce ~-14 LUFS, stemovi, 15/30/60 s, predaja u FilmCraft/EffectCraft) i reference.md sa 5 stilova, ritmovima drum_synth-a, zvucima subtractive_synth-a i miksom; registrovan u BUILTIN.
created_at: '2026-10-17T10:20:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Testovi NISU pokretani (želja korisnika); `every_built_in_skill_is_valid` bi trebalo da prođe (opis 1 red, ≤ 1024 znaka, fajl na koji se upućuje postoji, samo postojeći app_* alati)."
  - "Parametri komandi su iz SoundCraft koda (track.new, midi.new_clip, midi.note_add 480 tick/četvrtina, event.tempo, markers.add, mix.instrument, mix.insert, file.bounce_mix, file.bounce_stems); nije provjereno na pravoj aplikaciji, skill traži app_commands."
  - "Muzika je sintetička i kvalitet kompozicije zavisi od agenta; skill to kaže korisniku."
---

## Šta je urađeno

- `skills/music-for-video/SKILL.md`: bez loopova (sintetizovani instrumenti, korisnikovi zvukovi
  kroz `sampler`), koraci od briefa do snimanja sesije, imena fajlova, predaja, checklista (tačna
  dužina, kraj na end card-u, vrhunac na CTA-u, −14 LUFS / −1 dBTP, glas iznad muzike, nikad
  mikrofon), šta reći na kraju.
- `skills/music-for-video/reference.md`: pet stilova (bpm, tonalitet i akordi sa MIDI notama),
  ritmovi bubnja po 16 koraka sa GM notama, zvuci (pad, bas, pluck, lead, riser) kao parametri
  `subtractive_synth`-a, polazni miks (nivoi, EQ, kompresor, maximizer, glas).
- Registrovan u `BUILTIN`; red u `docs/GUIDE.md` 6.8.
