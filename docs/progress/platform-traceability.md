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
| P4 R oracle | tools/oracle_r/generate_fixtures.R; tools/oracle_r/generate_additional_fixtures.R | PR #48 expanded the deterministic fixture set to 18 cases; post-merge CI Oracle #50239903677 passed generation, schema, and coverage/request checks. PR #72 adds 14 cases (target 32) and a coverage-gate regression test. CI Oracle #50242363543 on head `1962c23` passed generation, schema, and coverage/request checks and uploaded both artifacts; local Python/YAML/shell checks also passed. Runtime comparison remains deferred because the baseline Rust manifest references a yanked crate (Issue #14); no numeric Rust-vs-R conformance is claimed. |
| NIST reference | NIST StRD Longley | Official data downloaded during CI; R OLS fixture generated |
| General-method references | R datasets::sleep and datasets::PlantGrowth | One-sample t-test and one-way ANOVA fixtures generated |
| Oracle fixture schema | contracts/v1/oracle-fixture.schema.json | Generated fixtures passed JSON Schema validation in CI |
| P4 Rust-vs-R harness | qa/oracle-harness/** | QA workspace is present on main; numeric comparison remains blocked by the missing committed CORE lockfile and callable run_method/Job path (Issues #14/#40). |
| P5 Charter schema | contracts/v1/statforge.schema.json | PR #12 merged; schema meta-validation and smoke examples passed |
| P5 runtime contract tests | qa/contract-tests/** | Contract crate and 121-ID registry are present on main; live FFI execution remains deferred until CORE lockfile/runtime is available. No runtime pass is claimed. |
| P5 E2E/performance | qa/e2e/**, qa/perf/** | The QA workspace exists, but E2E/performance suites and the Android app/runtime prerequisites are not yet available. No E2E or benchmark pass is claimed. |
| Rust license audit | deny.toml, ci-rust.yml, release.yml | Strict allowlist; Issue #2 unresolved; release workflow blocks |
| Gradle license audit | scripts/check_gradle_licenses.py; scripts/tests/test_check_gradle_licenses.py | PR #26 validator and unit tests are present; APP PR #53 contains a producer task, but no report/validator pass exists because APP configuration fails (Issues #22/#68) |
| Gradle 9 license CI invocation | .github/workflows/ci-android.yml; .github/workflows/release.yml; docs/adr/PLATFORM-0004-gradle-license-gate.md | Android/release license-report commands now use `--no-parallel --stacktrace` for the inspected APP Gradle 9.9.4 multi-project wrapper, based on the official plugin v3.1.6 README. Output is captured with `pipefail`/`tee` and uploaded as a 7-day diagnostics artifact without relaxing gates. Local regression coverage and a fake-Gradle failure-propagation harness pass; CI execution and APP report/validator/APK proof remain pending. |
| P6 release | docs/release/README.md; .github/workflows/release.yml | Release workflow and documentation are present; it fails closed for Issues #2/#14/#22/#40/#68 and missing APP prerequisites. No APK or release is claimed. |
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
| Rust-vs-R runtime conformance | `qa/oracle-harness/**` | Harness sudah ada di `main`, tetapi perbandingan numerik belum aktif karena lockfile/runtime CORE belum tersedia; fixture R bukan bukti konformansi Rust. |
| Android bridge dan rilis | `android-app/engine-bridge/**`, `release.yml` | `android-app/engine-bridge` sudah ada di `main`; root Gradle APP dan lockfile CORE belum tersedia, sehingga tidak ada APK atau verifikasi ELF 16 KB. |


| Requirement | Implementation | Evidence / state |
|---|---|---|
| P3 conditional Android bridge module | `android-app/engine-bridge/build.gradle.kts`, `README.md`, `consumer-rules.pro` | Module scaffold added in PLATFORM PR #34 (replacement PR pending). Uses APP version catalog/shared SDK properties; native task skips if CORE workspace or lockfile is absent. Gradle execution is not yet possible because APP root Gradle project is not on `main`. |
| P3 generated JNA runtime dependency | Conditional JNA 5.19.1 dependency in bridge Gradle file; `docs/ci/engine-bridge.md` | Version confirmed in Maven Central; official UniFFI Kotlin guide requires JNA >=5.12.0. JNA is dual licensed (LGPL OR Apache); APP must select Apache-2.0 explicitly in its license report (Issue #22). No license-gate pass claimed. |
| P3 NativeEngineGateway | Not yet implemented | CORE FFI currently lacks the full A.7.1 method surface and APP `:engine-api` is not on `main`; no guessed adapter or production stub added. |


| Requirement | Implementation | Evidence / state |
|---|---|---|
| Explicit license choice for Gradle multi-license dependencies | `scripts/check_gradle_licenses.py`, `scripts/tests/test_check_gradle_licenses.py`, `docs/ci/README.md` | PR #36 merged. A single license may be implicit; multiple alternatives require `selected_license`, which must be declared and allowlisted. CI Guard #50233238782 passed. |
| APP license-report contract | Issue #22; APP PR #53 | Contract requires `selected_license` for multi-license metadata and explicit Apache-2.0 selection for JNA. APP PR #53 contains the task, but it is not merged and CI has not produced a validated report. |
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
| APP Engine API handoff | APP PR #33 and PR #53 `android-app/engine-api`; Issues #42/#53 | Charter interfaces and an executable wrapper exist on APP PR #53, but the APP project is not on `main`. Wrapper verification passed on PR #53; no main-branch Android build pass is claimed. |
| Cargo.lock handoff | Issue #14; `.github/workflows/ci-rust.yml` | PR #31 upload step is merged, but CORE PR #6 has not yet been rerun against it; no artifact/committed lockfile confirmed. |

| Requirement | Implementation | Evidence / state |
|---|---|---|
| P4 Oracle readiness harness | `qa/oracle-harness/**`, `ci-oracle.yml` | Added. Classifies R fixtures against live catalog; a fixture ID missing from catalog is a failure, while planned/pending interface statuses are reported honestly. Numeric comparison intentionally remains pending until run_method/Job is callable on main. CI attempts ephemeral CORE lockfile resolution for Rust/QA/fixture changes; on main it was explicitly deferred because serde 1.0.229 is yanked (Issue #14). |
| P5 live contract tests | `qa/contract-tests/**`, `contracts/v1/statforge.schema.json`, `scripts/validate_engine_outputs.py`, `ci-contract.yml` | Added. Exercises actual engine_info/catalog/session FFI output, validates emitted JSON against schema, and asserts all 121 Charter A.8 IDs are present. CI runtime step is gated by committed Cargo.lock. |
| P5 QA workspace build gates | `qa/Cargo.toml`, `ci-rust.yml` | Added separate workspace; fmt runs on QA changes, Clippy/tests only when rust-core/Cargo.lock exists; QA Clippy/tests were skipped on main because the committed CORE lockfile is absent; no QA compile/test is claimed. No cargo-deny on dev-only QA workspace. |
| Oracle fixture-to-catalog classification | `qa/oracle-harness/src/lib.rs` | Statuses are explicit; `pending_engine_interface` is not reported as numeric pass. Runtime numeric comparison remains a DoD gap. |

| Frozen method registry | `contracts/v1/method-registry.json`, `$defs/methodRegistry`, `qa/contract-tests` | 121 unique IDs derived directly from Charter A.8; read-only comparison with CORE PR #6 `METHOD_IDS` matched 121/121. JSON Schema validates format/uniqueness and live contract tests require every ID in the FFI catalog. Schema smoke passed in CI Contract #50237648950; live runtime assertion was deferred because serde 1.0.229 is yanked (Issue #14). |

| Charter exact-copy requirement | `docs/CHARTER.md`, `scripts/tests/test_charter_copy.py` | Byte-for-byte comparison against Part A in `docs/agent-platform/MASTER-PROMPT.md` returned exact equality (24,899 characters); regression test added to CI Guard. |

| Post-merge QA CI evidence | `.github/workflows/ci-guard.yml`, `ci-rust.yml`, `ci-contract.yml`, `ci-oracle.yml`, `ci-android.yml` | Main commit `0d8b4c3`: Guard #50237649007 success; Rust #50237649181 success with QA rustfmt pass and runtime tests skipped; Contract #50237648950 schema pass/runtime deferred; Oracle #50237649002 generated and schema-validated 4 fixtures, uploaded fixture/report artifacts, runtime deferred due yanked serde; Android #50237648993 conditional skip. |


| Requirement | Implementation | Evidence / state |
|---|---|---|
| Version-tag release must not succeed as a no-op | `.github/workflows/release.yml`, `scripts/tests/test_qa_workflow_contract.py` | PR #50 merged as `e67c4d0`; explicit `v*` tag fails when APP Gradle wrapper/settings are unavailable. CI Guard #50238798487 passed regression test. |
| One-time signing handoff | `docs/release/README.md` | Documents four required GitHub Actions secrets, secure Base64 handling, debug-signed fallback boundary, and no-credential-in-repo rule. No signing secret is assumed to exist and no APK is claimed. |

| P6 release artifact generation | `.github/workflows/release.yml`, `scripts/tests/test_qa_workflow_contract.py`, `docs/release/README.md`, `docs/release/CHECKLIST.md` | PR #69 added the Issue #68 gate alongside #2/#14/#22/#40; release notes from all three agent progress docs, portable APK SHA-256, license assets, `--verify-tag`, and debug-signed prerelease warning are present. CI Guard #50241415567 passed; no APK/release is claimed. |

| Requirement audit 2026-12-18 | Implementation | Evidence / state |
|---|---|---|
| Master prompt persisted byte-for-byte | `docs/agent-platform/MASTER-PROMPT.md`, `scripts/tests/test_charter_copy.py` | PR #60 merged as `fcab8cf`; SHA-256 `4f1b5f614ec75410c84ceb68e2a3c2be1dc113ee18346a0563c144e7bf507bec` matches the 42,665-byte source. Post-merge CI Guard #50241274727 passed. |
| Charter issue labels | GitHub labels `for:core`, `for:app`, `for:platform` | Created and applied to Issues #2/#3, #14/#40, and #22/#42; metadata change, not a runtime test. |
| Oracle fixture breadth | `tools/oracle_r/generate_fixtures.R`, `tools/oracle_r/README.md` | Generator defines 18 deterministic base-R cases. Post-merge CI Oracle #50239903677 passed fixture generation, schema validation, and coverage/request checks; runtime harness classification was explicitly deferred, so no Rust numeric conformance is claimed. |
| Oracle scheduling and change triggers | `.github/workflows/ci-oracle.yml` | Manual dispatch, weekly schedule, and schema/validator path filters added; YAML parsed locally, actionlint delegated to CI Guard. |
| Honest QA report | `qa/oracle-harness/src/{lib,main}.rs` | Implemented count now derives from catalog statuses; unavailable differential comparison cannot produce a numeric PASS message. Rust compile/test remains CI-gated by CORE lockfile resolution. |
| ELF alignment verification | `scripts/verify_elf_alignment.sh`, `scripts/tests/test_verify_elf_alignment.py` | Local tests passed for aligned/unaligned ELF and missing-native APK cases; shell entrypoint executable modes fixed. This tests the checker, not an Android APK build. |
| Repository status registry count | `scripts/status.sh` | Frozen A.8 registry count is reported separately from unavailable runtime implemented/planned counts. |

| Android SDK/JDK CI setup | `.github/workflows/ci-android.yml`, `.github/workflows/release.yml`, `scripts/tests/test_android_bridge_workflow.py`, `scripts/tests/test_qa_workflow_contract.py` | PR #59/#65 merged pinned `android-actions/setup-android@v4.0.4`, `platform-tools platforms;android-36`, and `actions/setup-java@v6.3.0`. APP PR #53 run #50241634827 passed SDK/Gradle setup and wrapper verification but failed at license reporting; Issue #68/#22 remain open and no Android build pass is claimed. |


| Requirement | Implementation | Evidence / state |
|---|---|---|
| APP Gradle config prerequisite for release | `.github/workflows/release.yml`, `scripts/tests/test_qa_workflow_contract.py`, `docs/release/CHECKLIST.md` | Release blocks open Issue #68. APP PR #53 head `d2c2ac5` run #50241634827 passed SDK/Gradle setup and wrapper verification but failed at license reporting; the exact AGP 9 Kotlin error is recorded for the preceding head in Issue #68. No license report, test, lint, or APK pass is claimed. |

## Audit master prompt — pemetaan bukti (2026-12-18)

| Persyaratan pemilik | Status | Bukti |
|---|---|---|
| Master prompt tersimpan di repo sebagai memori | Ada di `main` (`docs/agent-core/MASTER-PROMPT.md`, isi identik kecuali newline akhir); salinan byte-identik (SHA-256 `48e9ce56…ff1b42e`) pada riwayat commit sesi audit | `cmp` lampiran vs salinan sesi identik; jalur newline akhir = wilayah CORE (tinjauan PR #57) |
| B.5 oracle harness dengan status jujur per kasus | Ada di `main` (via #43, berakar pada kerja PR #38 sesi ini) | `qa/oracle-harness/**`; CI Oracle R run 50237649002 `success` pada push #43 |
| B.6 tes kontrak runtime atas keluaran nyata | Ada di `main` (via #43) | `qa/contract-tests/**` + `scripts/validate_engine_outputs.py`; CI Contract run 50237648950 `success` |
| Gerbang CI workspace `qa` (fmt/clippy/test) | Ada di `main` (via #43) | CI Rust run 50237649181 `success`; penundaan lockfile dilaporkan eksplisit sebagai deferred (Issue #14), bukan pass |
| Audit diselesaikan tanpa mengklaim hal yang belum dibaca | Dipatuhi | Semua status CI di atas dibaca dari `gh run list`; kegagalan dan skip dipisahkan |

## Traceability audit rounds 1–2 (2026-12-18; current cycle only)
- Round 1 checked each Charter B requirement against the current `main` tree and separated file presence, CI execution, and runtime proof; stale QA/Oracle/SDK rows were corrected.
- Round 2 rechecked the remaining rows for contradictory claims, including the presence of `qa/`, `rust-core/`, and `android-app/engine-bridge`, and retained explicit deferred/blocked states where runtime evidence is absent.
- This is not the final Completion Audit or a DoD pass. NativeEngineGateway, numeric Rust-vs-R comparison, live contract tests, E2E/performance, real ELF/APK verification, and release remain incomplete or blocked as recorded above.
