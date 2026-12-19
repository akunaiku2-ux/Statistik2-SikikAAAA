# Design study: Orion Store (2.0 native)

| Field | Finding | Evidence |
|---|---|---|
| Source | https://github.com/RookieEnough/Orion-Store | README, architecture, and Kotlin UI files inspected at upstream `main` commit `2f6ad989af397c4a2e35b23c5997043a2259fe51` through GitHub API. Accessed 2026-12-18. |
| Product | Native Android app-store client, rewritten in Kotlin/Compose with Material 3 Expressive | README section “Orion Store 2.0 · Native at last”; `ARCHITECTURE.md` overview. |
| License | GNU GPL version 3 | Repository `LICENSE` begins with GNU General Public License Version 3; `LICENSE` is checked directly, not inferred from badge. |
| UI architecture | Single Activity + MVVM, a root host driven by view-model state, overlays/sheets, feature screens | `ARCHITECTURE.md` flow and feature map; `OrionActivity.kt`, `ui/Root.kt`, `ui/MainViewModel.kt`. |

## Copyright and reuse boundary

This study records observable interaction and design-system patterns only. No Orion source code, images, font files, icons, or other assets are copied into StatForge. Orion's GPL-3.0 license is recorded accurately; it is not described as inherently incompatible with this repository, whose root license is also GPL-3.0. Any future code reuse would still require a deliberate license/attribution review. The focus here is design research, not code reuse.

The README's “zero trackers” copy also describes an optional Unity Ads rewarded-video quest and a remaining `FullScreenWebViewDisplay` component. That privacy/product claim is specific to Orion and is not transferred to StatForge.

## Observed design patterns (observation → StatForge application)

1. **Expressive theme is a system, not isolated effects.** `ui/Theme.kt` calls `MaterialExpressiveTheme` with a color scheme, typography, and `MotionScheme.expressive()`. It also provides an instant-motion scheme when the user's reduced-motion preference is active. **StatForge application:** keep theme, typography, and motion choices centralized in `core-designsystem`; honor a reduced-motion setting rather than sprinkling unrelated animations.
2. **Surface modes have distinct intent.** Orion supports system/light/dark plus Dusk and OLED branches; dynamic Material You is optional, and OLED explicitly makes core backgrounds black. **StatForge application:** offer dynamic color with a high-contrast academic palette and true-black AMOLED mode; verify role contrast rather than copying Orion's palette values.
3. **Typography distinguishes hierarchy and emphasis.** The theme builds the M3 type scale, uses emphasized roles for editorial headlines, scales supported text sizes, and allows font selection. The implementation also fetches some fonts on demand. **StatForge application:** use a legible type scale and emphasized roles sparingly, with tabular figures for statistics; keep the app's default typographic experience usable offline and avoid copying bundled/font assets.
4. **Navigation changes with window width.** `ui/Root.kt` derives a width class; phones use a bottom dock, while wide windows default to a `NavigationRail` (with top/bottom alternatives). It keeps navigation state and accounts for system insets. **StatForge application:** use compact bottom navigation on phones and rail plus split content on expanded widths; derive this from window size classes and test resizing/foldables.
5. **Dense content is progressively disclosed.** `ui/StoreScreen.kt` uses adaptive grids, bounded content width, grouped collections, filters, and a “more” path instead of placing every catalog item in one flat list. **StatForge application:** present methods and output as searchable, grouped catalog/result sections; keep primary actions and context visible without uniform-card repetition.
6. **Loading and empty states are designed states.** The store uses skeleton content while loading, a purposeful empty state, pull-to-refresh feedback, and item-level progress indicators. **StatForge application:** use truthful loading/progress from `EngineJob.poll()`, explain empty/error states, and never substitute decorative progress for work status.
7. **Motion is semantic and has an off switch.** Architecture and UI sources show spring press feedback, staggered reveal, shared-element handoff, progress motion, and an explicit “Disable Animations” path mapping M3 motion tokens to `snap()`. **StatForge application:** reserve motion for state/relationship changes (e.g. selection, loading, canvas manipulation); keep it interruptible and honor reduced motion.
8. **Edge-to-edge is paired with explicit inset handling.** `OrionActivity.kt` configures transparent system bars; `Root.kt` applies status/navigation inset padding and avoids an extra opaque scaffold fill. **StatForge application:** draw behind system bars but centralize inset handling and test camera cutouts, gesture/three-button navigation, and large text.

## Source locations checked

- `README.md` — product framing, native rewrite, and public-source catalog approach.
- `LICENSE` — GPL-3.0 text.
- `ARCHITECTURE.md` — Compose/M3E stack, single-activity/MVVM flow, feature map, design-system conventions and checks.
- `app/src/main/java/com/orion/store/ui/Theme.kt` — theme modes, typography, font scaling, expressive motion and reduced-motion fallback.
- `app/src/main/java/com/orion/store/ui/Root.kt` — width-class navigation, rail/dock options, insets, saved tab state, Back handling.
- `app/src/main/java/com/orion/store/ui/StoreScreen.kt` — adaptive grid, filters, loading skeleton, empty state and per-item progress.
- `app/src/main/java/com/orion/store/OrionActivity.kt` — Activity setup and edge-to-edge system bars.

## Limits of this study

This is source inspection, not a visual QA or accessibility audit of Orion. The study does not claim measured contrast, TalkBack quality, or performance characteristics. Those are not adopted as facts without independent verification in StatForge.
