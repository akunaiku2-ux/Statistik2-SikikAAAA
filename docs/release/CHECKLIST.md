# Checklist pra-rilis StatForge

Gunakan daftar ini sebelum membuat tag `v*`. Item yang belum dapat diverifikasi harus tetap terbuka; jangan mengganti bukti dengan asumsi.

## Kesiapan produk dan kontrak

- [ ] Android Gradle wrapper, settings, `:app`, dan `:engine-api` tersedia pada `main`.
- [ ] `:engine-bridge` membangun `libstatforge.so` untuk `arm64-v8a` dari CORE yang terkunci.
- [ ] UniFFI CLI dan crate UniFFI memakai versi yang sama dengan lockfile CORE.
- [ ] `NativeEngineGateway` ditemukan oleh `EngineGatewayLoader`; sample dataset dan satu metode nyata berhasil dipanggil melalui APP.
- [ ] E2E emulator tidak menunjukkan crash atau ANR; kontrak Job/poll/cancel dan determinisme telah diverifikasi.

## Kualitas, lisensi, dan keamanan

- [ ] Issue #2, #14, #22, #40, dan #68 ditutup dengan bukti yang dapat diaudit.
- [ ] `cargo fmt`, Clippy, tes Rust, `cargo-deny`, tes kontrak, dan Oracle R tidak memiliki kegagalan yang belum ditangani.
- [ ] Laporan lisensi Gradle JSON/Markdown dihasilkan; tidak ada GPL/AGPL/LGPL yang masuk APK.
- [ ] Tidak ada secret, keystore, atau artefak build yang dikomit ke repository.

## Artefak rilis

- [ ] APK release `arm64-v8a` dibangun dari commit/tag yang dimaksud.
- [ ] Semua segmen ELF `PT_LOAD` di setiap native library pada APK final memiliki alignment minimal `0x4000`.
- [ ] `THIRD_PARTY_LICENSES.json` dan `THIRD_PARTY_LICENSES.md` tersedia dan lolos audit.
- [ ] `SHA256SUMS` cocok dengan APK yang diunggah.
- [ ] Catatan rilis memuat progres CORE, APP, dan PLATFORM dari dokumen masing-masing.
- [ ] Signing mode diverifikasi: keystore produksi atau debug-signed prerelease yang diberi label jelas.
- [ ] GitHub Release memiliki APK, checksum, laporan lisensi, dan catatan rilis; tautan aset dibuka dan diverifikasi.

## Pasca-rilis

- [ ] Simpan URL workflow run, commit SHA, tag, dan checksum dalam catatan rilis.
- [ ] Perbarui `docs/STATUS.md`, `docs/progress/platform.md`, dan catatan blocker yang relevan.
- [ ] Jangan menyatakan rilis produksi bila artefak hanya debug-signed.
