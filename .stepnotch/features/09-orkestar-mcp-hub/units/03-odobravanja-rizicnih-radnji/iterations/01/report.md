---
schema_version: 1
iteration: 1
intent: initial
summary: Odobravanja — hub poziv čeka odluku (Condvar) ili approval_timeout_s, WaitingApproval, push Approval, approvals.list/decide, „uvek za ovaj zadatak“, audit svake odluke; ork approvals [--all|--watch] i ork approve; pitanje u terminalu; odobreno ponovno pokretanje aplikacije bez kanala
created_at: 2026-10-12T16:34:29Z
criteria_met: [1, 2, 4]
follow_ups:
  - "Kriterijum 3 je ispunjen osim samog ork run, koji još ne postoji (unit 10/02 „Komanda ork run“). Pitanje u terminalu („VectorCraft želi: zatvori dokument bez čuvanja (`file.close`). Dozvoli? [d/n/u]“) je u approval_prompt::watch(client, Some(task)) i sada radi kroz ork approvals --watch (testirano u pravom pseudo-terminalu preko script). ork run treba samo da pozove watch za svoje zadatke kad je stdin terminal. ork approvals i ork approve <id> [--deny|--always] rade."
  - "Rok za MCP alate kod agenata: poziv koji čeka odobrenje traje do approval_timeout_s (podrazumevano 300 s). Agent CLI-jevi imaju sopstveni rok za MCP poziv (Codex tool_timeout_sec, Claude MCP_TOOL_TIMEOUT), koji može biti kraći, pa bi agent odustao pre odgovora. ork run / adapteri treba da ga podese (npr. -c mcp_servers.orkestar.tool_timeout_sec=<approval_timeout_s + 60> za Codex, MCP_TOOL_TIMEOUT za Claude)."
  - "Promena stanja zadatka (WaitingApproval i nazad) se upisuje u bazu, ali se ne šalje kao Push::Task; klijenti dobijaju Push::Approval i ApprovalNeeded događaj. Push::Task za promene stanja zadatka pripada redu zadataka (10/01)."
  - "Decision::NeedsApproval sada nosi i risk (za ljudsko pitanje: Risk::wish_sr). Ključ za „uvek“ je id komande (file.close), metoda ili alat, pa approvals.action više nije engine.execute nego file.close; hub testovi prethodnog unit-a su prilagođeni (i approval_timeout_s=1 tamo gde se očekuje odbijanje bez odgovora)."
---

## Šta je urađeno

### Hub (`orkestar-core::hub`, `policy`)
- `HubBackend::ask_approval(&ApprovalAsk) -> (id, ApprovalDecision)` blokira dok ne stigne odluka ili ne istekne rok. Ranija metoda `request_approval` je zamenjena. `ApprovalAsk { app, action, params, question }`: `action` je vrsta radnje (`file.close`, `app.quit`, `apps.restart`), a `question` ljudski opis („zatvori dokument bez čuvanja (`file.close`)“, iz novog `Risk::wish_sr()`).
- **Kad politika kaže NeedsApproval:**
  - dozvoli ili uvek: poziv se izvršava;
  - odbij: agent dobija „The user did not allow this (…; request #N). It was NOT done“;
  - istekao rok: „no answer came in time (request #N). It was NOT done“.
- **Aplikacija otvorena bez kanala:** pravi se zahtev `apps.restart`. Kad ga korisnik odobri, hub je regularno zatvara (pita za izmene) i pokreće sa kanalom (`HubBackend::restart_app` → `methods::restart_app`), pa nastavlja poziv.

### Daemon (`crates/daemon/src/approvals.rs`)
- **`ask`:**
  - ranije „uvek za ovaj zadatak“ za istu radnju u istoj aplikaciji odgovara odmah (i upisuje se u audit kao „ranije uvek“);
  - inače se pravi red u `approvals` (zahtev koji već čeka za isto se ponovo koristi), šalje se `Push::Approval` svim pretplatnicima i upisuje događaj `ApprovalNeeded`;
  - zadatak prelazi u `WaitingApproval`, čeka se na `Condvar` (sa proverom baze svake sekunde) do `approval_timeout_s`;
  - po isteku roka zahtev postaje `timed_out` i ide u audit;
  - na kraju se vraća prethodno stanje zadatka, osim ako čeka i drugi zahtev.
- **`decide`** (`approvals.decide {id, decision}`): prihvata `approved`, `denied` i `always`. Zahtev koji je već rešen daje grešku. Odluka ide u audit i budi poziv koji čeka.
- `approvals.list {all?, task_id?}` vraća novi tip `ApprovalInfo` (sa odlukom).
- **Audit:** svaka odluka je jedan red `approval` sa `{id, app, action, params, reason, decision, by}`, gde je `by` „korisnik“, „isteklo vreme“ ili „ranije „uvek za ovaj zadatak““.

### CLI
- `ork approvals [--all] [--json]`: zahtevi koji čekaju (sa `--all` i rešeni, uz odluku na srpskom) i uputstvo kako se odgovara.
- `ork approve <ID> [--deny | --always]`.
- `ork approvals --watch` (`approval_prompt::watch`): u terminalu pita za svaki zahtev koji čeka i za svaki novi (`d`/`n`/`u`), a bez terminala samo ispisuje zahteve sa komandom za odgovor. Isti kod će koristiti `ork run`.

## Testovi
- `apps/ork/tests/approvals.rs` (pravi `ork mcp --task`, daemon i lažni VectorCraft):
  - **dozvoli:** poziv čeka; zahtev ima tačan opis; zadatak je `waiting_approval`; pretplaćeni klijent dobija `Push::Approval`; ništa se ne izvršava pre odgovora; posle `ork approve` se izvršava `file.close`, zadatak je ponovo `running`, audit ima „approved/korisnik“, a drugi odgovor na isti zahtev je odbijen;
  - **odbij:** agent dobija poruku, ništa se ne izvršava, audit ima zapis;
  - **uvek:** drugi `file.close` u istom zadatku prolazi bez pitanja (jedan zahtev, dva audit reda), a drugi zadatak ponovo pita;
  - **istek roka** (`approval_timeout_s = 1`): odbijeno, `timed_out`, audit, stanje vraćeno, `ork approvals --all` prikazuje „odbijeno (isteklo vreme)“;
  - **terminal:** `script` daje `ork approvals --watch` pravi pseudo-terminal; pitanje je tačno „VectorCraft želi: zatvori dokument bez čuvanja (`file.close`). Dozvoli? [d/n/u]“, posle „d“ se poziv izvršava;
  - **ponovno pokretanje:** aplikacija „iz Dock-a“; posle odobrenja se zatvara preko osascript-a i pokreće sa kanalom, a `app_inspect` uspeva.
- Unit testovi: tekst pitanja, tumačenje odgovora. Testovi hub-a i zvaničnog MCP-a iz prethodnih unit-a su prilagođeni čekanju.
- Testovi odobravanja su stabilni (tri uzastopna pokretanja), a `cargo xtask ci` prolazi.
