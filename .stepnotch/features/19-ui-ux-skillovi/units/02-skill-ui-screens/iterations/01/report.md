---
schema_version: 1
iteration: 1
intent: initial
summary: Skill ui-screens - tok brief → tokovi → wireframe → hi-fi iz design systema sa svim stanjima → veličine → prototip → Dev Mode handoff u FigCraft-u, i šest referenci po tipu proizvoda (website, web app, desktop, mobile, e-commerce, productivity); registrovan u BUILTIN.
created_at: '2026-10-16T19:20:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Veličine uređaja i konvencije platformi (iOS HIG, Material 3, macOS, Windows Fluent) su iz opšteg znanja sa stanjem 2026-10, nisu provjerene na izvoru ovdje; skill traži od agenta da kaže šta je koristio."
  - "Prototip komande (proto.interaction.add, proto.flow.add, proto.preview) i devStatus kroz node.set su iz FigCraft repoa 0.6.0; parametri nisu provjereni na pravoj aplikaciji (skill traži app_commands)."
  - "Skill nije isproban sa pravim agentom i FigCraft-om."
---

## Šta je urađeno

- `skills/ui-screens/SKILL.md`: koji referentni fajl za koji tip (čita se samo potreban), koraci
  (`brief.md`, tokovi i `screens.md`, design system iz `ui-design-system`, wireframe sa
  `wireframe-kit` ili šablonima `mobile-app`/`landing-page`/`dashboard`, hi-fi frame po ekranu i
  veličini sa auto layoutom i instancama, sva stanja, veličine, prototip, Dev Mode `readyForDev`
  i anotacije, pregled i izvoz PNG + `flows.png`, `<product>.figcraft`), imena
  `<product>_<flow>_<nn>-<screen>_<w>x<h>`, checklista, šta reći na kraju.
- Šest referenci: `website.md` (breakpointi, grid, obavezne sekcije, obrasci, greške),
  `web-app.md` (navigacija, dashboard, tabele, stanja, tastatura), `desktop-app.md` (macOS HIG i
  Windows Fluent, prozori, meni, prečice), `mobile-app.md` (iOS 393×852 / Android 412×915, safe
  area, tab/navigation bar, 44 pt / 48 dp, onboarding i dozvole, Dynamic Type), `ecommerce.md`
  (home, lista, stranica proizvoda, korpa, checkout, narudžbe), `productivity.md` (capture,
  organizacija, rad, pregled, offline i sinhronizacija, prečice).
- Registrovan u `BUILTIN` (svih 7 fajlova); red u `docs/GUIDE.md` 6.8.
