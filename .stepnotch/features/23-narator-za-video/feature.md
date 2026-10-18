---
schema_version: 1
id: 044e9c39-2666-47a9-825e-4614296d1a4e
slug: narator-za-video
title: Narator za video
order: 23
status: in_progress
plan: 10-narator-elevenlabs-i-edge-tts
---

CraftCrew dobija naratora: agent napiše tekst, CraftCrew ga izgovori preko ElevenLabs-a (plaćeno, API ključ u Podešavanjima) ili Microsoft Edge TTS-a (besplatno, nezvanični endpoint) i zapiše WAV (i SRT sa vremenima) u folder taska ili sesije. Agent ga onda stavi na audio traku u FilmCraft-u (`file.import` + `timeline.place` sa `audioTrack`) ili u kompoziciju EffectCraft-a, i stiša muziku ispod glasa. Glas i jezik se biraju po provajderu u Podešavanjima, po sesiji u prompt baru, a agent može izabrati drugi glas za pojedini klip. Novi crate `craftcrew-tts` (L1), metode daemona `tts.*`, CLI `craftcrew tts`, alati huba `narrate` i `narration_voices`, sekcija "Narrator" u Podešavanjima, izbor u prompt baru i skill `voice-over`. Testovi koriste lažne HTTP/WS servere iz `craftcrew-testkit`, nikad prave servise.
