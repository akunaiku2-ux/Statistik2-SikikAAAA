# TRACEABILITY AGEN-1 CORE — Persyaratan → Bukti

Matriks awal dibuat saat A.0 (2026-12-19) dan diperbarui pada setiap batas tugas serta sebelum Completion Audit (A.3.5 poin 14). Status: `ADA`, `SEBAGIAN`, `BELUM`.

## Bagian A (Charter v2.0.0)

| Persyaratan | Pewujud | Bukti | Status |
|---|---|---|---|
| A.0 simpan prompt utuh ke `docs/agents/core/MASTER_PROMPT.md` | file repo | `cmp` identik dengan lampiran; penanda END; hitung judul 2/14/14 | ADA |
| A.0 LEDGER/JOURNAL/TRACEABILITY dari Bagian B | `docs/progress/core/{LEDGER,JOURNAL,TRACEABILITY}.md` | file ini + LEDGER C-001..C-054 | ADA |
| A.4 wilayah tulis dipatuhi | semua commit sesi | diff PR hanya jalur `rust-core/**`, `docs/literature/**`, `docs/adr/CORE-*`, `docs/agents/core/**`, `docs/progress/core/**`, `docs/blockers/core.md`, `docs/requests/from-core/**` | ADA |
| A.5 branch/trailer/Conventional | commit + PR | trailer `Agent: core`; judul PR konvensional; branch sesi Arena (penyimpangan mekanis dicatat di LEDGER/JOURNAL) | SEBAGIAN |
| A.7.1 permukaan FFI | `rust-core/stat-ffi` | `engine_info`, `list_methods`, `new_session` di `main`; `run_method`/Job/dataset menanti PR #6 | SEBAGIAN |
| A.8 katalog ID | `rust-core/stat-engine` | katalog penuh + status jujur menanti PR #6; `general.descriptives.summary` + `general.reg.ols` nyata sejak PR #4 | SEBAGIAN |
| A.9 clean-room + dependensi permisif | `deny.toml` (PLATFORM), keputusan dependensi CORE | ADR CORE-0002; gerbang `cargo deny` gagal pada GPL workspace (Issue #2, jalur PLATFORM) | SEBAGIAN |

## Bagian B (inti; rinci per tugas di LEDGER)

| Persyaratan | Pewujud | Bukti | Status |
|---|---|---|---|
| B.2 riset internet wajib per metode | `docs/literature/*.md` search log | `docs/literature/toolchain.md` (era v1); modul metode menyusul per tugas C-008+ | SEBAGIAN |
| B.3 SOP tugas metode | proses + LEDGER | LEDGER kolom kriteria = SOP B.3 | ADA |
| B.4 struktur 5 crate | `rust-core/` | workspace `stat-linalg,data,engine,lang,ffi` di `main` (PR #4) | ADA |
| B.10 gerbang tes di CI | `ci-rust` + PR #6 | run CI Rust PR #6 = FAILURE (terhubung Issue #14); status run `main` terakhir tidak terbaca (rate limit) — catat ulang pada tugas berikutnya | SEBAGIAN |
| B.13 LEDGER C-001..C-054 | `docs/progress/core/LEDGER.md` | 54 baris; status diaudit | ADA |
| B.14 DoD CORE | akhir siklus | C-052..C-054 belum | BELUM |
