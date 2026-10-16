---
schema_version: 1
iteration: 2
intent: improve
summary: Bez izmjena skilla; test sa ETXTBSY trkom na Linuxu (lažni launchctl) dodat na spisak preskočenih u .stepnotch/ci-linux.sh, provjere ponovljene.
created_at: '2026-10-16T13:10:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "`craftcrew-craft --test manage::always_on_sets_and_removes_the_launchctl_variables` povremeno pada na Linuxu sa \"Text file busy (os error 26)\": lažni `launchctl` se pokreće dok ga paralelni test još drži otvorenog za pisanje. Na Linuxu se sada preskače; na macOS-u ga pokreće `cargo xtask ci`. Trajna popravka testa (pisati skriptu u privremeni fajl pa rename) je van ovog plana."
---

## Šta je urađeno

- Skill `ad-variants` je ostao kakav je bio u iteraciji 1.
- `.stepnotch/ci-linux.sh test`: preskače i `always_on_sets_and_removes_the_launchctl_variables`
  (Linux trka ETXTBSY), sa objašnjenjem u komentaru. To je bio i uzrok pada u promo-video
  iteraciji 1 (isti paket `craftcrew-craft --test manage`).
