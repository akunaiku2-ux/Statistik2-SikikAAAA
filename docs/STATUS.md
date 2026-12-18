# Status Repositori StatForge

Pembaruan: 2026-12-18. Status ini membedakan perubahan yang sudah masuk `main`, PR terbuka, dan pekerjaan yang masih berupa branch.

| Area | Status teramati | Bukti / catatan |
|---|---|---|
| CORE | Workspace Rust lima crate dan runtime C1 berada dalam PR terbuka | PR #6 draft; hanya dua metode saat ini dilaporkan implemented menurut deskripsi PR |
| APP | Proyek Android belum ada di `main` | Belum ada `android-app/`; build APK belum dapat dilakukan |
| PLATFORM CI | Rust CI dan CI Guard sudah masuk `main` | PR #8 merged; CI Guard main run #12 sukses |
| Ownership guard | Aktif dan diuji positif/negatif | CI Guard run #9 sukses; run #11 gagal secara sengaja pada jalur CORE terlarang; PR uji #10 ditutup |
| Contract schemas | Schema v1 dan validator smoke sedang diajukan | Branch `agent-platform/p0-ci-foundation`; belum mengklaim runtime conformance |
| Engine bridge | Belum tersedia | `android-app/engine-bridge/` menunggu Android Gradle project/API |
| Oracle R | Baseline submitted | PR #13 adds NIST Longley, one-sample t-test, and one-way ANOVA fixture generation; CI result pending |
| Contract runtime/E2E/performance | Belum tersedia | `qa/` belum ada di `main` |
| Lisensi | Konflik kebijakan belum selesai | Issue #2: root/workspace GPL-3.0-only versus larangan copyleft pada APK |
| Toolchain dan branch protection | Sebagian tersedia | Rust GitHub Actions aktif; Issue #3 masih terbuka; pembacaan branch protection via integrasi menghasilkan 403 |

## Isu terbuka yang diketahui
- [Issue #2 — Review lisensi GPL-3.0](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/2)
- [Issue #3 — Toolchain dan branch protection](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/3)
- [Issue #9 — Perbaikan rustfmt pada kode CORE](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/issues/9)

## Pull request terkait
- [PR #6 — CORE C1 runtime (draft)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/6)
- [PR #8 — PLATFORM CI bootstrap (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/8)
- [PR #11 — PLATFORM evidence log (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/11)
- [PR #12 — Contract schemas (merged)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/12)
- [PR #13 — R oracle baseline (open)](https://github.com/akunaiku2-ux/Statistik2-SikikAAAA/pull/13)

Jumlah metode implemented/planned tidak disalin dari deskripsi PR sebagai fakta runtime karena katalog mesin belum tersedia pada `main`. Baca tab Actions untuk status build aktual; status tabel ini bukan klaim bahwa seluruh build produk telah lulus.
