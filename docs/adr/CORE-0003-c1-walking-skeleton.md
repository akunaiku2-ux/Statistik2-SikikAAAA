# CORE-0003 — C1: fondasi workspace dan estimasi awal

- Status: implementation-in-progress; seluruh source belum dikompilasi pada runner.
- Branch: `agent-core/c1-foundation`.
- Base: `agent-core/bootstrap`.
- Tanggal: 2026-12-18.

## Struktur workspace

Workspace `rust-core/` mendeklarasikan lima crate wajib:
- `stat-linalg`: primitive numerik dan estimasi least-squares.
- `stat-data`: dataset numerik in-memory dengan validasi bentuk data.
- `stat-engine`: prosedur deskriptif dan adapter OLS.
- `stat-lang`: identifier bahasa skrip Stata/SPSS/EViews.
- `stat-ffi`: crate `cdylib` UniFFI.

Konfigurasi linker Android dibatasi ke target `aarch64-linux-android` dan meminta maximum page size 16 KB. Hal ini baru konfigurasi; belum merupakan bukti binary benar-benar aligned 16 KB.

## Implementasi nyata yang sudah ditulis

1. `stat-linalg::solve_ols`: SVD least-squares, pemeriksaan dimensi, input finite, deteksi rank relatif, dan error eksplisit untuk desain kolinear.
2. `stat-data::Dataset`: model kolom numerik nullable, pemeriksaan ID/nama/kolom, panjang kolom konsisten, nama kolom unik, dan lookup kolom.
3. `stat-engine::descriptive_summary`: N valid, missing, mean, sample SD, standard error, median, kuartil type-7, IQR, skewness, dan excess kurtosis.
4. `stat-engine::ordinary_least_squares`: adapter prosedur OLS ke solver SVD.
5. `stat-ffi`: UniFFI scaffolding, Session dengan ID unik proses, `engine_info()`, dan katalog awal dengan status metode eksplisit.

## Keputusan numerik

- OLS menggunakan SVD untuk kestabilan terhadap desain yang ill-conditioned; desain rank-deficient ditolak dengan error, bukan menghasilkan koefisien diam-diam.
- Kuantil menggunakan interpolasi linear type 7.
- Missing dihitung dari `None` dan nilai non-finite; non-finite tidak diteruskan ke statistik.
- Seed deterministik, bootstrap, dan paralelisme belum diimplementasikan.

## Batasan penting

- A.7.1 belum lengkap: operasi dataset, Job/poll/cancel, validasi request, script, import/export, project, dan seluruh permukaan FFI lain belum diimplementasikan.
- Katalog A.8 belum lengkap. OLS di engine tersedia, tetapi belum dipanggil melalui `run_method`, sehingga katalog FFI masih menandainya `planned`.
- `stat-data` belum memiliki file I/O, format SAV/DTA/Parquet, undo/redo, sample dataset, atau operasi manipulasi.
- `stat-linalg` belum mencakup seluruh QR/SVD/Cholesky/Eigen API yang diminta B.3.
- Belum ada Cargo.lock; resolusi registry, dependency tree, dan lisensi transitif belum diperiksa.
- Tidak ada `cargo fmt`, `cargo clippy`, `cargo test`, atau Android build yang dijalankan. Semua tes yang tertulis masih berupa source test, bukan hasil lulus.

## Toolchain dan verifikasi

Issue #3 meminta PLATFORM menyediakan GitHub-hosted runners. CORE tidak menulis `.github/**` karena kepemilikan itu ditetapkan Charter untuk PLATFORM. Branch ini harus menjalani gerbang Cargo dan target Android setelah workflow tersedia. Jika workflow belum tersedia, status verifikasi tetap blocked.

## Langkah C1 berikutnya

1. Selesaikan kontrak dataset in-memory dan operasi session.
2. Implementasikan Job dengan status, polling, cancellation kooperatif, dan hasil persisten setelah sukses.
3. Implementasikan `run_method` untuk descriptive summary dan OLS dengan validasi request.
4. Lengkapi katalog A.8 dengan status `planned` jujur.
5. Tambahkan tes kontrak JSON dan FFI.
6. Jalankan semua gerbang pada runner GitHub sebelum menyatakan C1 selesai.