# PLATFORM — Traceability Charter v2

Snapshot: 2026-12-18 UTC. Matriks ini memisahkan keberadaan file, eksekusi CI, dan bukti runtime. Matriks bootstrap belum merupakan Completion Audit atau sertifikat DoD.

| Persyaratan v2 | Implementasi / bukti | Keadaan |
|---|---|---|
| Simpan prompt v2 utuh | `docs/agents/platform/MASTER_PROMPT.md`; SHA-256 `8aca92bf7362b543c7d09e9389831e4488e0fc5a44afe67956acf8e5e8edf69a` | Tersimpan byte-for-byte di branch; CI GitHub menunggu |
| Memori serial PLATFORM | `docs/progress/platform/LEDGER.md`, `JOURNAL.md`, matriks ini | Bootstrap; 32 tugas awal masih `TODO` |
| Build/test melalui GitHub Actions | Workflow Guard/Rust/Oracle/Contract/Android yang sudah ada | Bukti run lama saja; run untuk PR bootstrap belum ada |
| Penjaga ownership | `.github/ownership.yml`, `scripts/check_ownership.py`, dan path v2 yang akan ditambahkan | Validasi branch CI menunggu; tidak ada path CORE/APP yang diubah |
| Fixture Oracle diperluas | 18 kasus dasar di generator utama dan 14 kasus tambahan | Bukti artefak/schema saja; konformansi numerik Rust-vs-R tidak diklaim |
| QA langsung, E2E, performa | Workspace kontrak/QA yang ada, tetapi prerequisite runtime belum selesai | `TODO`/terblokir |
| Build Android native dan 16 KB ELF | CI bersyarat dan checker script | Tidak ada lulus build atau ELF/APK yang diklaim |
| Gate lisensi | Validator/workflow yang ada dan Issue laporan APP yang terbuka | Tidak ada lulus gate yang diklaim |
| Branch protection | Issue #3 | Belum terverifikasi; tidak ada klaim |
| Completion Audit akhir | Entry di LEDGER `P-030`–`P-032` | `TODO` |

## Audit perbedaan repository

Lampiran menyebut `akunaiku2-ux/FIXStatistik3-SikikAAAA`; Git remote dan branch yang ditetapkan adalah `akunaiku2-ux/Statistik2-SikikAAAA` pada `arena/0578af90-statistik2-sikikaaaa`. Repository FIX diperlakukan hanya sebagai referensi input. Tidak ada file, commit, PR, atau CI yang dibuat di repository tersebut.

## Memori prompt lama

`docs/agent-platform/MASTER-PROMPT.md` tetap sumber v1 (`4f1b5f61…`). CORE dan APP memiliki prompt/reference file mereka sendiri. Bagian A v2 belum dimigrasikan ke salinan bersama mereka karena memerlukan handoff kepemilikan dan pembaruan regression test byte-copy.

## Aturan audit penyelesaian

Saat penyelesaian, bandingkan setiap persyaratan dengan file yang dapat diperiksa dan hasil CI/runtime aktual. Catat langkah yang dilewati/deferred apa adanya; jangan mengubahnya menjadi bukti lulus.

## P-004 ownership guard

- Implementasi: `scripts/check_ownership.py`, `.github/ownership.yml`, `.github/workflows/ci-guard.yml`, dan `scripts/tests/test_ownership_guard.py`.
- Bukti lokal: 54 tes Python, pemeriksaan trailer Git aktual, dan validasi judul PR lulus.
- Uji negatif: PR #83 sengaja menolak path test milik PLATFORM; CI Guard `50438687925` gagal di ownership sesuai harapan dan PR ditutup tanpa merge. Rule sementara direvert di `a9b8a21`; final clean PR/CI masih menunggu. Tidak ada path CORE/APP atau branch lain yang diubah.
