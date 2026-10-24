---
schema_version: 1
id: 395346d1-315b-4f35-9b9d-1f321d909f84
slug: skill-typography
title: Skill typography
order: 2
status: done
current_iteration: 1
unit_base: bfcd63152ece47cfa9f15254b5b76dcbb0e2d358
git_base: bfcd63152ece47cfa9f15254b5b76dcbb0e2d358
acceptance:
  - >-
    `skills/typography/SKILL.md` i `reference.md` postoje, na engleskom, sa
    ispravnim frontmatter-om i opisom koji kaže kada se koriste
  - >-
    Koraci pokrivaju uloge, izbor fonta (sa brendom i bez njega), proveru u
    svakoj aplikaciji, hijerarhiju, tekst preko snimka, titlove i proveru posle
    izvoza
  - >-
    `reference.md` ima parove po tonu (prvo verovatno instalirani fontovi),
    tabele veličina za slike i video, pravila za titlove i proveru po aplikaciji
    iz `docs/APPS.md`
  - >-
    Skill je u `BUILTIN`, a test skillova prolazi (samo CraftCrew alati, bez
    programa)
  - Rezime koji skill traži navodi fontove po fajlu i šta je zamenjeno
priority: high
tags:
  - fonts
  - skills
estimate: null
depends_on: []
checks: []
---

## Context
Kreativni skillovi CraftCrew-a (`social-formats`, `ad-variants`, `app-store-assets`,
`product-photo`, `promo-video`, `campaign-pack`, `brand-kit`, `ui-*`, `creative-review`)
fontove pominju samo kao „brand fonts“ iz `brand.json`. Nema pravila za izbor fonta, za
hijerarhiju ni za tekst u videu, a nema ni provere da je font zaista korišćen. Ovaj skill je
jedno mesto za sve to, a ostali skillovi se na njega pozivaju. Činjenice o fontovima po
aplikaciji su u `docs/APPS.md` › Fonts i › Font facts for skills. Pročitaj ih pre pisanja.
Ako ta sekcija ne postoji, prvo je potrebna jedinica „Fontovi po aplikaciji u docs/APPS.md“.

Pravila za skillove (`skills/README.md`): engleski, kratko i operativno; frontmatter `name`
(= ime foldera) i `description` (≤ 1024 znaka, šta radi i **kada se koristi**); bez skripti i
drugih programa; samo CraftCrew MCP alati (`apps_list`, `app_commands`, `app_execute`,
`app_inspect`, `app_screenshot`, `app_ui`, `app_call`, `transfer`, `workspace_info`, `narrate`,
`narration_voices`) i zvanični `<app>__…` alati. Komande su primeri koje agent prvo proverava
sa `app_commands`.

## What to do
1. Napravi `skills/typography/SKILL.md`:
   - `description`, otprilike: „Choose and check the fonts for any image, video or screen:
     roles, pairing, size hierarchy, text over footage and captions, and a check that the
     app really used the font (no silent fallback). Use it whenever you put text on an
     image, a video or a UI screen.“
   - **When:** uvek kada se na sliku, video ili ekran stavlja tekst.
   - **Steps:**
     1. Uloge: headline, subhead, body, caption/titlovi, CTA, labele i brojevi.
     2. Fontovi: iz `brand.json` ako postoji (skill `brand-kit`). Ako ne postoji, par iz
        reference prema tonu, uz zapis da je to pretpostavka.
     3. Provera u **svakoj** aplikaciji koju koristiš: komanda za listu iz reference, tačno ime
        porodice i stila u toj aplikaciji. Ako font nedostaje: dodaj ga ako aplikacija to
        podržava i korisnik je dao fajl; inače izaberi najbliži dostupan i reci to.
     4. Hijerarhija i veličine po formatu (tabela iz reference).
     5. Tekst preko slike ili snimka: kontrast, panel, obris ili senka.
     6. Titlovi.
     7. **Provera posle izvoza:** komanda za fontove koji nedostaju (gde postoji), pa
        `app_screenshot` ili kadar iz izvoza zumiran na tekst. Uporedi oblik slova sa
        očekivanim fontom (npr. „a“ i „g“ sa jednim ili dva sprata, „R“, „Q“, brojevi) i
        proveri da je isti font u svim aplikacijama kampanje.
   - **Checklist:** nema zamenskog fonta; najviše dve porodice; hijerarhija čitljiva na
     telefonu; nijedan tekst odsečen ili izvan safe zone; titlovi u istom fontu u svim delovima;
     verzalni tekst sa razmakom slova; brojevi u jednakoj širini gde se porede.
   - **At the end:** tabela „fajl → fontovi (porodica, stil, veličina) → aplikacija“ i šta je
     zamenjeno ili pretpostavljeno.
2. Napravi `skills/typography/reference.md`:
   - **Parovi po tonu** (smireno/toplo, energično/sportsko, luksuzno/elegantno, tehnički/
     moderno, razigrano/dečje, ozbiljno/finansije), po 2–3 para. Prvo fontovi koji su na
     macOS-u i u aplikacijama iz `docs/APPS.md` › Fonts (npr. SF Pro, Helvetica Neue, Avenir
     Next, Futura, Gill Sans, Georgia, Baskerville, Didot, Rockwell, Menlo), zatim poznati
     besplatni fontovi samo uz „if installed or given by the user“ (Inter, Montserrat,
     Poppins, Playfair Display, Bebas Neue…). Uz svaki par: za šta je dobar i šta izbegavati.
   - **Hijerarhija za slike** (1080×1080, 1080×1350, 1080×1920, 1200×628, App Store
     1320×2868): veličine u px za headline, subhead, body i CTA; dužina reda; prored;
     razmak slova za verzal.
   - **Hijerarhija za video** (1080×1920, 1920×1080, 1080×1080): najmanja veličina teksta,
     najviše oko 7 reči na ekranu, najmanje oko 1,5 s plus oko 0,3 s po reči, ulazak i izlazak
     teksta, debljina (Regular/Medium ili više preko snimka, nikad Light/Thin).
   - **Tekst preko snimka:** panel 60–80 % neprozirnosti, obris 2–4 px ili meka senka,
     kontrast najmanje 4.5:1 za mali tekst.
   - **Titlovi:** 1–2 reda, oko 32–42 znaka po redu, iznad donje safe zone (veze ka
     `social-formats` reference), isti font i stil u celom snimku, karaoke isticanje samo ako
     tako traži korisnik ili brend.
   - **Provera po aplikaciji:** prepis iz `docs/APPS.md` › Font facts for skills (lista,
     dodavanje, nedostaje, zamena, postavljanje fonta).
   - **Licence:** koristi samo fontove koji su instalirani ili koje je dao korisnik; nikad
     „neki sličan font sa interneta“.
3. Dodaj skill u `BUILTIN` u `crates/core/src/skills.rs` (oba fajla preko `include_str!`), kao
   ostale.
4. U `skills/README.md` nema spiska skillova; ako ga dodaš, dodaj i ovaj.

## Details
- Postojeći test u `crates/core/src/skills.rs` proverava frontmatter i da skill pominje samo
  CraftCrew alate koji postoje. Mora da prođe.
- Ne pominji programe (ffmpeg, ImageMagick, fontconfig) niti preuzimanje fontova.
- SKILL.md neka ima oko 60–90 redova, kao ostali, a detalji idu u `reference.md`.
- Pokreni samo ciljane testove (`cargo test -p craftcrew-core skills`).

## Out of scope
Izmene `brand-kit` i ostalih skillova (posebne jedinice). Automatsko uključivanje
`typography` uz druge skillove (posebna jedinica). Činjenice o aplikacijama (`docs/APPS.md`).
