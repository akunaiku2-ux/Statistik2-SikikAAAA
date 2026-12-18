# PLATFORM — Blockers

## BPLATFORM-0001: GPL repository/workspace policy conflict
- Evidence: root LICENSE and Rust workspace metadata identify GPL-3.0; Charter A.9 permits only the specified permissive licenses for APK-linked dependencies.
- Impact: cargo-deny and release policy remain fail-closed; no APK may include GPL/AGPL/LGPL components.
- Tracking: Issue #2.
- Action: keep the APK dependency allowlist strict. Do not change the repository license or add a broad GPL exception without an explicit owner/legal decision.
- Status: OPEN.

## BPLATFORM-0002: Android CI SDK setup blocks APP Gradle verification
- Evidence: APP PR #53 now contains an executable Gradle wrapper and Android settings on its branch. CI Android run #50239045663 detected the project and completed JDK setup, then failed in Android SDK setup before wrapper/license/test/lint/assemble steps. The exact SDK error was `sdkmanager tools` → `Failed to find package 'tools'`; Google no longer serves that package. The pinned `android-actions/setup-android@v3` default still requested it. PLATFORM is upgrading to `setup-android@v4.0.4` and `setup-java@v6.3.0`, with explicit `platform-tools platforms;android-36`.
- Impact: APP Gradle tasks and the license report have not run; the wrapper/API are on PR #53 but are not yet on main.
- Tracking: Issue #54 (SDK setup), Issue #42 (wrapper), Issue #22 (license report).
- Action: merge the PLATFORM action fix, refresh APP PR #53 against current main, then require actual Gradle wrapper verification, JVM tests, lint, license report, and debug APK checks. Do not report the failed SDK setup as a build pass.
- Status: OPEN.
## BPLATFORM-0003: Oracle/QA/contract runtime comparison is partial
- Evidence: PR #43 merged the QA workspace, `qa/oracle-harness`, `qa/contract-tests`, validator, and 121-ID registry to main. CI Oracle #50237471158 generated and schema-validated four fixtures and uploaded fixture + deferred-report artifacts. CI Contract #50237471194 passed schema/registry checks but deferred live FFI tests because CORE lockfile resolution hit the known yanked baseline dependency. The current PLATFORM branch expands the generator to 18 deterministic cases, with CI confirmation pending; numeric Rust-vs-R comparison is still not active on `main`.
- Impact: current oracle harness classifies fixtures against the live catalog but does not compare numeric Rust results. Contract tests now enforce all 121 frozen Charter A.8 IDs; the current main catalog contains only two IDs, while a read-only comparison confirmed CORE PR #6 contains the exact 121/121 A.8 IDs; runtime QA will enforce this when the CORE branch reaches main with a committed lockfile. Runtime contract tests for `run_method`, Job poll/cancel, request validation, seed determinism, E2E emulator, and performance are not yet proven.
- Tracking: Issue #14 (CORE lockfile), Issue #40 (CORE non-statistical FFI stubs).
- Action: CI Oracle/Contract attempt ephemeral lockfile generation for CORE/QA/fixture/registry changes and skip only when the known yanked baseline dependency blocks resolution. Once CORE PR #6's manifest resolves, these workflows can run live readiness/contract checks even before the lockfile is committed; CI Rust QA Clippy/tests and Android native build still require a committed lockfile. Numeric comparison remains pending until `run_method`/Job can actually be invoked and result values extracted.
- Status: PARTIALLY RESOLVED.

## BPLATFORM-0004: Native bridge handoff still lacks committed lockfile
- Evidence: CORE PR #6 sets the cdylib name to `statforge` and exposes most Charter A.7.1 FFI symbols on its branch, but `rust-core/Cargo.lock` is absent on main and PR #6. The old Rust run predates PR #31's lockfile artifact upload, so it produced no current handoff artifact.
- Impact: PLATFORM cannot yet run the Android native build, generate verified Kotlin bindings, or inspect `libstatforge.so` alignment.
- Tracking: Issue #14.
- Action: CI Rust now supports lockfile generation/upload and manual dispatch; CORE must publish the lockfile. The Android workflow will build the native bridge independently of the Gradle wrapper once both bridge modules and the lockfile exist.
- Status: OPEN.

## BPLATFORM-0005: Non-statistical A.7.1 FFI operations still contain production stubs on CORE branch
- Evidence: read-only inspection of CORE PR #6 found `dataset_open`, `run_script`, `model_import`, `project_save`, `project_open`, and `export_table` unconditionally return `E_METHOD_NOT_IMPLEMENTED`.
- Impact: these are bridge operations, not A.8 method IDs whose catalogue status can be `planned`; the behavior conflicts with Charter A.9 Zero Stub.
- Tracking: Issue #40.
- Action: CORE owns `rust-core/**`; PLATFORM made no source edits and provided the exact method list/reproduction in the issue.
- Status: OPEN.

## BPLATFORM-0006: Gradle dependency license report is not yet provided
- Evidence: PLATFORM validator now requires explicit `selected_license` for components with multiple declared SPDX alternatives. Issue #22 specifies the report shape and the explicit Apache-2.0 selection required for JNA.
- Impact: no Gradle dependency license audit can run until APP supplies the report task/artifacts.
- Tracking: Issue #22.
- Action: retain fail-closed validation; do not infer a license choice from an alternatives list.
- Status: OPEN.

## BPLATFORM-0007: Repository branch protection remains unverified
- Evidence: GitHub repository settings/branch-protection API access returned 403 through the available integration; no authoritative confirmation of required checks/review rules is available.
- Impact: merge policy cannot be claimed enforced by repository settings.
- Tracking: Issue #3.
- Action: continue to require CI evidence in PLATFORM workflow; report branch protection as unverified until repository settings can be read.
- Status: OPEN.

## BPLATFORM-0008: Automatic status PR creation is restricted by repository settings
- Evidence: status monitor run #50238401746 successfully generated and pushed `agent-platform/status-report`; its log confirms repository settings prevent GitHub Actions from creating PRs. PLATFORM manually opened PR #47 from that branch and merged it after CI Guard success. Automation itself still cannot open a new PR.
- Impact: `docs/STATUS.md` can be generated on the report branch but cannot be automatically proposed when no status PR is already open.
- Tracking: `docs/ci/README.md` (operational note).
- Action: retain the compare URL/job-summary fallback; when autonomous follow-through is available, PLATFORM can create/merge the status PR through the GitHub integration. Do not claim the Actions workflow itself can create PRs.
- Status: OPEN.


## BPLATFORM-0009: QA runtime has not yet been compiled or executed against main CORE
- Evidence: PR #43 merged QA crates and CI gates. CI Oracle #50237471158 uploaded a deferred report; CI Contract #50237471194 passed schema validation but deferred live FFI tests after CORE lockfile resolution encountered the known yanked baseline dependency. CI Rust #50237471169 passed QA rustfmt but deferred QA Clippy/tests.
- Impact: no Rust-vs-R numeric comparison, live FFI contract test, Job behavior, or runtime fixture/catalog classification is proven on main.
- Tracking: Issue #14 and CORE PR #6.
- Action: CORE must first replace the yanked dependency pin with a resolvable version; CI Oracle/Contract can then generate an ephemeral lockfile and run QA on the PR merge ref. CORE must still commit `rust-core/Cargo.lock` for reproducible Android bridge/release builds and CI Rust QA gates. Do not weaken cargo-deny or report skipped runtime tests as passing.
- Status: OPEN.


## BPLATFORM-0010: Version-tag release must fail closed before APP exists
- Evidence: PR #50 merged `release.yml` guard requiring executable `android-app/gradlew` and settings for `v*` tag events; regression test passed in CI Guard #50238798487.
- Impact: prevents a version tag from receiving a green workflow result when no Android project is available. Non-tag main pushes remain conditional while APP is incomplete.
- Tracking: `docs/release/README.md`, Issue #42.
- Action: keep tag release gated until APP wrapper/API, CORE native bridge/lockfile, and license audits are ready.
- Status: RESOLVED (guard implemented); actual APK/release remains blocked by BPLATFORM-0002/0004/0006 and GPL policy.

## BPLATFORM-0011: Release assets are prepared but no APK has been produced
- Evidence: release workflow is now prepared to gate Issue #40, generate release notes from all three agent progress files, create a portable APK SHA-256 checksum, and attach APK/license/notes/checksum assets. CI Guard regression checks cover these workflow contracts.
- Impact: no APK, production signature, 16 KB ELF verification, or GitHub Release exists because APP Gradle/engine API and CORE lockfile prerequisites are not yet available; Issues #2/#14/#22/#40 remain open.
- Tracking: Issues #2, #14, #22, #40, and #42.
- Action: retain fail-closed behavior and run the release workflow only after all gates and the actual APK build/alignment checks pass.
- Status: OPEN.


## BPLATFORM-0011: Android SDK action setup failure on APP branch
- Evidence: Issue #54 and APP PR #53 run #50239045663 show CI Android reached Set up Android SDK and failed before Gradle. The failure was attributed to setup-android v3 requesting the removed SDK tools package; the job did not reach wrapper verification, license report, tests, lint, or APK assembly.
- Mitigation: PR #61 patch upgrades pinned setup actions to setup-android v4.0.4 and setup-java v6.3.0, requests platform-tools explicitly, and adds always-run SDK/Java diagnostics. CI Guard on the source PR passed; Android steps on that source PR were skipped because APP wrapper was not present there.
- Impact: actual SDK setup and Android build on APP PR #53 remain unverified until the updated workflow runs with the APP Gradle wrapper present.
- Tracking: Issue #54 and APP PR #53.
- Action: merge the PLATFORM workflow fix, then ask APP owner to rebase/rerun PR #53. Keep the issue open until SDK setup, Gradle wrapper verification, license report, tests, lint, and assembleDebug reach their expected results.
- Status: MITIGATED; runtime verification pending.
