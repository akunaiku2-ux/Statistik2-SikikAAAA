# CORE — C1 Runtime Progress

## Current branch
- Branch: `agent-core/c1-runtime`.
- Initial base at branch creation: `559528842906fa89c21c3093cb91eb47e4c2d788`; branch later synchronized with latest main (`4c51a394695f15e122a79ac3af8ab9c23e84d274`) through merge commit `a80047f5b90e87234070122d936463b2393a1f31`.
- Master prompt: `docs/agent-core/MASTER-PROMPT.md`; source SHA-256 `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.

## Implemented source in this increment
- Stateful UniFFI Session with isolated dataset registry.
- Additive JSON dataset ingress for C1 in-memory use.
- DatasetInfo, bounded row pagination, column profile, basic edit operations, undo/redo.
- Four deterministic A.7.7 sample IDs stored in JSON resources and embedded with `include_bytes!`.
- Request guard for contract, profile, seed, options, method ID, dataset, array-valued roles, selected columns, constant OLS predictors, method-specific profile support, and duplicate/overlapping OLS roles.
- Background Job lifecycle and persistent polling result.
- Cooperative cancellation state; `poll()` omits absent optional `result`/`error` fields to conform to schema v1.
- `run_method` now executes descriptive summary and OLS through the FFI Job path.
- `BridgeError::Failure { error_json }` is exposed as a UniFFI error.
- All 121 A.8 method IDs are represented; planned methods do not claim profile support. Per-method slots/options/references remain partial. Only two methods are marked implemented.

## Explicitly not complete
File format adapters, broad dataset transformations, full Smart Variable Type Guard, model/project persistence, script interpreters, table export, and all C3-C7 statistical procedures remain for their designated phases. They return explicit not-implemented errors where surfaced. This is not a C1 completion claim.

## Verification
- GitHub CI Rust run #20 executed `cargo fmt --check`, Clippy, and all 30 unit tests successfully (6 stat-data, 2 stat-engine, 15 stat-ffi, 7 stat-linalg), including NIST Norris and fixed-seed proptest (128 cases).
- `cargo-deny` run #20: advisories, bans, and sources pass; licenses fail because the five workspace crates inherit `GPL-3.0-only`.
- GitHub CI Guard passes actionlint, YAML, ownership, and hygiene checks. `main` still reports `protected=false`, with no required checks. Issue #3 remains open.
- UniFFI binding generation, Android arm64 build, and ELF 16 KB alignment check have not run.
- PR #4 is now merged on GitHub (merge commit `fd135c82a83bc0853d82e73dacaddfb16b26eb9c`); CORE did not invoke its merge action. The PR head had no status checks/workflow runs at the time checked. This is recorded as a governance risk in Issue #3.

## PR
- Draft PR #6: https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6.
- PR remains draft and unmerged; CI Rust run #33 passes fmt/Clippy/35 tests but fails cargo-deny only on workspace GPL metadata. CI Guard passes; Android workflow is skipped.

## Next
Run the GitHub-hosted Rust gates once PLATFORM provisions them, correct all failures, finish C1 edge cases, then begin C2 file/data adapters.