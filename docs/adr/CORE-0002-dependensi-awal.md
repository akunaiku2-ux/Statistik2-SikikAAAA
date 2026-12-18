# CORE-0002 — Kandidat dependensi fondasi Rust (hasil pemeriksaan awal)

- Status: keputusan awal bersyarat; belum ada build Cargo/Android yang dijalankan.
- Tanggal: 2026-12-18.
- Ruang lingkup: hanya kandidat dependensi yang diperlukan untuk walking skeleton; bukan persetujuan seluruh dependency tree APK.

## Kandidat yang diperiksa

| Crate | Versi kandidat | Lisensi deklaratif | Fungsi | Batas verifikasi |
|---|---:|---|---|---|
| `uniffi` | `0.33.0` | MPL-2.0 | Proc-macro/scaffolding Rust→Kotlin | Cargo.toml upstream dan LICENSE tag `v0.33.0` diperiksa; target Android untuk kombinasi dependency final belum dibuild |
| `nalgebra` | `0.35.0` | Apache-2.0 | Aljabar linear Pure Rust | Cargo.toml upstream menyatakan edition 2024 dan MSRV 1.89.0; target Android final belum dibuild |
| `serde_json` | `1.0.157` | MIT/Apache-2.0 (pernyataan proyek serde) | Parsing/serialisasi kontrak JSON | Versi terlihat pada dokumentasi registry/docs.rs; resolusi dependency final belum dilakukan |
| `polars` | `0.55.2` | MIT | Mesin data/DataFrame | Metadata registry/docs.rs menyatakan MIT; fitur ramping dan kompatibilitas Android belum diuji |

## Bukti sumber

1. UniFFI `0.33.0`: halaman registry/docs.rs mencatat versi 0.33.0 dan penggunaan untuk menghasilkan shared library serta binding lintas bahasa; Cargo.toml upstream pada tag `v0.33.0` secara eksplisit menyatakan `version = "0.33.0"` dan `license = "MPL-2.0"`. LICENSE upstream adalah Mozilla Public License 2.0.
   - https://docs.rs/crate/uniffi/0.33.0
   - https://github.com/mozilla/uniffi-rs/blob/v0.33.0/uniffi/Cargo.toml
   - https://github.com/mozilla/uniffi-rs/blob/v0.33.0/LICENSE
2. nalgebra `0.35.0`: Cargo.toml upstream menyatakan Apache-2.0, edition 2024, MSRV 1.89.0; fitur default memuat `std` dan `macros`.
   - https://docs.rs/crate/nalgebra/0.35.0
   - https://github.com/dimforge/nalgebra/blob/v0.35.0/Cargo.toml
3. serde_json `1.0.157`: halaman docs.rs/registry yang diperiksa menampilkan versi 1.0.157; lisensi paket harus tetap diperiksa pada metadata paket dan seluruh dependency tree ketika lockfile dibuat.
   - https://docs.rs/crate/serde_json/1.0.157
4. Polars `0.55.2`: halaman docs.rs dan metadata paket yang diperiksa menyatakan MIT; fitur harus dibatasi sesuai kebutuhan.
   - https://docs.rs/crate/polars/0.55.2
   - https://socket.dev/cargo/package/polars

## Keputusan dan pembatasan

- Kandidat versi di atas layak dipakai untuk membuat manifest awal, tetapi belum boleh disebut kompatibel Android/arm64 sampai workflow GitHub Actions benar-benar menyelesaikan `cargo check`/build pada `aarch64-linux-android`.
- Sebelum masuk APK, seluruh dependency tree harus diekspor dan diaudit lisensinya (termasuk build-dependencies, proc-macro, fitur opsional yang diaktifkan, serta dependency transitif). MPL-2.0 termasuk daftar lisensi permisif yang diizinkan Charter A.9.
- Polars belum diaktifkan pada walking skeleton sebelum fitur minimal dan beban build Android ditinjau; crate `stat-data` akan memulai dengan model data internal yang terukur dan adapter Polars dapat ditambahkan setelah uji.
- Versi crate tidak boleh menggunakan wildcard. Lockfile wajib dibuat di runner GitHub dan dikomit setelah resolusi registry sukses.
- Jangan menambahkan dependency berlisensi GPL/AGPL/LGPL ke APK.
- Tidak ada klaim bahwa kandidat di atas sudah berhasil dikompilasi atau semua dependency transitifnya sudah lolos audit.

## Tindakan berikut

1. PLATFORM menyiapkan GitHub Actions sesuai Issue #3.
2. CORE membangun lima crate dan menguji API UniFFI pada runner ketika workflow tersedia.
3. Perbarui ADR ini dengan Cargo.lock, hasil `cargo tree`, audit lisensi, dan hasil target Android aktual.