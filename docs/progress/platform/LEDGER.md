# PLATFORM — Antrean Tugas Serial

- Repository: `akunaiku2-ux/Statistik2-SikikAAAA`
- Branch: `arena/0578af90-statistik2-sikikaaaa`
- Keadaan antrean: **P-004 DONE; P-033 DONE; P-005 DONE; P-034 TODO; P-035 DONE**
- Diperbarui: 2026-12-18 (UTC)
- SHA-256 prompt sumber: `8aca92bf7362b543c7d09e9389831e4488e0fc5a44afe67956acf8e5e8edf69a`

Ini antrean v2 awal yang disalin dari Bagian B.12. Keseluruhan 32 tugas dimulai dengan status `TODO`; tidak ada tugas `IN_PROGRESS` sebelum PR prompt/memori A.0 digabung. Status yang diizinkan adalah `TODO`, `IN_PROGRESS`, `DONE`, dan `BLOCKED_EXTERNAL`. Setelah bootstrap, hanya satu tugas yang boleh `IN_PROGRESS`.

Bukti v1 yang sudah ada tidak otomatis menjadi bukti selesai untuk v2. Setiap perubahan status v2 harus mencantumkan file, perintah, atau tautan run yang dapat diperiksa.

| ID | Tugas | Kriteria selesai | Status | Bukti |
|---|---|---|---|---|
| P-001 | Audit repo, sandbox, dan kapabilitas GitHub | Inventaris tech stack dan `.github/workflows/`; verifikasi visibilitas repo, autentikasi/izin `gh`, dan strategi kuota; perbarui ADR `PLATFORM-0001`. | DONE | PR #79 merged as `5cb2808`; Guard `50437893685` passed on `bacdb9f`; post-merge Guard `50437953084` and Status Monitor `50437953029` passed; ADR `PLATFORM-0001` records the audit. |
| P-002 | PR optimasi CI/CD | Jalankan B.3: cache hanya untuk teknologi yang ada, tanpa pemicu ganda, concurrency, debug saat PR/release saat main, YAML valid, dan ringkasan teknologi/cache di PR. | DONE | PR #80 merged as `b54597f`; Guard `50438103105` passed on `23eae37`; post-merge Guard `50438189167` and Status Monitor `50438189154` passed; 44 local Python tests passed. |
| P-003 | Pengaturan repo, label, templat, dan berkas akar | Jalankan B.6 dan B.9, termasuk keputusan lisensi yang terdokumentasi dan berkas akar profesional; jangan menimpa lisensi yang sudah ada tanpa keputusan. | DONE | PR #81 merged as `86f080a`; Guard `50438406345` passed on `f0c482e`; post-merge Guard `50438480722` and Status Monitor `50438480743` passed; 48 local tests passed. Settings 403 fallback is documented in ADR `PLATFORM-0006`/BPLATFORM-0013. |
| P-004 | Penjaga kepemilikan jalur | Jalankan B.5 dengan ownership A.4 yang tepat, validasi branch/trailer, uji pelanggaran sengaja, dan tutup PR uji. | DONE | PR #84 squash-merged as `2ad283f`; Guard `50438801384` passed on `26779c4`; post-merge Guard `50438866392` and Status Monitor `50438866444` passed. Deliberate PR #83 failed at ownership for the intentional PLATFORM-owned test path and was closed unmerged; temporary rule reverted in `a9b8a21`. 54 local tests and actual Git trailer inspection passed. |
| P-005 | Workflow `dev-*` untuk rekan | Sediakan `dev-rust`, `dev-oracle`, dan `dev-android` melalui `workflow_dispatch` dengan input dan ringkasan job yang ringkas. | DONE | PR #90 digabung sebagai `11fefcc`; perbaikan path fixture eksternal digabung melalui PR #94 sebagai `0f342cc`. Guard `50443152609`, Contract `50443152516`, dan Oracle `50443152504` lulus pada head `4ad8736`; post-merge Guard `50443447723`, Contract `50443447748`, Oracle `50443447760`, dan Status `50443447713` lulus pada `0f342cc`. Dispatch branch `4ad8736`: oracle `50443273362` PASS; Rust `50443289485` FAILED/BLOCKED sebelum test karena lockfile tidak tersedia (baseline yanked `serde 1.0.229`, Issue #14); Android `50443291777` FAILED/BLOCKED di preflight karena wrapper/settings APP belum ada. Dispatch oracle pada `main` `50443462254` PASS. Penyediaan workflow dan fail-closed terverifikasi; tidak ada klaim tes Rust, build Android, atau konformansi numerik. |
| P-006 | CI kualitas repo | Tambahkan pemeriksaan objektif B.9 ke `ci-guard`, termasuk spelling/editor/Markdown/link bila alat yang diverifikasi tersedia. | TODO | Menunggu; tidak ada alat yang belum diverifikasi diasumsikan tersedia. |
| P-007 | Charter bersama, README, skrip status, dan STATUS | Jaga `docs/CHARTER.md` persis sama dengan Bagian A, perbarui README/status, dan hasilkan `docs/STATUS.md` dari keadaan agen yang jujur. | TODO | Migrasi Charter v1 bersama memerlukan handoff CORE/APP; lihat request file. |
| P-008 | Skema kontrak | Sediakan JSON Schema untuk A.7.3–A.7.6 serta tes validasi skema itu sendiri. | TODO | File schema yang sudah ada memerlukan audit penerimaan v2. |
| P-009 | Modul `engine-bridge` | Jalankan B.7 tanpa merusak build APP dengan/tanpa `rust-core/`; jangan mengarang simbol FFI yang belum ada. | TODO | Scaffold yang ada bukan bukti build native atau gateway runtime lulus. |
| P-010 | Verifikasi 16 KB | Sediakan `scripts/verify_elf_alignment.sh` dan integrasi CI; verifikasi alignment `.so` aktual ketika artefak tersedia. | TODO | Keberadaan checker bukan bukti ELF/APK lulus. |
| P-011 | Infrastruktur oracle R | Sediakan generator R nyata, schema fixture, kunci versi dependensi yang reproducible, NIST fetcher, dan README. | TODO | Infrastruktur R yang ada memerlukan audit reproducibility v2. |
| P-012 | Harness `qa/oracle-harness` | Implementasikan `ContractEngine`, `ReplayEngine`, `FfiEngine`, dan laporan per metode dengan status yang jujur. | TODO | Harness yang ada memerlukan audit penerimaan v2; tidak ada klaim konformansi numerik. |
| P-013 | Tes kontrak `qa/contract-tests` | Validasi keluaran engine nyata serta invariants registry/galat/pembatalan/determinisme terhadap schema. | TODO | CI schema bukan bukti runtime FFI langsung. |
| P-014 | Audit lisensi | Tegakkan dependensi APK yang permisif melalui `deny.toml`, audit Gradle, dan `THIRD_PARTY_LICENSES`; gagalkan copyleft yang dilarang. | TODO | Gate yang ada masih terblokir oleh masalah lisensi/report terbuka; tidak ada lulus yang diklaim. |
| P-015 | Fixture oracle: umum dasar | Lengkapi `descriptives`, `assumptions`, `crosstabs`, `ttest`, `nonpar`, `anova`, `posthoc`, `corr`, dan `reliability`. | TODO | Fixture yang ada memerlukan tinjauan penerimaan v2 per metode. |
| P-016 | Fixture oracle: regresi dan lanjutan umum | Lengkapi `dimred`, `cluster`, `discriminant`, `reg`, `glm`, `mixed`, `survival`, dan `diag`. | TODO | Menunggu eksekusi serial. |
| P-017 | Fixture oracle: deret waktu | Lengkapi `econ.ts.*` dan `econ.diag.*` dengan profil `eviews`. | TODO | Menunggu eksekusi serial. |
| P-018 | Fixture oracle: panel dan mikroekonometrika | Lengkapi `econ.panel.*`, `econ.micro.*`, dan `econ.post.*` dengan profil `stata`. | TODO | Menunggu eksekusi serial. |
| P-019 | Fixture oracle: kausal P1 | Lengkapi seluruh metode `causal.*` P1. | TODO | Menunggu eksekusi serial. |
| P-020 | Fixture oracle: SEM P1 | Lengkapi `sem.*` P1 dengan profil `smartpls` dan referensi yang setara serta terverifikasi. | TODO | Menunggu eksekusi serial. |
| P-021 | `ci-oracle` penuh dan pelaporan | Integrasikan harness dan fixture di CI dengan subset cepat untuk PR serta penuh untuk main/terjadwal. | TODO | Bukti CI yang ada terbatas pada run yang diamati; penerimaan v2 penuh belum selesai. |
| P-022 | E2E emulator | Tambahkan `ci-e2e.yml` dan `qa/e2e/`; muat APK nyata, temukan gateway, muat sample, jalankan metode nyata, dan periksa ANR/crash. | TODO | Terblokir sampai APK/runtime Android nyata tersedia; tidak ada lulus emulator yang diklaim. |
| P-023 | Performa | Tambahkan `ci-perf.yml` dan `qa/perf/`; jalankan workload benchmark/bootstrap yang ditentukan dan deteksi regresi. | TODO | Menunggu; tidak ada lulus benchmark yang diklaim. |
| P-024 | Workflow rilis dan skrip kesiapan | Jalankan B.10 poin 1–3, termasuk `dry_run` tanpa publikasi, penanganan signing, checksum, lisensi, SBOM, dan provenance bila terverifikasi. | TODO | Workflow rilis yang ada bukan lulus release atau RRG. |
| P-025 | Fixture oracle P2 | Tambahkan keluarga P2 secara serial sebagai sub-tugas `P-025.1`, `P-025.2`, dan seterusnya sesuai metode yang benar-benar `implemented`. | TODO | Menunggu; 14 fixture tambahan belum berarti seluruh keluarga P2 selesai. |
| P-026 | Tangkapan layar README (opsional mutu) | Ambil dari emulator CI dan masukkan gambar yang terverifikasi ke README. | TODO | Opsional; belum ada tangkapan layar emulator. |
| P-027 | Pemantauan dan perluasan berkelanjutan | Setiap iterasi: perbarui fixture untuk metode yang baru `implemented`, jalankan ulang oracle terhadap main, buka Issue kegagalan, rapikan STATUS, tegakkan guard, audit pola A.12, dan periksa Issue `for:platform`. Selesai bila CORE dan APP keduanya memiliki `FINAL_REPORT.md` atau `BLOCKED_EXTERNAL` terdokumentasi serta seluruh fixture metode `implemented` hijau. | TODO | Tugas panjang; belum selesai. |
| P-028 | Evaluasi RRG | Jalankan `scripts/release_readiness.sh`, selesaikan butir wilayah sendiri, dan buka Issue `blocker` untuk butir rekan; ulangi sampai semua lulus. | TODO | RRG belum lulus; tidak ada otorisasi rilis yang disimpulkan. |
| P-029 | Rilis stabil | Hanya bila RRG lulus: buat tag, jalankan `release.yml`, publikasikan GitHub Release, dan verifikasi artefak pasca-rilis. | TODO | Belum diotorisasi selama RRG belum lengkap. |
| P-030 | Completion Audit putaran 1 | Lakukan A.3.5 putaran 1, termasuk audit repo secara menyeluruh. | TODO | Menunggu antrean serial akhir; bootstrap ini bukan audit penyelesaian. |
| P-031 | Completion Audit putaran 2 | Lakukan A.3.5 putaran 2. | TODO | Menunggu; harus setelah P-030. |
| P-032 | `FINAL_REPORT.md` | Buat laporan A.3.5 poin 15 dan pesan akhir ke manusia, termasuk tautan rilis bila ada. | TODO | Menunggu; tidak ada klaim penyelesaian akhir. |
| P-033 | Provision Android API 37.1 untuk verifikasi compile APP | Tangani Issue #82 melalui path `.github/**` milik PLATFORM; sediakan dan laporkan SDK API 37.1 yang dibutuhkan, lalu verifikasi workflow dengan GitHub Actions tanpa mengklaim build APP/APK lulus. | DONE | PR #86 squash-merged as `497e7e0`; final Guard `50439534424` and SDK-only run `50439534402` passed; post-merge Guard `50439623345`, conditional Android `50439623342`, and Status Monitor `50439623382` passed. 55 local tests passed. Issue #82 was closed with the explicit boundary that APP compile/APK was not tested. |
| P-034 | Ekspos diagnostik laporan lisensi Gradle | Tangani Issue #77 melalui workflow PLATFORM dengan diagnostik/artefak yang dapat diperiksa; verifikasi melalui Actions tanpa mengklaim gate lisensi lulus. | TODO | Issue #77 terbuka dan dinyatakan non-blocking oleh pemilik issue; dijadwalkan serial setelah prioritas A.6. |
| P-035 | Perbaiki import QA untuk lib target `statforge` (Issue #93) | Ubah hanya `qa/**` agar `contract-tests` dan `oracle-harness` memakai nama lib target cdylib, tambahkan regression test, dan verifikasi CI Contract/Oracle dengan hasil aktual tanpa mengubah `rust-core/**`. | DONE | PR #97 head `2def860`: Guard `50447249434`, Rust `50447249359`, Contract `50447249357`, dan Oracle `50447249399` lulus. Contract menjalankan live engine invariants, emit JSON, dan schema validation; Oracle menghasilkan serta mengunggah harness report `17293152106`. 64 Python tests lokal lulus; tidak ada `rust-core/**` atau `android-app/**` di diff. |

Catatan prioritas batas P-004: P-033 adalah tugas baru hasil Issue #82 dan didahulukan sesuai A.6 sebelum P-005. P-033 dan P-005 telah selesai untuk batas pekerjaannya masing-masing. P-035 didahulukan karena Issue #93 memblokir CI Contract/Oracle pada runtime CORE; P-034 tetap `TODO` karena request #77 dinyatakan non-blocking. Urutan ID lama tetap dipertahankan dan hanya satu tugas yang boleh `IN_PROGRESS`.

## Aturan eksekusi serial

Setelah PR A.0 digabung, tugas berikutnya adalah **P-001**. Pada saat itu P-001 menjadi satu-satunya tugas `IN_PROGRESS`. Jangan menandai P-001 sampai P-032 `DONE` hanya karena artefak v1 lama sudah ada; catat bukti v2 dan tautan run yang tepat di kolom Evidence.

## Batas bukti

- Run CI yang sudah ada adalah bukti historis, bukan penerimaan v2 otomatis.
- Bootstrap ini tidak menetapkan lulus native Android/arm64/16 KB/APK, konformansi numerik Rust-vs-R, gate lisensi, branch protection, atau versi toolchain lokal mentah.
- Lampiran menyebut repository FIX yang berbeda; remote yang ditetapkan adalah repository ini dan tidak ada mutasi di repository FIX.
