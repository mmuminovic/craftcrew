---
schema_version: 1
id: 8e4a63e0-6b40-4f71-911c-4a5a14cb7715
slug: narator-elevenlabs-i-edge-tts
title: Narator (ElevenLabs i Edge TTS)
order: 10
status: active
created_at: '2026-10-18T10:31:31.321Z'
goal: >-
  Odluke koje je korisnik već donio: Edge TTS ide preko WebSocket crate-a
  (tungstenite + native-tls, pravilo "no TLS crates" u ARCHITECTURE.md dobija
  izuzetak samo za ovo), glas i jezik se biraju u Podešavanjima (podrazumijevano
  po provajderu) i po sesiji u prompt baru, a agent smije izabrati glas po
  klipu. ElevenLabs ne krši pravilo "No API": ono se odnosi na Anthropic/OpenAI,
  a `xtask no-api` traži samo te hostove i imena paketa. Ključ se čuva u
  `~/.craftcrew/tokens/elevenlabs` (0600), nikad u config.toml, logu, auditu ni
  okruženju agenta, a curl ga dobija preko stdin-a (`-K -`), ne kao argument
  (vidljiv u `ps`). Stvari koje nisam provjerio na pravim servisima i koje
  izvršilac treba potvrditi tek u ručnom smoke-u: (1) Edge protokol (Sec-MS-GEC
  token, verzija klijenta, zaglavlja) je nezvaničan i prepisan iz onoga što radi
  Python `edge-tts`; Microsoft ga može promijeniti, pa su URL i verzija klijenta
  u konfiguraciji. (2) Prihvata li Edge PCM/RIFF izlaz ne znam, pa plan traži
  MP3 i pretvara ga u WAV sistemskim `afconvert`-om (bez njega ostaje .mp3). (3)
  ElevenLabs `pcm_24000` uz `/with-timestamps` pretpostavljam da radi na svim
  planovima; ako ne radi, isti put kao Edge (mp3 + afconvert). (4) Koje
  ElevenLabs modele i jezike ima nalog, plan ne zakucava: čita ih iz
  `/v1/models`. Svjesno sam izostavio odobravanje potrošnje ElevenLabs kredita
  kroz approvals: umjesto toga postoji gornja granica znakova po pozivu, svaki
  poziv ide u audit, a Podešavanja pokazuju preostale znakove. Ako želiš da
  `standard` režim pita prije skupljeg poziva, to je mala dopuna jedinice 5. SRT
  iz vremena riječi je dodatak koji nisi tražio, ali je jeftin (oba servisa
  vraćaju vremena) i promo-video ga odmah koristi za titlove. Po dogovoru u ovom
  repou izvršilac piše testove, ali ih ne pokreće (fmt i clippy smiju).
---

Odluke koje je korisnik već donio: Edge TTS ide preko WebSocket crate-a (tungstenite + native-tls, pravilo "no TLS crates" u ARCHITECTURE.md dobija izuzetak samo za ovo), glas i jezik se biraju u Podešavanjima (podrazumijevano po provajderu) i po sesiji u prompt baru, a agent smije izabrati glas po klipu. ElevenLabs ne krši pravilo "No API": ono se odnosi na Anthropic/OpenAI, a `xtask no-api` traži samo te hostove i imena paketa. Ključ se čuva u `~/.craftcrew/tokens/elevenlabs` (0600), nikad u config.toml, logu, auditu ni okruženju agenta, a curl ga dobija preko stdin-a (`-K -`), ne kao argument (vidljiv u `ps`). Stvari koje nisam provjerio na pravim servisima i koje izvršilac treba potvrditi tek u ručnom smoke-u: (1) Edge protokol (Sec-MS-GEC token, verzija klijenta, zaglavlja) je nezvaničan i prepisan iz onoga što radi Python `edge-tts`; Microsoft ga može promijeniti, pa su URL i verzija klijenta u konfiguraciji. (2) Prihvata li Edge PCM/RIFF izlaz ne znam, pa plan traži MP3 i pretvara ga u WAV sistemskim `afconvert`-om (bez njega ostaje .mp3). (3) ElevenLabs `pcm_24000` uz `/with-timestamps` pretpostavljam da radi na svim planovima; ako ne radi, isti put kao Edge (mp3 + afconvert). (4) Koje ElevenLabs modele i jezike ima nalog, plan ne zakucava: čita ih iz `/v1/models`. Svjesno sam izostavio odobravanje potrošnje ElevenLabs kredita kroz approvals: umjesto toga postoji gornja granica znakova po pozivu, svaki poziv ide u audit, a Podešavanja pokazuju preostale znakove. Ako želiš da `standard` režim pita prije skupljeg poziva, to je mala dopuna jedinice 5. SRT iz vremena riječi je dodatak koji nisi tražio, ali je jeftin (oba servisa vraćaju vremena) i promo-video ga odmah koristi za titlove. Po dogovoru u ovom repou izvršilac piše testove, ali ih ne pokreće (fmt i clippy smiju).
