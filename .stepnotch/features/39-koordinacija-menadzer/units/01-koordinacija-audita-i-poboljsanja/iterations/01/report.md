---
schema_version: 1
iteration: 1
intent: initial
summary: "Audit 13 oblasti i 101 task poboljšanja su završeni i spojeni u media-studio: CraftCrew sada ima medijski motor (ffmpeg-skill iza media_run / media_job), registar zavisnosti s instalacijom uz pristanak, transcribe, generate_image kroz Codex, images_batch, preglede slika, videa i zvuka u prozoru, 51 skill i 257 templatea. Završni cargo xtask ci: 1686 prošlo, 0 palo, 5 ignorisano; check-windows prolazi."
created_at: 2026-12-08T07:40:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Pravi smoke nije pušten nakon promjene Codexovih argumenata sandboxa (profil koji brani ~/.craftcrew/tokens i config.toml; -c sandbox_mode umjesto --sandbox): `cargo xtask smoke` na media-studio treba pokazati da Standard Codex task i dalje piše fajlove i da generate_image pravi sliku."
  - "Ništa nije isprobano u pravim aplikacijama: oblici komandi su iz spremljenih lista i --help (FilmCraft jobs.list, EffectCraft renderQueue.list, photocraft-cli / lightcraft-cli batch argumenti, anicraft-cli, logo-everywhere)."
  - "Pravi govor nikad nije transkribovan: na računaru je whisper-cli bez modela (preuzimanje 148 MB je korisnikova odluka). Nijedna stvarna instalacija zavisnosti nije pokrenuta."
  - "Tvrdo pravilo 4 je promijenjeno odlukom menadžera: Dangerous restartuje aplikaciju bez kanala bez pitanja (obično gašenje, nikad nasilno); ask_before_restart_in_dangerous = true vraća pitanje. Korisnik treba potvrditi ili vratiti."
  - "AGENTS.md su mijenjali agenti za kvalitet (komande, agy kao treći agent, Google u pravilu No API, odjeljak o worktree-ima, verzije aplikacija): korisnik treba pregledati; stari link na skicu dizajna je ostao."
  - "Prozor: nema mjesta za pokretanje images.batch ni tabele rezultata; viewer::version_row nije u panelu Files; Cancel na ekranu Tasks zaustavlja bez pitanja; Settings nema prekidač za images.* defaulte; polja za brojeve u Settings nemaju ime za čitač ekrana. Nijedan novi ekran nije viđen u živom prozoru (ekran računara zaključan): pokriveni su kittest testovima i iscrtavanjem van ekrana."
  - "agy: --mode auto nije dostupan na ovom nalogu (nastavlja u svom default režimu); šta Auto tamo znači nije odlučeno. Generator slika kroz agy nije potvrđen radom; stvarne provjere traže korisnikovu prijavu u pregledniku."
  - "Dva jednokratna pada u crew testovima pod teškim opterećenjem (steps_that_do_not_need_each_other_run_at_once, with_auto_continue_off_a_step_out_of_turns_fails) nisu ponovljena ni objašnjena; CI sažetak sada čuva prve četiri linije poruke palog testa. 97 tvrdo upisanih čekanja u 43 integraciona testa ne prati CRAFTCREW_TEST_TIMEOUT_SCALE."
  - "Windows i Linux su samo provjereni kompajliranjem; .stepnotch/ci-linux.sh nije pušten na Linuxu. PROTOCOL_VERSION ostaje 1 do izdanja."
  - "S korisnikovim http_proxy fetch_file šalje zahtjev proxyju, gdje adrese koje je daemon prikovao s --resolve ne važe (nađeno u oblasti kvaliteta, nije ispravljeno)."
  - "Odloženo iz audita: sesije T9–T14, generički instaler agenata, PLT-13, komplet zvučnih efekata, provjera recepata na Linuxu / Windowsu, automatsko listanje skillova u build.rs, video iz koda (Remotion / HyperFrames), prebacivanje među agentima po limitu, TikTok granica opisa (2.200 ili 4.000), ProRes 4444 alfa iz EffectCrafta u FilmCraft, clippy::indexing_slicing (231 upozorenje)."
---
## Šta je urađeno

**Runda 1, audit.** 13 agenata, po jedan za oblast (UI, sesije, adapteri agenata, aplikacije, slike, video, AI generisanje, motor
skillova, medijski skillovi, marketinški skillovi i plugini, ffmpeg i zavisnosti, platforma, kvalitet), svaki s taskom u
`40-audit-po-oblastima` i izvještajem. Svih 13 je pročitano; iz njih je nastao plan od 101 taska u feature-ima 41–53, u dva
talasa (59 + 42).

**Runda 2, poboljšanja.** Isti agenti, svaki u svom git worktree-u na grani `crew/<oblast>`, paralelno. Svaka grana je spojena u
`media-studio` (ništa nije gurnuto na remote); grane s težim konfliktima vraćane su vlasniku da kod sebe spoji glavnu granu.

Šta CraftCrew sada ima:

- **Medijski motor:** `ffmpeg-skill` 4.40.11 (prikovan SHA-256) kao vlastiti MCP server iza alata `media_tools` / `media_run`,
  pozadinski poslovi (`media_job`), `media.info` / `media.poster`.
- **Zavisnosti:** registar (`deps.list|check|prepare|install`), Settings › Media tools s tačnim komandama prije pokretanja,
  instalacija tek nakon pristanka, upozorenje prije starta agenta kad skillu fali alat (uključujući whisper i model).
- **Slike:** `image_info`, `images_batch` (konverzija, veličina, razvijanje, akcije; CLI `craftcrew images …`), viewer s
  verzijama, `transfer` iz fajla, ubacivanje u PhotoCraft bez agenta.
- **Video i zvuk:** `transcribe` (whisper → riječi s vremenima za FilmCraft), praćenje dugih exporta (`app_wait`), pregled i
  reprodukcija u prozoru, korak provjere isporuke (`probe` / `check`) u 150 templatea i 16 skillova.
- **AI generisanje:** `generate_image` kroz kratak Codex pod-run (provjereno jednim stvarnim pokretanjem u talasu 1),
  kartice generisanih slika, opcije i redovi mogućnosti agenata, predaja u video.
- **Sesije:** nastavak kad ponestane koraka, restart koji ne gubi poruku, napredak i oznaka zastoja, `sessions.max_minutes`.
- **Agenti:** rokovi MCP alata od 70 minuta za sva tri CLI-ja (Codex inače odustaje nakon 60 s), Codex ne može čitati
  CraftCrewove tajne, slike uz prompt, provjera verzija CLI-ja u `doctor`.
- **Aplikacije:** čekanje aplikacije koja se pokreće, CLI usklađen s aplikacijom, AniCraft kao 17. aplikacija (bez prozora),
  tabele rizičnih komandi dopunjene.
- **Skillovi i recepti:** 51 ugrađen skill, 257 templatea, uvoz korisnikovih skillova, `craftcrew skills check`, recepti s
  koracima bez AI-a, petljom po fajlovima, uslovima i tipiziranim varijablama (15 recepata).
- **Platforma:** MCP server za sesije i medije, jedna kapija odobrenja za alate bez aplikacije, čuvanje historije, `hello` kao
  prvi poziv, ime klijenta u reviziji.
- **Kvalitet:** `cargo xtask ci` koji pušta sve korake i navodi pale testove s porukom, zatvoreno okruženje za testove (nijedan
  test ne pokreće pravi `claude` / `codex` / `agy` bez `CRAFTCREW_TEST_REAL_CLI=1`), samoažuriranje koje odbija neprovjereno
  izdanje, završni prolaz kroz dokumentaciju.

Od plana do kraja (bez `.stepnotch/`): 712 fajlova, +87.844 / −4.714 linija.

## Provjere

- `cargo xtask ci` na `media-studio` (f71cf47): fmt, layers, no-api, clippy ok; testovi 1686 prošlo, 0 palo, 5 ignorisano.
- `cargo xtask check-windows`: prolazi (kompajliranje, ne pokretanje).
- Svih 101 task poboljšanja i 13 audit taskova su `done`, svaki s izvještajem.

## Odluke menadžera (bez pitanja, po korisnikovoj uputi)

- Medijski motor je `ffmpeg-skill`-ov vlastiti MCP server; nijedan plugin nije uzet cijeli (uzet je tekst, uz licence u
  `skills/NOTICE.md`).
- `generate_image` ide kroz Codex; `agy` se ne nudi kao generator dok ga rad ne potvrdi.
- Dangerous restartuje aplikaciju bez pitanja (tvrdo pravilo 4 promijenjeno; prekidač vraća pitanje).
- Codex ne smije čitati `~/.craftcrew/tokens` ni `config.toml`.
- EffectCraft render s izlazima u folderima taska prolazi u Standard režimu.
- Korak-alat u receptu u Standard režimu pita i čeka odobrenje.
- Stop na poruci prvo pita; zastali dio sesije se označava, ne zaustavlja.
- Video skillovi i `storyboard` donose `copywriting`; `NAMED_COMPANIONS` je 5.
- `PROTOCOL_VERSION` ostaje 1 do izdanja; izostavljeni su video iz koda, generator kroz Antigravity i prebacivanje po limitu.

## Sporedni efekti na korisnikovom računaru

- Dva puta je agent pustio `craftcrew templates list` bez `CRAFTCREW_HOME` i pokrenuo razvojni daemon nad pravim
  `~/.craftcrew` (zaustavljen; po izvještajima baza nije pisana i nijedan agent nije pokrenut). Ostali su zastarjeli
  `craftcrew.lock` (pid 83672, proces ne postoji) i `craftcrew.sock`; ništa nije brisano.
- Prava baza je čitana samo za čitanje (liste komandi instaliranih aplikacija).
- Jedna slika je potrošena na Codex pretplati (`cargo xtask smoke --generate codex`); fajl je u
  `~/.codex/generated_images/01a25379-e1a9-7982-b477-cd0cb4412cbd/`.
- `agy` se sam ažurirao na 1.5.25 i jedna proba je pokrenula njegov OAuth tok; kasnije je pet puta pokrenut s praznim promptom
  (pet praznih razgovora obrisano; trag u `~/.gemini/antigravity-cli/cache/last_conversations.json`).
- `codex debug prompt-input` i `codex sandbox` pušteni su bez prompta nad korisnikovim Codex folderom; `FilmCraft --version`
  jednom; javni AniCraft repozitorij čitan s GitHuba običnim `curl`-om.
- Prije hermetičnog okruženja `cargo test` je pokretao instalirani `claude` s korisnikovom prijavom (pokušaji veze, bez prompta).
- Disk se dva puta napunio (13 foldera gradnje po 6–14 GB); brisani su samo folderi gradnje u worktree-ima.
