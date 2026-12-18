# CORE — Blockers

## BCORE-0001: Sandbox tidak memiliki toolchain Rust/Android

- Dampak: tidak dapat menjalankan `cargo fmt`, `cargo clippy`, `cargo test`, build target Android, UniFFI generation, atau benchmark.
- Bukti: pemeriksaan `command -v` pada 2026-12-18 menunjukkan `rustc`, `cargo`, `cargo-ndk`, `ndk-build`, `adb`, `R`, dan `gh` unavailable.
- Upaya alternatif: gunakan integrasi GitHub untuk membaca repository, membuat branch, dan commit dokumen; tidak menggantikan eksekusi Cargo.
- Tindakan lanjutan: sediakan CI/toolchain Rust + Android NDK dan jalankan semua gerbang B.8 sebelum menyatakan kode terverifikasi.

## BCORE-0002: Akses jaringan sandbox gagal

- Dampak: crates.io, Crossref, OpenAlex, dokumentasi registry, dan Git remote tidak dapat diakses langsung dari sandbox.
- Bukti: `git ls-remote` gagal dengan DNS `Could not resolve host: github.com`.
- Upaya alternatif: GitHub API melalui integrasi terhubung dapat membaca repo dan menulis file. Ini tidak membuktikan akses registry atau literatur.
- Tindakan lanjutan: lakukan verifikasi versi/lisensi crate dan riset DOI dari CI atau lingkungan dengan akses internet.

## BCORE-0003: Konflik sinyal lisensi repository

- Dampak: metadata dan file LICENSE menunjukkan GPL-3.0, sedangkan Charter A.9 melarang GPL/AGPL/LGPL sebagai dependensi APK dan mensyaratkan dependensi permisif.
- Bukti: metadata repository `license.spdx_id=GPL-3.0`; file `LICENSE` adalah GNU GPL v3.
- Batas kepemilikan: CORE tidak boleh mengubah `LICENSE` (wilayah PLATFORM).
- Tindakan lanjutan: PLATFORM perlu meninjau maksud lisensi repository dan konsistensi kebijakan distribusi. CORE akan menghindari dependensi copyleft dalam APK sampai dapat diverifikasi.

Belum ada blocker yang diselesaikan. Tidak ada klaim tes lulus.