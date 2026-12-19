# StatForge design language

> APP synthesis, revision 2.0 · 2026-12-18 · Normative design decisions for APP-owned UI; implementation and API compatibility remain subject to Android CI.

## 1. Product character

**A dependable statistical instrument with a calm editorial voice.** StatForge should feel familiar to researchers who work with data grids, method catalogs, model canvases and journal-style results, while using current Material 3 Expressive interaction patterns where they improve clarity. It must not resemble either a sterile admin dashboard or a playful toy.

Design decisions are subordinate to the master prompt's bridge contract, six UX laws, four-workspace architecture, accessibility requirements and truthful feature-state rules. This document specifies intended design; it is not evidence that every feature is implemented or compiled.

## 2. Evidence and decision principles

The six serial design studies inform this synthesis: Orion Store (expressive Android visual patterns), official Compose samples (adaptive navigation, state/test boundaries), Material-3-Design-Kit (educational token/component index), Rhythm (dense interactive surfaces and responsive layout), getartcraft.com (editorial product framing), and storytold/GridCraft (virtualized spreadsheet interactions and engine/UI separation). Their limitations are recorded in their individual studies. In particular:

- Reference screenshots/code are not copied; patterns are reimplemented against StatForge's contracts.
- Community examples are not normative specifications; official Material/Android documentation and the pinned dependency versions determine API and token behavior.
- Artwork/content-derived colors do not control statistical semantics. Data meaning, significance, diagnostics and variable roles must remain stable across themes.
- A research reference or this specification does not prove implementation, accessibility, performance, or build success.

## 3. Typography and numeric integrity

| Role | Typeface / treatment | Decision |
|---|---|---|
| Interface and prose | Roboto/system sans-serif | Use the platform default unless a bundled font is justified, licensed, size-budgeted and tested. This preserves familiar Android text rendering and avoids an unverified font asset dependency. |
| Results and dense numeric columns | Roboto Mono where available, with `fontFeatureSettings = "tnum"` on tabular figures | Use tabular numerals consistently in statistical tables and aligned numeric summaries; use a legible system fallback. The `tnum` feature, not monospace alone, is the alignment requirement. |
| Hierarchy | Material 3 type roles: display/headline/title/body/label | Use display sparingly; `titleLarge` identifies a method/screen, `bodyMedium` describes it, and label roles serve compact metadata and variable headers. |

Typography scales with user font settings; content may wrap/scroll rather than clip. Statistical symbols (β, SE, p, CI, R²) must remain selectable, spoken intelligibly where practical, and accompanied by unambiguous labels. Do not encode statistical meaning in typography alone.

## 4. Color system

### 4.1 Theme modes

- **Academic light/dark are the stable defaults.** Seed colors: academic ink blue `#345CA8` for light and deep maroon `#8C3A3A` for dark. These are palette-generation inputs, not promises that the raw seed itself is a compliant foreground/background pair. The resolved role colors must be contrast-tested before release.
- **Dynamic Color is an explicit user-selectable alternative** on supported Android versions, not the default. This preserves user agency and statistical reproducibility while honoring the Material You requirement. Dynamic palettes must retain readable semantic roles and must not recolor data categories unpredictably.
- **Pure Black AMOLED is an optional dark surface treatment.** `#000000` may be used for background-level surfaces, while cards/controls use discernible elevated surface roles. Do not flatten every surface to black or sacrifice boundaries and contrast.
- Light and dark academic palettes remain available on older Android versions and when Dynamic Color is unavailable or disabled. Dusk is not retained as a named required mode; it may be reconsidered only if a real user need and testable contrast model are established.

### 4.2 Semantic roles and statistical meaning

Use Material color roles (`primary/onPrimary`, containers, `surface/onSurface`, outline, error and inverse roles) rather than scattering literal colors. Keep brand/action color separate from chart series, categorical group identity, missing values, warnings and inferential status.

**Do not map p-value significance to green/orange/gray as the sole signal.** Statistical significance depends on the analysis' declared α and context; “not significant” does not mean “no effect,” and a fixed color threshold can mislead. Present estimates, intervals and exact p-values; if a declared threshold is relevant, pair explicit text/symbol and accessible semantics with a restrained visual cue. Distinguish warning/error status from analytic categories. Never rely on color alone.

WCAG AA contrast (minimum 4.5:1 for normal text and 3:1 for large text/non-text essential controls, as applicable) is a release target for resolved palette roles, not a claim that the seed hex values already pass. Test academic, Dynamic Color and AMOLED surfaces independently, including disabled/focus/error states and chart marks.

## 5. Shape, elevation and surface hierarchy

Use Material 3 shape roles and a restrained scale: 4dp extra-small, 8dp small, 12dp medium, 16dp large, and 28dp extra-large as initial design tokens subject to API/visual verification. Larger radii identify major editorial/result surfaces; small radii are for chips and compact controls. Avoid giving every component the same card silhouette.

Prefer tonal surface roles (`surfaceContainerLowest` through `surfaceContainerHighest`, where available in the pinned API) to heavy shadows. Reserve visible elevation/shadow for transient or floating layers such as an open sheet or FloatingToolbar. Keep grid, sheet and inspector distinct through tonal hierarchy and dividers, not competing shadows.

Morphing shapes are state feedback, not decoration: use only for meaningful selected/expanded/transition states, keep hit targets stable, and provide a reduced-motion/static alternative.

## 6. Spacing and density

- Base spacing increment: 4dp.
- Screen gutters: 16dp compact, 24dp expanded; verify against actual window size and content width.
- Within-section/card spacing: 12dp; between major sections: 24dp.
- Grid cells may use a compact visual density, but touch-editable controls retain at least 48dp targets or an equivalent accessible interaction target. Row height is an implementation choice to test, not a fixed universal 40dp token.
- Dense result tables may scroll horizontally and vertically; preserve headers, selection feedback and legibility rather than shrinking type to fit.

## 7. Motion and feedback

Use the official `MotionScheme.expressive()` only after confirming it exists in the selected Material 3 dependency. Prefer spring motion for direct manipulation and short, purposeful transitions; avoid prolonged or ambient animation. Suggested starting points for custom spring motion are damping ratio 0.8 and stiffness 380, to be validated on device and adjusted for reduced-motion settings.

| Interaction | Intended feedback | Guardrail |
|---|---|---|
| Canvas snap / node placement | Short spring settle; optional light haptic | Never make vibration the only confirmation; disable/respect system haptic settings. |
| Workspace/profile change | Brief state transition, selection remains obvious | Do not delay navigation or hide content during transition. |
| Analysis run | Real engine progress; indeterminate only when progress is genuinely unknown | Never animate fictitious 0–100 progress. Cancellation and errors remain visible. |
| Result card expand/collapse | Short size/shape transition | Preserve focus, reading position and content availability with motion disabled. |
| Back/navigation | Platform Predictive Back and correct transient-layer dismissal | Follow platform behavior; no custom transition may block Back. |

Material 3 Expressive components (`MaterialExpressiveTheme`, `MotionScheme`, `LoadingIndicator`, `SplitButtonLayout`, `ButtonGroup`, `FloatingToolbar`) are preferred only where confirmed in the pinned library, and only after CI compilation. Experimental APIs must be explicitly opted into; do not claim use before implementation.

## 8. Component and layout patterns

1. **Navigation:** compact windows use a four-destination pill/FloatingToolbar pattern when its API and accessibility semantics are verified; expanded windows use `NavigationRail` and workspace split content. Choose by available window size, not device marketing category. Preserve Predictive Back and state across workspace changes.
2. **Editorial method/result cards:** clear title, concise description, method/status metadata and primary action. Use varied hierarchy, not repeated identical cards. A `planned` method is visibly disabled and cannot imply it runs.
3. **Diagnostic chips:** inline, human-readable issue plus a specific fix action where the contract supplies one. Color supplements text/icon; it is never the only warning channel.
4. **Sheets:** `ModalBottomSheet` for variable mapping and column inspection on compact layouts; on expanded layouts, use a persistent side pane where it improves reach and preserves context. Avoid covering the control needed to resolve a sheet.
5. **Profile selector:** `ButtonGroup` for SPSS/Stata/EViews/SmartPLS/Neutral only if the API is verified; selection state and labels remain understandable to screen readers.
6. **Grid and results:** virtualize/window data from engine paging APIs; do not materialize the full dataset in Compose. Keep sticky headers/identifier columns and keyboard/focus navigation in the same coordinate model as scrolling and selection.
7. **Empty/loading/error states:** say what is happening, what data/method is affected and what action is available. “Engine not installed” is distinct from empty output or a failed analysis.

## 9. Why these decisions fit statistical work

Tabular numerals protect visual comparison across coefficients, standard errors and confidence intervals. Explicit estimates and uncertainty avoid reducing inference to a color-coded threshold. Stable palettes preserve meaning when switching themes or datasets. Adaptive layouts preserve workspace context on phones, tablets and resizable windows. Virtualized grids make the interface responsive without loading all data into the UI layer. Editorial hierarchy helps users scan method choices and outputs without pretending every capability is available.

## 10. Accessibility and quality gates

- Touch targets at least 48dp; visible focus and keyboard navigation for grid, sheets and workspace controls.
- Meaningful localized content descriptions; avoid duplicate or decorative announcements. Charts and sparklines need a textual summary or equivalent data access.
- TalkBack and large font scaling without clipped/truncated required content.
- WCAG AA contrast checks on all shipped theme modes; color is not the sole information channel.
- Honor reduced-motion and system haptic settings.
- Test layouts across compact/expanded/resized windows, light/dark/Dynamic Color, and screen-reader navigation.
- These are acceptance targets, not claims of current compliance; track execution evidence in the APP ledger and CI.

## 11. Reference attribution

Source-specific findings, licenses and reuse limits are in `docs/design/references/`. No source code or assets from those projects are copied into this specification. Orion Store and Rhythm are GPL-3.0/GPL-3.0-or-later; their patterns inform a clean-room implementation. Apache/MIT licensing for other repositories does not cover every third-party asset, trademark or bundled dependency; consult each source's notices before reuse.
