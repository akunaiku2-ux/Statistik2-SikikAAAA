# CORE — Traceability Baseline

Status: C0 baseline plus partial C1 source map; not Completion Audit. The authoritative requirements remain the AGEN-1 CORE master prompt.

| Requirement | Current implementation/evidence | Status |
|---|---|---|
| A.4 ownership | ADR CORE-0001; branch changes limited to CORE-owned paths | Applied |
| A.5 branch/PR | PR #1 C0; draft PR #4 C1 stacked on `agent-core/bootstrap` | Open; no merge |
| A.7.1 engine_info/list_methods/new_session | `rust-core/stat-ffi/src/lib.rs` | Partial |
| A.7.1 Session and dataset methods | `stat-ffi` Session exists; dataset methods absent | Partial |
| A.7.1 Job/poll/cancel | No Job implementation | Not implemented |
| A.7.3 JSON request/result schema | No complete request/result types | Not implemented |
| A.7.4 method catalogue | Two initial entries only; rest of A.8 absent | Partial |
| A.7.5 validate_request | No implementation | Not implemented |
| A.7.6 error mapping | No complete BridgeError/error-code map | Not implemented |
| A.7.7 sample datasets | No embedded sample datasets | Not implemented |
| B.3 numerical foundation | SVD-based OLS with finite/dimension/rank checks in `stat-linalg` | Partial; QR/Cholesky/Eigen and full adversarial suite absent |
| B.4 data engine/I/O | Numeric Dataset model with shape validation | Partial; formats, transforms, undo/redo, samples absent |
| B.5 compatibility profiles | Catalogue labels only | Not implemented |
| B.6 statistical methods | Descriptive summary and OLS numerical routines; OLS not yet reachable via `run_method` | Partial |
| B.7 journal research | No verified DOI literature notes yet | Not implemented |
| B.8 tests | Unit test source exists; no execution | Blocked pending GitHub Actions runner; Issue #3 |
| B.10 C0 | ADR/progress/blockers/request PLATFORM | Documentation baseline available; audit still open |
| B.10 C1 | Workspace and initial source | In progress; not DoD |
| B.11 DoD | This matrix | Not met |

## Verification state

- No `Cargo.lock` exists.
- No Cargo fmt/clippy/test command has run.
- No Android arm64 build or ELF 16 KB alignment inspection has run.
- No dependency-tree license audit or R oracle execution has run.
- GitHub Actions status checks and workflow runs for the current C1 head are empty.

No requirement is marked passed solely because source code or a test was written.