# Oracle R — referensi statistik independen

Oracle ini berjalan hanya di mesin pengembangan/GitHub Actions; dependensi R tidak ditautkan ke APK.

## Sumber data dan batasan
- NIST/ITL StRD Longley: [dataset resmi](https://itl.nist.gov/div898/strd/lls/data/Longley.shtml), data ASCII diunduh dari [Longley.dat](https://itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat). Dataset berisi 16 observasi dan enam prediktor; NIST menyediakan nilai regresi tersertifikasi.
- R base `stats` untuk statistik deskriptif (mean, sample SD/SE, kuantil type 7, skewness, excess kurtosis, dan missing); sumber R bawaan `datasets` untuk kasus deskriptif, OLS, t-test, ANOVA, uji nonparametrik, normalitas, korelasi, dan chi-square. Dataset bawaan seperti `sleep`, `PlantGrowth`, `mtcars`, `iris`, dan `ToothGrowth` adalah smoke/reference cases, bukan dataset NIST StRD.
- Implementasi R menghasilkan nilai referensi aktual pada setiap run; file fixture dihasilkan pada `fixtures/<method_id>/<case>.json` dan diunggah sebagai artefak CI. Generator saat ini menghasilkan 18 kasus deterministik; jumlah ini adalah cakupan fixture, bukan jumlah metode yang sudah diimplementasi CORE.
- Workflow Oracle juga dapat dijalankan manual dan sekali seminggu pada branch default untuk menyegarkan fixture penuh yang tersedia. Perubahan schema fixture atau validator schema memicu validasi ulang.

## Menjalankan
```sh
Rscript tools/oracle_r/generate_fixtures.R
```

Diperlukan R dan paket CRAN `jsonlite`. Workflow `ci-oracle.yml` memasang keduanya menggunakan action r-lib dan cache dependensi bawaan action.

## Toleransi dan interpretasi
Fixture mencatat `abs` dan `rel` untuk perbandingan Rust-vs-R. Longley bersifat sangat multikolinear dan berlevel kesulitan tinggi; nilai NIST tersertifikasi disimpan terpisah sebagai pemeriksaan tambahan. Jangan menyamakan toleransi terhadap NIST dengan toleransi Rust-vs-R. Jika algoritma atau profil berbeda, dokumentasikan perbedaan konvensinya daripada memaksa hasil identik.

## Cakupan awal
Baseline mencakup statistik deskriptif, OLS (NIST Longley dan `mtcars`), one-sample/independent/paired t-test, one-way/two-way ANOVA, Mann-Whitney, Wilcoxon, Kruskal-Wallis, Shapiro-Wilk, Bartlett, Pearson/Spearman/Kendall correlation, dan chi-square association. Ini masih baseline oracle; belum ada klaim bahwa mesin Rust telah diuji karena harness runtime belum tersedia. Metode yang berstatus `planned` tetap dicatat sebagai belum diimplementasi, bukan lulus palsu.
