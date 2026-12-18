# PLATFORM — Requirement Traceability

Snapshot: 2026-12-18. File presence, CI execution, and runtime proof are reported separately. Charter A remains authoritative.

| Requirement | Implementation | Evidence / state |
|---|---|---|
| AGEN-3 master prompt persistence | `docs/agent-platform/MASTER-PROMPT.md`; workspace copy | Fetched back and compared with uploaded source; SHA-256 recorded in progress log |
| P0 repository audit | `docs/adr/PLATFORM-0001-strategi-ci-dan-guard.md` | GitHub tree and repository metadata inspected |
| P1 Rust CI | `.github/workflows/ci-rust.yml` | Actual run failed at CORE rustfmt; Clippy/tests/cargo-deny skipped |
| P1 CI guard | `.github/workflows/ci-guard.yml` | CI Guard positive run success; actionlint/YAML/ownership/hygiene passed |
| P2 ownership policy | `.github/ownership.yml`, `scripts/check_ownership.py` | Legitimate branch passed; deliberate violation failed as expected; test PR closed |
| Shared Charter | `docs/CHARTER.md` | Copied from matching Charter A source |
| Cache/trigger/concurrency | `ci-rust.yml`, `ci-guard.yml`, `ci-contract.yml` | CI checks passed; Cargo cache only until Gradle/R projects appear |
| ELF 16 KB checker | `scripts/verify_elf_alignment.sh` | Script present; no APK available for execution |
| P3 bridge preflight | `scripts/build_android_engine.sh`; `docs/ci/engine-bridge.md` | Added, not executed; fails closed until Cargo.lock + `libstatforge.so` naming are corrected by CORE (Issue #14) and APP Gradle/engine-api exist |\n| P3 engine bridge module | `android-app/engine-bridge/**` | Not created yet to avoid causing APP's conditional module include to break before Gradle/API are present |
| P4 R oracle | `tools/oracle_r/generate_fixtures.R`, `tools/oracle_r/README.md` | Added current branch; GitHub R workflow must run before claiming generation success |\n| Oracle fixture envelope | `contracts/v1/oracle-fixture.schema.json`; `scripts/check_contract_schema.py` | Added; generated fixtures will be schema-validated after R generation in CI |
| NIST reference | NIST StRD Longley downloader in R script | Official NIST source URL recorded; dataset downloaded at CI runtime |
| General-method references | R script: one-sample t-test and one-way ANOVA | R bundled datasets; explicitly not described as NIST-certified |
| P4 Rust-vs-R harness | `qa/oracle-harness/**` | Blocked by absent QA harness and merged Rust runtime JSON interface |
| P5 schema | `contracts/v1/statforge.schema.json`; `contracts/v1/oracle-fixture.schema.json` | PR #12 merged; schema CI passed; oracle fixture schema added in PR #13 |
| P5 runtime contract tests | `qa/contract-tests/**` | Not implemented; live engine output not available on main |
| P5 E2E/performance | `qa/e2e/**`, `qa/perf/**` | Blocked by absent Android app and QA project |
| License audit | `deny.toml`, `ci-rust.yml` | Strict allowlist; GPL-3.0-only conflict tracked in Issue #2; cargo-deny step not yet observed passing |
| P6 release APK | `.github/workflows/release.yml`, `docs/release/**` | Not implemented; no Android Gradle project/signing inputs |
| P7 status | `scripts/status.sh`, `docs/STATUS.md` | Basic status helper exists; dynamic oracle/method counts await runtime/catalog |
| Completion audit (two passes) | This matrix + skeptical prompt review | Not complete; multiple DoD items remain blocked/incomplete |
