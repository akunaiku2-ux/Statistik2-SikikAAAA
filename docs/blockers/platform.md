# PLATFORM — Blockers

## BPLATFORM-0001: GPL repository/workspace policy conflict
- Evidence: root LICENSE and Rust workspace metadata identify GPL-3.0; Charter A.9 permits only the specified permissive licenses for APK-linked dependencies.
- Impact: cargo-deny and release policy remain fail-closed; no APK may include GPL/AGPL/LGPL components.
- Tracking: Issue #2.
- Action: keep the APK dependency allowlist strict. Do not change the repository license or add a broad GPL exception without an explicit owner/legal decision.
- Status: OPEN.

## BPLATFORM-0002: APP Gradle wrapper and engine API not yet on main
- Evidence: PLATFORM's `android-app/engine-bridge/**` module is now on main (PR #35), but the APP-owned root Gradle wrapper/settings and `:engine-api` module are not on main. APP PR #33 contains the API/settings on its branch but has no executable `android-app/gradlew`.
- Impact: Android/JVM tests, Gradle license report, APK assembly, and APK-level ELF alignment cannot yet run on main.
- Tracking: Issue #42 (Gradle wrapper), Issue #22 (license report).
- Action: keep Android CI conditional; do not fabricate an APK or claim a Gradle build pass. Once APP wrapper/API land, run debug tests and license audit.
- Status: OPEN.

## BPLATFORM-0003: Oracle/QA/contract runtime comparison is partial
- Evidence: PR #43 merged the QA workspace, live catalog/session readiness harness, contract tests, 121-ID frozen Charter A.8 registry, and schema validation. Main CI Oracle run #50237649002 generated and schema-validated four R fixtures; CI Contract #50237648950 passed schema/registry smoke checks. A read-only comparison confirmed CORE PR #6 `METHOD_IDS` matches the 121/121 A.8 registry exactly.
- Impact: the oracle harness currently classifies fixture IDs/status against the live catalog and reports `INCOMPLETE`; it does not compare numeric Rust results. Main still exposes only two catalog IDs. CI Oracle/Contract attempted ephemeral lockfile generation but deferred runtime checks because baseline `serde 1.0.229` is yanked (Issue #14). QA Rust compile/Clippy/tests, Job poll/cancel, request validation, seed determinism, E2E emulator, and performance remain unproven.
- Tracking: Issue #14 (CORE lockfile), Issue #40 (CORE non-statistical FFI stubs), Issue #42 (APP Gradle wrapper).
- Action: when CORE PR #6 reaches main with a resolvable manifest/lockfile, CI Oracle/Contract will run the live readiness/contract tests. Add numeric comparison only when the `run_method`/Job interface can actually be invoked and expected values can be extracted. Keep E2E/perf deferred until APP/CORE runtime dependencies exist.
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
- Evidence: status monitor can update `agent-platform/status-report`, but repository settings disallow GitHub Actions from creating pull requests; workflow falls back to a compare URL/job summary.
- Impact: `docs/STATUS.md` can be generated on the report branch but cannot be automatically proposed when no status PR is already open.
- Tracking: `docs/ci/README.md` (operational note).
- Action: keep the fallback and do not claim fully automatic status PR creation.
- Status: OPEN.
