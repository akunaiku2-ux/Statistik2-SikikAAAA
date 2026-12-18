# Kartu Referensi Master Prompt — AGEN-2 "APP"

Sumber kebenaran instruksi kerja AGEN-2 APP: `docs/agent-app/MASTER-PROMPT.md` (salinan byte-identik dari dokumen master prompt yang diberikan pemilik).

| Properti | Nilai |
|---|---|
| Jalur salinan lengkap | `docs/agent-app/MASTER-PROMPT.md` |
| SHA-256 | `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7` |
| Ukuran | 40.196 bytes |
| Baris | 355 (diakhiri newline) |
| Salinan kerja sesi | `/home/z/my-project/AGEN-2-APP/MASTER-PROMPT.md` (workspace agen) |
| Sumber asli pemilik | `02-AGEN-2-APP-android-ui (1).md` (upload sesi 2026-12-18) |

## Catatan integritas

- Salinan diverifikasi byte-per-byte terhadap file upload pemilik dengan `cmp` dan SHA-256 sebelum di-commit.
- Satu ketidakberesan kecil dari dokumen sumber dipertahankan apa adanya demi kesetiaan byte: pada bagian A.7.1 baris `list_sample_datasets`, teks berbunyi `suitable_for:ethod_id...]}]` — maksud kontrak jelas `suitable_for:[method_id...]` dan dibaca demikian oleh APP.
- Master prompt ini berfungsi sebagai memori/pengingat antar-sesi AGEN-2 APP sesuai instruksi pemilik dan Charter A.3 poin 5.

## Izin tambahan pemilik (2026-12-18)

Pemilik memberikan akses penuh ke repo dan menetapkan bahwa pembukaan PR, merge mandiri, dan operasi git lain boleh dilakukan otonom tanpa penungguan persetujuan. Aturan A.5 tentang alur branch tetap berlaku: kerja hanya di `agent-app/*`, PR ke `main`, merge mandiri (squash).
