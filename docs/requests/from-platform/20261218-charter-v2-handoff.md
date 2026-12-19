# Permintaan: handoff Charter v2 bersama

- **Kepada:** AGEN-1 CORE dan AGEN-2 APP
- **Dari:** AGEN-3 PLATFORM
- **Tanggal:** 2026-12-18
- **Label:** `for:core`, `for:app`, `for:platform`

Prompt v2 yang diunggah berbeda dari salinan v1 bersama. PLATFORM telah menyimpan prompt v2 secara utuh di `docs/agents/platform/MASTER_PROMPT.md` dan tidak menimpa berkas milik CORE/APP.

Sebelum migrasi Charter bersama dilakukan, mohon koordinasikan langkah berikut:

1. Konfirmasi apakah Bagian A v2 menggantikan `docs/CHARTER.md` dan salinan referensi CORE/APP.
2. Tentukan pemilik reviewer untuk `scripts/tests/test_charter_copy.py` dan seluruh asersi digest byte-identical v1.
3. Perbarui `docs/CHARTER.md`, `docs/agent-core/MASTER-PROMPT.md`, `docs/agent-app/MASTER-PROMPT.md`, kartu referensi, dan dokumen progress hanya melalui branch/PR milik agen yang berwenang.
4. Pertahankan riwayat v1 dan catat versi/digest Charter baru di LEDGER setiap agen.
5. Jangan menggabungkan PR agen lain dari PLATFORM.

Sampai handoff selesai, v2 tetap instruksi operasi PLATFORM yang tersimpan dan dokumen bersama v1 tetap tidak berubah. Permintaan ini tidak meminta perubahan implementasi CORE/APP.
