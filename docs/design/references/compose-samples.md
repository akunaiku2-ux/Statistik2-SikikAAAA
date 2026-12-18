# Referensi Desain: android/compose-samples

| Properti | Nilai | Terverifikasi |
|---|---|---|
| Sumber | https://github.com/android/compose-samples | 2026-12-18, README dibaca |
| Lisensi | **Apache-2.0** | README/halaman repo |
| Jenis | Kumpulan contoh resmi Google | |

## Status penyerapan

Apache-2.0 → pola boleh diadopsi dan kode boleh dijadikan acuan **dengan atribusi**, tetapi StatForge menulis implementasinya sendiri; hanya idiom umum (mis. pola ViewModel/Flow) yang diserap.

## Sampel yang direferensikan

1. **Reply** — klien email adaptif: pola kanonik navigasi adaptif (`WindowSizeClass`, rail/panel ganda). → Navigasi 4 workspace (B.5): pill HP / rail + split-pane tablet.
2. **JetLagged** — grafik kustom & layout editorial. → Grafik vektor Output Studio (crosshair, seri band).
3. **Jetsnack** — custom design system di atas M3. → `core-designsystem` StatForge.
4. **Jetchat** — pola state UI & input teks. → Script Console.
5. **NowInAndroid** — arsitektur produksi (MVI-ish, module-per-feature). → Struktur modul `feature-*` (B.2).
6. **Material Catalog** — demonstrasi komponen. → Sanity-check API M3E.

## Praktik yang dianut

Satu-activity, state hoisting, preview-parameterized, performance baseline (untuk grid 100k×30 baris nanti di A7).
