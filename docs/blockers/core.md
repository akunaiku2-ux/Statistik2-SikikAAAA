# CORE — Blockers

## BCORE-0001: GitHub-hosted toolchain tersedia sebagian

- Rust runner tersedia: CI Rust run #33 lulus `cargo fmt --check`, Clippy, dan seluruh 35 unit tests; CI Guard run #80 lulus.
- CI Android tersedia tetapi conditional: run #9 berstatus success karena seluruh Android/NDK/Gradle/Kotlin/ELF steps di-skip; `android-app/gradlew` dan Gradle settings belum ada.
- Oracle R workflow sudah ditambahkan PLATFORM tetapi belum berjalan pada bootstrap; workflow hanya terpicu oleh perubahan `tools/oracle_r/**` atau workflow file dan belum menyediakan `workflow_dispatch`.
- Branch API masih melaporkan `main.protected=false`; required checks/branch protection belum diberlakukan.
- Eskalasi: Issue #3 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/3 dan request `docs/requests/from-core/20261218-to-platform-github-toolchains.md`.
- Pemilik pekerjaan: PLATFORM; CORE tidak menulis `.github/**`, `tools/oracle_r/**`, atau `qa/**`.
- Status: OPEN.

## BCORE-0002: Audit dependency dan Android belum lengkap

- CI Rust run #33: `cargo-deny` melaporkan `advisories ok`, `bans ok`, `sources ok`; hanya `licenses FAILED` karena lima crate internal mewarisi `GPL-3.0-only`.
- Pin Serde diperbarui dari versi yanked 1.0.229 ke 1.0.230. Path dependencies internal kini exact `=0.1.0`; wildcard ban sudah lulus.
- Tidak ada `Cargo.lock` yang dikomit atau artifact runner yang dapat diunduh. Android build script secara eksplisit mensyaratkan lockfile dan memeriksa UniFFI 0.33.0; lihat Issue #14.
- Tidak ada SBOM, Android arm64 build, atau ELF 16 KB verification.
- Tindakan: PLATFORM menambahkan artifact upload untuk `rust-core/Cargo.lock`; CORE mengambil dan mengomit file tersebut, lalu jalankan Android build setelah APP Gradle project tersedia.
- Sisa concern v1 pada entri ini: verifikasi versi crate/lisensi transitif/kompatibilitas Android dari shell sandbox belum seluruhnya tergantikan CI, dan akses sumber literatur (wajib B.2) tetap melalui riset web eksternal yang dicatat di `docs/literature/**`.
- Status: OPEN.

## BCORE-0003: Konflik sinyal lisensi repository

- `cargo-deny` run #33 menolak kelima crate internal (`stat-data`, `stat-engine`, `stat-ffi`, `stat-lang`, `stat-linalg`) karena semuanya mewarisi `GPL-3.0-only`, yang tidak diizinkan `deny.toml` sesuai Charter A.9.
- Batas kepemilikan: CORE tidak mengubah `LICENSE`, `workspace.package.license`, atau allowlist lisensi tanpa keputusan hukum PLATFORM.
- Eskalasi: Issue #2 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/2.
- Status: OPEN; dependency-license check masih merah.

## BCORE-0004: PR merged without CI evidence

- Fakta: PR #1 dan PR #4 dilaporkan merged oleh GitHub; CORE tidak memanggil aksi merge PR #1 maupun PR #4.
- Merge commit PR #4: `fd135c82a83bc0853d82e73dacaddfb16b26eb9c`.
- Pemeriksaan head PR #4: tidak ada status checks maupun workflow runs.
- Branch API: `main.protected=false`, required checks off.
- Risiko: perubahan dapat masuk ke main tanpa semua gate.
- Eskalasi: Issue #3 meminta PLATFORM menyiapkan required status checks/branch protection.
- Draft PR #6: https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6.
- CI Guard lulus dan Rust fmt/Clippy/tests lulus, tetapi cargo-deny license gate gagal; Android workflow skipped.
- Status: OPEN; PR #6 tetap draft dan tidak boleh digabung.

## BCORE-0005: Android bridge reproducibility inputs missing

- CORE telah memperbaiki `rust-core/stat-ffi/Cargo.toml` dengan `[lib] name = "statforge"`, sehingga target native sesuai `libstatforge.so`.
- `rust-core/Cargo.lock` masih tidak tersedia di repo dan CI Rust tidak mengunggahnya sebagai artifact. `scripts/build_android_engine.sh` akan berhenti jika lockfile tidak ada.
- Eskalasi: Issue #14 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/14.
- Tindakan PLATFORM: upload runner-generated Cargo.lock atau sediakan controlled artifact/commit flow. CORE kemudian mengomit lockfile.
- Status: OPEN.

Tidak ada blocker yang dinyatakan selesai dan tidak ada tes yang dinyatakan lulus tanpa bukti run aktual.
