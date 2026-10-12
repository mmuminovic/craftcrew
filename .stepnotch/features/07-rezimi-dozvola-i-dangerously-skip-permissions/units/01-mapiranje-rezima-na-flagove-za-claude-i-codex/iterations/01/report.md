---
schema_version: 1
iteration: 1
intent: initial
summary: PermissionMode::label_sr/description_sr/is_dangerous i orkestar-agents::permissions::permission_args za Claude i Codex (novo/nastavak), provereno protiv --help instaliranih verzija
created_at: 2026-10-12T14:20:40Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Odstupanje od brief-a: Codex auto pri nastavku sesije dobija, pored -c sandbox_mode=\"workspace-write\", i -c approvals_reviewer=\"auto_review\". exec resume nema --approve-for-me; codex-cli 0.162.1 taj flag interno zove AUTO_REVIEW, a ključ approvals_reviewer prihvata user | auto_review | guardian_subagent. Bez toga bi auto pri nastavku bio isto što i standard. Ako treba tačno po brief-u, dovoljno je ukloniti dva argumenta."
  - "Claude pravila Edit(//<ws>/**) i Write(//<ws>/**) su svako zaseban argument. Nije provereno kako Claude čita pravilo kad putanja radnog prostora sadrži razmak (--allowedTools deli i po razmaku). Za ~/Orkestar na ovoj mašini to nije slučaj."
  - "permission_args još nigde ne koristi adapter (sledeći unit-i). Adapter mora da pošalje prompt preko stdin-a (--allowedTools je variadic) i da Codex argumente stavi posle exec / exec resume."
---

## Šta je urađeno

### `orkestar-proto`
- `PermissionMode::label_sr()` vraća „Samo čitanje“, „Standardno“, „Automatski“ i za dangerous tačno „Dangerously skip permissions“.
- `description_sr()` daje jednu rečenicu o tome šta režim dozvoljava agentu i u aplikacijama.
- `is_dangerous()` je true samo za `Dangerous`.

### `orkestar-agents::permissions`
`permission_args(agent, mode, &PermissionArgsOpts { workspace_dir, is_resume }) -> Vec<String>`; svaki flag, vrednost i pravilo je zaseban argument:

| Režim | Claude (novo i nastavak) | Codex `exec` | Codex `exec resume` |
|---|---|---|---|
| read | `--permission-mode plan` | `--sandbox read-only` | `-c sandbox_mode="read-only"` |
| standard | `--permission-mode acceptEdits --permission-prompts none --allowedTools Read Glob Grep Edit(//<ws>/**) Write(//<ws>/**) mcp__orkestar` | `--sandbox workspace-write` | `-c sandbox_mode="workspace-write"` |
| auto | `--permission-mode auto` | `--sandbox workspace-write --approve-for-me` | `-c sandbox_mode="workspace-write" -c approvals_reviewer="auto_review"` |
| dangerous | `--dangerously-skip-permissions` | `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-bypass-approvals-and-sandbox` |

- Standard za Claude nema Bash. Edit i Write važe samo za apsolutnu putanju radnog prostora (`//` je u Claude pravilu početak apsolutne putanje; kosa crta na kraju se ignoriše). Ako radni prostor nije apsolutna putanja, Edit/Write pravila se izostavljaju (agent ne može ništa da menja) i u log ide upozorenje; nema panic-a.
- Dangerous koristi pune flagove samih CLI-jeva, ništa nije zaključano.

### Provera protiv instaliranih verzija (Claude Code 2.1.296, codex-cli 0.162.1)
- `claude --help` ima `--permission-mode` (izbori: acceptEdits, auto, bypassPermissions, manual, dontAsk, plan), `--permission-prompts` (host, none), `--allowedTools` i `--dangerously-skip-permissions`.
- `codex exec --help` ima `--sandbox` (read-only, workspace-write, danger-full-access), `--approve-for-me` i `--dangerously-bypass-approvals-and-sandbox`.
- `codex exec resume --help` ima `-c` i `--dangerously-bypass-approvals-and-sandbox`, ali nema `--sandbox` ni `--approve-for-me`.

## Testovi
- `permissions.rs` (unit): tabela 4 režima × 2 agenta × (novo/nastavak), sa proverom da ima tačno 16 redova. Posebni testovi pokrivaju dangerous, standard za Claude (tačan spisak alata, bez Bash-a, kosa crta na kraju) i radni prostor koji nije apsolutna putanja.
- `crates/agents/tests/permissions.rs` (preskače se kad CLI nije na PATH-u): svaki flag koji `permission_args` koristi, za sve režime, mora postojati kao zasebna reč u `claude --help`, `codex exec --help` i `codex exec resume --help`, a vrednosti `--permission-mode`, `--permission-prompts` i `--sandbox` moraju biti među ponuđenim. `-c` podešavanja za nastavak se proveravaju učitavanjem konfiguracije kroz `codex … login status`. Test proverava i da Codex odbija pogrešnu vrednost, da prethodna provera zaista nešto znači. Pokreće se samo `--help` i `login status`, pa se pretplata ne troši. Na ovoj mašini oba testa prolaze.
- `orkestar-proto`: `label_sr()` za dangerous je tačno „Dangerously skip permissions“; tu su i ostali nazivi, `is_dangerous` i opisi.
- `cargo xtask ci` prolazi ceo.
