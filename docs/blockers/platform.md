# PLATFORM — Blockers

## BPLATFORM-0001: GPL repository/workspace policy conflict
- Evidence: root LICENSE and Rust workspace metadata identify GPL-3.0; Charter A.9 permits only the specified permissive licenses for APK-linked dependencies.
- Impact: cargo-deny and release policy remain fail-closed; no APK may include GPL/AGPL/LGPL components.
- Tracking: Issue #2; review analysis in `docs/adr/PLATFORM-0005-gpl-license-review.md` (owner election pending).
- Action: keep the APK dependency allowlist strict. Do not change the repository license or add a broad GPL exception without an explicit owner/legal decision.
- Status: OPEN.

## BPLATFORM-0002: Android SDK setup is remediated; APP Gradle verification remains blocked
- Evidence: PLATFORM PR #59/#65 moved CI and release to pinned `actions/setup-java@v6.3.0` and `android-actions/setup-android@v4.0.4` with `platform-tools platforms;android-36`. APP PR #53 runs #50240431986, #50240889009, #50241147067, and #50241634827 all passed JDK and Android SDK setup; the evidence-snapshot run also passed Gradle setup and wrapper verification. Issue #54 is closed.
- Impact: the SDK action is no longer the blocker. APP Gradle configuration, the license report, JVM tests, lint, and APK assembly still have not passed; see BPLATFORM-0012 and Issue #68/#22.
- Tracking: Issue #54 (resolved), Issue #42 (wrapper handoff), Issue #68 (APP Gradle configuration), Issue #22 (license report).
- Action: APP must correct its Gradle plugin configuration and rerun CI. PLATFORM will require actual wrapper, license, test, lint, and debug APK evidence; a conditional skip or SDK setup success is not a build pass.
- Status: RESOLVED for SDK setup; OPEN for the downstream APP Gradle gate.

## BPLATFORM-0003: Oracle/QA/contract runtime comparison is partial
- Evidence: PR #43 merged the QA workspace, `qa/oracle-harness`, `qa/contract-tests`, validator, and 121-ID registry to main. CI Oracle #50237471158 generated and schema-validated four fixtures and uploaded fixture + deferred-report artifacts. CI Contract #50237471194 passed schema/registry checks but deferred live FFI tests because CORE lockfile resolution hit the known yanked baseline dependency. Post-merge CI Oracle #50239903677 generated and schema-validated the expanded 18-case fixture set; numeric Rust-vs-R comparison is still not active on `main` because runtime classification was deferred.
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
- Evidence: APP PR #53 contains a `:app:generateThirdPartyLicenses` task using Gradle License Report 3.1.6, but the evidence-snapshot CI run #50241634827 fails before the report is produced because of APP Gradle configuration (Issue #68). PLATFORM's validator requires explicit `selected_license` for multiple declared SPDX alternatives and the explicit Apache-2.0 selection required for JNA.
- Impact: no Gradle JSON/Markdown report or PLATFORM validator pass exists yet.
- Tracking: Issues #22 and #68.
- Action: APP must make the report task execute and emit both files; PLATFORM will retain fail-closed validation and will not infer a license choice from an alternatives list.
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


## BPLATFORM-0012: APP Gradle project configuration blocks license report and Android build
- Evidence snapshot: APP PR #53 head `1ff52efdbf854c0f08ad601079ad3a2a8f9667f8`, CI Android run #50242721759. JDK setup, Android SDK setup, SDK diagnostics, Gradle setup, and wrapper verification passed; the license-report step failed and tests/lint/APK were skipped. CI Guard run #50242721831 passed. This head no longer declares `kotlin-android`; the earlier AGP 9 obsolete-Kotlin error from head `461cd32`/run #50240889009 is historical and is not asserted as the current root cause. Exact stderr was not accessible through the available API/web log views.
- Impact: THIRD_PARTY_LICENSES JSON/Markdown were not generated; the license validator, JVM tests, lint, and assembleDebug were skipped. No Android build is claimed.
- Tracking: APP Issue #68; Issue #22 remains open because the license report has not been generated and validated.
- Action: APP owner must rerun with the merged PLATFORM `--no-parallel` invocation and the accompanying `--stacktrace`/log-artifact diagnostics, then provide the complete stderr and actual report/validator/test/lint/APK evidence. Do not assume the historical Kotlin error is the current cause. Release now gates Issue #68 in addition to #2/#14/#22/#40.
- Status: OPEN (APP-owned).

## BPLATFORM-0013: Repository settings update is denied by the integration
- Evidence: the P-003 repository PATCH requesting Issues, squash-only merges, and auto-merge returned HTTP 403 `Resource not accessible by integration` on 2026-12-18. Branch-protection GET also returned HTTP 403; see BPLATFORM-0007.
- Impact: no repository settings change, auto-delete setting, or branch-protection enforcement is claimed. Labels, templates, root files, and ownership allowlist updates were delivered separately.
- Tracking: Issue #3 and ADR `PLATFORM-0006`.
- Action: retry through an owner-authorized administration path when available. Preserve the assigned Arena branch; do not enable automatic branch deletion as a way to bypass the session constraint.
- Status: OPEN (external permission).

## BPLATFORM-0014: Gradle SourceSet Provider failure in engine-bridge
- Evidence: regular PR CI run `50449579191` on APP PR #53 head `8a08172a59a256bc45ee37740ef9c3eae5ca6bb8` uploaded artifact `17293754166` and published bounded diagnostics to Issue #77. The failure at `android-app/engine-bridge/build.gradle.kts:21` is `Error : You cannot add Provider instances to the Android SourceSet API.` The independent `test`, `lint`, and `assemble` sections fail at the same location; the final license/PR gate fails closed. Branch-selectable dispatch `50449471025` also produced artifact `17294470658` and root-cause diagnostics.
- Impact: the Gradle license audit and Android unit-test/lint/assemble verification have not passed. No Android build, APK, ELF alignment, or license-gate success is claimed.
- Tracking: Issue #77 and APP PR #53; P-034 records the completed diagnostics/verification delivery separately from this source blocker.
- Action: the authorized owner of `android-app/engine-bridge/build.gradle.kts` must correct the SourceSet Provider configuration at line 21 and rerun CI/dispatch. This session did not edit `android-app/**`.
- Status: OPEN (source fix required).

## BPLATFORM-0015: APP-owned A.12 emoji findings
- Evidence: the full A.12 scan reports 21 emoji code points in APP-owned `docs/progress/app-traceability.md` at lines 3, 9–15, and 21–27. Issue #102 contains the reproduction and requested replacement with explicit text status labels.
- Impact: the full-repository A.12 scan is not clean. Scoped PLATFORM quality checks passed, and this peer-owned finding does not justify editing an APP path or weakening the scanner.
- Tracking: Issue #102; P-006 records the handoff separately from the completed B.9 gate.
- Action: the APP owner must replace the emoji markers while preserving the existing meaning and evidence, then rerun the scanner and relevant documentation checks. PLATFORM has not edited this file or any other APP/CORE-owned path.
- Status: OPEN (APP-owned).

## BPLATFORM-0016: CHARTER v2 exact-copy and B.9 quality conflict
- Evidence: the preserved v2 prompt `docs/agents/platform/MASTER_PROMPT.md` has SHA-256 `8aca92bf7362b543c7d09e9389831e4488e0fc5a44afe67956acf8e5e8edf69a`. A separate read-only extraction confirmed that the CORE and PLATFORM v2 Part A are byte-identical with SHA-256 `f670e58426277f117bdd5e40ad691801ba305dd9d2ca3753191aeb5360ded182`; regression tests now preserve this invariant. A byte-exact extraction of its Part A produced a `typos` finding for the technical identifier `cips` and Markdownlint MD029/MD031/MD040 findings. The validated v1 `docs/CHARTER.md` and legacy digest were restored after the audit.
- Impact: P-007 cannot be marked `DONE` for shared v2 Charter migration. The README/status-generator work is a partial PLATFORM-owned deliverable; the v1 exact-copy fallback remains intact and no quality rule was disabled.
- Tracking: Issue #105 for the CORE/APP handoff, the existing `docs/requests/from-platform/20261218-charter-v2-handoff.md`, and P-007. Issue #89 (the CORE v2 ownership prerequisite) was closed by PR #108/`764d7bb`; it does not resolve this source-quality conflict.
- Action: the authorized source owner must either retain v1 pending handoff or authorize a separately versioned v2 source/digest with a fresh quality review; CORE and APP must coordinate their own prompt/reference updates through authorized branches and PRs. See ADR `PLATFORM-0009`. PLATFORM will not edit peer paths or hide findings by disabling checks.
- Status: OPEN (source decision and peer handoff).
