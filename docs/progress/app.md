# APP — Progress Log

## Status saat ini

- Fase aktif: **A1 — kerangka proyek dan API tersedia; A1 belum selesai** karena wrapper Gradle, build Android, dan alur fake-end-to-end belum siap/teruji. A2–A7 belum dimulai.
- Master prompt AGEN-2 tersimpan di `docs/agent-app/MASTER-PROMPT.md`; SHA-256 cocok dengan lampiran sesi sebelumnya: `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7`.
- Branch sesi: `arena/ab6c2730-statistik2-sikikaaaa` (branch aktif Arena; tidak berpindah branch).

## Audit siklus terbaru

- `git fetch --all` memperbarui `origin/main` dari `0d8b4c3` ke `16a864b`; APP-owned `android-app/` belum masuk main pada hasil fetch tersebut. Tidak melakukan rebase karena checkout ini memiliki kerja belum di-commit dan perubahan upstream platform menyentuh dokumentasi milik PLATFORM.
- Issue aktif APP ditemukan: #42 (Gradle wrapper executable) dan #22 (laporan lisensi dependency). Keduanya menjadi pekerjaan/tindak lanjut APP.
- `android-app/engine-bridge/` adalah milik PLATFORM dan ada; tidak diedit. Adapter masih menunggu API/operasi CORE lengkap.
- Toolchain pada sandbox sesi ini tetap tidak tersedia: `java`, `javac`, `gradle`, wrapper, dan SDK tidak ditemukan. `./gradlew` belum ada, sehingga build, lint, dan tes Android tidak dapat dijalankan.

## Pekerjaan sesi ini

1. Melengkapi `core-common` dengan parser katalog dinamis untuk metode dan sample dataset (termasuk status `implemented`/`planned`, lokalisasi judul/deskripsi, dan field aditif yang diabaikan), serta mapper galat aman yang tidak mengekspos `technical`.
2. Menambahkan repository entry point untuk membaca katalog lewat `EngineGateway` pada `Dispatchers.IO`.
3. Menambahkan tes JVM source untuk bentuk katalog kontrak, field tak dikenal, katalog rusak, lokalisasi, dan pemetaan galat. Tes belum dieksekusi karena tidak ada JDK/Gradle.
4. Memperbarui ADR dan design language agar status Material 3 Expressive dinyatakan belum diverifikasi (sebelumnya ada klaim kompilasi yang tidak bisa dibuktikan pada lingkungan saat ini).

## Bukti yang benar-benar dijalankan

- `git fetch --all`: berhasil; `origin/main` bergerak ke `16a864b`.
- `gh issue list` / `gh issue view 42`: issue #42 dan #22 terbuka; #42 secara spesifik meminta wrapper terverifikasi.
- `git diff --check`: bersih sebelum unit perubahan ini; perlu diulang setelah penyuntingan final.
- Pemeriksaan Java/Gradle: `java`, `javac`, `gradle` tidak ditemukan; tidak menjalankan atau mengklaim tes Kotlin.
- Tes Python repo (23 tes) sempat lulus pada sesi sebelumnya; itu bukan bukti untuk perubahan Kotlin sesi ini.

## Hambatan dan tindak lanjut

- **Issue #42 / wrapper:** belum dapat menghasilkan wrapper resmi plus checksum yang dipin tanpa runtime Gradle/JDK dan tanpa menebak distribusi. Jangan commit wrapper jar buatan atau distribusi yang belum diverifikasi. Setelah toolchain tersedia, gunakan Gradle terverifikasi dari ADR, set `distributionSha256Sum`, lalu jalankan `./gradlew --version`.
- **Issue #22 / lisensi:** report Gradle runtime dependencies belum diimplementasikan; perlu task deterministik dan integrasi validator PLATFORM sebelum release.
- Build dan tes Android masih terhalang JDK/Gradle/SDK. Aksi lokal yang telah dilakukan: cari executable di PATH dan lokasi standar; tidak ditemukan.
- A1 belum memiliki `FakeEngineGateway`, test Compose, atau jalur sampel end-to-end. UI workspace saat ini baru navigasi kerangka.

## Pekerjaan selanjutnya

Selesaikan wrapper setelah toolchain verifikasi tersedia; kemudian compile/fix project dan jalankan unit/lint/build. Lengkapi tes fake, jalur sample yang benar-benar memakai sesi persisten, serta tema/navigasi adaptif. Setelah A1 hijau baru lanjut A2 Data Studio. Completion Audit belum dilakukan dan DoD belum terpenuhi.
