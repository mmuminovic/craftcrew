---
schema_version: 1
iteration: 1
intent: initial
summary: 113 non-media skills, 13 account-synced skills, 5 agents and 18 plugins graded; Claude agents are isolated from all of them, Codex agents are not (395 foreign skills, a plugin hook and 3 foreign MCP servers in every run); 10 concrete additions proposed
created_at: 2026-12-07T23:54:24Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - Run one real Claude task and read `system/init` to confirm what Claude Code 2.1.339 loads under `--setting-sources project,local` (account-synced skills and plugins, claude.ai connectors)
  - Run one real `agy` task from a session folder to see whether it walks up to `~/.agents/skills`
  - Licenses of the yt-* pack and of creative-brief / client-revisions / motion-pricing are unknown (no LICENSE, no source in the files)
---

# Audit: marketing and other Claude skills, agents and all plugins

## Summary

The user has 253 skills in `~/.claude/skills`; 113 of them are not media production and are graded here, with 13 account-synced
Anthropic skills, 5 agents in `~/.claude/agents` and 18 plugins. Per skill: **A 9, B 23, C 37, D 44**; per plugin: **C 6, D 12**.
Most of the valuable marketing knowledge is already in CraftCrew: `marketing-strategy`, `campaign-plan`, `ad-creative`, `carousel`
and others were built from marketingskills (MIT) and the user's own four course skills, with attribution in `skills/NOTICE.md`.
What is still missing for a media studio is narrow and concrete: the words on everything (`copywriting`), YouTube packaging,
images for the web (OG image, favicon, WebP/AVIF, alt text), a polish pass for generated-looking UI, handling of revision notes,
and conversion screens (pricing page, paywall, popup). The most important finding is not about content: **a Codex agent in
CraftCrew today starts with 395 skills that are not CraftCrew's** (19 from `~/.agents/skills`, 365 from the `ecc` plugin, 11 of
OpenAI's), a `SessionStart` hook of that plugin and three foreign MCP servers, while the Settings screen says "Only CraftCrew's
skills". Claude agents are isolated as documented; `agy` has no global skills on this machine. No plugin should be taken as a whole:
every one of them brings hooks, scripts or remote MCP connectors that break the hard rules; their text is what is worth taking.
Both Codex and `agy` already discover `<working folder>/.agents/skills` natively and Claude has `--plugin-dir`, so a clean,
per-session way to hand agents chosen skills or a plugin exists for all three.

## What works well

- **Claude isolation is deliberate and documented**: `--setting-sources project,local` + `--strict-mcp-config`
  (`crates/agents/src/claude.rs:12-16`, `:92-97`); the user's 253 skills, 5 agents, plugins and hooks stay out, CraftCrew's copies
  in `<folder>/.claude/skills` come in.
- **Standard mode disallows `Bash` for Claude** (`crates/agents/src/permissions.rs:6`), so a foreign skill's scripts cannot run
  even if one got in; `WebSearch`/`WebFetch` are allowed, so text-only research skills would work as they are.
- **Attribution is already done properly**: `skills/NOTICE.md` names marketingskills (MIT), superCMO-skills (Apache-2.0), Anthropic
  skills and Impeccable (Apache-2.0), the four marketing courses. New additions below fit the same pattern.
- **The user's own skills are already inside**: `reklamni-koncept` (strategy sentence, 15–20 headlines, 3 concepts, filter) is
  `ad-creative`; `cmo-thinking`, `marketing-diagnosis`, `digital-marketing-handbook`, `marketing-team-playbook` are
  `marketing-strategy` and `campaign-plan`.
- `~/.craftcrew/skills/<name>/` already accepts a user's skill (text files, ≤ 64 files, ≤ 1 MiB each, `crates/core/src/skills.rs:35-36`).

## Coverage: skills (113 + 13 synced + 5 agents)

Grades: **A** add as a built-in skill adapted to CraftCrew's tools · **B** useful as it is, by importing the user's copy (text only)
· **C** knowledge to merge into an existing built-in (named) · **D** not needed. Priority 1–3. "Needs" lists what the skill asks for.

| Group (count) | What it does | Needs | License · source | Overlap with built-ins | Grade | P |
|---|---|---|---|---|---|---|
| marketingskills: copy (2) `copywriting`, `copy-editing` | Page and ad copy protocol, CTA rules, a 309-line blacklist of generated-sounding patterns, the seven-sweep edit | nothing | MIT · coreyhaines31/marketingskills (already in NOTICE) | `ad-creative/copy.md` (voices, limits), `creative-review/reference.md` (short phrase list) | **A** | 1 |
| marketingskills: `image` | Marketing images: tool choice, hero/OG/banner workflows, web formats, optimization, OG tags | names cwebp, ImageMagick, API keys (left out) | MIT | `product-photo` mentions OG once; nothing on WebP/AVIF, favicon, alt text | **A** (web part) | 1 |
| marketingskills: already adapted (2) `ad-creative`, `ads` | Ad copy at scale, hooks, templates; paid media playbooks | MCP/GA4 named, optional | MIT | `ad-creative`, `ad-variants`, `campaign-plan/paid-media.md`; upstream 2.12.1 has 7 references CraftCrew lacks (Meta format tiers, iMessage-style ads, creative roadmap) | C → `ad-creative`, `campaign-plan` | 3 |
| marketingskills: conversion screens (7) `cro`, `signup`, `popups`, `paywalls`, `onboarding`, `pricing`, `site-architecture` | What a landing page, pricing page, paywall, popup, signup and onboarding flow must contain, with experiment ideas | nothing | MIT | `ui-screens/website.md` covers landing pages; no pricing page, paywall or popup | C → `ui-screens/conversion.md` | 2 |
| marketingskills: campaign add-ons (9) `aso`, `launch`, `social`, `emails`, `sms`, `sales-enablement`, `ab-testing`, `offers`, `marketing-psychology` | ASO scoring and store text limits; launch phases and Product Hunt; post templates and calendar; sequences; decks and one-pagers; sample size; offer anatomy | `aso` uses WebFetch | MIT | `app-store-assets`, `campaign-plan`, `carousel`, `pitch-deck`, `business-documents`, `ad-variants`, `promo-video` | C → those (see Top 10) | 2 |
| marketingskills: other merge (4) `influencer-marketing`, `public-relations`, `lead-magnets`, `video` | Creator deals and brief; press release and media kit; lead magnet formats; AI video tool landscape | `video`: npx, API keys | MIT | `campaign-plan/creators.md`, `business-documents`, `pdf-delivery`; `video` belongs to the media audit (unit 09) | C | 3 |
| marketingskills: strategy (12) `customer-research`, `competitor-profiling`, `competitors`, `product-marketing`, `content-strategy`, `marketing-plan`, `marketing-council`, `community-marketing`, `co-marketing`, `events`, `referrals`, `free-tools` | Research, positioning document, plans, a simulated advisor board | `competitor-profiling` prefers Firecrawl MCP, falls back to WebFetch | MIT | partly `marketing-strategy` | **B** (import) | 3 |
| marketingskills: site and CRM engineering (14) `analytics`, `attribution`, `conversion-tracking`, `seo-audit`, `ai-seo`, `schema`, `programmatic-seo`, `link-building`, `directory-submissions`, `revops`, `prospecting`, `cold-email`, `churn-prevention`, `marketing-loops` | Tracking, SEO, outbound, lifecycle; `conversion-tracking` has 28 scripts | GA4, GTM, Ahrefs/Semrush MCP, Python | MIT | none; not media | D | – |
| founder-skills (15, in `~/.agents/skills`, linked into `~/.claude/skills`) | `brand-copywriter`, `viral-hook-creator`, `cro-optimization`, `product-hunt-launch-plan` (C → `copywriting`, `ad-creative`, `ui-screens`, launch template); `linkedin-writer`, `x-writer`, `competitor-intel`, `go-to-market-plan`, `strategic-planning`, `pricing-strategist`, `marketing-ideas` (B); `lead-magnet-generator`, `outreach-specialist`, `prd-generator`, `sop-creator` (D) | nothing (text + references) | MIT · ognjengt/founder-skills (GitHub API, no LICENSE file locally) | `ad-creative` hook system, `marketing-strategy` | C 4 · B 7 · D 4 | 3 |
| User's course skills (4) `cmo-thinking`, `marketing-diagnosis`, `digital-marketing-handbook`, `marketing-team-playbook` | Strategy lenses, funnel diagnosis, setup handbook, team playbook | nothing | the user's own notes of four courses | already `marketing-strategy`, `campaign-plan` (NOTICE › Marketing training) | C (done) | – |
| `yt-*` (11) | `yt-package` title + thumbnail as one unit; `yt-script` 21 hook formulas and the first 15 s; `yt-seo`, `yt-chapters`, `yt-shorts` (A → one skill); `yt-edit` cut list from a transcript, `yt-retention` (C → video editing skill of unit 06, `creative-review`); `yt-audit`, `yt-plan`, `yt-viral`, `yt-comment` (B) | 6 small Python linters; a voice file in `~/.claude/youtube/` | **unknown** (no LICENSE, no source) | templates `07-social-youtube-thumbnail`, `social-formats`; no title/thumbnail pairing, chapters or description | A 5 · C 2 · B 4 | 1 |
| `geo` + `geo-*` (17) and agents `geo-*` (5) | GEO/SEO audits with sub-agents, PDF reports, a CRM, `/geo update` that pulls upstream | Python venv (3,462 files, Playwright, Flask), Bash | MIT · zubair-trabzada/geo-seo-claude | none | D | – |
| `freehire-*` (6) | Job search through the `freehire` CLI | CLI + API key | unknown (vendor's) | none | D | – |
| `planning-campaigns` (1) | Which ad concepts to test next, from own ads and competitor research | names Remotion, ffmpeg, ElevenLabs in a palette | Apache-2.0 · superCMO-skills (in NOTICE) | `ad-creative`, `campaign-plan` | C → `ad-creative` | 3 |
| Client work (3) `client-revisions`, `creative-brief`, `motion-pricing` | Classify each feedback note (revision / new request / vague), translate vague notes; 11 brief dimensions; a line-item quote | nothing | **unknown** (pack v0.1.0, no LICENSE) | `business-documents` (brief, proposal); nothing on revisions | A 1 (`client-revisions`) · C 2 | 2 |
| `saas-demo-playbook`, `ad-studio` (2, the user's own) | Product demo plan/capture/script; the spec-ad pipeline on a Remotion project | Remotion, npm | the user's own | `spec-ad`, `promo-video`, templates `01-spec-ad` | C (mostly done) | 3 |
| `find-skills`, `security-audit`, `reverse-engineer-anything` (3) | Install skills with `npx skills`; code security audit; REA reverse engineering | npx, MCP | MIT (vercel-labs, cloudflare); REA unknown | none; `find-skills` installs things, against hard rule 4 | D | – |
| Account-synced Anthropic skills (13, `~/.claude/skills/synced`) `docx`, `pdf`, `pptx`, `xlsx`, `skill-creator`, `deep-research`, `docs`, `google-workspace`, `import-memory`, `morning`, 3 browser/computer skills | Office files through scripts; writing a skill; research; account features | Python scripts, connectors | Apache-2.0 (`LICENSE.txt`) | WordCraft, DeckCraft, GridCraft, `pdf-delivery` do this through the apps | `skill-creator` B · rest D | 3 |

Skills graded A or B, one by one:

| Skill | Grade | Proposal |
|---|---|---|
| `copywriting`, `copy-editing` | A | one built-in `copywriting` (Top 10 #1) |
| `image` | A | built-in `web-images` (#3) |
| `yt-package`, `yt-script`, `yt-seo`, `yt-chapters`, `yt-shorts` | A | built-in `youtube-packaging` (#2) |
| `client-revisions` | A | built-in `revision-notes` (#5) |
| 12 marketingskills strategy skills, 7 founder-skills, `yt-audit`, `yt-plan`, `yt-viral`, `yt-comment`, `skill-creator` | B | text only, they work unchanged once a session can pick an imported skill (task T3); no copy into the repo |

## Coverage: plugins (18)

| Plugin (where) | Holds | License | For CraftCrew | Grade |
|---|---|---|---|---|
| `rust-analyzer-lsp` 1.0.0 (installed, user) | an LSP declaration, no skills | Apache-2.0 | nothing for agents (useful only to whoever develops CraftCrew) | D |
| `andrej-karpathy-skills` 1.0.0 (installed, user) | 1 skill, coding guidelines (67 lines) | MIT | nothing | D |
| `claude-seo` 2.5.0 (installed, project scope `mnamaz-website`) | 26 skills + 9 extension skills, 19 agents, a `PostToolUse` hook that runs Python, 165 scripts; extensions for Ahrefs, DataForSEO, Firecrawl, `banana` (image generation with a Gemini API key) | MIT | only the checklist of `seo-images` (alt text, formats, sizes) → `web-images`; `seo-image-gen` needs an API key (forbidden) | D |
| `founder-skill` 1.0.0 (installed, user) | 11 skills, 4 Python scripts; `founder-consumer` starts 100 buyer sub-agents | MIT | `founder-brand` (name checks, voice, promise, tagline, look brief) → `brand-kit`; the panel would burn the subscription | C |
| `dodopayments` 0.8.0 (installed, user) | 1 skill, a remote HTTP MCP server | MIT | nothing | D |
| `unslop` (installed, user) | 1 skill (236 lines) + 6 references (signs of slop, tokens, visuals, effects, RTL), 3 node scripts | **CC-BY-4.0** | the audit list and the nine-pass order → `ux-review`, `ui-screens`, `graphic-design` (#4) | C |
| `ecc` 2.2.3 (installed, local scope at `~`; also enabled in Codex) | 328 skills, 72 agents, 99 command shims, hooks on 8 events, MCP `chrome-devtools` (`npx -y`), 1,422 scripts | MIT | a developer harness; must never load in a CraftCrew agent (finding XMP-01). Text worth taking: `brand-voice` → `brand-kit`, `short-video-distribution` → `social-formats`, `investor-materials` → `pitch-deck`. `fal-ai-media`, `videodb`, `social-publisher` need API keys (forbidden); `video-editing`, `remotion-video-creation`, `manim-video`, `ui-demo` belong to units 09 and 11 | D |
| `marketing` 1.2.0 (synced, Anthropic) | 8 skills, 13 remote MCP connectors (Ahrefs, Canva, Figma, HubSpot, Klaviyo…) | Apache-2.0 | `brand-review` (severity + before/after fixes against the brand voice) → `creative-review`; `performance-report` → `data-report`; the rest overlaps `campaign-plan` | C |
| `sales` 2.1.0 (synced, Anthropic) | 36 skills, 23 connectors (CRM, call recorders) | Apache-2.0 | nothing | D |
| `small-business` 1.35.3 (synced, Anthropic) | 44 skills, 35 connectors (Gmail, Shopify, Stripe, Canva…), shared docs | none in the folder | nothing as a whole; `brand-style` (brand from a website link) is already what `brand-kit` does | D |
| `cowork-plugin-management` 0.2.2 (synced) | 2 skills | Apache-2.0 | nothing | D |
| `expo` 1.12.5 (synced) | 24 skills, 1 hook, 1 MCP server | MIT | nothing | D |
| `reklamni-koncept` (synced, the user's) | 1 skill, 116 lines, Bosnian | the user's own | already `ad-creative`; keep in sync when the user edits it | C (done) |
| `artcraft-slika-reklama` (synced, the user's) | 1 skill, 159 lines: key visual, tool choice, prompt formula, formats, post-processing with Python | the user's own | key visual and "no text in the generated picture" are in `ad-creative` / `product-scenes`; its Python steps are done in PhotoCraft instead | C |
| `artcraft-video-reklama` (synced, the user's) | 1 skill, 124 lines: hook, storyboard, key frames then motion, edit with ffmpeg | the user's own | covered by `storyboard`, `video-prompts`, `ai-commercial`, `promo-video`; ffmpeg steps are unit 11's question | C |
| `start-conversation` (synced, the user's) | 1 skill with a `Stop` hook that refuses to end a turn and a Spokenly MCP voice loop | the user's own | must not load in a headless agent (the hook would block every run's end); voice in CraftCrew is a UI feature | D |
| `cc-plugin-diff`, `cc-plugin-agents-md` (`store/`) | two state files of the CLI's built-in plugins (20 and 92 bytes) | – | nothing | D |

`marketplaces/` holds seven catalogs (the official one: 43 plugins and 14 external); nothing in them is installed beyond the above.
`.trash/` holds three old copies of `small-business`.

## What CraftCrew's agents see today

| | Claude Code 2.1.339 | Codex 0.171.0 | Antigravity `agy` 1.5.25 |
|---|---|---|---|
| CraftCrew's skills | `<folder>/.claude/skills` (native) | the same folder, listed in the instructions (`runner.rs:556-560`); Codex does **not** scan `.claude/skills` | `<folder>/.agents/skills` (native) + the list |
| User's `~/.claude/skills` (253), agents (5) | no (`--setting-sources project,local`) | no | no |
| User's `~/.agents/skills` (19, with `ffmpeg-skill` and its 68 scripts) | no | **yes, all 19** | not verified (walk-up from the folder) |
| User's plugins | no (per the code comment, checked on 2.1.325) | **yes**: `ecc` (365 skills, a `SessionStart` hook, MCP `chrome-devtools`) and 6 OpenAI plugins | none exist in `~/.gemini/config` |
| User's MCP servers | no (`--strict-mcp-config`) | **yes**: `node_repl`, `rea` | none (`mcp_config.json` is empty) |
| The CLI's own skills | about 19 built-ins | 4 (`imagegen`, `openai-docs`, `skill-creator`, `skill-installer`) | 9 built-ins |

Evidence for Codex, from a local render that sends nothing to the model (`codex debug prompt-input`, run with no prompt in an
empty folder, the user's two MCP servers turned off for the run):

```text
$ codex debug prompt-input                      → 110,889 bytes; skills block 40,459 chars, 396 entries:
  328  ~/.codex/plugins/cache/ecc/ecc/2.2.3/skills
   37  ~/.codex/plugins/cache/ecc/ecc/2.2.3/.codex-plugin/migrated-command-skills
   19  ~/.agents/skills
    7  ~/.codex/plugins/cache/openai-bundled + openai-primary-runtime
    4  ~/.codex/skills/.system
    1  <folder>/.agents/skills/probe-agents-skill     (a probe; <folder>/.claude/skills/probe-claude-skill was NOT listed)
$ codex --disable plugins debug prompt-input    → 71,225 bytes; 24 entries (19 + 4 + probe)
$ codex --disable plugins -c 'skills.config=[{path="…/.agents/skills/<name>/SKILL.md",enabled=false},…]' debug prompt-input
                                                → 65,135 bytes; 5 entries (4 system + probe)
```

The hook and the servers are read from `~/.codex/plugins/cache/ecc/ecc/2.2.3/.codex-plugin/plugin.json` (`"hooks"`, `"mcpServers"`)
and the section names of `~/.codex/config.toml`; no real Codex run was observed.

What they should see: only CraftCrew's chosen skills (built-in, the user's in `~/.craftcrew/skills`, and imported ones the session
picked), delivered the native way for each CLI, and nothing else unless the user turns isolation off. Codex's own `imagegen` skill
is the exception worth keeping: it generates and edits pictures with the built-in `image_gen` tool and says it "does not require
`OPENAI_API_KEY`" (`~/.codex/skills/.system/imagegen/SKILL.md`), which is AI image creation through the ChatGPT subscription.

**A plugin as a whole** is technically possible for all three (Claude: `--plugin-dir <path>`, session only; `agy`:
`<folder>/.agents/plugins/<name>/plugin.json`, and its docs say `agy plugin install` converts a `.claude-plugin`; Codex: a
`[plugins]` entry or the plugin's `skills/` copied to `<folder>/.agents/skills`), but none of the 18 qualifies: each has hooks,
scripts or remote MCP servers. CraftCrew should take a plugin's **skills** (text) and never its hooks or MCP servers.

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| XMP-01 | high | bug | `crates/agents/src/codex.rs:71-112` (no use of `isolate_skills`; `grep -n isolate` finds only the comment at `:27`) | A Codex agent starts with 395 skills that are not CraftCrew's, among them `ffmpeg-skill` (68 scripts, which Codex's `workspace-write` sandbox can run) and 365 developer skills of `ecc`: 40 KB of context per run, wrong skill picks, and "no scripts and no other programs" (`skills/README.md`) is not true for Codex | With `isolate_skills`: pass `--disable plugins` and `-c skills.config=[{path,enabled=false}…]` for every `SKILL.md` under `~/.agents/skills` (both checked above) | M |
| XMP-02 | high | security | same; `~/.codex/plugins/cache/ecc/ecc/2.2.3/.codex-plugin/plugin.json` (`"hooks": "./hooks/codex-hooks.json"`, `"mcpServers": "./.mcp.json"`) | Every Codex run of CraftCrew loads a plugin that declares a `SessionStart` hook (`node -e …`) and an MCP server `npx -y chrome-devtools-mcp@1.10.1`, plus the user's `node_repl` and `rea` servers, although Settings says "Only CraftCrew's hub" | `--disable plugins` removes the plugin's hook and server; for `isolate_mcp` add `-c mcp_servers.<name>.enabled=false` per user server (the comment at `codex.rs:24-27` already names it) | M |
| XMP-03 | medium | ux | `crates/ui-egui/src/settings_screen.rs:1061-1069`, `crates/core/src/config.rs:432-436` | "Only CraftCrew's skills" and "Only CraftCrew's hub" read as true for every agent; the hover text mentions Claude only, and nothing says Codex and `agy` are not covered | After XMP-01/02 the text is true; until then say which agents it covers and let `doctor` list what a Codex run would load | S |
| XMP-04 | medium | debt | `crates/daemon/src/runner.rs:556-560` | Codex gets the skills as a list in the prompt (about 18.5 KB of descriptions for 34 skills) pointing into `.claude/skills`, while Codex 0.171 loads `<folder>/.agents/skills` by itself (probe above); in a folder where a Gemini task ran before, Codex gets every skill twice | Install to `.agents/skills` for Codex too and drop the list for it | S |
| XMP-05 | medium | gap | `crates/core/src/skills.rs:421-441` and `collect_files`; `crates/daemon/src/methods.rs` (only `skills.list`) | There is no way to use a skill the user already has: 23 B-grade skills are text only and would work unchanged, but the user must copy folders by hand into `~/.craftcrew/skills`; symlinked files or subfolders inside a skill are skipped without a word (`entry.file_type()` does not follow links), and load problems are dropped (`let (skills, _)`, `runner.rs:707`, `:728`) | Import by reference (T3); show `skills.problems` like `templates.problems` | M |
| XMP-06 | medium | gap | `skills/` | No built-in covers copy as a job of its own; every visual skill writes copy from `ad-creative/copy.md` or from nothing (`ui-screens`, `pitch-deck`, `carousel`, `business-documents`) | Built-in `copywriting` as a companion (T4) | M |
| XMP-07 | medium | gap | `skills/`, `templates/` (`grep -ri 'webp\|avif\|favicon\|alt text'` → 0 hits in both) | Nothing tells an agent how to deliver pictures for a website, although PhotoCraft exports `webp` and `ico`, another app `avif` and `jxl` (`docs/APPS.md:1212`, `:1470`) | Built-in `web-images` (T6) | M |
| XMP-08 | medium | gap | `skills/`, `templates/09-static-social/07-social-youtube-thumbnail.md` | YouTube work stops at the thumbnail size: no title + thumbnail pairing, description, chapters, Shorts picks | Built-in `youtube-packaging` (T5) | M |
| XMP-09 | low | gap | `skills/ui-screens/` (`grep -ri 'paywall\|pricing page'` → 0) | No rules for pricing pages, paywalls, popups, signup | `ui-screens/conversion.md` (T8) | S |
| XMP-10 | low | gap | `skills/` (`grep -ri 'revision round'` → 0) | A session gets vague feedback ("make it pop") with no method to turn it into a change | Built-in `revision-notes` (T7) | S |
| XMP-11 | low | debt | `skills/ad-creative/` vs `~/.claude/skills/ad-creative` 2.12.1 | The adapted copy predates 7 upstream references (Meta format tiers, iMessage-style ads, creative roadmap, review page): `grep -ric 'imessage\|roadmap' skills/ad-creative` → 0 | Refresh once, note the upstream version in NOTICE (T10) | S |
| XMP-12 | low | docs | `.stepnotch/features/40-audit-po-oblastima/units/*/unit.md`, `crates/core/src/skills.rs:39` | The briefs say 36 built-in skills; `BUILTIN` and `skills/` hold 34 | Correct the number where it is repeated | S |

## Top 10: what to take and how

1. **`copywriting` (new built-in, companion of every visual skill).** From marketingskills `copywriting` + `copy-editing` (MIT):
   the drafting protocol (who, what they believe now, the one action), CTA rules, the blacklist of generated-sounding patterns as
   `tells.md`, the seven sweeps as the edit pass, the page section order. Output `copy.md` in the session, copy in the request's
   language. Add founder-skills `brand-copywriter`'s two-version habit (two frameworks, one recommendation).
2. **`youtube-packaging` (new built-in + 2 templates).** From `yt-package`, `yt-script`, `yt-seo`, `yt-chapters`, `yt-shorts`:
   title and thumbnail written as one unit (60 / 40 characters, three words on the thumbnail, never the same words), ten titles
   kept two, the thumbnail brief built in PhotoCraft or FigCraft, description, chapters from a transcript, Shorts picks. License
   unknown: the method only, rewritten, credited like the course material; the Python linters become checklist rules.
3. **`web-images` (new built-in).** From marketingskills `image` and the checklist of `claude-seo` `seo-images` (both MIT): hero,
   OG / social preview 1200 × 630, favicon and app icon set, format choice (WebP, AVIF, JPEG, PNG, SVG), display size and 2x, target
   weights, names, an `alt.md` with alt text; export through the apps (`app_commands` first).
4. **Polish pass against the generated look.** From `unslop` (CC-BY-4.0, attribution and "changes made" in NOTICE):
   `ux-review/signs.md` (signs by surface, type, icons, spacing, copy, components, heroes, visuals, motion), the three levels
   (heavy, light, none: "never change a good screen to make it different"), the nine passes in order in `ui-screens`, "one bright
   element, quiet chrome" in `graphic-design`. Its node scripts and story video are left out.
5. **`revision-notes` (new built-in).** From `client-revisions` (method only, license unknown): every note classified as revision,
   new request or vague; a vague note becomes a choice between two concrete changes; `revisions.md` with round, note, change, file
   version. With `creative-brief`'s 11 dimensions added to `business-documents/reference.md` (creative brief).
6. **Conversion screens in `ui-screens`.** New `conversion.md` from `cro`, `pricing`, `paywalls`, `popups`, `signup`, `onboarding`
   (MIT) and founder-skills `cro-optimization` (MIT): what each screen must hold, the order, the common failures, 3 test ideas.
7. **Store listing in `app-store-assets`.** New `listing.md` from `aso` (MIT): Apple and Google character limits, the six scored
   dimensions, screenshot message order, what rejects a listing; the skill then delivers `listing.md` beside the screenshots.
8. **Launch kit template.** `templates/12-campaigns/11-campaign-product-hunt-launch.md` from `launch` (MIT) and founder-skills
   `product-hunt-launch-plan` (MIT): gallery pictures, thumbnail, demo clip, OG image, launch-day posts; the sizes go to
   `social-formats/reference.md`.
9. **Brand voice that is derived, then checked.** `brand-kit`: fill `tone` in `brand.json` from the user's real texts (from
   `ecc` `brand-voice`, MIT, and `founder-brand`, MIT). `creative-review`: a brand voice check with severity and before/after
   lines (from Anthropic `marketing:brand-review`, Apache-2.0).
10. **Ready-to-publish check.** `social-formats/publishing.md` from `ecc` `short-video-distribution` (MIT) and marketingskills
    `social` (MIT): the file checked against each platform's limits, a native title and caption per platform, the disclosure
    choice, a `publish.md` the user copies from. CraftCrew never publishes.

## Gaps toward the goal

- **AI creation through Codex is entangled with the isolation bug**: turning Codex's skills off must keep `~/.codex/skills/.system`
  (`imagegen`), or CraftCrew loses the one subscription-only image generator found in this audit.
- **Every artifact has words, no skill owns them** (XMP-06); for a studio that makes ads, thumbnails, decks and pages this is the
  largest content gap in this area.
- **Video for YouTube and pictures for the web have no delivery knowledge** (XMP-07, XMP-08), though the apps can export the formats.
- **The user's own library is invisible to CraftCrew**: 23 useful text-only skills and the user's three ad plugins can only be
  used by copying folders by hand; there is no picker, no import, no problem list.
- **Skills that need programs** (the `yt-*` linters, `geo`, `conversion-tracking`, all media packs) are unit 08's and 11's
  decision; this audit only notes that Claude's standard mode disallows `Bash`, so they fail there by design today.

## Proposed tasks

Ordered by value. T1–T3 are code; T4–T10 are content and can all run in parallel with each other and with T1–T3.

**T1 · Real skill and plugin isolation for Codex** (M)
- Why: XMP-01, XMP-02. What: in `CodexAdapter::build_command`, when `isolate_skills`: `--disable plugins` and one
  `-c skills.config=[…]` listing every `SKILL.md` found under `~/.agents/skills` as `enabled=false` (the list is built by the runner
  and passed in `AgentRunOptions`); when `isolate_mcp`: `-c mcp_servers.<name>.enabled=false` for each server named in
  `~/.codex/config.toml` except `craftcrew`. Keep `~/.codex/skills/.system`. `doctor` lists what would load with isolation off.
- Files: `crates/agents/src/codex.rs`, `adapter.rs`, `crates/daemon/src/runner.rs`, `crates/daemon/src/doctor*.rs`,
  `crates/testkit` (fake `codex`), `docs/ARCHITECTURE.md` › Skills, `crates/core/src/config.rs` (comments).
- Acceptance: a test shows the flags for new and resumed runs and none with isolation off; a resumed run gets them too;
  `codex debug prompt-input` with the built flags lists only system skills and the folder's; `cargo xtask ci` passes.
- Depends on: nothing. Parallel with everything except T2.

**T2 · Codex gets its skills natively** (S)
- Why: XMP-04. What: install to `.agents/skills` for Codex as for Gemini, drop `index_text` for Codex (keep one line saying where
  they are), remove CraftCrew's copies there when the next agent is Claude only if nothing else uses them.
- Files: `crates/daemon/src/runner.rs`, `crates/core/src/skills.rs`, tests. Acceptance: a Codex task's prompt has no per-skill
  list; `.agents/skills/<name>/.craftcrew-managed` exists; a user's folder there is untouched. Depends on: T1 (same lines).

**T3 · Import the user's skills by reference** (M; overlaps unit 08, do it once)
- Why: XMP-05. What: `[skills] sources = ["~/.claude/skills", "~/.agents/skills"]` (off by default) and `skills.discover`: each
  found skill with name, description, source, license field, file count and a **kind**: `text` (only `.md`, `.json`, `.csv`,
  `.txt`) or `needs programs` (anything else, or `allowed-tools: Bash`). A session may pick `text` ones; they are copied to the
  working folder like the user's own, never into the repo, never enabled by default; symlinks followed once; hooks in frontmatter
  ignored and reported. Settings › Skills gets "Your Claude skills" with search; `skills.problems`.
- Files: `crates/core/src/skills.rs`, `config.rs`, `crates/daemon/src/methods.rs`, `sessions.rs`, `crates/proto`,
  `crates/ui-egui/src/settings_screen.rs`, `sessions` skill picker, CLI `skills list --all`.
- Acceptance: with fixtures, a text skill is listed and reaches the agent's folder; a script skill is listed as unavailable with the
  reason; a skill with a `hooks:` frontmatter is imported without it; kittest covers the list. Depends on: nothing; parallel with T1.

**T4 · Built-in `copywriting`** (M) — Top 10 #1. Files: `skills/copywriting/{SKILL.md,tells.md,pages.md}`,
`crates/core/src/skills.rs` (`BUILTIN`, companion of the visual skills that write copy), `skills/NOTICE.md` (extend the
marketingskills entry, add founder-skills MIT), `skills/ad-creative/copy.md` (point to it instead of repeating the phrase list).
Acceptance: the skills test passes; `## Phases` not needed (not a big result); no tool or program named. Depends on: nothing.

**T5 · Built-in `youtube-packaging` and two templates** (M) — #2. Files: `skills/youtube-packaging/{SKILL.md,reference.md}`,
`templates/09-static-social/25-social-youtube-title-thumbnail.md`, `templates/02-promo-video/…-youtube-video-package.md`,
`BUILTIN`, companions `typography`, NOTICE (method credit, no text copied). Acceptance: test passes; the checklist holds the 60/40
rule, three words, no repeated words; hands over `youtube.md` (titles, description, chapters, tags) and the thumbnail files.

**T6 · Built-in `web-images`** (M) — #3. Files: `skills/web-images/{SKILL.md,reference.md}`, `BUILTIN`, NOTICE. Acceptance:
formats and commands are checked against `docs/APPS.md` (PhotoCraft `webp`, `ico`; the app with `avif`); delivers
`web/<name>@1x|2x.<ext>`, `og.jpg` 1200 × 630, the icon set and `alt.md`. Depends on: nothing.

**T7 · Built-in `revision-notes` + brief dimensions** (S) — #5. Files: `skills/revision-notes/SKILL.md`,
`skills/business-documents/reference.md`, `skills/craftcrew-basics/SKILL.md` (one line: use it when a message is feedback on a
delivered file), `BUILTIN`. Acceptance: test passes; `revisions.md` format defined.

**T8 · Conversion screens, store listing, launch template** (M) — #6, #7, #8. Files: `skills/ui-screens/conversion.md`,
`skills/app-store-assets/listing.md` (+ `BUILTIN` file lists), `templates/12-campaigns/11-campaign-product-hunt-launch.md`,
`skills/social-formats/reference.md`. Acceptance: skills and templates tests pass; each new file is referenced from its `SKILL.md`.

**T9 · Polish pass and brand voice** (M) — #4, #9, #10. Files: `skills/ux-review/signs.md`, `skills/ui-screens/SKILL.md`,
`skills/graphic-design/SKILL.md`, `skills/brand-kit/{SKILL.md,reference.md}`, `skills/creative-review/reference.md`,
`skills/social-formats/publishing.md`, `skills/NOTICE.md` (new sections: unslop CC-BY-4.0 with the changes made, ECC MIT,
Anthropic knowledge-work plugins Apache-2.0, founder-skill MIT). Acceptance: tests pass; NOTICE carries each copyright line.

**T10 · Refresh `ad-creative` from marketingskills 2.12 and settings wording** (S) — XMP-11, XMP-03, XMP-12. Files:
`skills/ad-creative/*`, `skills/NOTICE.md` (upstream version), `crates/ui-egui/src/settings_screen.rs` (hover text), briefs' count.

## Not verified

- **What Claude Code 2.1.339 loads under `--setting-sources project,local`**: taken from the code comment (checked on 2.1.325).
  Not re-run, because it needs a prompt. Open points: the account-synced skills and plugins (`~/.claude/skills/synced`,
  `~/.claude/plugins/synced`: `marketing`, `sales`, `small-business`, `expo`, the user's four) and the claude.ai connectors arrived
  after that check; `ecc` was installed on 2026-12-07 at local scope for `~`. One real task with the `system/init` line read settles it.
- **Whether `agy` walks up from `~/CraftCrew/sessions/<id>` to `~/.agents/skills`**: its docs say it walks "from the CWD to the
  repository root", and neither the session folder nor `~` is a repository. `agy` has no offline render; needs one real run.
- **That the `ecc` hook and the foreign MCP servers actually start in a `codex exec` run**: read from the plugin manifest and the
  config, not observed.
- **Whether Codex's `image_gen` tool is available in `codex exec` with a ChatGPT login**: read from the skill's text only.
- **`codex debug prompt-input` was run with no prompt** in an empty scratch folder (and with a probe skill); it printed JSON
  and exited 0 with empty stderr. I did not confirm that it makes no network request, only that it sends no prompt.
- **Licenses**: marketingskills, founder-skills, geo-seo-claude, security-audit-skill and vercel-labs/skills are MIT per the public
  GitHub API (no LICENSE file in the local folders); the `yt-*` pack, `creative-brief` / `client-revisions` / `motion-pricing`
  and the `freehire-*` skills have no license or source in their files; `small-business` has no LICENSE in its folder.
- **Skill bodies were read selectively**: every `SKILL.md` frontmatter, headings and file list; full text only for the A and B
  candidates and the user's own. Grades of D groups rest on description, structure and requirements.
- Media skills (video, animation, image generation, sound), `ffmpeg-skill` and the program question are other units'; `figma`,
  marketingskills `video` and the media skills inside `ecc` are only named here.
- Nothing was installed, no skill or plugin script was run, no MCP server was authenticated or called, `cargo` was not run.
