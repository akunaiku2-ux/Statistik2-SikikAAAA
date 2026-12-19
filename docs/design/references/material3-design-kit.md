# Design reference study: Material-3-Design-Kit (devrath)

| Field | Finding | Evidence |
|---|---|---|
| Source | https://github.com/devrath/Material-3-Design-Kit | README, LICENSE, theme sources and sample component navigation inspected at upstream `main` commit `4d26a5a84cb594b6f3150e2220e3d0a60c904251`; accessed 2026-12-18. |
| License | Apache License 2.0 | Repository LICENSE and README license statement agree. This study copies no code or visual assets. Any reuse must follow license notices/attribution conditions. |
| Project | Community educational Android/Compose component catalog | README describes Material 3 and Compose explanations, code samples, links to official Material resources, and widget demonstrations. Not an official Google library or normative specification. |

## Scope and reliability

Inspected the README's component list, color-system and Dynamic Color explanations, M2-to-M3 comparison, typography section and theme example; also inspected `Color.kt`, `Theme.kt`, `Type.kt`, and `MainActivity.kt`. The repository contains a demonstrator application organized around component activities, a sample color scheme/theme, and educational prose. It is useful as a navigable example catalog, not as a complete design-token specification. Some README explanations and code comments are simplified or stale; resolve behavior against the official Material 3 and Android documentation and the app's pinned Compose/Material3 APIs.

## Useful patterns and StatForge application

1. **Treat theme as semantic roles, not isolated literal colors.** The sample `Color.kt` declares paired light/dark roles (primary/onPrimary, containers, surface/onSurface, outline, error, inverse roles) and product-specific custom roles. `Theme.kt` maps those roles into `lightColorScheme`/`darkColorScheme`. **StatForge:** define role-named tokens and typed palettes in `core-designsystem`, including contrast pairs; keep brand accents distinct from status/severity colors. Validate contrast and color-only meaning independently.
2. **Choose dynamic color deliberately.** The sample theme exposes a `dynamicColor` switch and selects platform wallpaper-derived light/dark schemes on Android 12+; otherwise it uses explicit static palettes. **StatForge:** use the master prompt's branded fixed palette by default; only offer dynamic color if it remains an explicit opt-in and preserves required semantic colors/contrast. Provide static light and dark fallback themes. Dynamic color is optional, not a universal Material requirement.
3. **Keep theme selection centralized.** `MaterialAppTheme` wraps app content in `MaterialTheme` and provides typography/color scheme from one root. **StatForge:** centralize theme policy and tokens in the design-system module rather than locally overriding colors in each workspace; keep any system-bar behavior edge-to-edge compliant and driven by the actual active surface.
4. **Use the catalog as a component inventory, not a mandate.** `MainActivity` links to separate examples for buttons, text fields, selection controls, tabs, toolbars, bottom bars, drawers, sheets, dropdowns and dialogs. **StatForge:** map each required component to a real workspace need and document states (disabled, focus, validation, loading, empty, error); avoid adding a widget just because the catalog demonstrates it.
5. **Build typography from hierarchy and readable roles.** `Type.kt` shows the Compose `Typography` customization seam and the README discusses headline/title/body/label families, but the actual sample overrides only `bodyLarge` and comments out other roles. **StatForge:** specify a complete, measured type scale from its own design language, preserving readable line heights and supporting font scaling. Do not derive a production typography system from this incomplete sample.
6. **Use official sources to settle token meaning.** The README links to Material color roles, key colors/tones, theme builder, typography, shape, and elevation documentation. **StatForge:** use these official references for the normative semantics; this repository is an index and an implementation example only.

## Inspected paths

- `README.md` — component coverage, color role descriptions, dynamic/custom themes, M2/M3 notes, typography, and official links.
- `LICENSE` — Apache License 2.0.
- `Application/app/src/main/java/com/istudio/materialapp/ui/theme/Color.kt` — generated-looking light/dark role constants and custom role examples.
- `Application/app/src/main/java/com/istudio/materialapp/ui/theme/Theme.kt` — scheme construction, Android 12+ dynamic color branch, root MaterialTheme, and system bar changes.
- `Application/app/src/main/java/com/istudio/materialapp/ui/theme/Type.kt` — partial Typography override.
- `Application/app/src/main/java/com/istudio/materialapp/MainActivity.kt` — theme root and component-catalog activity links.

## Caveats

The sample's `Theme.kt` comment says pre-Android-12 falls back to “material-2 colors,” although its constants are supplied to Material 3 `lightColorScheme`/`darkColorScheme`; comments around that branch are inaccurate. Its status bar is set to the primary color and uses a light-status-bar flag derived directly from `darkTheme`, an approach not adopted as StatForge edge-to-edge guidance. The README's token prose is educational shorthand, not authoritative role definitions. No claims are made that the sample builds against StatForge's pinned toolchain or that its custom component examples satisfy StatForge accessibility, responsive layout, M3 Expressive, or UX requirements.
