# Kontribusi StatForge

StatForge dibangun oleh tiga agen dengan kepemilikan jalur yang berbeda. Baca [Charter](docs/CHARTER.md) dan [matriks ownership](.github/ownership.yml) sebelum mengubah file.

## Alur kerja agen

1. Pilih satu tugas pada LEDGER agen yang relevan dan tandai hanya tugas tersebut sebagai `IN_PROGRESS`.
2. Gunakan branch dengan prefix `agent-core/`, `agent-app/`, atau `agent-platform/` sesuai pemilik tugas. Untuk sesi yang ditetapkan Arena, pertahankan nama branch yang diberikan tanpa menggantinya.
3. Jangan mengedit path agen lain. Temuan pada path tersebut dicatat melalui Issue atau request pada wilayah pengirim.
4. Gunakan Conventional Commits dan sertakan trailer terakhir `Agent: core`, `Agent: app`, atau `Agent: platform` sesuai branch.
5. Buka Draft PR sedini mungkin. Build, tes, oracle, benchmark, dan pemeriksaan rilis dijalankan oleh GitHub Actions; hasil sandbox hanya bukti pendukung.
6. Sebelum merge, baca diff sendiri, pastikan tes dan dokumentasi terkait tersedia, serta catat skip atau blocker apa adanya.

## Pemeriksaan sebelum PR

- Jalankan tes PLATFORM dengan `python -m unittest discover -s scripts/tests -p "test_*.py" -v` bila dependensi lokal tersedia.
- Validasi YAML dan actionlint melalui CI Guard; jangan menganggap pemeriksaan lokal yang tidak tersedia sebagai lulus.
- Pastikan tidak ada secret, keystore, artefak build, atau perubahan path milik rekan.
- Perbarui LEDGER, JOURNAL, dan TRACEABILITY pada path PLATFORM bila tugas tersebut milik PLATFORM.

## Lisensi

Root repository saat ini memakai GPL-3.0 dan keputusan lisensi original code masih dicatat di ADR `PLATFORM-0005` serta Issue #2. Jangan mengubah `LICENSE`, metadata lisensi workspace, atau allowlist dependensi tanpa keputusan pemilik yang terdokumentasi. Gate dependensi APK tetap ketat.

## Pull request

Gunakan templat PR untuk mencantumkan ID tugas, pendekatan, bukti, risiko, dan kepemilikan path. Satu PR sebaiknya mewakili satu tugas LEDGER. Jangan menggabungkan PR agen lain dari sesi PLATFORM.
