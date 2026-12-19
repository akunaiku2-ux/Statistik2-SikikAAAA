# Design and architecture study: Rhythm (cromaguy)

| Field | Finding | Evidence |
|---|---|---|
| Source | https://github.com/cromaguy/Rhythm | README, GPL license, adaptive layout, window-size, artwork palette, player and theme source inspected at upstream `main` commit `a5d230d5fe7dfb4b056a8158357bed826f0a84ea`; accessed 2026-12-18. |
| License | GPL-3.0-or-later | Root LICENSE states GNU GPL version 3; inspected Kotlin source headers also identify GPL-3.0-or-later. Study copies no code/assets. Any future reuse requires preserving applicable GPL obligations and review against this repository's license. |
| Project | Open-source Android music player using Compose and Material 3 Expressive | README and code. Project claims, including privacy/feature statements, are not independently verified here. |

## Scope and reuse boundary

This is a large, actively developed music-player app rather than a small design-system sample. I reviewed its README, root license, adaptive two-pane/window-size code, a mini-player, a portion of its full expressive player, artwork-derived color policy, and root theme implementation. No source, screenshots, icons, album art or other assets are copied. The findings are specific to inspected source and do not establish app-wide behavior or accessibility compliance.

## Observations and StatForge applications

1. **Adapt content arrangement using the available window and posture.** `AdaptiveTwoPaneLayout` switches from vertically stacked panes to a weighted side-by-side `Row` for landscape tablet or book/separated posture; `WindowSizeUtils` reads the current Compose window container dimensions through `LocalWindowInfo`. **StatForge:** use current window bounds rather than physical-device assumptions, and adapt workspace content—not just navigation chrome—between compact and expanded widths. Validate whether its 600dp threshold, aspect/orientation branch and spacing work for StatForge's own content; do not copy the exact threshold as a universal breakpoint.
2. **Keep visual dynamism separate from semantic information.** `PlayerArtworkColorPolicy` derives a player-specific M3 scheme from album artwork while preserving the chosen light/dark polarity. **StatForge:** artwork-derived hues are not suitable as a global palette for statistics. Keep chart series, significance, missingness, warnings and variable types anchored to stable semantic colors; if decorative dynamic surfaces are considered, constrain them to non-semantic surfaces and test contrast in both themes.
3. **Treat expressive shape/motion as a controlled design layer.** The expressive player and mini-player include stateful artwork/control shapes, transitions and interactions. **StatForge:** expressive shape and motion can distinguish selected/expanded states, but should not reduce legibility in dense data tables or analysis controls. Honor reduced-motion preferences and avoid decorative animation in critical progress/results paths.
4. **Make compact controls retain a meaningful larger-screen counterpart.** The repository has separate mini-player and full-player surfaces, and README presents phone/tablet layouts. **StatForge:** compact workspace navigation and contextual controls should map to the same persistent workspace actions on expanded screens, without making tablet-only content inaccessible on phones.
5. **Treat haptics as feedback, not the only signal.** `ExpressiveMiniPlayer` invokes light/heavy haptic feedback for interactions and also renders visible controls/icons/text. **StatForge:** haptics may reinforce actions such as Run completion or selection, but every outcome must remain visible and accessible without vibration (including on devices with haptics disabled).
6. **Model feature surfaces as maintained product scope.** The source tree includes player, lyrics, settings, widget and tests, while README describes multiple surfaces. **StatForge:** every committed route/action must have a real, testable purpose; do not infer completeness from a polished primary screen. This reinforces the no-dead-UI acceptance criterion, not a claim about all Rhythm features.
7. **Use architecture claims cautiously.** README describes MVVM, Clean Architecture, Kotlin, Coroutines and Flow; inspected player source shows flows collected by Compose and a `MusicViewModel` boundary, but this limited review does not verify all modules or the claimed architecture globally. **StatForge:** retain explicit state/action boundaries and testable policy helpers; make architecture decisions from its own contracts and source rather than copying this project's whole structure.

## Inspected paths

- `README.md` — project scope, Material 3 Expressive, tablet/foldable and feature claims, and its stated technology/architecture.
- `LICENSE` — GNU GPL version 3.
- `app/src/main/java/chromahub/rhythm/app/shared/presentation/components/bottomsheets/AdaptiveTwoPaneLayout.kt` — posture/size-based stacked versus side-by-side layout.
- `app/src/main/java/chromahub/rhythm/app/util/WindowSizeUtils.kt` — current window container dimensions from `LocalWindowInfo`.
- `app/src/main/java/chromahub/rhythm/app/shared/presentation/components/player/ExpressiveMiniPlayer.kt` — interactive compact player, visible controls and haptic calls.
- `app/src/main/java/chromahub/rhythm/app/shared/presentation/screens/player/ExpressivePlayerScreen.kt` — expressive player state, posture access, playback flow collection and color-policy use (partial source inspection).
- `app/src/main/java/chromahub/rhythm/app/shared/presentation/components/player/PlayerArtworkColorPolicy.kt` — artwork-derived palette, polarity, cache and background dispatch.
- `app/src/main/java/chromahub/rhythm/app/shared/presentation/theme/Theme.kt` — static/custom schemes, optional Android 12+ system dynamic color, and other dynamic-theme pathways.

## Limits and cautions

The repository is GPL-3.0-or-later; this study intentionally takes design lessons only and does not import its code or assets. GPL status is recorded accurately rather than called incompatible with the root repository's GPL-3.0. README feature/privacy claims are project statements, not findings of this review. The two-pane helper's docstring describes portrait/phone stacking and landscape-tablet side-by-side, but its implementation is a simple width/height/posture test; it should not be mistaken for a complete adaptive-window or hinge-avoidance policy. Dynamic palettes from media artwork are deliberately not adopted for statistical semantics. No claim is made that Rhythm's APIs or UI meet StatForge's pinned dependency versions, accessibility requirements, or full UX laws.
