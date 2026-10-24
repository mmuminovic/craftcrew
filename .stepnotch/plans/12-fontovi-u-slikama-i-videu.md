---
schema_version: 1
id: 90bd913e-6a51-4e18-ac96-71d954c7499b
slug: fontovi-u-slikama-i-videu
title: Fontovi u slikama i videu
order: 12
status: active
created_at: '2026-10-24T18:44:54.218Z'
goal: >-
  Danas skillovi fontove pominju samo kao „brand fonts“ iz `brand.json`. Bez
  brenda nema pravila i agent ostavlja podrazumevani font aplikacije. Font se
  proverava jednom (`brand-kit`, `app_commands "font"`), iako svaka aplikacija
  ima svoju listu i svoj Fonts folder. Zamenski font posle izvoza niko ne
  primećuje, a tipografija za video (tekst preko snimka, titlovi) ne postoji.
  Aplikacije za ovo već imaju alate: VectorCraft
  `text.fontList`/`missingFonts`/`replaceFont`/ `addFontFiles`/`fitHeadline`,
  DesignCraft `font.list`/`font.replace` i `documentFonts` iz `file.open`,
  EffectCraft `text.fonts`/`fontFeatures`, FilmCraft `text.captions.style.font`,
  FigCraft `--no-system-fonts`. Redosled: prvo činjenice o fontovima po
  aplikaciji u `docs/APPS.md`, jer se ostale jedinice na njih pozivaju; zatim
  skill `typography`; zatim izmene postojećih skillova. Šta nisam proverio: (1)
  za PhotoCraft i FigCraft nisam našao komande za fontove, pa to utvrđuje prva
  jedinica; ako ih nema, skillovi tamo tekst ne prave ili ga prave u drugoj
  aplikaciji. (2) Agenti ne smeju da preuzimaju fajlove ni da pokreću programe,
  pa parovi fontova u `typography` moraju da budu od fontova koji su verovatno
  instalirani (macOS sistemski i fontovi koje aplikacije donose). Google fontove
  skill predlaže samo „ako su instalirani ili ih korisnik da“. (3) Brojeve za
  veličine i titlove sam dao kao polazište, a autor skilla ih uskladi sa
  `social-formats/reference.md`. (4) Jedinica „typography ide uz vizuelne
  skillove“ je jedina promena koda (`crates/core/src/skills.rs`). Bez nje,
  sesija sa izabranim `promo-video` a bez `typography` dobija uputstvo koje
  pokazuje na skill koji agent nema. Ako je ne želiš, vizuelni skillovi moraju
  sami da nose ceo korak provere fonta, što u nacrtu ionako i rade, ukratko.
---

Danas skillovi fontove pominju samo kao „brand fonts“ iz `brand.json`. Bez brenda nema pravila i agent ostavlja podrazumevani font aplikacije. Font se proverava jednom (`brand-kit`, `app_commands "font"`), iako svaka aplikacija ima svoju listu i svoj Fonts folder. Zamenski font posle izvoza niko ne primećuje, a tipografija za video (tekst preko snimka, titlovi) ne postoji. Aplikacije za ovo već imaju alate: VectorCraft `text.fontList`/`missingFonts`/`replaceFont`/ `addFontFiles`/`fitHeadline`, DesignCraft `font.list`/`font.replace` i `documentFonts` iz `file.open`, EffectCraft `text.fonts`/`fontFeatures`, FilmCraft `text.captions.style.font`, FigCraft `--no-system-fonts`. Redosled: prvo činjenice o fontovima po aplikaciji u `docs/APPS.md`, jer se ostale jedinice na njih pozivaju; zatim skill `typography`; zatim izmene postojećih skillova. Šta nisam proverio: (1) za PhotoCraft i FigCraft nisam našao komande za fontove, pa to utvrđuje prva jedinica; ako ih nema, skillovi tamo tekst ne prave ili ga prave u drugoj aplikaciji. (2) Agenti ne smeju da preuzimaju fajlove ni da pokreću programe, pa parovi fontova u `typography` moraju da budu od fontova koji su verovatno instalirani (macOS sistemski i fontovi koje aplikacije donose). Google fontove skill predlaže samo „ako su instalirani ili ih korisnik da“. (3) Brojeve za veličine i titlove sam dao kao polazište, a autor skilla ih uskladi sa `social-formats/reference.md`. (4) Jedinica „typography ide uz vizuelne skillove“ je jedina promena koda (`crates/core/src/skills.rs`). Bez nje, sesija sa izabranim `promo-video` a bez `typography` dobija uputstvo koje pokazuje na skill koji agent nema. Ako je ne želiš, vizuelni skillovi moraju sami da nose ceo korak provere fonta, što u nacrtu ionako i rade, ukratko.
