# APP — Traceability (matriks persyaratan → bukti)

> Audit berkelanjutan 2026-12-18. Status: ✅ diverifikasi · 🟡 sebagian · ⏳ belum dikerjakan · 🚫 terhalang. Tes tidak dianggap lulus tanpa eksekusi.

## Master prompt, audit, dan desain

| Persyaratan | Pewujud | Bukti / status |
|---|---|---|
| Simpan master prompt penuh dalam repo sebagai memori | `docs/agent-app/MASTER-PROMPT.md` | SHA-256 terverifikasi sama dengan attachment sebelumnya: `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7` ✅ |
| Mulai siklus dengan fetch, progres, blockers, issue dan request scan | `docs/progress/app.md` | Fetch terbaru dan issue #42/#22 diperiksa; request lintas agen belum perlu aksi APP ✅ |
| Audit JDK/SDK/Gradle/emulator | `docs/progress/app.md` | Lokal tidak ada toolchain, tetapi GitHub Hosted berhasil menyiapkan JDK/SDK/Gradle dan menjalankan `./gradlew --version` di run #50240431986 ✅ |
| Pelajari 6 referensi, lisensi/atribusi, sintesis desain | `docs/design/**`, `docs/adr/APP-0001-*` | Deliverable sebelumnya ada; detail belum di-fetch ulang sesi ini, klaim API M3E dikoreksi menjadi belum terverifikasi 🟡 |

## A1 Walking Skeleton

| Persyaratan | Pewujud | Bukti / status |
|---|---|---|
| Struktur Gradle dan modul Android | `android-app/settings.gradle.kts`, modul dan version catalog | Berkas sumber dibuat; belum bisa dikompilasi 🟡 |
| `minSdk=26`, compile/target dan include bridge kondisional | `android-app/gradle.properties`, `settings.gradle.kts` | Tertulis; belum diverifikasi build 🟡 |
| Engine API A.7.2 dan loader refleksi | `engine-api/.../EngineGateway.kt` | Semua method interface A.7.2 ada; loader tanpa bridge mengembalikan null; compile belum dijalankan 🟡 |
| Parser kontrak forward-compatible | `engine-api/.../ContractJson.kt` | Parser object/array lenient, unknown keys tidak ditolak; belum ada tes eksekusi 🟡 |
| Katalog metode dinamis + label status | `core-common/.../EngineCatalog.kt` | Parsing list metode dan terjemahan status, test source mencakup implemented/planned; belum dieksekusi 🟡 |
| Sample catalog + suitable_for | `EngineCatalog.sampleDatasets` | Membaca array kontrak sample dan daftar metode cocok; test source ada, belum dieksekusi 🟡 |
| Seluruh panggilan gateway pada thread latar | `core-common/.../EngineRepository.kt` | Pengambilan katalog dibungkus `Dispatchers.IO`; alur interaksi layar belum lengkap 🟡 |
| Galat manusiawi dan `technical` tidak terlihat | `EngineFailureMapper` | Mengambil pesan lokal dan action, tidak mengembalikan technical; test source untuk redaction ada, belum dieksekusi 🟡 |
| UI awal 4 workspace + mesin absen jujur | `app/.../MainActivity.kt` | Navigasi Compose kerangka; belum adaptive, belum fitur workspace dan belum compile 🟡 |
| Fake gateway di tes, hasil end-to-end sample, test UI | `src/test`, `src/androidTest` | Belum dibuat ⏳ |
| Tema API Material 3 Expressive terverifikasi | `core-designsystem`, ADR | Belum diimplementasi/compile; ADR menyatakan secara eksplisit belum terverifikasi ⏳ |
| Wrapper Gradle dengan checksum (issue #42) | `android-app/gradlew*`, `gradle/wrapper/**` | PR #53 memuat wrapper resmi Gradle 9.9.4; JAR `621008af…cdaf8` dan distribusi `b2e94884…e9f9b` cocok dengan checksums resmi; `./gradlew --version` lulus pada GitHub run #50240431986 ✅ |
| AGP 9 built-in Kotlin (Issue #68) | Seluruh `android-app/*/build.gradle.kts`, version catalog | `org.jetbrains.kotlin.android` dihapus; build Kotlin memakai built-in AGP, Compose/serialization plugins tetap ada. Belum terverifikasi lewat rerun CI ⏳ |
| `assembleDebug`, `testDebugUnitTest`, lint | Gradle CI | Run terdahulu berhenti pada config plugin sebelum tes/lint/assemble; koreksi terbaru belum punya hasil CI 🚫 |

## A2–A7 / DoD APP

| Persyaratan | Status | Catatan |
|---|---|---|
| Data Studio virtual/paging 100k×30, operasi, impor/ekspor, undo/redo | ⏳ | Belum dimulai |
| Analyze katalog generik, Type Guard, Guided/Expert, script console | 🟡 | Parser katalog tersedia; layar, request builder, validasi/run, skrip belum ada |
| Output APA, sitasi, grafik, ekspor tabel/SVG/PNG | ⏳ | Belum dimulai |
| Model Canvas lengkap, undo/redo, auto-save | ⏳ | Belum dimulai |
| Poles: lokalisasi UI, aksesibilitas, haptik, AMOLED, adaptive/tablet | ⏳ | Belum dimulai |
| Issue #22: report lisensi dependency Gradle | 🟡 | Formatter SPDX Python + task Gradle ada di PR #53; run #50242411892 tetap gagal pada composite report setelah koreksi Kotlin. Root cause belum terlihat di run #50242721759; finalizer kini menangkap kegagalan renderer maupun converter untuk diagnostik run berikutnya |
| Enam hukum UX, 3-tap-to-first-result | ⏳ | Belum diimplementasikan/dibuktikan dengan tes |
| Zero dead UI/semua metode implemented dapat dijalankan | ⏳ | Skeleton bukan aplikasi fungsional |
| Completion Audit dua putaran | 🚫 | Belum dilakukan; seluruh DoD belum tercapai |

## Bukti eksekusi terakhir

- Fetch memperbarui `origin/main` ke `420f98c`; PR #53 direbase di atasnya.
- GitHub run #50241634827: setup JDK/SDK dan `./gradlew --version` lulus; composite license-report step exit 1. Tes/lint/assemble belum dieksekusi. Detailed log download via `gh run view --log-failed` gagal EOF ke signed Actions results host; check annotations hanya memuat exit code.
- CI Guard #50241634706 lulus. `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/tests -v`: 33 tes repo/platform lulus, bukan bukti Kotlin/Android.
- Build Android belum lulus; tidak ada klaim test/lint/assemble.
