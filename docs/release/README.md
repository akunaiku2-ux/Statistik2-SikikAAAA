# Rilis StatForge — prasyarat dan prosedur

## Status saat ini

Belum ada APK yang dapat dirilis: branch `main` belum memiliki proyek Android/Gradle. Karena itu belum ada `release.yml`, APK, AAB, atau klaim pemeriksaan ELF 16 KB yang berhasil. Jangan membuat artefak kosong atau mengganti build produk dengan placeholder.

## Kriteria artefak

- Target ABI utama: `arm64-v8a`.
- Semua native library di dalam APK wajib memiliki setiap segmen ELF `PT_LOAD` dengan alignment minimal `0x4000` (16 KB). Jalankan `scripts/verify_elf_alignment.sh <apk>` pada APK final, bukan hanya pada library perantara.
- Build PR menggunakan varian debug; varian release hanya pada push ke `main` atau tag rilis.
- Artefak CI berumur pendek (target retensi 7 hari); rilis resmi menyimpan APK dan checksum.
- Jangan commit `.apk`, `.aab`, `.so`, `target/`, atau `build/` ke Git.

## Penandatanganan

Saat Android project hadir, workflow release akan menggunakan Android keystore dari GitHub Actions secrets (bukan file di repo). Nama secret yang akan dipakai:
- `ANDROID_KEYSTORE_BASE64`
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

Jika seluruh secret tersedia, build release ditandatangani dengan keystore tersebut. Jika tidak tersedia, hanya APK debug-signed yang boleh diunggah dan harus diberi label jelas sebagai build non-release. Jangan pernah membuat atau mengklaim APK release dari debug signing.

Workflow mendekode `ANDROID_KEYSTORE_BASE64` ke file sementara runner dan meneruskan path melalui environment `ANDROID_KEYSTORE_PATH`; konfigurasi signing Gradle milik APP harus membaca path/password/alias dari environment tersebut.\n\nPengisian/rotasi secret keystore merupakan satu-satunya langkah rilis yang memerlukan pemilik manusia; secret tidak boleh dicetak ke log atau disimpan di repository.

## Gerbang lisensi

Sebelum rilis, audit dependensi Rust dan Gradle. Dependensi yang ditautkan ke APK harus sesuai allowlist Charter A.9. Konflik root/workspace GPL-3.0-only tetap dilacak di Issue #2; jangan melemahkan `deny.toml` atau mengubah lisensi tanpa keputusan yang terdokumentasi.

## Urutan rilis ketika APP tersedia

1. Jalankan CI debug, unit test, lint, kontrak, dan integrasi engine bridge.
2. Build release arm64 dan verifikasi alignment semua native library dalam APK.
3. Hasilkan `THIRD_PARTY_LICENSES` dan checksum SHA-256.
4. Upload APK dan catatan rilis yang merujuk progres CORE, APP, PLATFORM.
5. Simpan bukti run dan checksum pada catatan rilis; jangan menganggap upload sukses sebelum GitHub mengonfirmasi.
