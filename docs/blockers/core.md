# CORE — Blockers

## BCORE-0001: GitHub-hosted toolchain tersedia sebagian

- Dampak tersisa: UniFFI Kotlin binding generation, Android arm64 build, pemeriksaan ELF 16 KB, benchmark target, dan oracle R belum dapat dijalankan.
- Bukti: PLATFORM telah menambahkan `.github/workflows/ci-rust.yml` dan `ci-guard.yml`; CI Rust run #20 pada head PR #6 lulus `cargo fmt --check`, Clippy, dan 30 unit tests. CI Guard juga lulus.
- Batasan: workflow Rust gagal pada tahap akhir `cargo-deny` karena metadata lisensi GPL workspace (BCORE-0003). Ini terpisah dari ketersediaan runner.
- Branch API masih melaporkan `main.protected=false`; required checks/branch protection belum diberlakukan.
- Eskalasi: Issue #3 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/3 dan request `docs/requests/from-core/20261218-to-platform-github-toolchains.md`.
- Pemilik pekerjaan: PLATFORM; CORE tidak menulis `.github/**`, `tools/oracle_r/**`, atau `qa/**`.
- Status: OPEN.

## BCORE-0002: Audit dependency dan Android belum lengkap

- Dampak tersisa: tidak ada `Cargo.lock` yang dikomit, SBOM belum diterbitkan, dan kompatibilitas target Android/ELF belum diverifikasi.
- Direct dependency review dicatat di `docs/adr/CORE-0006-dependency-registry-audit.md`; pin Serde diperbarui dari versi yanked 1.0.229 ke 1.0.230.
- CI Rust run #20: `cargo-deny` melaporkan `advisories ok`, `bans ok`, dan `sources ok`; hanya `licenses FAILED` karena lima crate internal mewarisi `GPL-3.0-only`. Path dependency wildcard yang dilaporkan pada run #18 telah diperbaiki dengan exact `=0.1.0` dan run #20 mengonfirmasi `bans ok`.
- Dependency license gate tidak boleh diloloskan dengan menambahkan GPL ke allowlist atau mengubah metadata lisensi tanpa keputusan PLATFORM (BCORE-0003).
- Tindakan tersisa: komit Cargo.lock dari runner, keluarkan SBOM, konfirmasi metadata lisensi UniFFI 0.33.0, audit feature graph, dan compile `aarch64-linux-android` serta inspeksi ELF 16 KB.
- Status: OPEN.

## BCORE-0003: Konflik sinyal lisensi repository

- Dampak: `cargo-deny` run #20 secara nyata menolak kelima crate internal (`stat-data`, `stat-engine`, `stat-ffi`, `stat-lang`, `stat-linalg`) karena semuanya mewarisi `GPL-3.0-only`, yang tidak diizinkan `deny.toml` sesuai Charter A.9.
- Batas kepemilikan: CORE tidak mengubah `LICENSE`, `workspace.package.license`, atau allowlist lisensi tanpa keputusan hukum PLATFORM.
- Eskalasi: Issue #2 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/2.
- Status: OPEN; dependency-license check masih merah.

## BCORE-0004: PR merged without CI evidence

- Fakta: PR #1 dan PR #4 dilaporkan merged oleh GitHub; CORE tidak memanggil aksi merge PR #1 maupun PR #4.
- Merge commit PR #4: `fd135c82a83bc0853d82e73dacaddfb16b26eb9c`.
- Pemeriksaan head PR #4: tidak ada status checks maupun workflow runs.
- Branch API: `main.protected=false`, required checks off.
- Risiko: perubahan dapat masuk ke main tanpa Cargo/Android/contract checks.
- Eskalasi: Issue #3 meminta PLATFORM menyiapkan workflow dan required status checks/branch protection.
- Draft PR #6: https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6.
- CI Guard lulus dan Rust fmt/Clippy/tests lulus, tetapi cargo-deny license gate gagal serta branch protection belum aktif.
- Status: OPEN; PR #6 tetap draft dan tidak boleh digabung.
