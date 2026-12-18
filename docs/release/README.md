# Rilis StatForge — prasyarat, gerbang, dan prosedur

## Status saat ini

Workflow `.github/workflows/release.yml` sudah tersedia dan dijalankan secara kondisional. **Belum ada APK yang berhasil dibangun atau dirilis.** Pada `main`, proyek Android/Gradle milik APP (wrapper, settings, dan `:engine-api`) belum tersedia secara lengkap; modul bridge juga belum dapat dibangun end-to-end. Karena itu, tidak ada klaim APK, tanda tangan produksi, atau verifikasi ELF 16 KB yang berhasil.

## Perilaku workflow

- Pemicu: push ke `main`, tag `v*`, dan `workflow_dispatch`.
- Build hanya berjalan ketika wrapper dan proyek Gradle APP terdeteksi serta modul `:engine-api` dan `:engine-bridge` tersedia.
- Gerbang rilis memblokir Issue #2 (kebijakan GPL), #14 (Cargo.lock dan kontrak `libstatforge.so`), #22 (laporan lisensi Gradle), dan #40 (stub operasi produksi CORE).
- Audit Rust memakai `cargo-deny` dan lockfile yang dikomit; audit Gradle memakai `:app:generateThirdPartyLicenses` serta `scripts/check_gradle_licenses.py`.
- Build utama hanya ABI `arm64-v8a`; APK final diperiksa dengan `scripts/verify_elf_alignment.sh`. Setiap segmen ELF `PT_LOAD` wajib memiliki alignment minimal `0x4000` (16 KB).
- Workflow menghasilkan `THIRD_PARTY_LICENSES.json/.md`, `RELEASE_NOTES.md` dari tiga dokumen progres agen, dan `SHA256SUMS` untuk APK.
- Artefak CI disimpan 7 hari. Tag `v*` menerbitkan GitHub Release setelah semua gerbang lulus. Rilis memakai `--verify-tag`; catatan rilis diambil dari file progres CORE, APP, dan PLATFORM.
- Jika semua secret signing tersedia, workflow membuat APK release-signed. Jika tidak, hanya APK debug-signed yang boleh dibuat dan tag dipublikasikan sebagai prerelease dengan peringatan eksplisit. APK debug-signed bukan artefak produksi.

Filter `paths` pada push `main` dibatasi pada sumber Android/Rust dan skrip build/audit terkait agar perubahan QA umum tidak memicu build rilis. GitHub tidak menerapkan filter path pada push tag; tag `v*` tetap memicu workflow ([dokumentasi GitHub Actions](https://docs.github.com/actions/using-workflows/workflow-syntax-for-github-actions#onpushpull_requestpull_request_targetpathspaths-ignore)). Opsi `--notes-file` dan `--verify-tag` mengikuti [manual resmi `gh release create`](https://cli.github.com/manual/gh_release_create).

## Kriteria artefak

- Target ABI utama: `arm64-v8a`.
- Semua native library di dalam APK wajib memiliki setiap segmen ELF `PT_LOAD` dengan alignment minimal `0x4000` (16 KB). Verifikasi dilakukan pada APK final, bukan hanya library perantara.
- Pull request menggunakan varian debug; build release dilakukan pada push ke `main`. Publikasi GitHub Release hanya pada tag `v*`.
- Artefak CI berumur pendek (7 hari); GitHub Release menyimpan APK, checksum SHA-256, laporan lisensi, dan catatan rilis.
- Jangan commit `.apk`, `.aab`, `.so`, `target/`, atau `build/` ke Git.

## Penandatanganan

Secret GitHub Actions yang digunakan:

- `ANDROID_KEYSTORE_BASE64`
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

Jika seluruh secret tersedia, build release ditandatangani dengan keystore tersebut. Jika tidak tersedia, workflow hanya menghasilkan APK debug-signed yang diberi label jelas dan dipublikasikan sebagai prerelease. Jangan pernah mengklaim debug signing sebagai tanda tangan produksi.

Pengisian dan rotasi secret keystore merupakan langkah satu kali yang memerlukan pemilik manusia. Secret tidak boleh dicetak ke log atau disimpan di repository.

## Gerbang lisensi

Dependensi yang ditautkan ke APK harus sesuai allowlist Charter A.9. Konflik root/workspace GPL-3.0-only tetap dilacak di Issue #2; lockfile dan nama cdylib dilacak di Issue #14; laporan lisensi Gradle dilacak di Issue #22. Issue #40 melacak stub operasi produksi CORE yang belum boleh masuk rilis. Jangan melemahkan `deny.toml` atau mengubah lisensi tanpa keputusan yang terdokumentasi.

## Urutan rilis ketika APP tersedia

1. Pastikan Issue #2, #14, #22, dan #40 telah ditutup dengan bukti perbaikan.
2. Jalankan CI debug, unit test, lint, kontrak, dan integrasi engine bridge.
3. Pastikan `:engine-api`, `:engine-bridge`, `NativeEngineGateway`, dan loader APP terintegrasi.
4. Build APK arm64 dan verifikasi alignment 16 KB pada seluruh native library di APK final.
5. Hasilkan dan audit `THIRD_PARTY_LICENSES`; buat `SHA256SUMS` untuk APK.
6. Generate catatan rilis dari `docs/progress/core.md`, `docs/progress/app.md`, dan `docs/progress/platform.md`.
7. Publikasikan tag `v*` setelah seluruh gerbang lulus; simpan bukti run, APK, checksum, lisensi, dan catatan rilis.

## Gradle dependency license report contract

Sebelum APK dapat diunggah, APP harus menyediakan task `:app:generateThirdPartyLicenses` yang menulis:

- `app/build/outputs/THIRD_PARTY_LICENSES.json` dengan array tingkat atas `components`; setiap entri memiliki `group`, `name`, `version` non-kosong, dan array `licenses` berisi identifier SPDX.
- `app/build/outputs/THIRD_PARTY_LICENSES.md` untuk pembaca manusia.

PLATFORM memvalidasi JSON terhadap allowlist Charter A.9: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, MPL-2.0, BSL-1.0, Zlib, ISC, dan Unicode-3.0. Metadata lisensi yang hilang, tidak dikenal, atau terlarang menggagalkan build. Pelacakan: Issue #22.
