# CORE — Progress Log

## Identitas dan sumber kerja
- Peran: AGEN-1 / CORE.
- Master prompt lengkap: `docs/agent-core/MASTER-PROMPT.md`.
- SHA-256 sumber: `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.
- Branch aktif: `agent-core/c1-runtime`; sinkronisasi main terbaru (`9935df96354bb3359ee66390d265f3fa1ae68715`, PR #7 APP) tercatat melalui merge commit `0746fe55df691be9cc93aef46f67a342983d8ade`.
- Semua perubahan pada branch ini berada di `rust-core/**` dan dokumentasi CORE-owned.

## Status fase
- C0: dokumentasi dasar tersedia; audit keseluruhan belum selesai.
- C1: implementasi walking skeleton berlangsung; belum memenuhi DoD.
- C2-C7: belum dimulai sebagai fase penuh.

## Pekerjaan yang telah masuk GitHub
- PR #1 C0 telah merged.
- PR #4 C1 workspace dasar juga sekarang berstatus merged, merge commit `fd135c82a83bc0853d82e73dacaddfb16b26eb9c`. CORE tidak memanggil aksi merge PR #4. Pada pemeriksaan, PR #4 tidak memiliki status checks/workflow run; `main` juga melaporkan `protected=false`. Risiko ini dicatat di BCORE-0004 dan Issue #3.
- PR #6 `CORE: C1 session, dataset, and Job runtime` tersedia sebagai draft: https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6. Cabang disinkronkan dengan main terbaru tanpa menimpa tiga file APP yang berubah pada PR #7. PR ini belum boleh digabung karena belum ada CI checks.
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
- Request validation awal untuk contract/profile/seed/options/method/dataset/roles/kolom dan zero-variance predictor.
- Job asynchronous dengan state queued/running/succeeded/failed/cancelled, persistent result, dan cancellation flag.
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
- Unit test source ditulis, termasuk test dataset history, pagination, descriptive Job, OLS Job, BridgeError JSON, registry, sample catalogue, dan cancellation. Review statis menemukan transisi cancel sebelumnya menandai Job terminal sebelum worker berhenti; diperbaiki agar cancel hanya mengirim sinyal, worker yang menetapkan state terminal, dan tes kini mengunci kondisi ini.
- Tidak ada `cargo fmt --check`, `cargo clippy`, `cargo test`, UniFFI binding generation, Android arm64 build, atau ELF alignment inspection yang dijalankan. Tidak ada tes yang diklaim lulus.
- GitHub contents endpoint untuk `.github/workflows` mengembalikan 404. Branch API melaporkan `main` tidak terlindungi dan tanpa required checks. Issue #3 masih menjadi eskalasi PLATFORM.
- Uji NIST diperketat menjadi toleransi absolut 1e-10 untuk intercept, slope, R², serta residual standard deviation tersertifikasi. Perubahan ini masih berupa source; belum dieksekusi.
- Audit registry menemukan pin `serde 1.0.229` telah yanked; diperbaiki ke `1.0.230`. ADR CORE-0006 mencatat fakta versi/lisensi direct dependency dan sisa audit transitif.
- Katalog metode dikoreksi agar metode planned tidak mengklaim dukungan profil; metode implemented diberi judul/deskripsi bilingual yang akurat dan tidak lagi mengklaim dukungan Model Canvas. Test source memeriksa metadata ini.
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
3. Setelah runner tersedia, jalankan fmt/clippy/test dan UniFFI generation, perbaiki semua kegagalan.
4. Selesaikan sisa C1, kemudian mulai C2.
