---
schema_version: 1
iteration: 1
intent: initial
summary: "Pokretanje recepta se u aplikaciji prati uživo. Na ekranu Recepti je graf koraka nacrtan preko egui::Painter-a, u slojevima po needs. Svaki čvor prikazuje aplikacije, šta korak radi, agenta i režim (crveni okvir za Dangerously skip permissions), a stanje je u boji i menja se sa push-om RecipeStep. Klik na čvor otvara bočni panel sa detaljima i dugmetom „Otvori zadatak …“. Kod „bolji od dva“ ispod grafa je odluka sudije sa „Izaberi A“ / „Izaberi B“ (recipes.pick). Daemon uz pokretanje šalje i plan koraka (needs, šta rade, režim). Pokriveno egui_kittest testovima, a --demo snimci su pregledani."
created_at: 2026-10-13T18:10:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Klik na čvor bira korak: bočni panel prikazuje detalje i dugme „Otvori zadatak <id>“ za svaki zadatak koraka. Dvoklik odmah otvara prvi zadatak. Na zadatak se, dakle, prelazi preko panela, a ne jednim klikom na čvor."
  - "`RecipeRunInfo` je dobio `plan` (`RecipeStepPlan`: needs, aplikacije kako su napisane, kratak opis, režim i njegov izvor, agent, headless). Daemon ga računa iz izvora sačuvanog uz pokretanje, pri `recipes.get` i `recipes.run`. Režim se računa kao pri pokretanju (izbor za pokretanje, pa korak ili recept, pa podrazumevani za aplikacije). Za `foreach` korak važe samo aplikacije koje su napisane imenom."
  - "Čitanje odluke sudije prebačeno je u `orkestar-proto` (`RecipeVerdict::parse`), pa ga koriste i CLI i UI."
  - "Dok se pokretanje prati, zauzima celu širinu ekrana: lista recepata se ne vidi, a vraća se dugmetom „← Recepti“. U levoj koloni liste dodata su „Pokretanja“ (poslednjih 8 iz `recipes.runs`), odakle se svako otvara. Uz to postoje i „Otkaži“ (`recipes.cancel`) i „Nastavi“ (`recipes.resume`)."
  - "Ako graf ne staje pored bočnog panela (npr. RAW do PDF-a ima 6 slojeva), panel ide ispod grafa. Kod veoma dugih recepata graf se pomera vodoravno. Dugi tekstovi u čvoru se seku sa „…“, a ceo tekst je u tooltip-u i u panelu. „Dangerously skip permissions“ je u uskom čvoru isečen, ali okvir i tekst su crveni."
  - "Pokretanje sa pravim daemon-om i pravim aplikacijama u aplikaciji nije gledano. Pregledani su snimci `orkestar --demo` (primer pokretanja „RAW do PDF-a“ u toku i završenog „Bolji od dva“) i kittest testovi sa lažnim daemon-om."
---

# Uživo prikaz recepta

## Šta je urađeno

**Graf pokretanja** (`crates/ui-egui/src/recipe_run.rs`), kriterijum 1
- Raspored:
  - koraci su u slojevima: bez `needs` u prvoj koloni, inače jedna posle poslednjeg koraka koji čekaju;
  - korak bez `needs` se pomera odmah ispred prvog koraka koji ga čeka. Tako `nov-dokument` stoji pored `retus`, a ne na početku, i ivice se ne seku preko grafa;
  - kolona je vertikalno centrirana, a širina čvora se prilagođava prostoru (136–196 px).
- Crtanje je sopstveno, preko `egui::Painter`-a:
  - ivice su kubne Bezier krive sa strelicom; zelene su kad je prethodni korak gotov;
  - čvor ima id i stanje (u boji stanja), aplikacije (prenos kao „PhotoCraft → DesignCraft“), šta radi, agenta (u boji Claude-a/Codex-a ili „bez AI“) i režim;
  - stanje je i traka sa leve strane čvora: čeka (sivo), radi (plavo, pulsira), čeka odobrenje (žuto), gotovo (zeleno), neuspeh (crveno), preskočen ili otkazan (linija);
  - korak u „Dangerously skip permissions“ ima crveni okvir od 2 px i crven tekst režima.
- Uživo: push `RecipeStep` menja korak, a push `Recipe` stanje pokretanja (zaglavlje, lista pokretanja).
- Svaki čvor je dugme za pristupačnost („Korak <id>“). Klik bira korak, a dvoklik otvara njegov prvi zadatak.
- Bočni panel izabranog koraka: vrsta, aplikacije, šta radi, režim sa izvorom, agent, „Posle“, trajanje, greška, izlaz, fajlovi i „Otvori zadatak <id>“ za svaki zadatak (vodi na ekran Zadaci).
- Ekran Recepti:
  - u listi su „Pokretanja“, odakle se svako otvara;
  - „Pokreni“ odmah otvara graf tog pokretanja;
  - zaglavlje ima „← Recepti“, ime, id, stanje, „Otkaži“ i „Nastavi“.

**Odluka sudije** (kriterijum 2)
- Kad gotov korak u izlazu ima `{"winner", "reasons"}` (`RecipeVerdict::parse`), ispod grafa je panel „ODLUKA SUDIJE · korak <id>“ sa tekstom „Sudija predlaže: B“ i razlozima.
- Panel ima dugme „Izaberi <korak>“ za svaki korak koji je sudija poredio (njegov `needs`). Kod `bolji-od-dva` to su „Izaberi A“ i „Izaberi B“. Predlog sudije je istaknut.
- Dugme poziva `recipes.pick` i prikazuje „Rezultat se otvara u <aplikaciji>.“ sa „Otvori zadatak“.

**Daemon i proto**
- `RecipeRunInfo.plan: Vec<RecipeStepPlan>` daju `recipes.get` i `recipes.run`. Ostalo je u follow_ups.
- `RecipeVerdict` je u proto, a CLI `verdict()` ga koristi.

**Demo:** `orkestar --demo` ima dva pokretanja u listi:
- „RAW do PDF-a“ u toku: razvij i nov-dokument su gotovi, retus radi u opasnom režimu, ostali čekaju;
- „Bolji od dva“ završen, sa odlukom sudije.

**Dokumentacija:** `docs/ARHITEKTURA.md`.

## Testovi i snimci (kriterijum 3)

- `crates/ui-egui/tests/recipe_run.rs` (egui_kittest, lažni daemon; boje se čitaju iz nacrtanih oblika, `Harness::output().shapes`):
  - `a_run_drawn_in_layers_and_live`:
    - slojevi (razvij < retus < slozi, `nova` u koloni retuša);
    - crveni okvir samo na opasnom koraku;
    - stanja se menjaju posle push-a (čeka = sivo → gotovo = zeleno, neuspeh = crveno);
    - neuspelo pokretanje ima „Nastavi“, a ne „Otkaži“;
    - klik na čvor daje panel sa režimom, opisom i greškom, a „Otvori zadatak t3“ vodi na Zadatke;
    - „← Recepti“ zatvara prikaz.
  - `the_judges_decision_and_the_pick`: graf a, b → sudija, odluka i razlozi, „Izaberi B“ šalje `recipes.pick {id, step: "b"}`, poruka, „Otvori zadatak“.
- `crates/ui-egui/tests/recipes_screen.rs`: posle „Pokreni“ se otvara prikaz pokretanja.
- `apps/ork/tests/recipes.rs::the_recipes_screen_methods`: `plan` u `recipes.run` i `recipes.get` (needs, opis, režim „korak recepta“ za opasan korak).
- Snimci `orkestar --demo --control 7990` su pregledani:
  - „RAW do PDF-a“: tok LightCraft → PhotoCraft → DesignCraft, crveni okvir na `retus`, panel ispod grafa;
  - „Bolji od dva“: graf, panel pored njega, odluka sudije sa „Izaberi A“ / „Izaberi B“.

## Kriterijumi

1. **Ispunjeno.** Graf je nacrtan preko `egui::Painter`-a u slojevima, boje stanja se menjaju uživo, a sa koraka se preko panela (ili dvoklikom) ide na njegov zadatak.
2. **Ispunjeno.** Za „bolji od dva“ postoji panel sa odlukom sudije i dugmadima „Izaberi A“ / „Izaberi B“.
3. **Ispunjeno.** egui_kittest testovi prolaze, a snimci su pregledani.

## Provera

`cargo xtask ci` prolazi.
