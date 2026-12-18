# APP — Progress Log

## Status saat ini

- Fase aktif: **A0 selesai → A1 Walking Skeleton dimulai.**
- Master prompt AGEN-2 APP tersimpan di repo: `docs/agent-app/MASTER-PROMPT.md` (SHA-256 `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7`, 40.196 bytes, diverifikasi byte-identik dengan dokumen pemilik). Kartu referensi: `docs/agent-app/MASTER-PROMPT-REFERENCE.md`.
- Branch kerja sebelumnya: `agent-app/master-prompt` → PR #7 dimerge squash ke `main` (2026-12-18).

## Audit lingkungan sandbox (2026-12-18, hasil final A0)

| Alat | Status | Bukti |
|---|---|---|
| `git` | Tersedia | clone/fetch berjalan |
| JDK | OpenJDK **21.0.13** (Debian) | `java -version` |
| Gradle | **9.9.4** terpasang di `/home/z/tools/gradle-9.9.4` | `gradle --version` = "Welcome to Gradle 9.9.4"; versi current diambil dari `services.gradle.org/versions/current` |
| Android SDK | cmdline-tools + **platforms;android-36** + **build-tools;36.0.0** + platform-tools terinstal di `/home/z/android-sdk` | skrip `setup-android-sdk.sh`; log `/tmp/sdk-install.log` |
| Emulator | Tidak ada | sesuai A.11 → Robolectric/Compose JVM; `connectedDebugAndroidTest` diserahkan ke CI PLATFORM |
| Jaringan shell | AKTIF | github.com, services.gradle.org, dl.google.com, repo1.maven.org semuanya HTTP 200 |
| Resource | 2 vCPU, 4.1 GB RAM, ±8 GB disk | `nproc`, `free -h`, `df -h` |

## Hasil A0 — studi desain (2026-12-18)

- 6/6 referensi B.3 diakses & dibaca (bukan dikarang): Orion-Store (README+ARCHITECTURE), Rhythm (README), compose-samples (README), Material-3-Design-Kit (README), getartcraft.com (halaman), org GitHub storytold (daftar repo).
- Lisensi terverifikasi: **Orion-Store = GPL-3.0, Rhythm = GPL-3.0** → nol salin kode, pola saja; compose-samples & M3-Design-Kit = Apache-2.0 (acuan pola + atribusi); getartcraft/storytold = karakter editorial.
- Deliverable: `docs/design/design-language.md` (sintesis "instrumen ilmiah yang hangat"), `docs/design/references/*.md` (5 file), `docs/adr/APP-0001-arsitektur-dan-versi.md` (matriks 16 versi dari registry nyata), `docs/progress/app-traceability.md`.

## Pemindaian siklus (A.6)

- Issue berlabel `for:app`: belum ada yang menuntut aksi APP.
- `docs/requests/from-core/`: request CORE→PLATFORM tentang toolchain CI — tidak menuntut aksi APP.
- `rust-core/` sudah masuk `main` (PR #4 CORE); `android-app/engine-bridge/` **belum ada** → fallback B.7 tetap aktif.

## Langkah berikutnya (A1)

Walking Skeleton: proyek Gradle di `android-app/`, modul `engine-api` (A.7.2 + parser kotlinx.serialization), `EngineGatewayLoader`, tema M3E + navigasi adaptif 4 workspace, layar "mesin belum terpasang", `FakeEngineGateway` (src/test), `assembleDebug` + `testDebugUnitTest` hijau, PR + merge mandiri.
