---
schema_version: 1
id: bc02b76e-a04d-4637-beca-e7b6f3298f76
slug: promo-video-sa-muzikom
title: 'promo-video: muzika iz SoundCraft-a'
order: 4
status: done
current_iteration: 1
unit_base: 45b17b9754fe8124b355eb78bbb925227189dc3c
git_base: 45b17b9754fe8124b355eb78bbb925227189dc3c
acceptance:
  - >-
    `skills/promo-video/SKILL.md`: kad u materijalu nema muzike (ili je korisnik
    traži), napraviti je skillom `music-for-video` u SoundCraft-u prije završnog
    miksa; WAV ispod videa u FilmCraft-u (`file.import`, `timeline.place`) ili
    EffectCraft-u; dužina muzike = dužina verzije
  - >-
    Checklista `promo-video` dopunjena: muzika završava na end card-u, glas
    iznad muzike (ducking), −14 LUFS za cijeli video
  - '`docs/GUIDE.md` 6.8 red za `promo-video` pominje SoundCraft'
priority: normal
tags:
  - soundcraft
  - skills
estimate: null
depends_on:
  - 81f1449c-059d-4aa2-9a91-a6c400adcc1e
checks:
  - bash .stepnotch/ci-linux.sh skip
---

## Context
`promo-video` (skills/promo-video/SKILL.md) danas pretpostavlja da muzika postoji u materijalu.
Sa SoundCraft-om i skillom `music-for-video` agent je može napraviti.

## What to do
Dopuniti `skills/promo-video/SKILL.md` i GUIDE prema acceptance.

## Details
- Pravila iz `AGENTS.md` (kod ArtCraft aplikacija se ne mijenja; nema API-ja; bez `unwrap`/`panic!`
  u isporučenom kodu; sve na engleskom).
- Po želji korisnika: **testovi se ne pokreću** (provjera je `bash .stepnotch/ci-linux.sh skip`);
  napisati/ažurirati testove gdje treba, ali ih ne pokretati. Smije se `cargo check` za greške
  kompajliranja.
- Grana `skills-marketing`; commit, bez pusha.

## Out of scope
Sam skill `music-for-video` (unit 3).
