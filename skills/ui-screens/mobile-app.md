# Mobile app (iOS, Android)

**Sizes:** iOS 393 × 852 pt (iPhone 16/17 class; check 375 × 667 for small phones), Android
412 × 915 dp. Safe areas: iOS status bar ~59 pt (Dynamic Island) and home indicator 34 pt;
Android status bar 24–48 dp and gesture bar ~24 dp. Export at 3× (iOS) / xxhdpi.

**iOS (HIG):** tab bar at the bottom with 3–5 items (49 pt + home indicator), large titles that
collapse, navigation bar with back on the left, sheets for focused tasks, swipe actions on rows,
SF Pro, SF Symbols, touch targets ≥ 44 × 44 pt.

**Android (Material 3):** navigation bar at the bottom (80 dp) with 3–5 items or a navigation
drawer, top app bar 64 dp, FAB for the main action where it fits, bottom sheets, Roboto/the brand
font, Material icons, touch targets ≥ 48 × 48 dp, system back gesture.

**Required:** launch/onboarding (≤ 3 screens, skippable, permission asks with a reason, at the
moment they are needed), sign in/up (with Apple/Google where it fits), the main tab screens,
detail, create/edit, settings, profile; states: empty, loading, error, offline, no permission.

**Patterns:** thumbs reach the bottom: main actions low; one primary action per screen; lists with
48–72 rows; pull to refresh; inputs ≥ 16 pt (no zoom on iOS), the right keyboard type; dark mode;
Dynamic Type / font scaling up to ~200% without breaking.

**Common mistakes:** tiny tap targets; content under the notch or home indicator; web-style
hamburger menus for main navigation; iOS and Android made identical against their conventions;
asking for every permission at launch.
