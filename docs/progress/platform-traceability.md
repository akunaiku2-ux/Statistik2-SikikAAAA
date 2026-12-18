# PLATFORM — Requirement Traceability

Snapshot: 2026-12-18. File presence, CI execution, and runtime proof are reported separately. Charter A remains authoritative.

| Requirement | Implementation | Evidence / state |
|---|---|---|
| AGEN-3 master prompt persistence | docs/agent-platform/MASTER-PROMPT.md; workspace copy | Workspace byte-compared with uploaded source |
| P0 repository audit | docs/adr/PLATFORM-0001-strategi-ci-dan-guard.md | GitHub tree and metadata inspected |
| P1 Rust CI | .github/workflows/ci-rust.yml | CORE PR #6 CI run #35: rustfmt, Clippy, and unit tests passed; cargo-deny installation was still running at last check; full job not yet green |
| P1 CI guard | .github/workflows/ci-guard.yml | Positive ownership path passed; forbidden-path test failed as expected |
| P2 ownership policy | .github/ownership.yml, scripts/check_ownership.py | Legitimate branch passed; deliberate violation failed; test PR closed |
| Shared Charter | docs/CHARTER.md | Charter A copied from source |
| Cache/trigger/concurrency | ci-rust.yml, ci-guard.yml, ci-contract.yml, ci-oracle.yml | CI guard and contract schema checks passed; cache only for existing Cargo/R/Gradle projects |
| ELF 16 KB checker | scripts/verify_elf_alignment.sh | Script present; no APK exists to execute it against |
| P3 native build preflight | scripts/build_android_engine.sh | Merged; fail-closed on missing Cargo.lock, cargo-ndk/UniFFI version mismatch, or non-libstatforge artifact. Runner lockfile artifact handoff added in PLATFORM PR (runtime artifact pending) |
| P3 bridge Gradle module | android-app/engine-bridge/** | Blocked: APP Gradle project/engine-api absent; CORE PR #6 has set lib name statforge but Cargo.lock remains absent (Issue #14) |
| P4 R oracle | tools/oracle_r/generate_fixtures.R | PR #13 merged; CI Oracle run #10 succeeded; new fixture for implemented general.descriptives.summary awaits CI on this PR |
| NIST reference | NIST StRD Longley | Official data downloaded during CI; R OLS fixture generated |
| General-method references | R datasets::sleep and datasets::PlantGrowth | One-sample t-test and one-way ANOVA fixtures generated |
| Oracle fixture schema | contracts/v1/oracle-fixture.schema.json | Generated fixtures passed JSON Schema validation in CI |
| P4 Rust-vs-R harness | qa/oracle-harness/** | Blocked by absent QA harness and merged Rust JSON runtime entry point |
| P5 Charter schema | contracts/v1/statforge.schema.json | PR #12 merged; schema meta-validation and smoke examples passed |
| P5 runtime contract tests | qa/contract-tests/** | Not implemented; live engine output not available |
| P5 E2E/performance | qa/e2e/**, qa/perf/** | Blocked by absent Android app and QA project |
| Rust license audit | deny.toml, ci-rust.yml, release.yml | Strict allowlist; Issue #2 unresolved; release workflow blocks |
| Gradle license audit | scripts/check_gradle_licenses.py; scripts/tests/test_check_gradle_licenses.py | PR #26 merged; CI Guard unit tests passed; APP task/report still required (Issue #22) |
| P6 release | docs/release/README.md; .github/workflows/release.yml | PR #15 docs and PR #20 workflow merged; release blocks Issues #2/#14/#22 and skips without Android project; no APK or release claimed |
| P7 status monitor | scripts/status.sh; .github/workflows/status-monitor.yml | PR #21/#24/#25/#28 merged; script/workflow succeeded on main, pushes report branch and compare URL; automatic PR creation blocked by repository Actions setting |
| Owner authorization memory | docs/agent-platform/OPERATIONAL-OVERRIDES.md | PR #27 merged; original master prompt remains byte-identical |
| Completion audit, two passes | This matrix + skeptical prompt review | Not complete; P3, runtime QA, APK release remain blocked/incomplete |


## Siklus verifikasi 2026-12-18

| Persyaratan | Implementasi terkini | Bukti dan batas klaim |
|---|---|---|
| Oracle deskriptif untuk metode CORE yang sudah implemented | `tools/oracle_r/generate_fixtures.R`, fixture `general.descriptives.summary/r_base_missing_type7.json` (dihasilkan di CI) | PR #32. Mencakup N/missing, mean, sample SD/SE, median, Type-7 Q1/Q3/IQR, skewness, excess kurtosis. |
| Kontrak request fixture | `contracts/v1/oracle-fixture.schema.json`, `scripts/check_contract_schema.py` | Validasi CI sempat menemukan `options: []` tidak sesuai kontrak object; generator diperbaiki agar output menjadi `options: {}`. Menunggu run #50232505106 pada commit `af36bf6d4e28bd0645a127d74294e1a4d365ea38`. |
| Validasi guard PR oracle | `.github/workflows/ci-guard.yml`, `scripts/check_ownership.py`, `scripts/check_repo_hygiene.py` | Run #50232505135 pada commit yang sama: actionlint, shell syntax, PLATFORM Python tests, YAML, ownership, secret/size checks telah selesai sukses; job belum selesai ketika snapshot ini ditulis. |
| Lockfile Cargo untuk bridge | `.github/workflows/ci-rust.yml` | PR #31 merged; run main #50231297028 gagal pada lockfile generation akibat `serde 1.0.229` yanked; tidak ada artefak Cargo.lock yang dihasilkan. |
| Rust-vs-R runtime conformance | `qa/oracle-harness/**` | Belum ada harness di `main`; fixture R hanya referensi, tidak boleh dilaporkan sebagai perbandingan Rust. |
| Android bridge dan rilis | `android-app/engine-bridge/**`, `release.yml` | `android-app/` belum ada di `main`; tidak ada APK atau verifikasi ELF 16 KB. |


| Requirement | Implementation | Evidence / state |
|---|---|---|
| P3 conditional Android bridge module | `android-app/engine-bridge/build.gradle.kts`, `README.md`, `consumer-rules.pro` | Module scaffold added in PLATFORM PR #34 (replacement PR pending). Uses APP version catalog/shared SDK properties; native task skips if CORE workspace or lockfile is absent. Gradle execution is not yet possible because APP root Gradle project is not on `main`. |
| P3 generated JNA runtime dependency | Conditional JNA 5.19.1 dependency in bridge Gradle file; `docs/ci/engine-bridge.md` | Version confirmed in Maven Central; official UniFFI Kotlin guide requires JNA >=5.12.0. JNA is dual licensed (LGPL OR Apache); APP must select Apache-2.0 explicitly in its license report (Issue #22). No license-gate pass claimed. |
| P3 NativeEngineGateway | Not yet implemented | CORE FFI currently lacks the full A.7.1 method surface and APP `:engine-api` is not on `main`; no guessed adapter or production stub added. |


| Requirement | Implementation | Evidence / state |
|---|---|---|
| Explicit license choice for Gradle multi-license dependencies | `scripts/check_gradle_licenses.py`, `scripts/tests/test_check_gradle_licenses.py`, `docs/ci/README.md` | PR #36 merged. A single license may be implicit; multiple alternatives require `selected_license`, which must be declared and allowlisted. CI Guard #50233238782 passed. |
| APP license-report contract | Issue #22 | Updated to require `selected_license` for multi-license metadata and explicit Apache-2.0 selection for JNA. APP report/task remains absent. |
| Conditional Android bridge scaffold | `android-app/engine-bridge/**`, `docs/ci/engine-bridge.md` | PR #35 merged. CI Guard passed; Android workflow skipped because APP Gradle root/wrapper/settings are absent. No native build or APK proof. |
| Descriptive statistics R oracle fixture | `tools/oracle_r/generate_fixtures.R` | PR #32 merged; Oracle R + CI Guard passed, four fixture files schema-validated, 3,395-byte artifact uploaded. No Rust runtime comparison. |


| Requirement | Implementation | Evidence / state |
|---|---|---|
| Build native bridge before APP Gradle wrapper exists | `.github/workflows/ci-android.yml` | PR #41 CI Guard #50234196149 passed; Android run #50234196181 was a conditional skip. Native build detection is independent of Gradle wrapper; it requires both bridge modules and committed Cargo.lock, then uploads .so + generated bindings for 7 days. |
| Manual Rust lockfile artifact run | `.github/workflows/ci-rust.yml` | PR #41 CI Guard #50234196149 passed. Adds workflow_dispatch; no dispatch was run in this cycle. |
| Fail-closed main APK prerequisite | `.github/workflows/ci-android.yml` | PR #41 CI Guard #50234196149 passed. Main push fails before signing/build if bridge modules or committed Cargo.lock are missing. |

| Requirement | Implementation | Evidence / state |
|---|---|---|
| CORE FFI bridge surface audit | Read-only inspection of `agent-core/c1-runtime` `rust-core/stat-ffi/src/lib.rs` | Issue #40 records six A.7.1 operations that still always return `E_METHOD_NOT_IMPLEMENTED`; no CORE files changed. |
| APP Engine API handoff | Read-only inspection of APP PR #33 `android-app/engine-api`; Issue #42 | Charter interfaces exist on APP branch; executable Gradle wrapper missing, so Android CI skips. Issue #42 records the wrapper handoff. |
| Cargo.lock handoff | Issue #14; `.github/workflows/ci-rust.yml` | PR #31 upload step is merged, but CORE PR #6 has not yet been rerun against it; no artifact/committed lockfile confirmed. |


## Siklus PR #38 — audit master prompt & harness QA (2026-12-18)

| Persyaratan | Implementasi | Bukti / batas klaim |
|---|---|---|
| Master prompt tersimpan byte-identik (perintah pemilik) | `docs/agent-core/MASTER-PROMPT.md` | `cmp` + SHA-256 `48e9ce56…` identik dengan lampiran sumber; hanya newline akhir yang diperbaiki |
| B.5 oracle harness | `qa/oracle-harness/**`, langkah harness di `ci-oracle.yml` | Dibuat pada PR #38; bukti eksekusi = run CI PR #38 (diisi setelah run selesai). Perbandingan numerik tertunda `run_method` (PR #6 CORE) — tidak diklaim |
| B.6 tes kontrak runtime | `qa/contract-tests/**`, `scripts/validate_engine_outputs.py`, `ci-contract.yml` | Invarian katalog↔engine_info, format ID, unik, tanpa `panicked at`, sesi berbeda, validasi `$defs` atas keluaran nyata. Invarian `run_method`/Job tertunda runtime C1 — tidak disimulasikan |
| Skema `engineInfo` (aditif A.7.1) | `contracts/v1/statforge.schema.json` `$defs.engineInfo` | Smoke valid/invalid `check_contract_schema.py` + `validate_engine_outputs.py` exit 0 dijalankan lokal |
| B.2 deteksi perubahan + gerbang workspace `qa` | `.github/workflows/ci-rust.yml` | YAML tervalidasi lokal; digabung dengan langkah lockfile + unggah artefak + `workflow_dispatch` sesi lain tanpa menghapusnya |
| B.2 trigger oracle sesuai spesifikasi | `.github/workflows/ci-oracle.yml` (`rust-core/**`, `tools/oracle_r/**`, `qa/**`) | YAML tervalidasi lokal; run = bukti CI PR #38 |
| Keamanan trigger rilis tag | `.github/workflows/release.yml` (blok `paths` dihapus) | Menghapus entri `build_android_engine.sh` duplikat dan risiko tag `v*` tidak ter-trigger; YAML tervalidasi lokal |
