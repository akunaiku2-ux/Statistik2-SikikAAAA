# CI/CD — kondisi terverifikasi dan rencana aktivasi

## Workflow yang tersedia
- `ci-rust.yml`: Rust formatting, Clippy, unit tests, dan cargo-deny untuk workspace Rust yang sudah ada.
- `ci-guard.yml`: actionlint, parsing YAML, ownership enforcement, pemindaian pola secret sederhana, dan batas ukuran berkas.
- `ci-contract.yml`: validasi meta-schema JSON Schema dan smoke examples dari Charter v1.

## Trigger dan penghematan kuota
- Push hanya ke `main`; pull request hanya ketika targetnya `main`.
- Rust CI dibatasi ke `rust-core/**` dan `qa/**`; kontrak schema hanya ke `contracts/v1/**` dan validatornya.
- Concurrency memakai workflow + ref dan membatalkan run lama pada ref yang sama.
- Job memiliki timeout dan token read-only.
- Cargo cache digunakan karena Cargo workspace terdeteksi. Gradle/R cache belum dipasang karena `android-app/` dan `tools/oracle_r/` belum ada di `main`.
- Tes emulator, matrix ABI, dan retensi artefak belum relevan sebelum APK benar-benar dapat dibangun.

## Batas validasi kontrak
`ci-contract.yml` saat ini hanya membuktikan bahwa JSON Schema valid dan contoh representatif sesuai/tidak sesuai skema. Ia **belum** menguji keluaran runtime Rust. Pengujian runtime harus memanggil entry point JSON mesin melalui `run_method`/Job poll dari harness independen setelah CORE runtime dan direktori `qa/` tersedia.

## Workflow yang akan diaktifkan ketika dependensi hadir
- Android: debug unit test/lint/assemble pada PR; release hanya pada push `main`; Gradle cache hanya setelah wrapper/project Gradle hadir.
- Oracle R: setup R dan dependensi CRAN hanya setelah `tools/oracle_r/` berisi skrip dan fixture nyata.
- Release: APK arm64 dengan pemeriksaan ELF 16 KB; tidak menghasilkan artefak palsu bila proyek Android tidak ada.

## Troubleshooting
Buka tab Actions pada PR. Untuk CI Guard, periksa pesan actionlint/YAML atau path yang melanggar ownership. Untuk Rust, periksa output tahap pertama yang gagal; kegagalan rustfmt pada CORE-owned source dilaporkan melalui Issue #9 dan tidak diperbaiki oleh PLATFORM.

## Android dan release workflow (conditional)

- `ci-android.yml` hanya menjalankan Gradle ketika `android-app/gradlew` dan `android-app/settings.gradle.kts` benar-benar ada. PR menjalankan unit test, lint, dan debug APK; push `main` menjalankan tes/lint serta release APK jika signing secrets lengkap, atau debug-signed fallback yang diberi label.
- Gradle cache hanya diaktifkan setelah wrapper/project Gradle terdeteksi melalui `gradle/actions/setup-gradle`; tidak ada cache ganda dari `setup-java`.
- `release.yml` mempertahankan concurrency non-cancellable untuk rilis, memblokir rilis selama Issue #2 (GPL policy) masih terbuka, memeriksa alignment 16 KB pada APK final, dan membuat GitHub Release hanya untuk tag `v*`.
- Selama Android project belum ada, kedua workflow menyelesaikan job dengan notice eksplisit dan tidak membuat APK palsu.
