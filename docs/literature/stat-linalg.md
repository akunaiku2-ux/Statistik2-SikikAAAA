# Literature — `stat-linalg` (C-003: QR, Cholesky, SVD, eigen, rank, least-squares)

Riset wajib B.2 sebelum menulis kode metode. Pencarian dijalankan 2026-12-19 dari sesi AGEN-1 CORE.

## Log pencarian

### Pencarian 1 — rank-revealing QR & kestabilan least-squares
- Kueri: `rank-revealing QR least squares numerical stability Golub Van Loan condition number estimation`
- Sumber utama:
  1. Gu & Eisenstat, *Efficient Algorithms for Computing a Strong Rank-Revealing QR Factorization* (SIAM J. Matrix Anal. Appl., 1996) — <https://math.berkeley.edu/~mgu/MA273/Strong_RRQR.pdf>
  2. J. Lambert, *Solving Least-Squares with QR* (2025) — <https://johnwlambert.github.io/least-squares/>
  3. Dessole & Marcia, *Deviation Maximization for Rank-Revealing QR Factorizations* (arXiv:2106.03138) — <https://arxiv.org/pdf/2106.03138>
  4. Drmač & Veselić, *A note on the ScaLAPACK routines for computing the QR-factorization with column pivoting* (arXiv:1910.05623) — <https://arxiv.org/pdf/1910.05623>
- Keputusan yang dipakai:
  - QR tanpa pivoting hanya sah untuk matriks **full column rank**; untuk rank-deficient gunakan SVD (paling aman) atau QR + column pivoting (RRQR).
  - Rank numerik default: `tol = max(m, n) · ε · σ_max` (kriteria standar; kebijakan ini juga tercatat di ADR CORE-0005) — sama dengan yang sudah dipakai `solve_ols`.
  - Karena itu API `numerical_rank` berbasis SVD, dan `least_squares` berbasis SVD (min-norm, tahan rank-deficiency); jalur QR dipakai untuk faktorisasi eksplisit + uji identitas, bukan untuk menentukan rank.

### Pencarian 2 — sertifikasi least-squares (NIST StRD)
- Kueri: `NIST statistical reference datasets linear regression least squares SVD algorithm reference`
- Sumber utama:
  1. NIST StRD Linear Least Squares — <https://www.itl.nist.gov/div898/strd/lls/lls.shtml>
  2. Dataset Norris (certified values) — <https://www.itl.nist.gov/div898/strd/lls/data/Norris.shtml> (data tersimpan di `rust-core/stat-linalg/tests/data/nist_norris.csv` sejak PR #6/#91)
- Keputusan yang dipakai:
  - Data Norris (36 observasi, 2 parameter, lower difficulty) dipakai sebagai **ujih balik sertifikasi** untuk jalur `least_squares` (koefisien, R², residual standard deviation) dengan toleransi ketat, melengkapi uji `solve_ols` yang sudah ada.

### Pencarian 3 — Cholesky, eigen simetris, algoritma & stabilitas
- Kueri: `Cholesky decomposition symmetric positive definite failure pivoting eigenvalue algorithm Householder tridiagonalization accuracy`
- Sumber utama:
  1. Eigen documentation, *Catalogue of dense decompositions* — <https://libeigen.gitlab.io/eigen/docs-master/group__TopicLinearAlgebraDecompositions.html>
  2. mpmath DeepWiki, *Linear Algebra Methods* (eigsy: tridiagonalisasi Householder + QR iteration dengan Wilkinson shift) — <https://deepwiki.com/mpmath/mpmath/5.2-linear-algebra-methods>
  3. Ringkasan sifat Cholesky (A = LLᵀ ada ⇔ simetris positif definit; tanpa pivoting untuk SPD; kegagalan = pivot ≤ 0 pada minor utama pertama; kompleksitas ≈ n³/3) — <https://lessonsvault.app/lessons/mathematics/cholesky-decomposition/> dan <https://www.learnmathclass.com/linear-algebra/decompositions/cholesky>
- Keputusan yang dipakai:
  - `cholesky` dihitung langsung dengan rekurensi klasik kolom-per-kolom (bukan lewat nalgebra) agar **kegagalan minor pertama tercatat eksplisit**: galat `NotPositiveDefinite { leading_minor }` pada minor utama pertama yang pivotnya tidak positif, dan `NotSymmetric` bila input tidak simetris dalam toleransi default; tanpa pivoting (sesuai literatur: stabil untuk SPD).
  - `symmetric_eigen` untuk matriks simetris: nilai eigen nyata, vektor eigen ortogonal — diuji lewat identitas `A·v = λ·v` dan orthonormalitas, **bukan** perbandingan langsung tanda vektor (tanda ambigu).
  - Rute QR/SVD/eigen/rank/least-squares memakai `nalgebra` (dependensi workspace yang sudah di-pin, ADR CORE-0002); Cholesky dihitung langsung agar kegagalan minor terekam (lihat keputusan di atas). Nilai tambah crate = API ber-validasi, kebijakan toleransi statistik, dan pengujian identitas/sertifikasi, bukan implementasi LAPACK baru.

## Kebijakan numerik yang dipegang (ringkasan)

| Fungsi | Algoritma (via nalgebra) | Toleransi / galat |
|---|---|---|
| `qr` | Householder | identitas `QᵀQ = I`, `Q·R = A`, `R` segitiga atas |
| `cholesky` | Cholesky klasik tanpa pivoting | `NotSymmetric`, `NotPositiveDefinite { leading_minor }` |
| `svd` | SVD ekstensif (u, v) | σ terurut menurun, ≥ 0; rekonstruksi `U·Σ·Vᵀ = A` |
| `symmetric_eigen` | tridiagonalisasi + QR (nalgebra `SymmetricEigen`) | `A·v = λ·v`, v orthonormal |
| `numerical_rank` | hitung σ via SVD | `tol = max(m,n)·ε·σ_max` default; toleransi relatif opsional |
| `least_squares` | SVD (solusi min-norm, tahan rank-deficient) | residu tegak lurus kolom (`Aᵀ·r ≈ 0`); rekonstruksi `A·x + r ≈ b` |

## Referensi
- Golub, G. H. & Van Loan, C. F. — *Matrix Computations* (konsep QR/RRQR/SVD; dikutip lewat sumber di Pencarian 1).
- NIST/SEMATECH e-Handbook of Statistical Methods, StRD archives (Pencarian 2).
- ADR `docs/adr/CORE-0005-numeric-validation.md` (kebijakan rank/toleransi yang sudah ada).
