---
schema_version: 1
id: 0f52787a-f005-4ff8-b52f-5ef686b95181
slug: fontovi-u-skillovima-za-slike
title: Fontovi u skillovima za slike
order: 2
status: done
current_iteration: 1
unit_base: 38d4ab9a5347e58ddeb96c99572f15b0c2561cf4
git_base: 38d4ab9a5347e58ddeb96c99572f15b0c2561cf4
acceptance:
  - >-
    Svih pet skillova ima korak Fonts koji upućuje na `typography` i proverava
    font u aplikaciji u kojoj se radi
  - Svih pet proverava zamenski font posle izvoza i to ima u checklisti
  - Rezime svakog skilla navodi fontove po fajlu
  - '`campaign-pack` traži iste fontove u svim formatima i aplikacijama'
  - >-
    Brojevi za veličine nisu na dva mesta (veza ka `typography` reference); test
    skillova prolazi
priority: normal
tags:
  - fonts
  - skills
estimate: null
depends_on: []
checks: []
---

## Context
Skillovi `social-formats`, `ad-variants`, `app-store-assets`, `product-photo` i
`campaign-pack` (`skills/<ime>/SKILL.md`, neki i sa `reference.md`) prave tekst na slikama u
VectorCraftu, FigCraftu, DesignCraftu ili PhotoCraftu. Danas samo kažu „brand fonts“ ili
„in the brand's heading font“. Ne proveravaju da li font postoji u aplikaciji u kojoj rade, ne
proveravaju zamenski font posle izvoza i ne prijavljuju koji su fontovi korišćeni. Pravila su
u skillu `typography` (uloge, parovi, tabela veličina, provera posle izvoza), komande po
aplikaciji su u `docs/APPS.md` › Fonts, a fontovi brenda su u `brand.json` → `fonts.<role>`,
sa tačnim imenom po aplikaciji u `fonts.<role>.apps.<app>`.

## What to do
U svakom od pet skillova:
1. Dodaj korak **Fonts** pre prvog teksta: „Follow the skill `typography`: fonts from
   `brand.json` (the name in `fonts.<role>.apps.<app>`), else a pair from its reference;
   check the font in this app with the list command from `docs/APPS.md` › Fonts.“ Napiši
   jednu ili dve rečenice konkretne za taj skill, npr.:
   - `app-store-assets`: headline je u `fonts.heading`, a brojevi i ocene u brojevima jednake
     širine ako ih font ima;
   - `ad-variants`: font je isti u svim varijantama, osim ako je font upravo ono što se
     testira.
2. U korak provere (svi imaju „look at each one“ / `app_screenshot`) dodaj proveru fontova:
   komanda za fontove koji nedostaju (VectorCraft `text.missingFonts`) ili lista fontova
   dokumenta, pa zumiran screenshot teksta. Zamenski font je greška koja se ispravlja pre
   predaje.
3. U checklistu dodaj: „- [ ] No fallback font: every text is in the planned font (checked
   in the app and on the export).“ i „- [ ] Type hierarchy readable at phone size (sizes
   from `typography`).“ Postojeća pravila za veličinu (`social-formats`: najmanje oko 42 px)
   uskladi sa tabelom iz `typography` reference ili ih zameni vezom ka njoj, da brojevi ne
   budu na dva mesta.
4. U **At the end** / rezime dodaj spisak fontova po fajlu (porodica, stil) i šta je zamenjeno.
5. `campaign-pack` dobija pravilo da se fontovi biraju jednom za celu kampanju (`brand.json`)
   i da su isti u svim formatima i aplikacijama.

## Details
- Pravila iz `skills/README.md`: engleski, kratko, bez programa, samo CraftCrew MCP alati,
  komande prvo proveriti sa `app_commands`.
- Ne kopiraj pravila iz `typography` u svaki skill. Upućuj na njega, a ovde drži samo ono što
  je posebno za taj skill. Skillovi treba da ostanu otprilike iste dužine (+5–12 redova).
- Test skillova (`cargo test -p craftcrew-core skills`) mora da prođe.

## Out of scope
`brand-kit`, `promo-video` i titlovi (video jedinica), `ui-*` skillovi, `creative-review`.
