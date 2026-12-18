# CORE — Progress Log

## Identitas dan sumber kerja
- Peran: AGEN-1 / CORE.
- Master prompt lengkap: `docs/agent-core/MASTER-PROMPT.md`.
- SHA-256 sumber: `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.
- Branch aktif: `agent-core/c1-runtime`; sinkronisasi main terbaru (`4c51a394695f15e122a79ac3af8ab9c23e84d274`, Android/Oracle workflow bootstrap PLATFORM) tercatat melalui merge commit `a80047f5b90e87234070122d936463b2393a1f31`.
- Semua perubahan pada branch ini berada di `rust-core/**` dan dokumentasi CORE-owned.

## Status fase
- C0: dokumentasi dasar tersedia; audit keseluruhan belum selesai.
- C1: implementasi walking skeleton berlangsung; belum memenuhi DoD.
- C2-C7: belum dimulai sebagai fase penuh.

## Pekerjaan yang telah masuk GitHub
- PR #1 C0 telah merged.
- PR #4 C1 workspace dasar juga sekarang berstatus merged, merge commit `fd135c82a83bc0853d82e73dacaddfb16b26eb9c`. CORE tidak memanggil aksi merge PR #4. Pada pemeriksaan, PR #4 tidak memiliki status checks/workflow run; `main` juga melaporkan `protected=false`. Risiko ini dicatat di BCORE-0004 dan Issue #3.
- PR #6 `CORE: C1 session, dataset, and Job runtime` tersedia sebagai draft: https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6. Cabang disinkronkan dengan main terbaru dan tidak menimpa path PLATFORM-owned. PR belum boleh digabung karena cargo-deny license gate gagal dan branch protection belum aktif.
- Master prompt lengkap disimpan dan diverifikasi di `docs/agent-core/MASTER-PROMPT.md`.
- Issue #2: konflik kebijakan lisensi repository vs Charter A.9.
- Issue #3: permintaan PLATFORM untuk GitHub-hosted Rust/Android/R/gh toolchains dan required checks.

## C1 source yang sudah ditulis
- Lima crate workspace: `stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, `stat-ffi`.
- OLS berbasis SVD dengan pemeriksaan dimensi, input finite, dan rank deficiency.
- Known-answer test NIST StRD Norris (36 observasi, certified intercept/slope/R²) serta deterministic proptest (fixed seed, 128 cases) ditambahkan sebagai source; belum dijalankan.
- Statistik deskriptif dasar.
- Dataset numerik in-memory, validasi kolom, paginasi baris, profil kolom, edit rename/drop/cell, undo/redo dengan revision monoton.
- Empat ID sample dataset A.7.7 dengan data sintetis deterministik awal.
- Session dengan dataset registry terisolasi.
- Request validation untuk contract/profile/seed/options/method/dataset, role array sesuai schema v1, unsupported profile pada dua metode implemented, kolom, zero-variance predictor, serta duplicate/overlapping OLS roles.
- Job asynchronous dengan state queued/running/succeeded/failed/cancelled, persistent result, cancellation flag, dan field `result`/`error` opsional yang dihilangkan saat belum tersedia.
- `run_method` menghubungkan FFI ke descriptive summary dan OLS.
- `BridgeError::Failure { error_json }` melalui UniFFI.
- Seluruh 121 ID metode A.8 sudah direpresentasikan. Metadata planned kini tidak mengklaim profil yang belum didukung; metadata slot/opsi/referensi per-metode tetap parsial. Dua metode implemented memiliki judul/deskripsi bilingual khusus dan hanya mengklaim profil `neutral`.

## Bagian yang tetap belum selesai
- CSV/TSV/Parquet/SAV/Z-SAV/DTA/SFORGE import/export dan dataset transform penuh (C2).
- Smart Variable Type Guard lengkap dan seluruh opsi/profil (C2+).
- Semua metode selain descriptive summary dan OLS (C3-C5).
- PLS-SEM/PLSc/CB-SEM, model import, project persistence (C5).
- Interpreter Stata/SPSS/EViews (C6).
- Eksekusi NIST known-answer dan proptest, adversarial suite lengkap, benchmark, fuzzing, literature notes dengan DOI terverifikasi, dan audit lisensi transitif masih belum tersedia.

## Verifikasi
- GitHub Actions Rust run #33 menjalankan 35 unit test: 6 `stat-data`, 5 `stat-engine`, 17 `stat-ffi`, 7 `stat-linalg`; semuanya lulus, termasuk NIST Norris, fixed-seed proptest, extreme finite-value moments, signed-zero uniqueness, dan sparkline overflow. `cargo fmt --check` dan Clippy juga lulus.
- Review statis memperbaiki transisi cancel agar worker yang menetapkan state terminal; uji membuktikan `cancel()` hanya mengirim sinyal.
- Request roles kini menggunakan daftar string sesuai schema; Job poll menghilangkan optional nulls; profil dan role OLS diperiksa lebih ketat.
- CI Rust run #33 pada commit `6cbb1859926953ea4c4f82c07dad40b3ec140694`: format, Clippy, dan seluruh 35 unit tests lulus. NIST Norris certified intercept/slope/R²/residual SD pada toleransi 1e-10 dan fixed-seed proptest benar-benar telah dijalankan. Uji extreme finite values dan signed zero juga lulus.
- `cargo-deny` run #20: advisories/bans/sources OK; licenses FAILED hanya karena GPL-3.0-only pada lima crate workspace. Path dependency wildcard yang ditemukan pada run #18 diperbaiki ke exact `=0.1.0` dan bans kini OK.
- GitHub CI Guard run #80 lulus. CI Android run #9 sukses secara conditional tetapi semua Android/NDK/Gradle/Kotlin/ELF steps di-skip karena Gradle project APP belum ada. Oracle R workflow belum terpicu. Branch API masih melaporkan `main.protected=false`; required checks belum diwajibkan.
- FFI cdylib target kini bernama `statforge` sesuai kontrak. UniFFI Kotlin binding generation, Android arm64 build, ELF alignment 16 KB, R oracle, dan benchmark target belum dijalankan karena lockfile/Gradle/oracle runner trigger belum tersedia.
- Audit registry menemukan pin `serde 1.0.229` telah yanked; diperbaiki ke `1.0.230`. ADR CORE-0006 mencatat fakta versi/lisensi direct dependency dan sisa audit transitif.
- Katalog metode dikoreksi agar metode planned tidak mengklaim dukungan profil; metode implemented diberi judul/deskripsi bilingual yang akurat dan tidak lagi mengklaim dukungan Model Canvas. Unit test metadata lulus.
- Descriptive moments dinormalisasi terhadap skala maksimum untuk menghindari overflow antara; hasil yang tidak representable menghasilkan `NumericOverflow` dan FFI `E_INTERNAL`. Kuantil memakai interpolasi stabil.
- Unique count menyatukan `-0.0`/`0.0`; sparkline bins menangani rentang `max-min` yang overflow.
- FFI cdylib target eksplisit `statforge` untuk menghasilkan `libstatforge.so`.
- Workspace path dependencies kini memiliki versi exact `=0.1.0`, menghapus temuan wildcard `cargo-deny`.
- FFI diselaraskan dengan `contracts/v1/statforge.schema.json`: roles arrays, profile enum/method support, Job optional fields, DatasetInfo, dan error envelope.
- Sandbox tidak dipakai untuk memasang toolchain atau menjalankan build/test sesuai arahan pemilik.

## ADR dan catatan
- CORE-0001: baseline arsitektur.
- CORE-0002: kandidat dependency awal; belum lulus audit transitif/Android.
- CORE-0003: C1 workspace awal.
- CORE-0004: Session, Dataset, Job runtime dan keterbatasannya.
- Traceability: `docs/progress/core-traceability.md`; matriks ini adalah baseline kerja, bukan Completion Audit dua putaran.
- Blocker: `docs/blockers/core.md`.

## Langkah kerja berikutnya
1. Lakukan review statis menyeluruh terhadap branch `agent-core/c1-runtime`; perbaiki ketidaksesuaian kontrak dan source.
2. Buka PR draft ke `main`; jangan merge tanpa checks hijau.
3. Selesaikan keputusan lisensi PLATFORM dan jalankan ulang cargo-deny sampai seluruh gate hijau.
4. Lengkapi sisa C1, dapatkan binding/Android/ELF evidence, lalu baru pertimbangkan C2.
