# Design and architecture study: android/compose-samples

| Field | Finding | Evidence |
|---|---|---|
| Source | https://github.com/android/compose-samples | README, Apache LICENSE, Reply/JetNews source and JetNews instrumentation tests inspected at upstream `main` commit `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`; accessed 2026-12-18. |
| License | Apache License 2.0 | Repository `LICENSE` text checked directly. Any future code reuse must preserve license, copyright, NOTICE and modified-file notices as applicable. This study copies no source. |
| Project | Official Android/Jetpack Compose samples | README describes independent Android Studio projects covering different use cases, complexity levels and APIs. |

## Study scope and reuse boundary

The repository is a collection, not one canonical production architecture. I inspected **Reply** for adaptive navigation and foldable/list-detail behavior, **JetNews** for state and UI-test seams, plus the root README for sample intent. No sample code, screenshots, images, or resources are copied into StatForge. API choices and architecture must be checked against StatForge's own frozen contracts and current dependencies rather than copied wholesale.

## Observations and StatForge applications

1. **Adapt both navigation chrome and content layout.** Reply selects bottom navigation, rail, or permanent drawer from adaptive window size and posture; on an unfolded book-like fold it uses a dual pane, while compact windows stay single pane. Its navigation wrapper consumes window posture and display features, not only device labels. (`Reply/ui/ReplyApp.kt`, `Reply/ui/navigation/ReplyNavigationComponents.kt`, `Reply/ui/utils/WindowStateUtils.kt`.) **StatForge:** select bottom pill/FloatingToolbar on compact windows and rail + list/detail or split workspace on expanded windows; account for folds and avoid the hinge. Resize behavior is based on available window size.
2. **Make adaptive decisions explicit and testable.** Reply maps `WindowSizeClass` and `FoldingFeature` into small enums (`SINGLE_PANE`/`DUAL_PANE`, navigation type, posture) before rendering. **StatForge:** use similarly small layout-state decisions so a phone/tablet/fold state does not leak scattered width conditionals throughout workspace composables.
3. **Keep rendering state separate from business logic.** JetNews `HomeViewModel` owns a private mutable state flow, derives a sealed `HomeUiState` that distinguishes `NoPosts` and `HasPosts`, and exposes it to UI. Data dependencies enter through a repository. **StatForge:** model loading/data/error explicitly, keep raw engine strings and gateway dispatch outside composables, and inject `EngineGateway`/repository at boundaries.
4. **Use stable callbacks and hoisted state at screen boundaries.** JetNews `HomeFeedScreen` receives explicit UI state, list state, snackbar host, and callbacks. Its Compose test supplies those values directly without driving repository internals. **StatForge:** workspace screens should be independently renderable with explicit state/actions, enabling deterministic previews and focused tests against fake engine responses.
5. **Test observable behavior, not implementation details.** JetNews tests assert visible text or a snackbar produced by error state; the app-level tests exercise a visible navigation action and resulting screen. **StatForge:** tests should assert workspace transitions, human-readable error surfaces, and the sample-to-result user path; do not only test private helper methods. A fixture/fake gateway keeps those tests deterministic.
6. **Preserve navigation/state intentionally.** Current JetNews navigation state keeps per-top-level back stacks with saveable state decorators and handles incoming intents; Reply handles Back to dismiss an open drawer before leaving the screen. **StatForge:** preserve important per-workspace scroll/draft state across navigation, support predictive/system Back, and close transient sheets/drawers first.
7. **Use varied sample complexity as a design tool.** README describes JetNews as a typical Material app with architecture/UI testing, Jetchat for state/input, Jetsnack for a custom design system/custom layouts, Jetcaster for dynamic theming and insets/local storage, Reply for adaptive UI, and JetLagged for custom graphics. **StatForge:** take targeted patterns from a sample appropriate to each requirement; no single example is treated as proof of production fitness.

## Files inspected

- `README.md` — sample list, intended scope, feature descriptions.
- `LICENSE` — Apache 2.0 terms.
- `Reply/app/src/main/java/com/example/reply/ui/ReplyApp.kt` — width class/fold posture to one- or two-pane content.
- `Reply/app/src/main/java/com/example/reply/ui/navigation/ReplyNavigationComponents.kt` — NavigationSuite type, rail/bar/drawer and Back handling.
- `Reply/app/src/main/java/com/example/reply/ui/utils/WindowStateUtils.kt` — explicit posture/navigation/content enums.
- `JetNews/app/src/main/java/com/example/jetnews/ui/home/HomeViewModel.kt` — sealed render state from private StateFlow and injected repository.
- `JetNews/app/src/main/java/com/example/jetnews/ui/navigation/NavigationState.kt` and `Navigator.kt` — top-level stacks, saveable entry state, navigation transitions.
- `JetNews/app/src/androidTest/java/com/example/jetnews/HomeScreenTests.kt` — screen rendered with explicit state/callbacks; snackbar assertion.
- `JetNews/app/src/androidTest/java/com/example/jetnews/JetnewsTests.kt` — visible app launch, post open, and navigation behavior.

## Limits

Samples illustrate APIs and approaches, not universal recommendations. This review does not assert that every sample currently builds in StatForge's toolchain, that Reply's exact NavigationSuite API matches the app's pinned dependencies, or that the screenshots meet StatForge's UX/accessibility requirements. StatForge implementation remains subject to its own GitHub CI and tests.
