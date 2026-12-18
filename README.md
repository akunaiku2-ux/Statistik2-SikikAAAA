# StatForge

StatForge adalah proyek aplikasi statistik Android native yang menargetkan analisis statistik umum dan multivariat, ekonometrika, inferensi kausal, serta PLS-SEM/CB-SEM. Rancangan produk mengutamakan pemrosesan lokal di perangkat: mesin statistik Pure Rust, jembatan UniFFI, dan antarmuka Kotlin/Jetpack Compose.

## Cara kerja tiga agen

- **CORE** membangun mesin statistik, pengelolaan data, interpreter skrip, dan FFI Rust.
- **APP** membangun aplikasi Android, desain antarmuka, workspace analisis, dan integrasi UI.
- **PLATFORM** membangun CI/CD, bridge Rust–Android, oracle R, QA independen, pemeriksaan lisensi, dan proses rilis.

Ketiga agen bekerja pada branch dengan prefix masing-masing dan memiliki kepemilikan jalur yang berbeda. Aturan bersama terdapat di [Charter](docs/CHARTER.md).

## Kondisi pengembangan

Lihat [Status proyek](docs/STATUS.md) dan log tiap agen di `docs/progress/`. Jangan menganggap suatu fitur atau tes selesai kecuali log mencantumkan bukti eksekusi yang dapat diperiksa.

## Membangun proyek

### Mesin Rust

Workspace berada di `rust-core/`. Dengan Rust stable dan Cargo terpasang:

```sh
cargo fmt --manifest-path rust-core/Cargo.toml --all -- --check
cargo clippy --manifest-path rust-core/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path rust-core/Cargo.toml --workspace
```

### Android

Proyek Android belum tersedia di branch `main` pada audit PLATFORM 2026-12-18. Instruksi build Android akan ditambahkan setelah AGEN-2 mengirimkan proyeknya.

## QA independen

Workspace `qa/` berisi pengujian yang tidak ditulis oleh pembuat mesin: `oracle-harness` mencocokkan ID/status fixture R dengan katalog mesin hidup, dan `contract-tests` memeriksa invarian kontrak atas keluaran `stat-ffi` nyata. Perbandingan numerik Rust-vs-R belum berjalan sampai `run_method`/Job tersedia di `main` dan harness menggunakannya. Cara menjalankan dan arti status jujur per kasus dijelaskan di [qa/README.md](qa/README.md).

## CI

- CI Guard memeriksa ownership, YAML/actionlint, secret-pattern, ukuran berkas, dan tes Python.
- CI Rust memeriksa workspace CORE serta workspace QA ketika lockfile CORE tersedia.
- CI Oracle R menghasilkan fixture referensi dan menjalankan readiness harness bila runtime Rust siap.
- CI Contract memvalidasi skema dan, bila lockfile tersedia, keluaran FFI nyata.
- CI Android dan release aktif kondisional sesuai keberadaan wrapper APP, modul bridge, dan Cargo.lock.

Lihat [panduan CI](docs/ci/README.md). Cache hanya dipasang untuk teknologi yang benar-benar terdeteksi. Status skip ditulis eksplisit dan tidak dihitung sebagai bukti runtime pass.
