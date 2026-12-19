# JOURNAL AGEN-1 CORE

Log bukti kerja. Hanya ditambah di akhir setiap unit kerja. Bahasa Indonesia untuk pemilik; pesan commit/PR bahasa Inggris.

## 2026-12-19 — Inisialisasi A.0 (CHARTER v2.0.0) di Statistik2-SikikAAAA

- Identitas dari lampiran: AGEN-1 `CORE`, CHARTER **v2.0.0** (67.562 byte, penanda `<!-- END-OF-MASTER-PROMPT CORE -->`, judul 2 `# BAGIAN` / 14 `## A.x` / 14 `## B.x` — diverifikasi terhadap lampiran dengan `cmp`).
- Salinan kerja workspace: `MASTER_PROMPT_CORE.md` (di luar folder yang di-commit).
- Salinan kanonik repo dibuat di `docs/agents/core/MASTER-PROMPT.md`. Salinan v1.0.0 lama `docs/agent-core/MASTER-PROMPT.md` **dipertahankan** (file prapenyediaan; A.4 melarang penghapusan) — statusnya dicatat di LEDGER sebagai arsip konstitusi lama.
- Penyimpangan mekanis tercatat di LEDGER: sesi Arena memaksa branch `arena/298a2f07-statistik2-sikikaaaa`; push ke `agent-core/*` tidak tersedia bagi sesi ini. Substansi aturan (wilayah tulis, trailer `Agent: core`, Conventional Commits, PR ke `main`) dipatuhi.
- Kondisi awal yang diwarisi dan perlu diketahui: working tree sesi ini sempat berisi 25 file modifikasi tak-ter-commit milik sesi lain (16 identik dengan `main`, 9 berbeda, termasuk suntingan workflow PLATFORM); seluruhnya **dibackup** ke `_workspace-backup-20261219/` (patch + salinan `status-monitor.yml`) sebelum tree dibersihkan ke `origin/main` (33d8b6b). Tidak ada konten orang lain yang dihapus tanpa cadangan.
- Audit jujur awal (langkah 5 perintah): PR #4 merged (fondasi 5 crate + summary/OLS); PR #6 `agent-core/c1-runtime` OPEN dengan CI Rust FAILURE; `run_method` dan katalog penuh belum ada di `main`; Issue `for:core` terbuka: #14 (lockfile yanked), #40 (stub A.7.1). LEDGER diisi dengan status hasil audit (C-001 BLOCKED_EXTERNAL, C-002 IN_PROGRESS, sisanya TODO), bukan salinan buta B.13.
- `docs/blockers/core.md` (BCORE-0001..0004, era v1) dipertahankan utuh.
- Bukti lokal: `cmp` lampiran==salinan kerja; `git status` tree bersih kecuali untracked milik sesi; `git config user.name` = `StatForge CORE Agent`.

## 2026-12-19 — C-002: adopsi PR #6, diagnosis gerbang merah

- **A.0 selesai**: PR #88 di-merge squash ke `main` (`221e92c`); Issue #89 (for:platform) = allowlist `agent-core` belum memuat jalur CHARTER v2 (`docs/agents/core/**`, `docs/progress/core/**`).
- **Adopsi C1 runtime**: PR #6 tidak dapat dilanjutkan langsung (hanya branch sesi yang boleh di-push) → konten 21-path persis `+2684/-187` diadopsi ke branch sesi (commit `04a45ac`, PR #91), jalur platform utuh tidak disentuh, `docs/blockers/core.md` mempertahankan BCORE-0001..0005 + mengembalikan kalimat norma v1 yang hilang dari suntingan PR #6.
- **Diagnosis gerbang merah PR #91 (bukti job, bukan asumsi)**:
  1. ci-rust `Check dependency licenses and advisories (APK engine)` exit **4** = cargo-deny licenses gagal pada 5 crate internal GPL-3.0-only → Issue #2 / BCORE-0003 / ADR CORE-0006; advisories/bans/sources ok; **eksternal, bukan wilayah CORE**.
  2. ci-contract exit **101** (job 155636103251) & ci-oracle exit **101** (job 155636103174) = qa gagal kompilasi: `[lib] name = "statforge"` (wajib Charter A.7.1 untuk `libstatforge.so`) membuat Cargo mengekspos crate sebagai `statforge`, sedangkan `qa/contract-tests` dan `qa/oracle-harness` masih mengimpor `stat_ffi::` (aturan extern = lib name; rust-lang/cargo#6827, #4231). Bukti pendukung: langkah qa di ci-rust (clippy/test `--workspace`) **ter-skip** karena `hashFiles('rust-core/Cargo.lock')` kosong, sehingga ketidakkonsistenan ini belum pernah teruji sebelumnya. → Issue **#93** (for:platform) dengan dua opsi perbaikan qa-only; revert rename DILARANG (Charter + `build_android_engine.sh` + `uniffi.toml`).
  3. Pemeriksaan katalog: `METHOD_IDS` = **121/121** identik dengan `contracts/v1/method-registry.json` (semula curiga kurang 2 ID — ternyata artefak regex hitungan; dicatat agar tidak diulang).
  4. Lockfile (Issue #14): artefak `rust-core-cargo-lock-…` dari run 50440719645 ada, tetapi unduhan diarahkan ke `productionresultssa*.blob.core.windows.net` yang di luar allowlist egress → komentar bukti di Issue #14 dengan dua rute penyelesaian untuk PLATFORM.
- **Keputusan**: PR #91 **tidak di-merge** selama gerbang merah (BCORE-0004 melarang merge tanpa bukti CI; Issue #2 dan #93 eksternal). C-002 tetap `IN_PROGRESS` dengan kendaraan PR #91; tidak memulai C-003 (aturan serial).
- **Reklasifikasi C-002 → `BLOCKED_EXTERNAL`**: seluruh sisa kriteria menunggu pihak lain (Issue #2 lisensi, Issue #93 impor qa, rute lockfile Issue #14); bagian CORE lengkap dan terdokumentasi. Setelah LEDGER diperbarui, tugas serial berikutnya = C-003 (`stat-linalg`), dimulai dengan audit baseline + riset internet B.2 sebelum kode.

## 2026-12-19 — C-003: riset B.2 + kode test-first (dihold lokal)

- **B.2 dipatuhi sebelum kode**:3 pencarian internet (RRQR/kestabilan LS; NIST StRD Norris; Cholesky/eigen Householder-Wilkinson) dicatat lengkap dengan URL, keputusan toleransi, dan kebijakan galat di `docs/literature/stat-linalg.md` (pushed, commit `b1e185c` — ikut PR #91 sebagai dokumen, tidak memengaruhi gerbang).
- **Baseline audit**: `stat-linalg` saat ini = `solve_ols` (SVD, NIST Norris bersertifikat, proptest seeded) + `LinearAlgebraError`; kekurangan C-003 = API dekomposisi terpisah (QR/Cholesky/SVD/eigen/rank/LS stabil).
- **B.3 test-first**: commit `07a8ad5` = kontrak tes (identitas QᵀQ/QR/LLᵀ/USVᵀ/A·v=λv, Norris untuk `least_squares`, min-norm rank-deficient, normal equations,6 proptest seeded `20261219`) yang sengaja belum compile; commit `ac65839` = implementasi (QR/SVD/eigen via nalgebra, Cholesky rekurensi klasik agar kegagalan minor terekam, rank = kebijakan `max(m,n)·ε·σ_max` ADR CORE-0005).
- **Keputusan mekanis (dicatat agar tidak dilanggar)**: sesi hanya boleh push ke `arena/298a2f07-statistik2-sikikaaaa`, dan PR #91 (kendaraan C-002) masih terbuka dengan base `main` — commit C-003 **dihold lokal** agar (a) aturan "satu PR satu tugas" terjaga dan (b) diff PR C-003 nanti berisi nyata (bukan kosong setelah adopsi ikut merge). Konsekuensi: fmt/clippy/test C-003 belum diverifikasi CI (verifikasi lokal mustahil — tidak ada toolchain Rust/crates.io di sandbox); diverifikasi pada PR C-003 setelah #91 merge.
- Gerbang PR #91 (run terbaru50443590347/50443590419/50443590344): ci-rust **fail** (deny exit4 — Issue #2), ci-contract **fail**, ci-oracle **fail** (impor qa — Issue #93), ci-guard **pass**, Android **pass** (skip sah). Tidak ada perubahan status; tidak ada klaim hijau.
