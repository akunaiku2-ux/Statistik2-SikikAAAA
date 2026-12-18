# ADR APP-0001 — Arsitektur Gradle & Matriks Versi (terverifikasi dari sumber nyata)

- Status: **Diterima** · Tanggal: 2026-12-18 · Pemilik: AGEN-2 APP
- Kewajiban: B.2 ("diverifikasi dari Maven/Google nyata... jangan menebak API") dan A.9 (anti-halusinasi).

## 1. Matriks versi (semua diambil dari registry nyata pada 2026-12-18)

| Komponen | Versi dipilih | Bukti sumber |
|---|---|---|
| Gradle | **9.9.4** | `services.gradle.org/versions/current` → `{"version":"9.9.4","buildTime":"20261210…"}`; distribusi 9.9.4 diunduh & `gradle --version` jalan |
| AGP | **9.5.3** (stable terbaru) | `dl.google.com/.../com.android.application.gradle.plugin/maven-metadata.xml` — daftar stable berakhir di 9.5.3 (9.6.0-rc01 & 9.7.0-alpha01 belum stable → tidak dipakai) |
| Kotlin Android support | **AGP 9.5.3 built-in Kotlin**; do not apply `org.jetbrains.kotlin.android` | GitHub CI #50240889009 captured AGP 9 error: Android Kotlin plugin is no longer required since AGP 9.0; see Issue #68 |
| Kotlin Compose compiler plugin | **2.5.0** | Kotlin plugin metadata; applied for Compose compiler integration |
| kotlinx-serialization plugin | **2.5.0** | metadata gradle plugin `<latest>2.5.0</latest>` |
| kotlinx-serialization-json (runtime) | **1.13.0** | metadata Maven Central `<latest>1.13.0</latest>` |
| Compose BOM | **2026.12.00** | `compose-bom/maven-metadata.xml` (tertinggi) |
| → material3 | **1.5.0** | POM BOM 2026.12.00 dipetakan eksplisit ke material3 1.5.0 |
| → compose ui/runtime | 1.13.1 | POM BOM |
| material3-window-size-class | **1.5.0** | metadata (stable terakhir; BOM mengikuti) |
| activity-compose | **1.13.0** | metadata (stable terakhir) |
| navigation-compose | **2.10.2** | metadata (stable terakhir) |
| kotlinx-coroutines | **1.11.0** | metadata Maven Central |
| Robolectric (tes) | **4.18.1** | metadata (stable terakhir; 4.19-beta-1 diabaikan) |
| JUnit (tes) | **4.13.2** | metadata |
| JDK build | **21.0.13** (OpenJDK Debian, tersedia di sandbox) | `java -version` |
| Android SDK | platform **android-36**, build-tools **36.0.0**, platform-tools (terinstal via sdkmanager dl.google.com) | log instalasi `/tmp/sdk-install.log` |

## 2. Keputusan SDK target

- `statforge.minSdk=26` (Charter A.9 — tetap).
- `statforge.compileSdk=36`, `statforge.targetSdk=36` — API 36 adalah platform stable yang tersedia di sdkmanager hari ini. Bila material3 1.5.0 menuntut lebih tinggi saat build (AAR metadata `minCompileSdk`), kenaikan dicatat di ADR ini; build nyata adalah verifikator akhirnya.

## 3. Keputusan arsitektur modul

`settings.gradle.kts` auto-include modul APP dan `:engine-bridge` hanya bila direktori/build file-nya ada. AGP 9.5.3 menyediakan built-in Kotlin; mengikuti koreksi yang diwajibkan CI pada Issue #68, APP tidak menerapkan plugin `org.jetbrains.kotlin.android` karena plugin tersebut konflik/redundan pada AGP 9. Root mendeklarasikan plugin Android application/library, Kotlin Compose compiler, dan serialization `apply false`; modul Android mengaktifkan Compose sesuai kebutuhan.

## 4. API Material 3 Expressive (B.2/B.3)

API yang akan ditargetkan: `MaterialExpressiveTheme`, `MotionScheme.expressive()`, `LoadingIndicator`, `SplitButtonLayout`, `ButtonGroup`, `FloatingToolbar`, `WavyProgressIndicator` dan `@OptIn(ExperimentalMaterial3ExpressiveApi::class)`.
**Status verifikasi: belum diverifikasi dengan kompilasi.** Kode tema A1 saat ini masih memakai `MaterialTheme`; API Expressive belum dipanggil. Sandbox sesi ini tidak memiliki JDK/Gradle, sehingga versi katalog dan ketersediaan API Material3 1.5.0 tetap klaim dari catatan riset sebelumnya dan harus dibuktikan pada build nyata sebelum digunakan.

## 5. Konsekuensi & risiko

- AGP 9.x menuntut Gradle ≥ 9.x dan JDK ≥ 17. GitHub Hosted CI memenuhi JDK/Gradle requirements; sandbox sesi ini sendiri tidak memiliki JDK.
- Tidak ada emulator di sandbox (A.11): UI test memakai Robolectric 4.18.1 + compose-ui-test-junit4 (BOM); `connectedDebugAndroidTest` diserahkan ke CI PLATFORM, dicatat sebagai keterbatasan jujur.
- Versi AGP 9.5.3 vs 9.6.0-rc01: dipilih stable untuk keandalan; peningkatan menunggu rilis stable 9.6.x.
