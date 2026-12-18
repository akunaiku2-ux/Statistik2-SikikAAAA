# CORE-0004 — C1 session, dataset, and Job runtime

- Status: implementation-in-progress; GitHub CI compiled and tested the Rust workspace, but the dependency-license gate and Android acceptance remain blocked.
- Branch: `agent-core/c1-runtime`.
- Base commit: `559528842906fa89c21c3093cb91eb47e4c2d788` (`main` at branch creation).
- Date: 2026-12-18.

## Scope

This increment advances the C1 Walking Skeleton from isolated statistical routines to a stateful UniFFI runtime. It remains within CORE-owned `rust-core/**` and CORE documentation paths.

## Decisions

1. **Session isolation:** each `Session` owns a mutex-protected map of datasets. Dataset IDs are unique within a session; a duplicate registration is rejected rather than silently replacing data.
2. **Dataset revision history:** dataset edits are transactional snapshots. Successful mutations increment revision monotonically and clear redo history. Undo/redo restore data while still incrementing revision.
3. **Bounded row windows:** `dataset_rows` requires a limit from 1 to 10,000 and returns only selected columns and the requested page.
4. **Job lifecycle:** `Job` is an UniFFI object backed by synchronized state and an atomic cancellation flag. The worker thread stores the final result/error in the Job; subsequent `poll()` calls continue to return it. Cancellation is cooperative and a terminal cancelled state is retained.
5. **Error boundary:** `BridgeError::Failure { error_json }` is a UniFFI error. String-returning Session operations use a common panic boundary; failures become structured A.7.6 JSON. Statistical job errors are retained inside `poll()`.
6. **Method catalogue:** all 121 IDs parsed from A.8 are represented. Only descriptive summary and OLS are marked `implemented`; all other IDs remain `planned`.
7. **In-memory fixture ingress:** `dataset_create_json` is an additive C1 convenience for deterministic tests and in-memory data creation. It does not replace any frozen A.7.1 method.
8. **Samples:** the four fixed A.7.7 IDs have deterministic JSON resources embedded with `include_bytes!` and bilingual catalogue descriptions. These are smoke-test fixtures, not substitutes for the richer C2 benchmark/sample datasets.
9. **Contract JSON alignment:** request role values are column-name arrays as specified by A.7.3; `Job.poll()` omits absent `result`/`error` fields rather than serializing `null`, matching the v1 schema.
10. **Profile and role validation:** the two implemented methods advertise and accept only `neutral`; OLS rejects duplicate predictors and a predictor that duplicates the dependent variable.

## Implemented in this increment

- Session dataset registry and duplicate-ID protection.
- JSON dataset ingress, DatasetInfo, paged row windows, column profile, and basic rename/drop/edit operations.
- Dataset undo/redo with monotone revision numbers.
- Four fixed sample dataset IDs and deterministic numeric samples.
- Request validation for contract version, profile, seed, options object, method ID, required array-valued roles, dataset existence, selected columns, constant OLS predictors, unsupported implemented-method profiles, and duplicate/overlapping OLS roles.
- Background Job with queued/running/succeeded/failed/cancelled states, progress, persistent result, and cancellation.
- Real execution path from `run_method` to descriptive summary and OLS, with listwise deletion for OLS missing rows.
- UniFFI `BridgeError` carrying the exact `error_json` field.
- All 121 A.8 method IDs are represented with truthful implementation statuses; rich per-method metadata, references, slots, and options remain incomplete.
- Job snapshots omit absent optional payloads, and the request/Job shapes align with the PLATFORM v1 JSON schema for the implemented paths.

## Deliberately incomplete (later phases)

- CSV/TSV/Parquet/SAV/Z-SAV/DTA/SFORGE file adapters and dataset save: C2.
- Full compute/recode/filter/split/weight/labels/user-missing/sort/dummy operations: C2.
- Complete Smart Variable Type Guard and all role-specific diagnostics: C2+.
- Model import and project persistence: C5.
- Stata/SPSS/EViews script interpreters: C6.
- Table export: C2/C6.
- Full numerical suite, profile-specific inference, all method families, journal literature, NIST/proptest/adversarial/benchmark suite: C3-C7.

Unsupported operations return an explicit `E_METHOD_NOT_IMPLEMENTED`; they do not pretend to perform work.

## Verification and blocker

GitHub CI Rust run #35 on synchronized PR head `911594eab0744502b0e54f26bcbed6776d60a543` completed `cargo fmt --check`, Clippy, and all 35 unit tests successfully (6 stat-data, 5 stat-engine, 17 stat-ffi, 7 stat-linalg). NIST Norris, fixed-seed proptest, extreme finite-value moments, signed-zero uniqueness, and sparkline overflow tests passed. `cargo-deny` reported advisories/bans/sources OK but rejected the five workspace crates' inherited `GPL-3.0-only` license. Internal path wildcard findings are fixed with exact `=0.1.0` versions. CI Android run #9 skipped all Android steps because the APP Gradle project is absent. `rust-core/Cargo.lock` is still not committed; Issue #14 asks PLATFORM to expose the runner-generated lockfile artifact. `main` remains unprotected. Issues #2, #3, and #14 remain open. CORE must not create or edit `.github/**`.

UniFFI error derive semantics are aligned with the official proc-macro guide: https://mozilla.github.io/uniffi-rs/next/proc_macro/errors.html. This documentation is a design reference, not evidence that the selected pinned UniFFI version has compiled this crate.

## Next

1. Obtain actual Cargo fmt/clippy/test and UniFFI binding generation evidence on a GitHub runner.
2. Fix every compiler/test failure without weakening tests.
3. Finish remaining C1 contract gaps, then proceed to C2 file I/O and operations.
4. Keep the PR draft until checks are available and green.
