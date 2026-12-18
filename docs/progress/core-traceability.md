# CORE — Traceability Baseline

Status dokumen: baseline C0, belum Completion Audit. Persyaratan penuh tetap merujuk master prompt AGEN-1 CORE.

| Persyaratan | Lokasi/artefak saat ini | Status/bukti |
|---|---|---|
| A.4 kepemilikan jalur | ADR CORE-0001 dan Charter | Diterapkan; CORE tidak menulis wilayah PLATFORM |
| A.5 branch non-main | `agent-core/bootstrap` | Branch aktif; PR #1 terbuka |
| A.7.1 seluruh FFI | `rust-core/stat-ffi` (belum ada) | Belum diimplementasikan |
| A.7.3–A.7.6 kontrak JSON, error | Belum ada | Belum diimplementasikan |
| A.7.4 katalog dan A.8 semua ID | Belum ada | Belum diimplementasikan |
| B.3 fondasi numerik | Belum ada | Dependensi/toolchain belum diverifikasi |
| B.4 mesin data dan I/O | Belum ada | Belum diimplementasikan |
| B.5 profil kompatibilitas | Belum ada | Belum diimplementasikan |
| B.6 seluruh metode | Belum ada | Belum diimplementasikan |
| B.7 riset jurnal | Belum ada | Belum dilakukan; sumber dan DOI harus diverifikasi |
| B.8 gerbang tes | Issue #3 / request PLATFORM | Belum tersedia; menunggu workflow GitHub Actions |
| B.10 C0 | ADR, progress, blocker, request PLATFORM | Dokumentasi awal tersedia; C0 belum selesai |
| B.11 DoD | Dokumen ini | Belum terpenuhi |

Matriks ini akan diperluas per modul/metode dan bukti tes aktual. Tidak ada status `implemented` atau `passed` tanpa implementasi/perintah dan hasil yang benar-benar diamati.