# CI/CD — kondisi terverifikasi dan rencana aktivasi

## Workflow yang tersedia
- `ci-rust.yml`: Rust formatting, Clippy, unit tests, dan cargo-deny untuk workspace `rust-core/` **dan** `qa/`, dengan deteksi perubahan per-workspace (lihat bagian kuota).
- `ci-guard.yml`: actionlint, parsing YAML, ownership enforcement, pemindaian pola secret sederhana, batas ukuran berkas, dan tes unit skrip Python.
- `ci-contract.yml`: validasi meta-schema JSON Schema + smoke examples Charter v1, **dan** menjalankan `qa/contract-tests` (invarian atas keluaran mesin nyata) lalu memvalidasi JSON `--emit-dir` terhadap `$defs` skema via `scripts/validate_engine_outputs.py`.
- `ci-oracle.yml`: generate fixture R, validasi envelope, **dan** menjalankan `qa/oracle-harness` dengan laporan JSON ke job summary.
- `release.yml`, `status-monitor.yml`: lihat bagian masing-masing di bawah.

## Trigger dan penghematan kuota
- Push hanya ke `main`; pull request hanya ketika targetnya `main`.
- Rust CI pada PR dibatasi ke `rust-core/**`, `qa/**`, dan `deny.toml`; push `main` juga memantau perubahan `ci-rust.yml` sendiri. Kontrak schema ke `contracts/v1/**`, validator, dan `qa/contract-tests/**`; oracle ke `rust-core/**`, `tools/oracle_r/**`, dan `qa/**` (sesuai spesifikasi Charter B.2).
- Di dalam `ci-rust.yml`, langkah `fmt/clippy/test` hanya berjalan untuk workspace yang berubah (PR: `base...head`; push: `before..after`; rentang tak dikenal atau perubahan file workflow → uji penuh) — PR yang hanya menyentuh `qa/` tidak memicu pemeriksaan `rust-core/`, dan sebaliknya.
- Concurrency memakai workflow + ref dan membatalkan run lama pada ref yang sama.
- Job memiliki timeout dan token read-only.
- Cargo cache digunakan karena Cargo workspace terdeteksi. Rust CI menjalankan `cargo generate-lockfile` bila lockfile belum ada, lalu mengunggah `rust-core/Cargo.lock` hasil resolusi runner sebagai artefak 7 hari (jika file tersedia), agar CORE dapat memakai lockfile aktual untuk bridge UniFFI. Gradle/R cache sudah ditangani workflow masing-masing saat proyeknya hadir.
- Tes emulator, matrix ABI, dan retensi artefak belum relevan sebelum APK benar-benar dapat dibangun.

## Batas validasi kontrak
`ci-contract.yml` kini membuktikan dua hal: (1) skema valid + smoke examples; (2) **keluaran runtime nyata** `engine_info`/`list_methods`/sesi dari `qa/contract-tests` lolos invarian Charter dan `$defs` skema. Yang **belum** teruji sampai CORE C1 runtime (`run_method`/Job) masuk `main`: kode galat `E_METHOD_NOT_IMPLEMENTED` untuk metode planned, bentuk `result`/`jobPoll`, determinisme seed, dan pembatalan Job ≤1 detik — tertunda, tercatat di traceability, tidak disimulasikan.

## Workflow yang akan diaktifkan ketika dependensi hadir
- Android: debug unit test/lint/assemble pada PR; release hanya pada push `main`; Gradle cache hanya setelah wrapper/project Gradle hadir.
- Oracle R: setup R dan dependensi CRAN hanya setelah `tools/oracle_r/` berisi skrip dan fixture nyata.
- Release: APK arm64 dengan pemeriksaan ELF 16 KB; tidak menghasilkan artefak palsu bila proyek Android tidak ada.

## Troubleshooting
Buka tab Actions pada PR. Untuk CI Guard, periksa pesan actionlint/YAML atau path yang melanggar ownership. Untuk Rust, periksa output tahap pertama yang gagal; kegagalan rustfmt pada CORE-owned source dilaporkan melalui Issue #9 dan tidak diperbaiki oleh PLATFORM.

## Oracle R (baseline)

- `ci-oracle.yml` installs R and `jsonlite` when `rust-core/**`, `tools/oracle_r/**`, or `qa/**` change (Charter B.2 paths).
- R package cache is managed by the pinned `r-lib/actions/setup-r-dependencies` action.
- The baseline downloads official NIST StRD Longley and generates OLS, one-sample t-test, one-way ANOVA, and descriptive-statistics fixtures as a short-lived CI artifact.
- After schema validation the job runs `cargo run -p oracle-harness -- --fixtures-dir tools/oracle_r/fixtures --report …` and publishes the JSON report to the job summary. On current builds every case reports honestly (`not_implemented`/`missing_from_catalog`/`pending_engine_interface`) because `run_method` is not on `main` yet; numeric R-vs-Rust comparison activates automatically after the C1 runtime merges — no earlier claim is made.

## Android toolchain pins

- Android NDK r30 LTS `30.0.16248370` is installed only when the Android Gradle project is detected; NDK r30 is the currently documented LTS release.
- Rust Android target: `aarch64-linux-android`; cargo-ndk `4.1.2`; UniFFI CLI `0.33.0`; Cargo-deny `0.22.3` for release license/advisory checks.
- Native bridge build runs only after both `:engine-api` and `:engine-bridge` Gradle modules exist. The release workflow additionally blocks while Issues #2 and #14 remain open.

## Status monitor permissions

The status monitor updates branch `agent-platform/status-report` and refreshes an existing status PR. The repository currently disallows GitHub Actions from creating pull requests, so when no status PR is open the workflow publishes a compare URL in its job summary instead of failing. To enable fully automatic PR creation, a repository administrator can enable **Allow GitHub Actions to create and approve pull requests** under Settings → Actions → General → Workflow permissions. This is a repository setting and is not changed by the workflow.

## Gradle license gate

- APP must expose `:app:generateThirdPartyLicenses` and emit both `app/build/outputs/THIRD_PARTY_LICENSES.json` and `THIRD_PARTY_LICENSES.md`.
- PLATFORM validates every dependency's SPDX ID against the exact Charter A.9 allowlist using `scripts/check_gradle_licenses.py`; missing/unknown/non-allowlisted metadata fails closed.
- The validator has stdlib unit tests run by CI Guard. Android CI and release workflows invoke the Gradle task and validator before producing APKs. Release remains blocked while Issue #22 is open.


## Gradle dependency license selection

The runtime dependency report must preserve all declared SPDX alternatives in `licenses`. When a component declares multiple alternatives, it must also include `selected_license` naming the exact license under which the dependency is distributed in the APK. The release validator requires that selection to be one of the declared alternatives and one of the exact Charter A.9 allowlist entries. A single-license component remains compatible without an explicit selection. Missing selections, unlisted selections, and selected copyleft licenses fail closed.

This distinction matters for dual-licensed dependencies such as JNA: the report must explicitly select `Apache-2.0`; the mere presence of Apache-2.0 alongside LGPL in the alternatives is not sufficient.


## Android bridge CI without the APP wrapper

The Android workflow detects three independent prerequisites: the APP Gradle wrapper/settings, the two bridge modules (\`:engine-bridge\` and \`:engine-api\`), and the committed CORE \`rust-core/Cargo.lock\`. When the bridge modules and lockfile exist, CI can build \`libstatforge.so\`, generate UniFFI Kotlin bindings, verify 16 KB ELF alignment, and upload the native/binding artifact even if APP has not yet committed its Gradle wrapper. Gradle/JVM tests remain conditional on the wrapper. Main-branch APK creation fails closed if the bridge modules or lockfile are missing.

The Rust workflow also supports manual \`workflow_dispatch\` so an operator can run the same lockfile-generation/upload gate against a specific agent branch; the default PR/push path filters remain unchanged.
