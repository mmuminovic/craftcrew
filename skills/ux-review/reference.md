# Criteria (score 1–5)

| # | Criterion | 5 means | Look at |
|---|---|---|---|
| 1 | **Status and feedback** | every action answers at once (pressed, loading, saved, error) | buttons, forms, async actions |
| 2 | **Match with the real world** | users' words, familiar icons, logical order | labels, menus, copy |
| 3 | **Control and freedom** | back, cancel, undo everywhere; nothing destructive without a way back | dialogs, deletes, flows |
| 4 | **Consistency** | same component, word and position for the same thing; follows the design system and the platform | buttons, nav, spacing, type |
| 5 | **Error prevention and recovery** | constraints and defaults prevent errors; messages say what happened and how to fix it, next to the field | forms, empty and error states |
| 6 | **Recognition over recall** | options visible; no need to remember from screen to screen | navigation, forms, search |
| 7 | **Efficiency** | few steps for the main tasks; shortcuts, defaults, bulk actions for frequent users | main flows (count steps) |
| 8 | **Hierarchy and clarity** | one primary action per screen; the eye goes to what matters; minimal noise | layout, weights, color use |
| 9 | **Accessibility** | contrast AA (4.5:1 text, 3:1 large text and UI parts), body ≥ 16 px on mobile, targets 44 pt / 48 dp (web ≥ 24 px), visible focus, not color alone, labels on inputs | colors from layers, sizes, states |
| 10 | **States and edge cases** | empty, loading, error, long content, offline, no permission all designed | every list, form and async screen |
| 11 | **Platform rules** | the product type's rules from `ui-screens` are met | its reference file |
| 12 | **Typography** | a clear hierarchy from a few text styles; body lines 45–75 characters on the web; text contrast AA; layouts survive Dynamic Type / font scaling to about 200 % (nothing cut, overlapping or truncated that matters); no fallback font: the planned family everywhere | text styles (`ui-design-system` › Type scale), `text.missingFonts`, screens zoomed in |
| 13 | **Own character** | no sign of a generated look ([signs.md](signs.md)); one rich moment a screen and quiet chrome around it; with another product's name on it, the screen would not fit | the signs listed, the level (heavy, light, none) |

Overall: the average, one decimal.

# Severity

- **Critical:** blocks a main task or loses data/money (no way to pay, can't recover a deleted item).
- **Major:** slows or confuses most users, or fails accessibility for some (low contrast on key text, hidden primary action).
- **Minor:** friction in less common paths, inconsistencies.
- **Cosmetic:** polish (alignment, spacing, wording).

# Template

```markdown
# UX review: <name>

Product: <type, platform> · Users and tasks: <…> · Reviewed: <file / screens> · Assumed: <…>

| Criterion | Score | Evidence |
|---|---|---|
| Status and feedback | 3 | Settings › Save gives no confirmation. |
| Typography | 4 | Orders › table: amounts not in tabular figures, columns jump. |
| Own character | 2 | Home: gradient headline, emoji in every card title, three shades of violet for text. |
| … | | |

**Overall: 3.6 / 5**

## Problems
| # | Severity | Screen › element | Problem | Why | Fix |
|---|---|---|---|---|---|
| 1 | Critical | Checkout › Pay | … | … | … |

## Generated look: <heavy | light | none>
- <screen › element>: <the sign> → <the fix, with the value>
- …

## Quick wins
- …

## What works
- …

Screens: `review/<screen>.png`
```
