# CORE — Blockers

## BCORE-0001: GitHub-hosted toolchain belum disediakan

- Dampak: Cargo fmt/clippy/test, UniFFI binding generation, Android arm64 build, benchmark, dan oracle R belum dapat dijalankan.
- Bukti: GitHub contents API untuk `.github/workflows` mengembalikan HTTP 404; branch API melaporkan `main.protected=false` dan required checks off; status dan workflow run pada head C1 yang diperiksa kosong.
- Arahan pemilik: build/test harus dilakukan di GitHub, bukan sandbox.
- Eskalasi: Issue #3 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/3 dan request `docs/requests/from-core/20261218-to-platform-github-toolchains.md`.
- Pemilik pekerjaan: PLATFORM; CORE tidak menulis `.github/**`, `tools/oracle_r/**`, atau `qa/**`.
- Status: OPEN.

## BCORE-0002: Audit dependency transitif dan Android belum lengkap

- Dampak: versi, lisensi transitif, kompatibilitas target Android, dan build aktual belum terbukti.
- Audit registry langsung dicatat di `docs/adr/CORE-0006-dependency-registry-audit.md`. `nalgebra 0.35.0` (Apache-2.0, MSRV 1.89), `serde_json 1.0.157` (MIT/Apache), `uniffi 0.33.0` (metadata lisensi tepat masih perlu konfirmasi), dan `proptest 1.12.0` (dev-only, MIT/Apache) telah diperiksa pada tingkat paket.
- Temuan korektif: `serde 1.0.229`/`serde_core`/`serde_derive` 1.0.229 telah yanked; pin workspace diperbarui ke `serde = 1.0.230` agar resolusi baru tidak bergantung pada versi yanked.
- MSRV workspace 1.89 sesuai dengan nalgebra 0.35.0; versi lain memiliki MSRV lebih rendah. Dependency graph transitif belum diaudit.
- Tindakan setelah runner tersedia: hasilkan Cargo.lock, jalankan `cargo tree`/`cargo deny` atau `cargo license`, konfirmasi metadata MPL UniFFI 0.33.0, dan compile target Android.
- Status: OPEN.

## BCORE-0003: Konflik sinyal lisensi repository

- Dampak: repository berlisensi GPL-3.0, sedangkan Charter A.9 melarang GPL/AGPL/LGPL sebagai dependensi APK dan mensyaratkan dependensi permisif.
- Batas kepemilikan: CORE tidak mengubah `LICENSE`.
- Eskalasi: Issue #2 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/2.
- Status: OPEN.

## BCORE-0004: PR merged without CI evidence

- Fakta: PR #1 dan PR #4 dilaporkan merged oleh GitHub; CORE tidak memanggil aksi merge PR #1 maupun PR #4.
- Merge commit PR #4: `fd135c82a83bc0853d82e73dacaddfb16b26eb9c`.
- Pemeriksaan head PR #4: tidak ada status checks maupun workflow runs.
- Branch API: `main.protected=false`, required checks off.
- Risiko: perubahan dapat masuk ke main tanpa Cargo/Android/contract checks.
- Eskalasi: Issue #3 meminta PLATFORM menyiapkan workflow dan required status checks/branch protection.
- Draft PR #6: https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6.
- Status: OPEN; PR #6 tetap draft sampai checks benar-benar tersedia dan lulus.
