# Rilis StatForge — prasyarat dan prosedur

## Status saat ini

Workflow `.github/workflows/release.yml` dan scaffold bridge PLATFORM telah tersedia, tetapi branch `main` belum memiliki executable APP Gradle wrapper/engine API dan CORE lockfile yang diperlukan. Karena itu belum ada APK/AAB, build native, atau klaim pemeriksaan ELF 16 KB yang berhasil. Jangan membuat artefak kosong atau mengganti build produk dengan placeholder.

## Kriteria artefak

- Target ABI utama: `arm64-v8a`.
- Semua native library di dalam APK wajib memiliki setiap segmen ELF `PT_LOAD` dengan alignment minimal `0x4000` (16 KB). Jalankan `scripts/verify_elf_alignment.sh <apk>` pada APK final, bukan hanya pada library perantara.
- Build PR menggunakan varian debug; varian release hanya pada push ke `main` atau tag rilis.
- Artefak CI berumur pendek (target retensi 7 hari); rilis resmi menyimpan APK dan checksum.
- Jangan commit `.apk`, `.aab`, `.so`, `target/`, atau `build/` ke Git.

## Penandatanganan

Saat Android project hadir, workflow release memakai NDK r30 LTS (`30.0.16248370`) dan cargo-ndk `4.1.2`; workflow release akan menggunakan Android keystore dari GitHub Actions secrets (bukan file di repo). Nama secret yang akan dipakai:
- `ANDROID_KEYSTORE_BASE64`
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

Jika seluruh secret tersedia, build release ditandatangani dengan keystore tersebut. Jika tidak tersedia, hanya APK debug-signed yang boleh diunggah dan harus diberi label jelas sebagai build non-release. Jangan pernah membuat atau mengklaim APK release dari debug signing.

Pengisian/rotasi secret keystore merupakan satu-satunya langkah rilis yang memerlukan pemilik manusia; secret tidak boleh dicetak ke log atau disimpan di repository.

## Gerbang lisensi

Sebelum rilis, audit dependensi Rust dan Gradle. Dependensi yang ditautkan ke APK harus sesuai allowlist Charter A.9. Konflik root/workspace GPL-3.0-only tetap dilacak di Issue #2; mismatch nama cdylib/Cargo.lock ditrack di Issue #14. Release workflow memblokir keduanya sampai ditutup dengan bukti perbaikan. Jangan melemahkan `deny.toml` atau mengubah lisensi tanpa keputusan yang terdokumentasi.

## Urutan rilis ketika APP tersedia

1. Jalankan CI debug, unit test, lint, kontrak, dan integrasi engine bridge.
2. Build release arm64 dan verifikasi alignment semua native library dalam APK.
3. Hasilkan `THIRD_PARTY_LICENSES` dan checksum SHA-256.
4. Upload APK dan catatan rilis yang merujuk progres CORE, APP, PLATFORM.
5. Simpan bukti run dan checksum pada catatan rilis; jangan menganggap upload sukses sebelum GitHub mengonfirmasi.

## Gradle dependency license report contract

Before an APK can be uploaded, APP must implement `:app:generateThirdPartyLicenses` and write:
- `app/build/outputs/THIRD_PARTY_LICENSES.json` with a top-level `components` array; each entry contains non-empty `group`, `name`, `version`, and a `licenses` array of SPDX identifiers.
- `app/build/outputs/THIRD_PARTY_LICENSES.md` for humans.

PLATFORM validates the JSON against Charter A.9's exact allowlist (MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, MPL-2.0, BSL-1.0, Zlib, ISC, Unicode-3.0). Missing, unknown, or prohibited license metadata blocks the build. Tracking: Issue #22.

## One-time owner setup for Android signing

The release workflow supports two explicit modes:

- **Production release signing** only when all four repository Actions secrets are present.
- **Debug-signed fallback** when one or more secrets are absent. The fallback APK is not a production-signed artifact; tag releases are marked prerelease with an explicit warning.

No signing secret or keystore is stored in this repository. Do not commit a keystore, passwords, aliases, Base64 payloads, or generated signing files.

1. Create or obtain the production upload keystore in a trusted local environment and store a protected backup outside this repository.
2. Encode the keystore as one Base64 value. On Linux/macOS: `base64 < upload-keystore.jks | tr -d '\\n'`. On PowerShell: `[Convert]::ToBase64String([IO.File]::ReadAllBytes("upload-keystore.jks"))`.
3. In GitHub, open **Settings → Secrets and variables → Actions → New repository secret**. Add all four names:
   - `ANDROID_KEYSTORE_BASE64` — Base64-encoded keystore bytes.
   - `ANDROID_KEYSTORE_PASSWORD` — keystore password.
   - `ANDROID_KEY_ALIAS` — signing key alias.
   - `ANDROID_KEY_PASSWORD` — key password.
4. Verify the names exactly match the workflow. Never paste values into an issue, pull request, workflow log, or repository file.
5. After APP wrapper, bridge modules, CORE lockfile, and license gates are ready, create/re-run the intended `v*` tag release. Production signing is selected only when all four values are non-empty.

As of 2026-12-18, APP's executable Gradle wrapper is not on `main` (Issue #42), CORE's committed `rust-core/Cargo.lock` is pending (Issue #14), and the repository GPL policy issue remains open (Issue #2). Therefore no APK or production release is claimed. A `v*` tag fails closed when the Android Gradle project is unavailable; a debug-signed fallback is not a substitute for missing build prerequisites or a production signature.
