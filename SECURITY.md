# Keamanan StatForge

## Versi yang didukung

Hanya branch `main` yang menjadi target perbaikan keamanan saat ini. Belum ada rilis stabil yang didukung; status rilis dicatat di `docs/release/`.

## Melaporkan kerentanan

Laporkan kerentanan melalui GitHub private vulnerability reporting atau Issue privat kepada pemilik repository. Jangan mempublikasikan detail eksploit, credential, keystore, atau data pengguna pada Issue publik. Sertakan langkah reproduksi minimal, dampak, dan bukti yang aman dibagikan.

## Aturan repository

- Jangan menyimpan token, password, keystore, atau secret lain di source, workflow, Issue, atau artifact.
- Gunakan permission GitHub Actions yang minimum dan pin third-party Actions ke commit SHA.
- Jangan menonaktifkan required checks atau melemahkan license/ownership gates untuk membuat CI hijau.
- R hanya digunakan sebagai oracle CI/dev dan tidak boleh ditautkan ke APK.
- Artefak diagnostik harus diskrub dari data sensitif sebelum dibagikan.

## Respons

Tim akan menilai dampak, membatasi perubahan pada path yang berwenang, menjalankan verifikasi melalui GitHub Actions, dan mendokumentasikan hasil serta batas bukti. Kerentanan yang memerlukan keputusan pemilik atau secret akan dicatat sebagai blocker, bukan disembunyikan.
