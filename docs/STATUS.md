# Status Repositori StatForge

Pembaruan: 2026-12-18. Ringkasan ini disusun dari bukti GitHub yang telah diperiksa; status otomatis akan dipelihara oleh scripts/status.sh setelah PR status monitor digabungkan.

| Area | Status teramati | Bukti / catatan |
|---|---|---|
| CORE | Workspace Rust lima crate dan runtime C1 berada dalam PR terbuka | PR #6 masih draft; CI Rust pernah gagal pada rustfmt milik CORE; Issue #9 terbuka |
| APP | Proyek Android belum ada di main | Belum ada android-app/gradlew atau engine-api; APK belum dapat dibangun |
| PLATFORM CI | Rust CI dan CI Guard telah masuk main | PR #8 merged |
| Ownership guard | Aktif dan diuji positif/negatif | CI Guard positif lulus; PR uji #10 gagal sesuai ekspektasi dan ditutup; PR #11 merged |
| Contract schemas | Tersedia di main | PR #12 merged; schema CI dan smoke tests lulus; belum membuktikan runtime output |
| Oracle R | Baseline tersedia dan dijalankan | PR #13 merged; CI Oracle run #10 sukses; NIST Longley OLS, one-sample t-test, dan one-way ANOVA fixtures dihasilkan dan divalidasi |
| Native bridge preflight | Helper tersedia, belum dapat dieksekusi end-to-end | scripts/build_android_engine.sh menunggu Cargo.lock dan nama libstatforge.so dari CORE (Issue #14), serta Gradle/engine-api dari APP |
| Android CI/release workflow | Merged | PR #20 merged; CI Guard passed; Android job skips with explicit notice until the APP Gradle project exists |
| Release documentation | Tersedia | PR #15 merged; tidak ada APK yang diklaim atau dirilis |
| Runtime QA/E2E/performance | Belum tersedia | qa/ dan Rust JSON runtime belum tersedia di main |
| Lisensi | Konflik belum selesai | Issue #2: GPL-3.0-only versus kebijakan APK Charter A.9; rilis diblokir |
| Toolchain/branch protection | Sebagian tersedia | Rust Actions aktif; Issue #3 terbuka; branch protection read menghasilkan 403 |
| Status monitor | Dalam PR | Branch status-monitor menambahkan generator dan workflow harian yang membuat PR pembaruan status |

## Isu terbuka
- [Issue #2 — Review lisensi GPL-3.0](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/2)
- [Issue #3 — Toolchain dan branch protection](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/3)
- [Issue #9 — Perbaikan rustfmt pada kode CORE](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/9)
- [Issue #14 — Cargo.lock dan nama cdylib libstatforge.so](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/14)

## Pull request terkait
- [PR #6 — CORE C1 runtime (draft)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6)
- [PR #8 — PLATFORM CI bootstrap (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/8)
- [PR #11 — PLATFORM evidence log (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/11)
- [PR #12 — Contract schemas (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/12)
- [PR #13 — R oracle baseline (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/13)
- [PR #15 — Release documentation (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/15)
- [PR #20 — Conditional Android CI/release (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/20)

## Catatan
Jumlah metode implemented/planned belum ditampilkan karena katalog metode JSON belum tersedia pada main. Fixture R adalah nilai referensi independen, bukan bukti bahwa implementasi Rust sudah cocok. Tidak ada APK, E2E emulator, atau benchmark yang diklaim berhasil.
