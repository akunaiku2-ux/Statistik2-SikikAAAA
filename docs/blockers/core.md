# CORE — Blockers

## BCORE-0001: GitHub-hosted toolchain belum disediakan

- Dampak: gerbang `cargo fmt`, `cargo clippy`, `cargo test`, build Android, UniFFI generation, benchmark, dan oracle R belum dapat dijalankan.
- Bukti audit sandbox 2026-12-18: `rustc`, `cargo`, `cargo-ndk`, `ndk-build`, `adb`, `R`, dan `gh` tidak tersedia.
- Keputusan pemilik: jangan memasang toolchain di sandbox; gunakan GitHub-hosted Actions runners.
- Eskalasi resmi: Issue #3 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/3 dan request `docs/requests/from-core/20261218-to-platform-github-toolchains.md`.
- Pemilik pekerjaan: PLATFORM menurut Charter A.2; CORE tidak mengubah `.github/**`, `tools/oracle_r/**`, atau `qa/**`.
- Status: OPEN; belum ada workflow atau run yang membuktikan toolchain tersedia.

## BCORE-0002: Akses registry/literatur dari sandbox

- Dampak: versi crate, lisensi transitif, kompatibilitas Android, dan sumber literatur belum dapat diverifikasi melalui shell sandbox.
- Tindakan: lakukan verifikasi melalui runner GitHub atau sumber eksternal yang dapat diakses; catat versi, lisensi, URL/DOI, dan hasil build secara reproducible.
- Status: OPEN.

## BCORE-0003: Konflik sinyal lisensi repository

- Dampak: metadata dan file LICENSE menunjukkan GPL-3.0, sedangkan Charter A.9 melarang GPL/AGPL/LGPL sebagai dependensi APK dan mensyaratkan dependensi permisif.
- Batas kepemilikan: CORE tidak boleh mengubah `LICENSE` (wilayah PLATFORM).
- Eskalasi: Issue #2 https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/2.
- Status: OPEN.

Tidak ada blocker yang dinyatakan selesai dan tidak ada tes yang dinyatakan lulus tanpa bukti run aktual.

## BCORE-0004: PR merged without CI evidence

- Fakta: GitHub melaporkan PR #1 merged ke `main` pada commit `81d6eed32c68f752e8a4a00a25c1ae8460013e0f`.
- Pemeriksaan status pada head PR #1 menghasilkan daftar status kosong dan workflow runs kosong.
- CORE tidak memanggil aksi merge.
- Risiko: perubahan berikutnya dapat masuk tanpa Cargo/CI gates.
- Eskalasi: Issue #3 meminta PLATFORM mengaktifkan workflow dan required status checks/branch protection.
- Status: OPEN; PR #4 tetap draft dan tidak boleh digabung sebelum CI benar-benar lulus.
