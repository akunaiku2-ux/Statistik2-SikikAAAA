# APP Task Ledger

Master prompt: `docs/agents/app/MASTER_PROMPT.md` (CHARTER v2.0.0). Status vocabulary: `TODO`, `IN_PROGRESS`, `DONE`, `BLOCKED_EXTERNAL`. Exactly one task may be `IN_PROGRESS`.

| ID | Task | Acceptance / special criteria | Status | Evidence |
|---|---|---|---|---|
| A-001 | Audit lingkungan & ADR-0001 | Audit JDK/SDK/Gradle, CI/gh, verify AGP/Kotlin/Compose/Material3 and compileSdk with source evidence and CI. | DONE | CI Android #50437021858: JDK17, Android SDK setup, Gradle setup, wrapper `--version` passed; CI Guard #50437021842 passed. Official AGP 9.5 notes establish Gradle ≥9.6/JDK17/API37; official BOM mapping resolves 2026.12.00 to Compose UI 1.13.1 + Material3 1.5.0; official UI notes require compileSdk API 37 minor 1. ADR records current mismatch and PLATFORM SDK request #82. License-report diagnostics remain separately requested in Issue #77; no app-build pass claimed. |
| A-002 | Studi desain: Orion-Store | `docs/design/references/orion-store.md` | DONE | Read README, ARCHITECTURE, LICENSE, Theme.kt, Root.kt, StoreScreen.kt and OrionActivity.kt at upstream commit `2f6ad989`; recorded concrete patterns, GPL-3.0, reuse limits, attribution, and StatForge adaptations. CI Guard #50437528490 passed. No code/assets copied. |
| A-003 | Studi desain: compose-samples | `docs/design/references/compose-samples.md` | DONE | README/LICENSE and Reply/JetNews implementation/tests reviewed at upstream `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`; concrete adaptation, limits and Apache-2.0 boundary recorded. CI Guard #50437575111 passed. No code/assets copied. |
| A-004 | Studi desain: Material-3-Design-Kit | `docs/design/references/material3-design-kit.md` | DONE | README/LICENSE and theme/component catalog source reviewed at upstream `4d26a5a`; evidence, caveats and StatForge applicability recorded. CI Guard #50437697615 passed. No code/assets copied. |
| A-005 | Studi desain: Rhythm | `docs/design/references/rhythm.md` | DONE | README, GPL-3.0 LICENSE and adaptive/player/theme sources reviewed at upstream `a5d230d`; source-backed study records reuse boundary, applications and limits. CI Guard #50437867780 passed; no code/assets copied. |
| A-006 | Studi desain: getartcraft.com | `docs/design/references/getartcraft-storytold.md` | DONE | Official root site and full `/apps` catalog reviewed; editorial lessons, unverified product claims and website-license boundary documented. CI Guard #50438067677 passed; no copy/assets reused. |
| A-007 | Studi desain: storytold | `docs/design/references/getartcraft-storytold.md` | DONE | Queried public org inventory (97 repos, point-in-time); confirmed license diversity; audited GridCraft README, MIT/Apache LICENSE/NOTICE, visible-grid and selection source/tests at `9bdd8e9`; findings and reuse limits recorded. CI Guard #50438137594 passed; no code/assets copied. |
| A-008 | Sintesis bahasa desain | `docs/design/design-language.md` (token terpadu + alasan) | DONE | Reconciled all six studies with B.3/B.4/B.5 and accessibility constraints; superseded unsupported palette/significance/density/API assertions with evidence-qualified tokens and acceptance targets. CI Guard #50438242484 passed; not a claim of UI implementation or Android build success. |
| A-009 | Kerangka Gradle | Settings auto-include, bridge kondisional, root/wrapper/properties/catalog/modules compile; `assembleDebug` green in CI. | BLOCKED_EXTERNAL | APP modules use API 37/minor 1 DSL. SDK provisioning resolved by PLATFORM PR #86, Issue #82 closed; SDK-only run #50439534402 passed. Standard PR license gate remains failing. Hosted verifier #50449471025 exposed the build blocker in PLATFORM-owned `android-app/engine-bridge/build.gradle.kts:21`: AGP 9.5 rejects Provider values passed to Android SourceSet `srcDir`; all APP module checks stop before compilation. PLATFORM Issue #100 tracks the fix. No build pass; revisit every task boundary. |
| A-010 | `engine-api` | A.7.2 interface, typed JSON parser tolerant of unknown fields, human-readable error mapper, loader, fixture tests. | BLOCKED_EXTERNAL | Typed models, lenient decoder, JSON fixtures, loader tests and safe error-mapper tests are committed in `661add2`. Verifier #50449471025 identified a blocker in PLATFORM-owned `engine-bridge/build.gradle.kts:21` (Provider passed to AGP Android SourceSet API), so all Android Gradle tasks fail before APP code compiles. PLATFORM Issue #100 requests correction; no Kotlin tests pass. Keep blocked and resume once GitHub verification clears the external bridge configuration. |
| A-011 | `core-designsystem` | `MaterialExpressiveTheme`, tabular typography, dynamic/academic colors, AMOLED, components. | BLOCKED_EXTERNAL | Theme, palette, tnum, shape and component source plus unit tests are committed in `09c72af`. GitHub verifier #50449471025 fails before any APP Kotlin compilation due to PLATFORM-owned `engine-bridge/build.gradle.kts:21` using Provider in Android SourceSet `srcDir`; exact AGP error is recorded in `docs/blockers/app.md`. PLATFORM Issue #100 opened. No local SDK/build/test; resume after hosted bridge configuration fix. |
| A-012 | `core-common` | APA number formatting, dispatcher, `values-in`/`values` i18n helpers. | BLOCKED_EXTERNAL | Added APA formatter, injectable dispatchers used by repository/shell, locale-explicit resource lookup and `values`/`values-in` fallback, plus unit tests in `1abac82`. GitHub verifier #50450062452 ran its hosted license diagnostic successfully but all independent Gradle checks failed configuring PLATFORM-owned `engine-bridge/build.gradle.kts:21`, before APP code compiles. Issue #100 requests PLATFORM fix. Source/test completion is not claimed; resume after GitHub bridge/build checks unblock. |
| A-013 | Shell aplikasi | Edge-to-edge Activity, adaptive nav, Predictive Back, honest engine-not-installed screen. | IN_PROGRESS | Added width-responsive bottom NavigationBar/NavigationRail (600dp breakpoint), system Back navigation to the primary Data workspace, and retained safe-drawing edge insets plus explicit missing-engine notice; no implementation worktree verification attempted. GitHub verification blocked by Issue #100. Continue B.5 review and hosted checks after PLATFORM fix; no local SDK/build/test. |
| A-014 | Walking skeleton E2E | Sample → method → Run → result with fake test; four navigable workspaces with real content. | TODO | — |
| A-015 | Data Studio: grid | Virtualized windowed paging, pinned headers/columns. | TODO | — |
| A-016 | Data Studio: inspector | `ModalBottomSheet`, sparkline, missingness, measurement level. | TODO | — |
| A-017 | Data Studio: operasi | Compute/Recode/Filter/Split/Weight/labels/user-missing + Undo/Redo. | TODO | — |
| A-018 | Data Studio: I/O | SAF import/export formats and one-tap samples. | TODO | — |
| A-019 | Analyze: katalog | Search, grouping, disabled `planned`, `priority`. | TODO | — |
| A-020 | Analyze: pemetaan & opsi | Generic variable sheet, generic options, Guided/Expert. | TODO | — |
| A-021 | Analyze: Guard, profil, Run | `validate_request`, fix chips, profile ButtonGroup, real progress and cancel. | TODO | — |
| A-022 | Analyze: Script Console | `.do`/`.sps`/`.prg`, snippets, `runScript`. | TODO | — |
| A-023 | Output: kartu & tabel | Foldable/comparable editorial cards, APA table with tabular numerals. | TODO | — |
| A-024 | Output: referensi metode | Method & Journal Reference, `why_id`/`why_en`, DOI. | TODO | — |
| A-025 | Output: kerangka grafik | line/band/points/bars/step renderers, crosshair tooltip, generic fallback. | TODO | — |
| A-026 | Output: grafik khusus | Event study, QQ, scree, ROC, KM, IRF, FEVD, volatility, CUSUM, IPMA, forest, funnel, dendrogram, margins, RDD, forecast. | TODO | — |
| A-027 | Output: ekspor | LaTeX/CSV/HTML via `exportTable`, own SVG and HD PNG renderer. | TODO | — |
| A-028 | Canvas: dasar | Pan/zoom, dot grid, constructs, arrows. | TODO | — |
| A-029 | Canvas: konstruk lanjut | Reflective/Formative/Composite, higher-order, Bezier, moderation, auto-layout. | TODO | — |
| A-030 | Canvas: hasil & persistensi | `model_result`, attention markers, `modelImport`, project save/open, autosave, Undo/Redo. | TODO | — |
| A-031 | Verifikasi 6 hukum UX | Tests covering all six UX laws, including three-tap path. | TODO | — |
| A-032 | Haptik, a11y, lokalisasi | Haptics, TalkBack, font scaling, Indonesian/English, AMOLED. | TODO | — |
| A-033 | Tablet/DeX | Adaptive split-pane, rail, resize. | TODO | — |
| A-034 | Performa & ukuran | 100k×30 grid, 5k-point chart, APK size and memory profile. | TODO | — |
| A-035 | Tes UI end-to-end | Compose UI/Robolectric tests; no clipped text. | TODO | — |
| A-036 | Audit lisensi & kebersihan | Permissive Gradle dependencies, remove dead code, A.12 compliance. | TODO | Latest CI Android #50437021858 failed in the license report step before validator, tests, lint, or APK. Diagnostic artifact uploaded but inaccessible from this sandbox; follow-up tracked by PLATFORM Issue #77. |
| A-037 | Integrasi mesin nyata | If bridge exists on main, run real flow; otherwise evidence and revisit at task boundaries. | TODO | — |
| A-038 | Completion Audit putaran 1 | First independent completion audit per A.3.5. | TODO | — |
| A-039 | Completion Audit putaran 2 | Second independent completion audit per A.3.5. | TODO | — |
| A-040 | `FINAL_REPORT.md` | Final report per A.3.5. | TODO | — |

## Serial execution rule

Work only on the first unfinished task in order. Do not set another task `IN_PROGRESS` until the current task is genuinely complete or documented as `BLOCKED_EXTERNAL` under the charter escalation rule.
