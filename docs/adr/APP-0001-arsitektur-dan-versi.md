# ADR APP-0001 — Arsitektur Gradle & Matriks Versi (terverifikasi dari sumber nyata)

- Status: **Diterima** · Tanggal: 2026-12-18 · Pemilik: AGEN-2 APP
- Kewajiban: B.2 ("diverifikasi dari Maven/Google nyata... jangan menebak API") dan A.9 (anti-halusinasi).

## 1. Matriks versi (semua diambil dari registry nyata pada 2026-12-18)

| Komponen | Versi dipilih | Bukti sumber |
|---|---|---|
| Gradle | **9.9.4** | Pinned wrapper `android-app/gradle/wrapper/gradle-wrapper.properties`; GitHub run #50437021858 completed `./gradlew --version`. AGP 9.5 requires Gradle ≥9.6.0; 9.9.4 satisfies this. |
| AGP | **9.5.3** | Version catalog pin; official AGP 9.5 notes list API 37 maximum, Gradle 9.6.0 minimum, JDK 17 minimum, Build Tools 36.0.0 default: https://developer.android.com/build/releases/agp-9-5-0-release-notes |
| Kotlin Android support | **AGP 9.5.3 built-in Kotlin**; do not apply `org.jetbrains.kotlin.android` | GitHub CI #50240889009 captured AGP's migration error; official guidance: https://developer.android.com/build/migrate-to-built-in-kotlin. Compose and serialization plugins pin KGP 2.5.0 (supported; built-in aligns to declared KGP). |
| Kotlin Compose compiler plugin | **2.5.0** | Kotlin plugin metadata; applied for Compose compiler integration |
| kotlinx-serialization plugin | **2.5.0** | metadata gradle plugin `<latest>2.5.0</latest>` |
| kotlinx-serialization-json (runtime) | **1.13.0** | metadata Maven Central `<latest>1.13.0</latest>` |
| Compose BOM | **2026.12.00** | Official Android BOM mapping lists 2026.12.00; https://developer.android.com/develop/ui/compose/bom/bom-mapping |
| → material3 | **1.5.0** | Official BOM mapping for 2026.12.00 |
| → Compose UI/foundation/runtime | **1.13.1** | Official BOM mapping; Compose UI 1.13 release notes require compileSdk 37.1: https://developer.android.com/jetpack/androidx/releases/compose-ui |
| → Compose compiler | **2.5.0** | Kotlin Compose compiler plugin follows the Kotlin compiler version; version catalog pins Kotlin plugins to 2.5.0 |
| material3-window-size-class | **1.5.0** | metadata (stable terakhir; BOM mengikuti) |
| activity-compose | **1.13.0** | metadata (stable terakhir) |
| navigation-compose | **2.10.2** | metadata (stable terakhir) |
| kotlinx-coroutines | **1.11.0** | metadata Maven Central |
| Robolectric (tes) | **4.18.1** | metadata (stable terakhir; 4.19-beta-1 diabaikan) |
| JUnit (tes) | **4.13.2** | metadata |
| JDK build | **17 (Temurin, hosted CI)** | Workflow pins `actions/setup-java` to Java 17; run #50437021858 reports setup success. Local sandbox JDK is not used as Android build evidence. |
| Android SDK (current CI) | platform **android-36** + platform-tools | Workflow setup and SDK diagnostics succeeded in run #50437021858. This is not enough for the selected Compose BOM; the AGP compile SDK API/minor level 37.1 is required. PLATFORM provisioning is requested separately in Issue #82; Issue #77 concerns access to license-report diagnostics. |

## 2. Keputusan SDK target

- `statforge.minSdk=26` (Charter A.9 — tetap) dan `statforge.targetSdk=36` (compile SDK tidak mengubah behavior runtime).
- **Required compile SDK: Android API 37, minor API level 1.** Compose UI 1.13.1 (resolved by BOM 2026.12.00) release notes explicitly raise Compose libraries' compile SDK requirement to 37.1; API 36 is insufficient. AGP 9.5.3 supports API 37 and documents the minor-level DSL form `compileSdk { version = release(37) { minorApiLevel = 1 } }`. APP is migrating its owned modules to that DSL and changing the shared major-level property to 37; PLATFORM provisioning of the matching platform is requested in Issue #82. The workflow is owned by PLATFORM and is not edited by APP. See https://developer.android.com/build/releases/agp-9-5-0-release-notes and https://developer.android.com/jetpack/androidx/releases/compose-ui.

## 3. Keputusan arsitektur modul

`settings.gradle.kts` auto-include modul APP dan `:engine-bridge` hanya bila direktori/build file-nya ada. AGP 9.5.3 menyediakan built-in Kotlin; mengikuti koreksi yang diwajibkan CI pada Issue #68, APP tidak menerapkan plugin `org.jetbrains.kotlin.android` karena plugin tersebut konflik/redundan pada AGP 9. Root mendeklarasikan plugin Android application/library, Kotlin Compose compiler, dan serialization `apply false`; modul Android mengaktifkan Compose sesuai kebutuhan.

## 4. API Material 3 Expressive (B.2/B.3)

API yang akan ditargetkan: `MaterialExpressiveTheme`, `MotionScheme.expressive()`, `LoadingIndicator`, `SplitButtonLayout`, `ButtonGroup`, `FloatingToolbar`, `WavyProgressIndicator` dan `@OptIn(ExperimentalMaterial3ExpressiveApi::class)`.
**Status verifikasi: belum diverifikasi dengan kompilasi.** Kode tema A1 saat ini masih memakai `MaterialTheme`; API Expressive belum dipanggil. Sandbox sesi ini tidak memiliki JDK/Gradle, sehingga versi katalog dan ketersediaan API Material3 1.5.0 tetap klaim dari catatan riset sebelumnya dan harus dibuktikan pada build nyata sebelum digunakan.

## 5. Konsekuensi & risiko

- AGP 9.5 requires Gradle ≥9.6.0 and JDK ≥17 per official release notes. Hosted CI (Gradle 9.9.4 wrapper, Temurin 17) passed setup in #50437021858. Android compile remains blocked: selected Compose requires platform 37.1, while current CI provisions 36.
- Tidak ada emulator di sandbox (A.11): UI test memakai Robolectric 4.18.1 + compose-ui-test-junit4 (BOM); `connectedDebugAndroidTest` diserahkan ke CI PLATFORM, dicatat sebagai keterbatasan jujur.
- Versi AGP 9.5.3 vs 9.6.0-rc01: dipilih stable untuk keandalan; peningkatan menunggu rilis stable 9.6.x.
