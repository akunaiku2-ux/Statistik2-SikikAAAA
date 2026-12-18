# CORE — Progress Log

## Status saat ini

- Fase aktif: C1 — Walking Skeleton (implementasi awal, belum selesai).
- C0 dokumentasi awal berada pada PR #1: https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/1.
- Branch C1: `agent-core/c1-foundation`, ditumpuk di atas `agent-core/bootstrap`.
- Master prompt sumber: `01-AGEN-1-CORE-mesin-rust (1).md`, SHA-256 `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.

## Toolchain

Pemilik meminta build/test dilakukan di GitHub, bukan sandbox. Issue #3 meminta PLATFORM menyiapkan GitHub-hosted runners untuk Rust/Cargo, Android SDK/NDK, R, dan GitHub CLI. CORE tidak mengubah `.github/**`, `tools/oracle_r/**`, atau `qa/**` karena wilayah tersebut milik PLATFORM.

Belum ada workflow atau run yang membuktikan toolchain tersedia. Karena itu tidak ada hasil tes yang dilaporkan lulus.

## Pekerjaan C1 yang sudah ditulis

- Workspace Cargo dengan lima crate wajib dibuat pada `rust-core/`.
- Target Android `aarch64-linux-android` diberi linker flag maximum page size 16 KB.
- `stat-linalg`: SVD-based OLS solver dengan pemeriksaan dimensi, finite values, dan rank deficiency; tes unit ditambahkan.
- `stat-data`: model Dataset numerik nullable dan validasi bentuk data; tes unit ditambahkan.
- `stat-engine`: descriptive summary dan adapter OLS; tes unit ditambahkan.
- `stat-lang`: identifier Stata/SPSS/EViews.
- `stat-ffi`: UniFFI scaffolding, Session, `engine_info()`, dan katalog metode awal.
- ADR desain C1: `docs/adr/CORE-0003-c1-walking-skeleton.md`.

## Yang belum dikerjakan

A.7.1 masih belum lengkap; belum ada Job/poll/cancel, run_method, dataset I/O/transform, validate_request, script execution, model/project import-export, atau full method catalogue A.8. C1 belum selesai.

Belum ada Cargo.lock, Cargo fmt/clippy/test, build Android arm64, verifikasi 16 KB binary, audit lisensi dependency tree, atau R oracle run. Source tests bukan bukti bahwa tes telah lulus.

## Langkah berikut

Selesaikan session/dataset/job/request flow di C1; setelah itu jalankan Cargo gates dan Android build melalui workflow GitHub Actions yang dimiliki PLATFORM.

## Master prompt source preservation

The complete 40,480-character source text is committed at `docs/agent-core/MASTER-PROMPT.md`. The GitHub copy was fetched back and compared byte-for-character with the supplied attachment text; the comparison matched. SHA-256 source identity remains recorded in `docs/agent-core/MASTER-PROMPT-REFERENCE.md`.
