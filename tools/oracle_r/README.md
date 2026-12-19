# Oracle R — referensi statistik independen

Oracle ini berjalan hanya di mesin pengembangan/GitHub Actions; dependensi R tidak ditautkan ke APK.

## Sumber data dan batasan
- NIST/ITL StRD Longley: [dataset resmi](https://itl.nist.gov/div898/strd/lls/data/Longley.shtml), data ASCII diunduh dari [Longley.dat](https://itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat). Dataset berisi 16 observasi dan enam prediktor; NIST menyediakan nilai regresi tersertifikasi.
- R base `stats` untuk statistik deskriptif (mean, sample SD/SE, kuantil type 7, skewness, excess kurtosis, dan missing); sumber R bawaan `datasets` untuk kasus deskriptif, OLS, t-test, ANOVA, uji nonparametrik, normalitas, korelasi, dan chi-square. Dataset bawaan seperti `sleep`, `PlantGrowth`, `mtcars`, `iris`, `ToothGrowth`, `InsectSprays`, dan `trees` adalah smoke/reference cases, bukan dataset NIST StRD.
- Implementasi R menghasilkan nilai referensi aktual pada setiap run; file fixture dihasilkan pada `fixtures/<method_id>/<case>.json` dan diunggah sebagai artefak CI. Generator utama men-*source* `generate_additional_fixtures.R` sehingga menargetkan 32 kasus deterministik; jumlah ini adalah cakupan fixture, bukan jumlah metode yang sudah diimplementasi CORE.
- Workflow Oracle juga dapat dijalankan manual dan sekali seminggu pada branch default untuk menyegarkan fixture penuh yang tersedia. Perubahan schema fixture atau validator schema memicu validasi ulang.

## Menjalankan
```sh
Rscript tools/oracle_r/generate_fixtures.R
```

Diperlukan R dan paket CRAN `jsonlite`. Workflow `ci-oracle.yml` memasang keduanya menggunakan action r-lib dan cache dependensi bawaan action.

### Dispatch terfilter untuk PLATFORM/rekan

`workflow_dispatch` pada `.github/workflows/dev-oracle.yml` menyediakan `method_id` (ID registry persis), `family` (prefix keluarga, misalnya `general.ttest`), dan `profile` (`neutral`, `spss`, `stata`, `eviews`, atau `smartpls`). Gunakan salah satu filter method/family, bukan keduanya secara bersamaan. Filter kosong menghasilkan seluruh fixture; hasil nol kecocokan merupakan kegagalan, bukan keberhasilan kosong.

Untuk penggunaan lokal, output dapat diisolasi tanpa mengubah fixture yang sudah dicek:
```sh
ORACLE_FIXTURE_OUT=/tmp/statforge-oracle \
DEV_METHOD_ID=general.ttest.one_sample \
Rscript tools/oracle_r/generate_fixtures.R
python scripts/check_contract_schema.py --fixtures-dir /tmp/statforge-oracle
```

Variabel `DEV_FAMILY` dan `DEV_PROFILE` memakai aturan yang sama. Generator tetap mengevaluasi generator R yang sudah ada, tetapi hanya menulis kasus yang cocok ke `ORACLE_FIXTURE_OUT`; output default tanpa variabel lingkungan tetap sama.

## Toleransi dan interpretasi
Fixture mencatat `abs` dan `rel` untuk perbandingan Rust-vs-R. Longley bersifat sangat multikolinear dan berlevel kesulitan tinggi; nilai NIST tersertifikasi disimpan terpisah sebagai pemeriksaan tambahan. Jangan menyamakan toleransi terhadap NIST dengan toleransi Rust-vs-R. Jika algoritma atau profil berbeda, dokumentasikan perbedaan konvensinya daripada memaksa hasil identik. Logit, Poisson, ARIMA, dan lag selection memakai toleransi `abs=rel=1e-7` karena metode iterative/nonlinear; baseline lainnya memakai `1e-10`.

## Cakupan
Baseline awal mencakup statistik deskriptif, OLS (NIST Longley dan `mtcars`), one-sample/independent/paired t-test, one-way/two-way ANOVA, Mann-Whitney, Wilcoxon, Kruskal-Wallis, Shapiro-Wilk, Bartlett, Pearson/Spearman/Kendall correlation, dan chi-square association. Ekspansi 2026-12-18 menambahkan logistic/Poisson regression, Friedman test, Cronbach alpha, partial correlation, rank-based ROC AUC, ARIMA/lag selection, ANCOVA, Fisher exact, Cramér's V, dan kasus dasar tambahan. Cronbach alpha, partial correlation, ROC AUC, dan Cramér's V memakai formula base R yang dicatat dalam generator; nilai tersebut adalah referensi formula, bukan klaim hasil paket yang belum dipasang. Ekspansi memakai varian metode registry `general.crosstabs.association` dengan `options.statistic=fisher` atau `cramers_v` agar tidak mengubah kontrak publik.

Ini masih baseline oracle; belum ada klaim bahwa mesin Rust telah diuji karena harness runtime belum tersedia. Metode yang berstatus `planned` tetap dicatat sebagai belum diimplementasi, bukan lulus palsu.
