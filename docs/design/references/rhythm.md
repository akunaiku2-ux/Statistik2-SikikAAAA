# Referensi Desain: Rhythm

| Properti | Nilai | Terverifikasi |
|---|---|---|
| Sumber | https://github.com/cromaguy/Rhythm | 2026-12-18, README dibaca |
| Lisensi | **GPL-3.0** (badge lisensi halaman repo; LICENSE 35 KB) | WebFetch |
| Jenis | Pemutar musik Android, privacy-first, UI M3 Expressive | README |

## Status penyerapan

**Dilarang menyalin kode** (GPL-3.0). Pola & ide saja.

## Apa yang diserap

1. **Kekayaan interaksi pada layar padat-informasi**: pemutar musik = layar dengan banyak kontrol realtime; Rhythm membuktikan M3E tetap jernih pada kepadatan tinggi. → Data Studio grid & Console Script StatForge.
2. **Adaptive shapes & transisi halus antar postur perangkat** (foldable posture-aware layouts, multi-pane tablet). → `WindowSizeClass` HP→tablet→DeX (B.5).
3. **Material Symbols variable-weight** untuk ikon tajam di semua ukuran. → StatForge memakai `material-icons-extended`/Material Symbols pendekatan serupa.
4. **MVVM + Clean Architecture, Kotlin murni, Coroutines + Flow**. → Konfirmasi arsitektur B.2.
5. **Widget & layar sekunder tidak ditinggalkan mati** — setiap permukaan dirawat. → Hukum B.9.1 "tidak ada tombol/layar mati".

## Pelajaran desain yang ditolak

Tema spesifik musik (artwork-based color extraction via Palette) tidak dipakai — statistik butuh warna semantik stabil, bukan warna dinamis per konten.
