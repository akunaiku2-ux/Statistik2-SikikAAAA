# Oracle R — referensi statistik independen

Oracle ini berjalan hanya di mesin pengembangan/GitHub Actions; dependensi R tidak ditautkan ke APK.

## Sumber data dan batasan
- NIST/ITL StRD Longley: [dataset resmi](https://itl.nist.gov/div898/strd/lls/data/Longley.shtml), data ASCII diunduh dari [Longley.dat](https://itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat). Dataset berisi 16 observasi dan enam prediktor; NIST menyediakan nilai regresi tersertifikasi.
- R base `stats` untuk statistik deskriptif (mean, sample SD/SE, kuantil type 7, skewness, excess kurtosis, dan missing); sumber R bawaan `datasets::sleep` untuk uji t satu sampel dan `datasets::PlantGrowth` untuk ANOVA satu arah. Keduanya merupakan smoke/reference cases, bukan dataset NIST StRD.
- Implementasi R menghasilkan nilai referensi aktual pada setiap run; file fixture dihasilkan pada `fixtures/<method_id>/<case>.json` dan diunggah sebagai artefak CI.

## Menjalankan
```sh
Rscript tools/oracle_r/generate_fixtures.R
```

Diperlukan R dan paket CRAN `jsonlite`. Workflow `ci-oracle.yml` memasang keduanya menggunakan action r-lib dan cache dependensi bawaan action.

## Toleransi dan interpretasi
Fixture mencatat `abs` dan `rel` untuk perbandingan Rust-vs-R. Longley bersifat sangat multikolinear dan berlevel kesulitan tinggi; nilai NIST tersertifikasi disimpan terpisah sebagai pemeriksaan tambahan. Jangan menyamakan toleransi terhadap NIST dengan toleransi Rust-vs-R. Jika algoritma atau profil berbeda, dokumentasikan perbedaan konvensinya daripada memaksa hasil identik.

## Cakupan awal
Statistik deskriptif (method ID CORE implemented), OLS (NIST Longley), one-sample t-test, dan one-way ANOVA. Ini hanya baseline oracle; belum ada klaim bahwa mesin Rust telah diuji karena harness runtime belum tersedia.
