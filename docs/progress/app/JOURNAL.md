# APP Journal

Append-only work log. Evidence is reported narrowly; source-level inspection and Python checks are not Android build evidence.

## 2026-12-18 — Master prompt refresh and current audit

- Read the newly attached APP master prompt (CHARTER v2.0.0, 487 lines). Its SHA-256 is `6d3144434fb1b4b4e1bb2dcf187e356b6bb26259f2b52bfaf60d6d524d1d5a5f`.
- Persisted byte-identical copies at `docs/agents/app/MASTER_PROMPT.md` and the local workspace-only `MASTER_PROMPT_APP.md`; verified the end marker and 2 `# BAGIAN` headings plus 24 numbered `## A.x`/`## B.x` headings.
- Kept the existing APP branch `arena/ab6c2730-statistik2-sikikaaaa` and existing PR #53; no branch switch or repo relocation was performed.
- Current pushed head when initialized: `a6f425de1df57d2e21709ed9ebce0cce073c8869` (`app: capture license converter failure diagnostics`); prompt/ledger commit later advanced head to `b24ace91ce56573b69635a2e67b240654178f2c9`.
- Latest observable CI Android run #50242721759 failed at the composite license-report step. SDK/JDK/wrapper setup passed; tests, lint, and `assembleDebug` did not execute. The GitHub page exposes only generic exit code 1; `gh run view --log-failed` and the API are blocked (EOF / rate limit). No Android pass is claimed.
- `gh auth status` succeeded for `akunaiku2-ux`; repository issue/PR operations are available through gh as observed. Do not use a different repository named in the attachment text; this session's repository and branch are fixed by Arena context.
- Established the B.9 serial task ledger. A-001 is the only active task because environment/version evidence and a completed Android CI build are still missing. All downstream tasks remain TODO pending the serial gate.
- Light checks from the preceding work: report formatter Python syntax and sample conversion/audit succeeded; repository Python unit tests last returned 35 passing tests. These are not Android/Kotlin verification.

## 2026-12-18 — CI diagnostic escalation

- Updated current pushed head after memory/ledger commit: `b24ace91ce56573b69635a2e67b240654178f2c9`; the workspace-only file `MASTER_PROMPT_APP.md` is ignored by local `.git/info/exclude` and is byte-identical to the attached prompt.
- The subsequent Android run #50437021858 used the updated main workflow and failed at the same license report step; JDK/SDK and wrapper passed, and downstream tests/lint/assemble remained skipped.
- `gh run view --log-failed` still failed at GitHub's signed results host with EOF. The Actions jobs API provided full step conclusions. Artifact API confirmed uploaded artifact `statforge-gradle-license-diagnostics-4425330a0d2b54bf0f97c57f33861893e53203d5` (artifact ID 17287824707).
- Attempted `gh run download`; it redirected to `productionresultssa15.blob.core.windows.net`, which is outside permitted outbound hosts, and failed with EOF. No report contents were inferred.
- Opened non-blocking PLATFORM request Issue #77 and commented the artifact-fetch limitation; requested that CI expose the trace in GitHub summary/annotation or issue text. APP continues its own Gradle/config review.
- PR #53 remains open. The exact master prompt, ledger, journal and traceability were committed with trailer `Agent: app`; no merge was performed because the Android verification gate is still failing.

## 2026-12-18 — A-001 audit closed; A-002 started

- A-001 now has source-checked findings in `docs/adr/APP-0001-arsitektur-dan-versi.md`: official AGP 9.5 compatibility (Gradle minimum 9.6.0, JDK 17, API 37 ceiling), official BOM 2026.12.00 mapping (Compose UI/foundation/runtime 1.13.1; Material3 1.5.0), and official Compose UI release notes raising the compile platform to 37.1.
- At A-001 close, module property and CI provisioning were `statforge.compileSdk=36` / `platforms;android-36`; this was recorded as incompatible and reserved for A-009. The A-001 journal's old reference to Issue #77 for SDK provisioning was inaccurate: #77 requests license-report diagnostics; A-009 opened distinct PLATFORM provisioning request #82. APP has not edited `.github/**` or `engine-bridge/**`. `targetSdk=36` and `minSdk=26` remain unchanged.
- This audit is not a build verification: Android run #50437021858 passed JDK/SDK/Gradle/wrapper setup but failed later in license reporting; unit tests, lint, AAR metadata, and APK assembly were skipped. CI Guard #50437021842 passed.
- A-001 is considered complete as an environment/version audit only; A-009/A-036 retain the build/licensing gates. Began A-002 in serial order; no other B.9 task is active.

## 2026-12-18 — A-002 Orion Store source review (in progress)

- Inspected current upstream `RookieEnough/Orion-Store` at commit `2f6ad989af397c4a2e35b23c5997043a2259fe51`: README, `ARCHITECTURE.md`, `LICENSE`, and `Theme.kt`, `Root.kt`, `StoreScreen.kt`, `OrionActivity.kt` via GitHub web/API.
- Verified GPL-3.0 from the LICENSE text. Corrected the reference: GPL-3.0 is not inherently incompatible with this repository (root LICENSE is GPL-3.0), but this design task copies no code/assets and records future reuse requires a deliberate license review. Also corrected claims about “zero trackers”: README describes an optional Unity rewarded-video SDK component; Orion-specific privacy statements are not adopted.
- Documented concrete theme/motion, reduced-motion switch, typography, adaptive navigation, density hierarchy, loading/empty states, and edge-to-edge/inset patterns with file paths and limits. StatForge adaptations are design guidance only, not claims of implementation.
- Remaining A-002 gate: review the staged diff and get GitHub CI Guard evidence for this documentation change; Android compilation is not relevant to this research deliverable and remains unverified globally.

## 2026-12-18 — A-002 completed; A-003 started

- Reviewed the Orion Store reference diff and corrected stale license/privacy assertions; no Orion code or asset reuse was introduced.
- Pushed `a87daa7` (`docs(app): audit Orion Store design reference`). CI Guard run #50437528490 passed.
- Android CI run #50437528511 was canceled by GitHub due to a higher-priority merge-ref request before wrapper verification; it is not a failure or pass for Android build gates. The latest full Android evidence remains #50437021858: report step failure, diagnostic artifact uploaded but inaccessible at its signed blob host, no unit tests/lint/APK.
- Marked A-002 done on its research/documentation acceptance and advanced the sole active task to A-003. PR #53 remains open; do not represent global app build as green.

## 2026-12-18 — A-003 Compose samples review (in progress)

- Read official `android/compose-samples` README and Apache-2.0 LICENSE at upstream main `924e1b5587f54f1a8b48c39aee0f30c2f503f97d`.
- Inspected Reply's `ReplyApp`, adaptive NavigationSuite wrapper and posture enums; inspected JetNews's sealed home UI state/ViewModel, saveable per-top-level navigation state, and instrumentation tests for error/UI/navigation behavior.
- Rewrote `docs/design/references/compose-samples.md` with the sample-specific scope, exact source locations, concrete StatForge applications, licensing boundary, and limits. It explicitly avoids treating all samples as one architecture or claiming their APIs are compatible with StatForge without compilation.
- A-003 remains the only active task until its diff and GitHub CI Guard check are verified.

## 2026-12-18 — A-003 completed; A-004 started

- Reviewed and pushed the Compose samples study as `63c2360` (`docs(app): audit official Compose sample patterns`); CI Guard #50437575111 passed.
- Android run #50437575128 passed setup/wrapper, reached the license-report step, then that step failed and the job was canceled by GitHub's higher-priority PR merge-ref request. The diagnostics artifact uploaded, but its content remains inaccessible via the signed blob host from this sandbox. No unit-test/lint/APK result is claimed.
- Marked A-003 done on its research/documentation acceptance and advanced the sole active task to A-004 Material 3 Design Kit.

## 2026-12-18 — A-004 Material 3 Design Kit review (in progress)

- Upstream `devrath/Material-3-Design-Kit` main is `4d26a5a84cb594b6f3150e2220e3d0a60c904251`; checked README and Apache-2.0 LICENSE, plus `Color.kt`, `Theme.kt`, `Type.kt`, and `MainActivity.kt`.
- Replaced the prior unsourced summary with a source-located study and explicitly recorded that this is a community educational catalog, not an official normative spec. Noted its stale “Material 2 colors” comment despite code using Material 3 color-scheme functions, incomplete typography override, and system-bar implementation not adopted as edge-to-edge advice.
- No source or visual assets copied. A-004 remains active pending diff review and CI Guard.

## 2026-12-18 — A-004 completed; A-005 started

- Pushed the Material 3 Design Kit research as `6a6b460` (`docs(app): audit Material 3 design kit reference`); CI Guard #50437697615 passed.
- Android run #50437697677 again passed environment setup and Gradle wrapper, then failed the Gradle runtime license-report gate; diagnostic upload ran, but the run was canceled by the higher-priority PR merge-ref request. Unit tests, lint and APK assembly were skipped. Android build verification remains unproven.
- Closed A-004 for its source-backed documentation acceptance; A-005 Rhythm is now the only active serial research task.

## 2026-12-18 — A-005 Rhythm research (in progress)

- Inspected README, root GPL-3.0 LICENSE, and current upstream main `a5d230d5fe7dfb4b056a8158357bed826f0a84ea`; reviewed adaptive two-pane/window sizing, mini-player interactions/haptics, expressive player (partial), artwork-color policy, and root theme.
- Rewrote `docs/design/references/rhythm.md` with source citations, scoped claims, license boundary, responsive-layout findings and explicit caveats. Did not copy code/assets.

## 2026-12-18 — A-005 completed; A-006 started

- Committed the Rhythm study as `540be0a` (`docs(app): audit Rhythm design reference`); CI Guard #50437867780 passed.
- Android #50437867773 failed only at the Gradle runtime license-report step; tests, lint and APK assembly did not run. This is not a validation of app compilation.
- Marked A-005 done for its research acceptance and advanced A-006 getartcraft.com as the sole active task. The existing combined `getartcraft-storytold.md` reference will be audited for the distinct A-006/A-007 sources rather than assuming its prior summary is adequate.

## 2026-12-18 — A-006 getartcraft.com source review (in progress)

- Read `https://getartcraft.com/` and the full `/apps` catalog. The root page links to its app catalog; the catalog describes 17 creative apps and states shared principles around familiar workflows, local files, native software, automation and browser builds.
- Replaced the prior broad, unsupported summary with a website-specific editorial study. Separated website license from app licensing claims, scoped all product assertions as unverified, and marked the GitHub organization study as still pending A-007. No website copy or assets reused.

## 2026-12-18 — A-006 completed; A-007 started

- Committed website research as `9769713` (`docs(app): audit ArtCraft website reference`); CI Guard #50438067677 passed.
- Android #50438067643 was in progress when observed. It is not required for this research acceptance; no Android build/test result is claimed.
- Closed A-006 on the website-source research and advanced A-007 storytold as the sole active serial task.

## 2026-12-18 — A-007 storytold organization source audit (in progress)

- Queried the public `storytold` organization repository API: 97 public repositories returned in the first/only page at the time; page 2 empty. Repository metadata demonstrates varied licenses and missing SPDX metadata, so the old statement that licenses vary by repository is retained but the stale “80+” inventory description is replaced with a dated count.
- Chose GridCraft as a relevant example for dense data-grid design. Inspected README, LICENSE-APACHE, LICENSE-MIT, NOTICE, grid rendering/viewport/selection source and interaction-test paths at `9bdd8e9f47f5de22da6d41a4e7849948c3914a68`.
- Added source-based lessons on engine/UI separation, virtualized visible-cell rendering, frozen panes, interaction commands and test scope. Recorded third-party asset/trademark caveats; copied no source/assets.

## 2026-12-18 — A-007 completed; A-008 started

- Committed the organization/GridCraft study as `ab4f8d8` (`docs(app): audit storytold GridCraft patterns`); CI Guard #50438137594 passed.
- Marked A-007 done for its source-backed study acceptance and began A-008 design-language synthesis as the sole active task. The local Android validation run #50438137623 was still in progress at last observation; no Android result is claimed in this journal entry.

## 2026-12-18 — A-008 design-language synthesis (in progress)

- Re-audited the prior design-language file against the six completed source studies and APP B.3/B.4/B.5/B.6 accessibility/UI requirements.
- Removed unsupported and potentially misleading rules: Dynamic Color as default, p<0.05=green/0.05–0.10=orange, unqualified 40dp touch grid rows, blanket Dusk mode, unverified expressive API usage, and claims of implemented/verified behavior. Reconciled fixed academic palettes with Dynamic Color as an explicit option, clarified AMOLED surface hierarchy, and made significance cues threshold-aware and non-color-only.
- Rewrote the synthesis as a normative but explicitly unimplemented design spec, with typography/color/shape/spacing/motion/component tokens, accessibility and quality gates, and source/license boundaries.

## 2026-12-18 — A-008 completed; A-009 started

- Committed the design-language synthesis as `497655a` (`docs(app): reconcile statistical design language`); CI Guard #50438242484 passed.
- Marked A-008 complete as a design specification only; Android app compilation and UX implementation remain unverified.
- Advanced A-009 Gradle skeleton/build as the sole active task. Hosted Android run #50437867773 failed in the runtime license-report step before tests/lint/APK; later #50438242487 was canceled at that gate by the higher-priority merge-ref request. Signed logs/artifacts remain inaccessible, with diagnostic request #77 open.

## 2026-12-18 — A-009 Gradle skeleton audit (in progress)

- Re-read APP-owned project settings, root/module build scripts, version catalog, CI Android task order (read-only), ADR and license-report task. No local Android build was run.
- Found and fixed the known API requirement mismatch in APP-owned Gradle configuration: changed the shared compile SDK major property from 36 to 37 and migrated all eight APP-owned Android modules to AGP 9's `release(37) { minorApiLevel = 1 }` DSL. Left PLATFORM-owned `.github/**` and `android-app/engine-bridge/**` untouched.
- Opened PLATFORM Issue #82 requesting its Android SDK setup to provision/report the API 37.1 platform. Corrected ADR's previous issue cross-reference: #82 is the SDK package request; #77 is the Gradle license-report diagnostics request.
- A-009 remains active: cannot claim compilation until the hosted report gate is diagnosed/passes and a GitHub run reaches successful tests, lint and `assembleDebug`.
- On the compileSdk migration commit `198c539`, Android run #50438497478 confirmed JDK/SDK setup and `./gradlew --version` success, but failed at `Generate and audit Gradle runtime license report`; unit tests, lint and APK were skipped. Check-run annotations still expose only generic exit code 1. Artifact #17289825988 uploaded (3,563 bytes) but its signed blob URL is inaccessible from this sandbox. CI Guard #50438497479 passed. The Android run configured the APP Gradle scripts without reporting a Kotlin DSL configuration error, but it did not execute compilation.
- Investigated Gradle License Report upstream compatibility notes: plugin 3.x documents Gradle 9 support but warns that multi-project builds must disable parallel; APP already sets `org.gradle.parallel=false`. No upstream finding identifies this specific root cause; do not claim diagnosis based on speculation. Platform requests #77 and #82 remain open.

## 2026-12-18 — A-009 externally blocked; A-010 started

- Rechecked open Issues #77/#82: both remain open with no response that supplies failure text or provisions the required minor SDK. Latest Android run #50438744593 (head `4a2bf50`) failed at the composite license-report step after wrapper verification; tests/lint/APK did not execute. Diagnostic artifact #17289253377 uploaded but remains inaccessible via its signed blob host.
- Documented six distinct escalation approaches and evidence in `docs/blockers/app.md`. A-009 is now `BLOCKED_EXTERNAL` per A.3.2; not marked done. Return to it at every task boundary and before final report.
- Started A-010 as the sole active task. No local Kotlin/Android build will be used as verification.

## 2026-12-18 — A-010 contract-model and fixture implementation (in progress)

- Audited `EngineGateway`/`EngineSession` against the frozen A.7.2 signatures; retained the 1:1 String/IntArray API and optional reflection loader.
- Added serializable typed models for engine metadata, dataset/columns, paged rows, column profiles, job state and structured errors. Wire enum-like fields remain strings/JSON values so additive values do not break clients. `ContractJson.decodeOrNull<T>` uses `ignoreUnknownKeys` and safe failure behavior.
- Added small JSON fixtures for all typed response families, contract model tests, and a test-only class under `id.statforge.bridge` to test successful optional loader reflection (never in production source). Refactored human-error mapping to typed model and retained omission of technical diagnostics; added localized/fallback/invalid-action tests.
- CI test execution is not yet available because the active external A-009 gate fails before unit tests; authored sources are not reported as passing. APP requested PLATFORM to decouple test/lint/APK steps from the separate license check in Issue #77 comment `7860260373`.
- Committed implementation as `661add2` (`app: add typed engine contract models and fixtures`, trailer `Agent: app`) and pushed to the active PR branch. Android run #50439383202 was subsequently cancelled when the newer journal commit superseded it; Guard #50439383196 passed.

## 2026-12-18 — A-010 CI recheck and A-009 blocker update

- Rechecked the PR's latest relevant Android run #50439435527 for head `b3cc51b`: workflow completed with failure specifically at `Generate and audit Gradle runtime license report`; wrapper and SDK setup passed. `testDebugUnitTest`, lint and APK steps were skipped. `gh run view --log-failed` still returned EOF from the signed Actions log host, so the task's nested cause remains unknown. CI Guard passed; this is not evidence of Kotlin compilation.
- Rechecked escalation issues at this task boundary: Issue #77 remains open without diagnostic text. Issue #82 is now closed following PLATFORM PR #86 (`497e7e07`); SDK-only run #50439534402 confirms `platforms;android-37.1` provisioning. Its post-merge Android workflow skipped APP checks because wrapper/settings were absent at that main head. A-009 remains externally blocked solely on the inaccessible license-report failure; blocker file and ledger now distinguish this resolved SDK dependency.
- No task transition: A-010 remains the sole `IN_PROGRESS` task because its Android tests and compilation remain unverified. No local Android build was run.

## 2026-12-18 — A-010 CI retry and escalation (continued)

- Confirmed PR #53 remains open at head `50e814c`. SDK provisioning check #50446883909 and CI Guard #50446883838 passed. Android run #50446883831 again passed JDK, SDK, Gradle setup and wrapper verification, then failed at the runtime license report. Unit tests, lint and APK assembly were skipped.
- Read GitHub check-run annotations through the API: only generic `Process completed with exit code 1`; no nested failure detail. `gh run view --log-failed` still receives EOF from the signed Actions log endpoint. No SDK install, Android build, or test was run in the local workspace.
- Rechecked Issue #77 (still open/no maintainer diagnostic reply) and posted latest evidence/request in comment `7861317318`: expose diagnostics or enable independent GitHub test/lint/APK jobs. Issue #82 remains closed after API 37.1 provisioning was confirmed in GitHub.
- Refreshed `docs/blockers/app.md` with latest run. A-009 remains `BLOCKED_EXTERNAL`; A-010 stays the sole `IN_PROGRESS` task pending CI execution. No completion claim.
- Per the user's explicit constraint, all Android SDK/build/test verification remains exclusively in GitHub Actions; no local SDK installation, Gradle build, or Android test command was run. GitHub run #50447105299 reproduced the same license-report failure with all downstream Android tasks skipped.

## 2026-12-18 — A-010 blocked on hosted verification; A-011 started

- Checked latest PR head and GitHub Actions run #50447262725: CI Guard and API 37.1 SDK provisioning passed; Android verification failed at `Generate and audit Gradle runtime license report`. Unit tests, lint and APK were skipped. Issue #77 remains open with no platform reply to the diagnostic request.
- Completed >5 documented attempts to clear the A-009/A-010 verification barrier (source/config review, log access, artifact retrieval, annotations/run conclusions, upstream/plugin review, and PLATFORM escalation). Added A-010-specific blocker rationale. Because local Android SDK/build/test is explicitly prohibited, A-010 is now `BLOCKED_EXTERNAL` for verification only—not marked `DONE`; resume it at every task boundary.
- Started A-011 as the sole `IN_PROGRESS` task, in serial order. Source audit found `core-designsystem` contained only its Gradle file; the app still wrapped content in plain `MaterialTheme`.
- Implemented the design-system theme and components: academic light/dark palettes, user-selectable dynamic palette with API-level fallback, pure-black AMOLED mode, expressive Material theme entrypoint, `tnum` numeric text styles, standard shape tokens, section heading/panel components, and app-root theme wiring. Added palette resolver and numeric-style unit tests. This is authored source only until GitHub executes it.
- Found the hosted `dev-android` workflow on `main` via `gh workflow list`/`gh workflow view`; it runs unit tests, lint and assemble directly without the license-report gate. Dispatch to this PR ref was rejected by GitHub with HTTP 422 because `.github/workflows/dev-android.yml` is absent on the branch. APP cannot edit `.github/**`; requested PLATFORM to add a branch-selectable verifier in Issue #77 comment `7861423816`. No local Android SDK, build, or test commands used.
- A-011 source commit `09c72af` triggered GitHub PR Android run #50447741611, which was cancelled by concurrency after the documentation follow-up; latest run #50447793163 on head `6c142e6` failed at the same license-report task. Tests/lint/APK did not run, so design-system compilation/tests remained unverified. SDK setup and Guard checks passed for the source commit.
- PLATFORM then merged `verify-android-pr.yml` in main commit `a47b2ef`, enabling GitHub-only verification against an open same-repository PR branch. Dispatch run #50448830489 on PR head `7d04880` passed source validation, JDK, SDK, and license-report diagnosis, but independent Android checks failed with `BUILD FAILED in 955ms`; Issue #77 diagnostic comment contains only a stack-trace tail, not the root error. Artifact size is 18.7 KB; its download redirects to inaccessible storage host, so no cause is inferred.
- Asked PLATFORM in Issue #77 comment `7861595781` to publish the first actionable error summary. Focused workflow run #50449074758 failed during `Set up job`; no Android task ran. No local SDK/build/test command was run.

## 2026-12-18 — PLATFORM bridge configuration blocker found; A-012 started

- Rechecked GitHub Issue #77 and found diagnostic comments for verifier run #50449471025. Exact root cause: Gradle fails configuring `android-app/engine-bridge/build.gradle.kts:21` with `You cannot add Provider instances to the Android SourceSet API`; the same issue occurs at line 22. Test, lint and assemble all fail before APP Kotlin sources compile. This file is PLATFORM-owned and was not edited.
- Opened PLATFORM Issue #100 with exact run, offending lines, error, desired AGP 9.5-compatible source API and request for hosted rerun. A-009, A-010 and A-011 remain incomplete and `BLOCKED_EXTERNAL` pending the owner fix; ledger evidence updated. No local build/test.
- Began A-012 as the sole `IN_PROGRESS` task after recording blockers and checking relevant Issues. Audit found hard-coded `Dispatchers.IO`, inline generic failure copy, and no APA formatter or locale resource helper.
- Added `ApaNumberFormatter.statistic` (fixed precision, US decimal/grouping, HALF_UP) and `pValue` (no leading zero, `< .001` boundary, strict finite/range validation); a per-call DecimalFormat avoids shared mutable formatter state.
- Added injectable `EngineDispatchers` and wired EngineRepository/MainActivity bridge calls through its IO dispatcher. Added `Context.localizedString` with explicit LocaleList configuration to select Android `values`/`values-in`; generic safe engine-error fallback now loads from those resources. Added JVM tests for number formatting boundaries, dispatcher injection, and mapper fallback injection.
- A-009/A-010/A-011 remain blocked by PLATFORM Issue #100's SourceSet Provider error; A-012 source/tests are authored but uncompiled. GitHub-only verification will be rerun after owner fix; no local SDK/build/test was run.
- Pushed A-012 implementation as `1abac82`; dispatched hosted verifier #50450062452 with focused `ApaNumberFormatterTest`. It confirmed license diagnostics passed, then failed test/lint/assemble during external bridge Gradle configuration at line 21 before APP code compiled. No A-012 test result is established. Marked A-012 `BLOCKED_EXTERNAL` for hosted verification and started A-013 serially; A-012 resumes at every task boundary after Issue #100 fix. No local SDK/build/test.
- Started A-013 by auditing the shell against B.5 and adding width-adaptive bottom NavigationBar/NavigationRail at a 600dp breakpoint and a BackHandler that returns from any secondary workspace to Data; safe-drawing insets and explicit unavailable-engine state remain. Committed/pushed as `a00c135`.
- Dispatched hosted verifier #50450731633 for A-013, but the initial watch did not reach a final result and subsequent GitHub API requests returned HTTP 403 rate limit; outcome remains unknown. No Android build/test ran locally. Escalated A-013 `BLOCKED_EXTERNAL` pending recovery of GitHub status access and bridge issue #100; began serial A-014 audit.
- A-014 audit found `EngineGateway` already exposes sample/method catalogs, request validation, method execution and polling; `EngineCatalog` parses samples/methods. Feature modules are still build-file-only, and `MainActivity` only offers sample loading—no method selection, Run/result flow or app-level fake-gateway test. Next implement the smallest true end-to-end flow and fake gateway test, then use GitHub Actions after the external Gradle blocker clears. No local Android build/test.
