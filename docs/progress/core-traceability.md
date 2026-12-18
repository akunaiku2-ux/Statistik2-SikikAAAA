# CORE — Traceability Baseline

Status: interim implementation map for C0/C1. This is **not** the two-pass Completion Audit required by Charter A.3.8 and B.11. The complete authoritative requirements are in `docs/agent-core/MASTER-PROMPT.md`.

| Requirement | Current implementation/evidence | Status |
|---|---|---|
| A.3 autonomy/progress | CORE progress and blocker files are maintained; work continues without waiting for PLATFORM | Applied, ongoing |
| A.4 path ownership | Current branch writes only `rust-core/**` and CORE-owned docs | Applied |
| A.5 Git workflow | PR #1 and PR #4 merged; draft PR #6 contains current runtime work; branch `agent-core/c1-runtime` synchronized with latest main by merge commit `bb1de3122c560520f5ebddbeaefc06a9c743b42f`; no direct main writes | Partial; PR #4 merged without CI evidence by external action |
| A.6 cross-agent communication | Issue #2 license; Issue #3 GitHub-hosted toolchain/branch protection | Open |
| A.7.1 engine_info | `stat-ffi::engine_info` | Implemented in source; compiled/tested by GitHub CI run #33 |
| A.7.1 list_methods | Complete 121-ID registry, truthful implemented/planned statuses | Compiled/tested by GitHub CI run #33; rich metadata still partial |
| A.7.1 list_sample_datasets | Four fixed sample IDs and bilingual descriptions | Compiled/tested by GitHub CI run #33 |
| A.7.1 new_session / Session | Session object and per-session dataset registry | Compiled/tested by GitHub CI run #33 |
| A.7.1 dataset_open | Explicit unsupported adapter error for C2 formats | Exposed, not implemented |
| A.7.1 load_sample_dataset | Four deterministic starter datasets | Compiled/tested by GitHub CI run #33 |
| A.7.1 dataset_rows | Bounded selected-column pagination | Compiled/tested by GitHub CI run #33 |
| A.7.1 dataset_column_profile | Missing count, unique count, summary, 16-bin sparkline | Compiled/tested by GitHub CI run #33 |
| A.7.1 dataset_apply | rename/drop/edit-cell only | Partial; rest C2 |
| A.7.1 dataset_undo/redo | Snapshot history and monotone revision | Compiled/tested by GitHub CI run #33 |
| A.7.1 dataset_save | Explicit unsupported adapter error for C2 formats | Exposed, not implemented |
| A.7.1 validate_request | Initial contract/profile/seed/options/method/dataset/roles/column checks | Partial; full Type Guard C2+ |
| A.7.1 run_method / Job / poll / cancel | Worker-backed Job, persistent results, cooperative cancellation, optional poll payloads, two real methods | Rust CI run #33 unit tests pass; Android/UniFFI binding acceptance pending |
| A.7.1 run_script | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C6 |
| A.7.1 model_import | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C5 |
| A.7.1 project_save/open | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C5 |
| A.7.1 export_table | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C2/C6 |
| A.7.3 JSON request/result | JSON request/result, array-valued roles, Job optional fields, DatasetInfo and error envelope aligned with PLATFORM schema v1 | Partial; no full JSON Schema runtime validation, all result blocks absent |
| A.7.4 method catalogue | 121 IDs; only summary and OLS implemented; planned methods do not claim supported profiles; implemented methods have bilingual descriptions and truthful canvas/profile flags | Partial; slot/options/reference details for all methods incomplete |
| A.7.5 Smart Variable Type Guard | Basic required roles, profile, seed, dataset and zero-variance predictor checks | Partial |
| A.7.6 BridgeError/error codes | UniFFI `BridgeError::Failure { error_json }`, schema-shaped error envelope | Compiled/tested by GitHub CI run #33; full code coverage remains partial |
| A.7.7 sample datasets | Four fixed IDs, deterministic embedded JSON fixtures loaded with `include_bytes!` | Smoke fixtures tested in CI run #33; C2-quality benchmark samples not yet complete |
| B.2 workspace | Five required crates | Compiled/tested by GitHub CI run #33 |
| A.9 dependency verification | Direct package review plus CI cargo-deny: advisories/bans/sources OK; workspace GPL license gate fails | Blocked on PLATFORM license decision and Android build |
| B.3 numerical foundation | SVD OLS; NIST StRD Norris certified coefficients/R²/residual-SD fixture with 1e-10 tolerances; fixed-seed proptest affine recovery and residual orthogonality | Tests executed/passed in CI run #33; QR/Cholesky/Eigen and broader edge suites absent |
| B.4 data engine/I/O | Numeric Dataset, row pagination, basic edit, undo/redo | Partial; Polars/I/O/format adapters/transforms/labels/missing codes absent |
| B.5 compatibility profiles | Profile names in catalogue and request validation | Not implemented; conventions absent |
| B.6 general methods | Descriptives summary and OLS | Partial; all other general methods planned |
| B.6 econometrics/causal/SEM | Registry entries only | Not implemented |
| B.6 script | Three script IDs in registry | Not implemented |
| B.7 journal research | No completed DOI-verified literature module notes | Not implemented |
| B.8 internal gates | Cargo fmt, Clippy, 30 unit tests including NIST/proptest pass in CI run #33 | Dependency-license gate fails due workspace GPL metadata; Android/ELF gates remain |
| B.9 fallback | C1 in-memory ingress and internal Rust tests have a GitHub Rust runner | Partial; Android/R/benchmark tools remain |
| B.10 C0 | ADR/progress/blocker/PLATFORM request | Partial |
| B.10 C1 | Workspace, FFI surface, initial dataset/job/method execution source | In progress; DoD not met |
| B.10 C2-C7 | No phase completion | Not started |
| B.11 DoD | See this matrix | Not met |

## Verification ledger

- GitHub branch API: `main.protected=false`; required status checks are still off. CI Android run #9 was conditional-success with all build steps skipped; Oracle R workflow has not run.
- GitHub CI Guard run for the latest PR head passes ownership, actionlint, YAML, and hygiene checks.
- GitHub CI Rust run #20: `cargo fmt --check`, Clippy, and 30 unit tests pass (6 data, 2 engine, 15 FFI, 7 linalg).
- NIST StRD Norris certified known-answer test, fixed-seed proptest, extreme finite-value moments, signed-zero uniqueness, and sparkline overflow tests executed and passed.
- `cargo-deny` run #20: `advisories ok`, `bans ok`, `sources ok`, `licenses FAILED` because five workspace crates inherit `GPL-3.0-only`.
- Internal path dependency wildcard findings from run #18 fixed with exact `=0.1.0`; run #33 confirms bans pass.
- Serde workspace pin corrected to 1.0.230. The yanked 1.0.229 warnings during CI came from cargo-deny's own installer lockfile, not the application workspace graph.
- No `Cargo.lock` committed; CI resolution is ephemeral and the Android build script requires a committed lockfile.
- No UniFFI Kotlin bindings, Android `arm64-v8a` build, ELF 16 KB inspection, R oracle, or benchmark run. CI Android run #9 skipped all steps because the APP Gradle project is absent; the native library target name `statforge` is now fixed, but Cargo.lock remains missing.

A source file or test definition is not evidence of a passing test. No requirement above is marked verified without a real run.
