# Design Language StatForge — Material 3 Expressive dengan DNA "Craft"

> Versi 1.0 · Fase A0 · Pemilik: AGEN-2 APP
> Sintesis dari enam referensi wajib (B.3). Semua pola diadopsi sebagai **ide/pola**, bukan salinan kode — dua jangkar utama (Orion-Store, Rhythm) berlisensi GPL-3.0 sehingga kode produksi StatForge ditulis nol-dari-nol (clean-room).

## 1. Prinsip satu kalimat

**"Instrumen ilmiah yang hangat": presisi tabel SPSS + karakter editorial ArtCraft + gerak fisik Material 3 Expressive.**

Aplikasi statistik gagal bila terasa seperti database korporat abu-abu, dan gagal juga bila terasa seperti permainan. StatForge memposisikan diri sebagai *perkakas tangan peneliti*: setiap angka punya makna, setiap gerak punya fisika, dan setiap layar punya hierarki editorial yang jelas.

## 2. Tipografi

| Peran | Font | Alasan |
|---|---|---|
| Judul & UI | **Roboto Flex / Roboto** (sistem) | Familier (prinsip ArtCraft: "familiar interface"), variable weight untuk hierarki editorial tanpa biaya APK tambahan |
| Angka tabel & hasil | **Roboto Mono** + `fontFeatureSettings = "tnum"` | Monospace menjaga kolom angka sejajar; `tnum` wajib di SEMUA tabel hasil (hukum anti-slop B.3). Angka statistik (β, SE, p, CI) harus dapat dibandingkan vertikal |
| Body/paragraf | Roboto | Skala M3 standar, aksesibel |

Skala: M3 type scale (display → headline → title → body → label) dipertahankan; StatForge menambah aturan: **titleLarge hanya untuk nama metode statistik**, bodyMedium untuk deskripsi, labelLarge untuk nama variabel kolom.

## 3. Warna

1. **Dynamic Color (Material You)** sebagai bawaan — wallpaper menghasilkan palet, seperti Orion-Store dan Rhythm.
2. **Palet akademik bawaan** ber-kontras tinggi (WCAG AA, rasio ≥ 4.5:1 teks): biru tinta akademik (`#345CA8`) sebagai seed light; maroon tua (`#8C3A3A`) sebagai seed dark. Dipilih karena asosiasi jurnal cetak, bukan neon.
3. **Empat mode** mengikuti pola Orion-Store: Light, Dark, **Pure Black AMOLED** (`#000000` murni untuk panel), Dusk (pertengahan hangat).
4. Semantik statistik konsisten: `tertentu/primary` = aksi utama; **hijau = signifikan (p<0.05)**, **jingga = perhatian (0.05≤p<0.10)**, abu = n.s.; badge `model_result` di Canvas memakai semantik ini sehingga warna punya makna, bukan hiasan.

## 4. Bentuk & morfing

- Skala bentuk M3 Expressive: `corner extraSmall 4dp → small 8dp → medium 12dp → large 16dp → extraLarge 28dp`.
- **Morfing bentuk** untuk perubahan status (kartu metode `planned → implemented` saat mesin diperbarui; kartu hasil berlipat): `RoundedCornerShape` beranimasi via spring, pola yang dipraktikkan Orion-Store 2.0.
- Kartu hasil utama memakai `extraLarge`; chip diagnostik `small`; tidak pernah kartu seragam tanpa hierarki (anti-slop).

## 5. Elevasi & tonal

- StatForge hidup di **tonal surface**, bukan bayangan: `surfaceContainerLowest/Low/Container/High/Highest` untuk lapisan Data Studio (grid → sheet → inspector).
- Elevasi bayangan hanya untuk `FloatingToolbar` dan sheet terbuka.

## 6. Ritme spasi

- Grid 4dp; gutter layar 16dp (HP) / 24dp (tablet); jarak antar-kartu editorial 12dp; jarak antar-seksi 24dp.
- Grid data memakai tinggi baris tetap 40dp (densitas SPSS) dengan padding sel 8dp — padat tapi tersapu sentuhan ≥48dp pada kontrol.

## 7. Motion (spring physics)

Target motion memakai `MotionScheme.expressive()` dari Material 3 Expressive; belum dipakai/terverifikasi melalui kompilasi pada source app saat ini:

| Peristiwa | Spesifikasi | Haptik |
|---|---|---|
| Snap kanvas konstruksi | spring `dampingRatio = 0.8`, `stiffness = 380` | taktil ringan |
| Ganti profil (SPSS/Stata/…) | spring default expressive | taktil ringan |
| Selesai hitung (progres 100%) | morphing `LoadingIndicator → hasil` | `LongPress` lembut |
| Lipat/buka kartu hasil | spring | — |
| Navigasi workspace | transisi fade-through singkat | — |

Polanya diserap dari Orion-Store (expressive springs, wavy progress, icon hand-off) dan Rhythm (transisi adaptif); implementasi ditulis sendiri di `core-designsystem`.

## 8. Pola komponen khas StatForge

1. **Pill navigation / `FloatingToolbar`** (HP) — 4 workspace; tablet/DeX: `NavigationRail` + split-pane (`WindowSizeClass`, pola Reply dari compose-samples).
2. **Kartu editorial berhierarki** — pola "feature atlas" Orion-Store: baris judul besar, ikon kecil, deskripsi padat, chip teknis. Dipakai di katalog metode & Output Studio.
3. **Chip diagnostik** (Type Guard) — peringatan sopan dengan aksi perbaikan satu-ketuk (A.7.5 fix).
4. **Sheet kerja** — `ModalBottomSheet` untuk Column Inspector & pemetaan variabel; zona jangkauan ibu jari (B.5).
5. **`ButtonGroup` profil** — saklar SPSS/Stata/EViews/SmartPLS/Neutral.
6. **`WavyProgressIndicator`/`LoadingIndicator`** — progres 0–100% nyata dari `poll()`.

## 9. Mengapa cocok untuk aplikasi statistik

- **`tnum` + monospace** menjaga integritas visual tabel APA — inti kepercayaan ilmiah.
- **Warna semantik p-value** mengubah angka menjadi keputusan tanpa membaca detail.
- **Spring motion** memberi umpan balik kausal ("tangkapan layar tidak bergerak, tapi aplikasi hidup") yang menurunkan beban kognitif saat pemetaan variabel.
- **Hierarki editorial** membuat 100+ metode terasa dikurasi, bukan dibuang ke daftar panjang (pelajaran Orion-Store: informasi padat tapi berjenjang).

## 10. Aksesibilitas (B.3)

Target sentuh ≥48dp, `contentDescription` bermakna (sparkline punya deskripsi distribusi), TalkBack, dukungan skala font 200%, kontras AA diuji per palet, tanpa emoji pada tab/tombol utama.

## 11. Atribusi

Lisensi & apa yang diserap: lihat `docs/design/references/*.md`. Dilarang menyalin kode dari Orion-Store/Rhythm (GPL-3.0). M3-Design-Kit & compose-samples (Apache-2.0) boleh dijadikan acuan pola API dengan atribusi.
