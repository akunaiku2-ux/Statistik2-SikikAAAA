# PLATFORM — Blockers

## BPLATFORM-0001: License policy conflict
- Evidence: root LICENSE and GitHub repository metadata identify GPL-3.0; Rust workspace package metadata is GPL-3.0-only.
- Charter A.9 permits only a defined set of permissive licenses for APK dependencies and prohibits GPL/AGPL/LGPL linkage.
- Tracking: Issue #2.
- Action: keep cargo-deny allowlist strict; do not silently change the root license or add a broad GPL exception.
- Status: OPEN.

## BPLATFORM-0002: Android project not yet on main
- Evidence: recursive main tree has no `android-app/` directory.
- Impact: no real APK can be built, no NativeEngineGateway can be integrated, and ELF 16 KB alignment cannot yet be tested against an APK.
- Action: implement CI/bridge when APP publishes the relevant API and Gradle project; do not create fake release artifacts.
- Status: OPEN.

## BPLATFORM-0003: Oracle/QA/contract paths not yet on main
- Evidence: no `tools/oracle_r/`, `qa/`, or `contracts/` at audit time.
- Impact: no R differential run, runtime contract test, E2E, or performance benchmark can be executed.
- Action: prepare after CORE's engine and contracts are available; do not label placeholder output as a pass.
- Status: OPEN.

## BPLATFORM-0004: CI results pending
- Evidence: PR #8 created and initial CI Rust run observed as queued.
- Impact: YAML/actionlint and Rust test status not yet known.
- Action: inspect run logs, fix errors in the same PR, then merge only if required checks are green or an explicitly documented external policy blocks merge.
- Status: OPEN.


## BPLATFORM-0005: Native bridge inputs not ready
- Evidence: CORE PR #6 currently lacks `rust-core/Cargo.lock`; `rust-core/stat-ffi/Cargo.toml` does not explicitly name the cdylib `statforge` required by Charter A.7.1.
- Impact: PLATFORM cannot pin UniFFI bindgen to the lockfile or consume the expected `libstatforge.so` output. The bridge build preflight fails closed rather than renaming an unverified artifact.
- Tracking: Issue #14 (created with built-in `bug` label because repository Charter labels `for:core`/`for:app`/`for:platform` are not provisioned).
- Action: CORE to commit Cargo.lock and set/confirm the cdylib target name; PLATFORM will then execute the Android build once APP's Gradle project/API exists.
- Status: OPEN.
