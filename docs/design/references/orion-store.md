# Referensi Desain: Orion-Store — JANGKAR bahasa desain

| Properti | Nilai | Terverifikasi |
|---|---|---|
| Sumber | https://github.com/RookieEnough/Orion-Store | 2026-12-18, README & ARCHITECTURE dibaca |
| Lisensi | **GPL-3.0** (badge lisensi di halaman repo; LICENSE 35 KB) | WebFetch halaman repo |
| Jenis | Aplikasi Android native: toko aplikasi open-source | README |

## Status penyerapan

**Dilarang menyalin kode** (GPL-3.0 tidak kompatibel dengan APK proprietary StatForge). Yang diserap adalah **pola, ide, dan bahasa visual** yang dijelaskan README publiknya.

## Apa yang diserap (pola → penggunaan di StatForge)

1. **M3 Expressive penuh sebagai fondasi**: README 2.0 menyatakan aplikasi ditulis ulang native di Kotlin + Jetpack Compose pada Material 3 Expressive — konfirmasi bahwa M3E siap untuk aplikasi produksi nyata, bukan demo. → StatForge memakai M3E sebagai bahasa inti.
2. **Expressive springs, shape morphs, wavy progress, icon hand-off animations** — daftar eksplisit di README. → `MotionScheme.expressive()`, morfing kartu, `WavyProgressIndicator` untuk progres hitung.
3. **Sistem tema 4-mode: Light / Dusk / Dark / OLED** + 14 palet & palette maker. → StatForge: Dynamic Color + palet akademik + **Pure Black AMOLED** (B.3) + Dusk.
4. **Kartu editorial berhierarki ("feature atlas")**: tabel fitur berisi ikon, judul besar, deskripsi padat, chip teknis — padat informasi tanpa kartu seragam membosankan. → Katalog metode & Output Studio.
5. **Hierarki informasi padat**: "app-first, backend-light", semuanya inspeksi-able. → Prinsip Output Studio: setiap angka hasil dapat ditelusuri ke blok `Result` mesin (tanpa data palsu).
6. **Single-activity Compose + MVVM** (ARCHITECTURE.md). → Selaras dengan Clean Architecture + MVI (B.2).

## Mengapa jangkar

Orion-Store adalah satu-satunya referensi yang adalah **aplikasi produksi penuh di M3 Expressive** (bukan katalog komponen). Sisanya pola/tokennya; Orion membuktikan bahwa bahasa ini bekerja untuk aplikasi kerja harian yang padat data — persis karakter StatForge.
