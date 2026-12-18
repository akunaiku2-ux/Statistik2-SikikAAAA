# CORE-0001 — Audit awal dan keputusan arsitektur

- Status: provisional; belum memilih crate numerik maupun versi dependensi.
- Tanggal audit: 2026-12-18.
- Branch: `agent-core/bootstrap`.
- Basis kontrak: AGEN-1 CORE Master Prompt, Charter v1.0.0.

## Kondisi repositori

Audit GitHub menunjukkan branch `main` hanya berisi `LICENSE`; belum ada workspace Rust, CI, dokumentasi, issue, atau PR. Default branch `main`, commit awal `a46297569955f4647e2f1212903a17ff1db5631b`. Repository-level metadata menyatakan lisensi GPL-3.0. File LICENSE yang dibaca adalah GNU GPL v3.

## Lingkungan eksekusi

Sandbox berjalan pada `x86_64`. Perintah `rustc`, `cargo`, `cargo-ndk`, `ndk-build`, `adb`, `R`, dan `gh` tidak tersedia. Uji jaringan DNS dari sandbox ke GitHub gagal (`Could not resolve host: github.com`). GitHub API tetap dapat diakses melalui integrasi GitHub yang terhubung.

## Keputusan sementara

1. Tidak memilih dependensi sebelum registry, lisensi transitif, dan target Android dapat diverifikasi sebagaimana diwajibkan A.9 dan B.3.
2. Struktur workspace akan mengikuti lima crate wajib: `stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, dan `stat-ffi`.
3. Kontrak UniFFI JSON-string A.7.1 serta registri A.8 diperlakukan sebagai kontrak tetap.
4. Implementasi produksi tidak akan memakai stub, mock, `todo!`, atau `unimplemented!`.
5. Tidak menulis pada `LICENSE`, karena file itu berada di wilayah PLATFORM menurut A.4.

## Risiko lisensi yang perlu ditangani

Prompt mengharuskan seluruh dependensi yang masuk APK bersifat permisif dan melarang pustaka GPL/AGPL/LGPL. Sementara itu, repository-level license metadata dan file `LICENSE` saat ini menunjukkan GPL-3.0. Ini tidak otomatis membuktikan bahwa seluruh kode baru harus berlisensi GPL, tetapi merupakan konflik kebijakan distribusi yang harus dianalisis oleh pemilik LICENSE/PLATFORM sebelum rilis. CORE tidak mengubah file tersebut.

## Belum diverifikasi

- Versi dan lisensi crate numerik, Polars, UniFFI, parser format data.
- Kompilasi `aarch64-linux-android`, NDK r28/r29, dan alignment 16 KB.
- Presisi numerik, performa, serta semua gerbang tes B.8.

Tidak ada klaim bahwa salah satu hal tersebut telah lulus.