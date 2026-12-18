# CORE — Traceability Baseline

Status: interim implementation map for C0/C1. This is **not** the two-pass Completion Audit required by Charter A.3.8 and B.11. The complete authoritative requirements are in `docs/agent-core/MASTER-PROMPT.md`.

| Requirement | Current implementation/evidence | Status |
|---|---|---|
| A.3 autonomy/progress | CORE progress and blocker files are maintained; work continues without waiting for PLATFORM | Applied, ongoing |
| A.4 path ownership | Current branch writes only `rust-core/**` and CORE-owned docs | Applied |
| A.5 Git workflow | PR #1 and PR #4 merged; draft PR #6 contains current runtime work; branch `agent-core/c1-runtime` synchronized with latest main by merge commit `0746fe55df691be9cc93aef46f67a342983d8ade`; no direct main writes | Partial; PR #4 merged without CI evidence by external action |
| A.6 cross-agent communication | Issue #2 license; Issue #3 GitHub-hosted toolchain/branch protection | Open |
| A.7.1 engine_info | `stat-ffi::engine_info` | Implemented in source; uncompiled |
| A.7.1 list_methods | Complete 121-ID registry, truthful implemented/planned statuses | Implemented in source; uncompiled |
| A.7.1 list_sample_datasets | Four fixed sample IDs and bilingual descriptions | Implemented in source; uncompiled |
| A.7.1 new_session / Session | Session object and per-session dataset registry | Implemented in source; uncompiled |
| A.7.1 dataset_open | Explicit unsupported adapter error for C2 formats | Exposed, not implemented |
| A.7.1 load_sample_dataset | Four deterministic starter datasets | Implemented in source; uncompiled |
| A.7.1 dataset_rows | Bounded selected-column pagination | Implemented in source; uncompiled |
| A.7.1 dataset_column_profile | Missing count, unique count, summary, 16-bin sparkline | Implemented in source; uncompiled |
| A.7.1 dataset_apply | rename/drop/edit-cell only | Partial; rest C2 |
| A.7.1 dataset_undo/redo | Snapshot history and monotone revision | Implemented in source; uncompiled |
| A.7.1 dataset_save | Explicit unsupported adapter error for C2 formats | Exposed, not implemented |
| A.7.1 validate_request | Initial contract/profile/seed/options/method/dataset/roles/column checks | Partial; full Type Guard C2+ |
| A.7.1 run_method / Job / poll / cancel | Worker-backed Job and two real methods; cancellation requests are now cooperative and worker owns terminal transition | Partial; lifecycle source present, no execution evidence |
| A.7.1 run_script | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C6 |
| A.7.1 model_import | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C5 |
| A.7.1 project_save/open | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C5 |
| A.7.1 export_table | Explicit E_METHOD_NOT_IMPLEMENTED | Exposed; C2/C6 |
| A.7.3 JSON request/result | JSON request parsing, result blocks for summary/OLS, poll schema | Partial; full schema and all blocks absent |
| A.7.4 method catalogue | 121 IDs; only summary and OLS implemented; planned methods do not claim supported profiles; implemented methods have bilingual descriptions and truthful canvas/profile flags | Partial; slot/options/reference details for all methods incomplete |
| A.7.5 Smart Variable Type Guard | Basic required roles, profile, seed, dataset and zero-variance predictor checks | Partial |
| A.7.6 BridgeError/error codes | UniFFI `BridgeError::Failure { error_json }`, common JSON error shape | Partial; all codes and panic-boundary integration need compile/contract verification |
| A.7.7 sample datasets | Four fixed IDs, deterministic embedded JSON fixtures loaded with `include_bytes!` | Partial; C2-quality benchmark samples not yet complete |
| B.2 workspace | Five required crates | Implemented in source; uncompiled |
| A.9 dependency verification | Direct package review in ADR CORE-0006; Serde 1.0.229 yanked pin corrected to 1.0.230 | Partial; transitive graph/license and Android build not verified |
| B.3 numerical foundation | SVD OLS; NIST StRD Norris certified coefficients/R²/residual-SD fixture with 1e-10 tolerances; fixed-seed proptest affine recovery and residual orthogonality | Partial; tests not executed; QR/Cholesky/Eigen and broader edge suites absent |
| B.4 data engine/I/O | Numeric Dataset, row pagination, basic edit, undo/redo | Partial; Polars/I/O/format adapters/transforms/labels/missing codes absent |
| B.5 compatibility profiles | Profile names in catalogue and request validation | Not implemented; conventions absent |
| B.6 general methods | Descriptives summary and OLS | Partial; all other general methods planned |
| B.6 econometrics/causal/SEM | Registry entries only | Not implemented |
| B.6 script | Three script IDs in registry | Not implemented |
| B.7 journal research | No completed DOI-verified literature module notes | Not implemented |
| B.8 internal gates | Unit tests, NIST StRD known-answer, deterministic proptest source added | Blocked; no cargo fmt/clippy/test execution |
| B.9 fallback | C1 in-memory ingress and internal Rust tests are source-level fallbacks | Partial; still no compiler/test runner |
| B.10 C0 | ADR/progress/blocker/PLATFORM request | Partial |
| B.10 C1 | Workspace, FFI surface, initial dataset/job/method execution source | In progress; DoD not met |
| B.10 C2-C7 | No phase completion | Not started |
| B.11 DoD | See this matrix | Not met |

## Verification ledger

- GitHub branch API: `main.protected=false`; required status checks are off.
- GitHub contents request for `.github/workflows`: HTTP 404.
- GitHub commit status/workflow queries on inspected C1 PR head: empty status list and empty workflow-run list.
- Static review fixes committed: cooperative Job cancellation state transition/test; NIST known-answer tolerances tightened to 1e-10 and residual standard deviation added; planned catalogue entries no longer claim unsupported profiles.
- Direct dependency review found `serde 1.0.229` yanked; manifest pin corrected to `1.0.230` and documented in ADR CORE-0006.
- No `Cargo.lock` generated.
- No Cargo fmt/clippy/test output exists.
- No UniFFI Kotlin bindings generated.
- No Android `arm64-v8a` build or ELF 16 KB inspection.
- No NIST StRD known-answer run, R oracle comparison, dependency-tree license audit, or 100k×30 benchmark.

A source file or test definition is not evidence of a passing test. No requirement above is marked verified without a real run.
