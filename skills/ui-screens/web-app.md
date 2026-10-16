# Web app, SaaS, dashboard

**Sizes:** 1440 × 900 main, 1280 × 800 minimum desktop, 1024 tablet; a mobile 390 view for the
2–3 tasks people do on the phone. Layout: sidebar 240–280 (collapsible to 64) or top nav; content
area with a max width for forms (~720).

**Required:**
- Navigation: sidebar or top bar with ≤ 7 main sections, the current one clear; account menu;
  search or command palette (⌘K) for larger apps.
- Dashboard: the few numbers that matter, with period and comparison; each card leads somewhere.
- Lists/tables: column headers with sorting, filters and search above, bulk actions on selection,
  pagination or infinite scroll, row actions on hover and in a menu, density setting if dense.
- Detail and edit views, create flows (modal for short, page for long), settings, onboarding
  (first-run empty states that teach), notifications.
- States: empty (with the first action), loading (skeletons, not spinners for whole pages), error
  (inline for fields, banner for the page), no results for filters, no permission.

**Patterns:** primary action top right of the content area; destructive actions confirm with what
will be lost (or undo); forms validate on blur, errors next to the field; keyboard: Tab order,
Enter submits, Esc closes; numbers right-aligned in tables.

**Common mistakes:** charts without labels or units; everything bold; modals on top of modals;
settings scattered; no empty states; hover-only actions with no other way.
