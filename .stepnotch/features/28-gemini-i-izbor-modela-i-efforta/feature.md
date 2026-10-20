---
schema_version: 1
id: 3061d1ab-f8c5-4327-9ac7-f6db89d1f5fc
slug: gemini-i-izbor-modela-i-efforta
title: Gemini kao treći agent i izbor modela i effort-a po agentu
order: 28
status: in_progress
plan: null
---

Pored Claude Code-a i Codex-a, CraftCrew dobija trećeg agenta: **Gemini** preko Googleovog
Antigravity CLI-ja `agy`, prijavljenog Google AI Pro/Ultra pretplatom. Kao i do sada, nema API-ja ni
API ključeva. Gemini CLI (`gemini`) više ne radi s pretplatom od 18. 6. 2026, pa se ne koristi.

Za svakog od tri agenta korisnik bira **model** i **effort** iz onoga što taj CLI stvarno nudi:
- Codex: `codex debug models`, gdje svaki model ima svoje `supported_reasoning_levels`;
- Claude: aliasi i efforti iz `claude --help`;
- Gemini: `agy models` i `--effort low|medium|high`.

Izbor postoji u CLI-ju (`craftcrew run`, `craftcrew session send`, `craftcrew continue`), u
aplikaciji (prompt bar, Podešavanja) i kao podrazumijevana vrijednost po agentu u `config.toml`
(`[agents.<agent>]`). Usput se popravlja greška zbog koje `--agent both` šalje isti `--model` i
Claude-u i Codex-u.
