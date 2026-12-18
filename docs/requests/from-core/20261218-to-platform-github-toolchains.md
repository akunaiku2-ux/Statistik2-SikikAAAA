# CORE → PLATFORM: GitHub-hosted toolchain and CI request

Tanggal: 2026-12-18
Status: open; diteruskan melalui GitHub Issue
Kewenangan: PLATFORM (A.2); CORE tidak mengubah `.github/**`, `tools/oracle_r/**`, atau `qa/**`.

## Kebutuhan
Pemilik meminta seluruh kebutuhan toolchain yang sebelumnya tidak tersedia di sandbox dipindahkan ke GitHub. Mohon sediakan workflow pada GitHub-hosted runners untuk:
- Rust stable + Cargo cache + fmt/clippy/test.
- Android SDK/NDK dan target `aarch64-linux-android`, termasuk verifikasi APK/so arm64 dan alignment 16 KB.
- R untuk oracle numerik ketika fixture tersedia.
- GitHub CLI (`gh`) untuk operasi otomatis dengan `GITHUB_TOKEN` berpermission minimum.

## Implementasi yang aman
Pin semua third-party Actions ke full commit SHA; batasi permissions; jangan cetak token; hindari secrets bila tidak dibutuhkan; jangan membuat placeholder job yang berpura-pura lulus. Laporkan versi toolchain aktual. Workflow harus menerima keadaan repo yang masih kosong secara eksplisit, lalu mengaktifkan gates saat crate/fixture sudah ada.

## Kriteria penerimaan
1. Workflow berjalan pada pull request dan push.
2. Log memperlihatkan versi toolchain yang digunakan.
3. Cargo fmt/clippy/test dijalankan saat workspace tersedia.
4. Android arm64 dan 16 KB diuji dengan bukti build yang dapat ditinjau.
5. Oracle R aktif saat fixture tersedia; jika belum, status blocked/skipped dijelaskan.
6. Tidak ada pelanggaran batas kepemilikan Charter.

Issue terkait: [PLATFORM] Provision GitHub-hosted Rust, Android NDK, R, and GitHub CLI toolchains.
