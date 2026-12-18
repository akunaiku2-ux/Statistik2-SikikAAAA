// StatForge — proyek Gradle Android (pemilik: AGEN-2 APP).
//
// Charter A.7.2: plugin `com.android.library` + Kotlin compiler plugins dideklarasikan
// `apply false` di sini agar modul PLATFORM `engine-bridge` dapat memakainya tanpa mengubah file ini.
//
// Catatan versi (terverifikasi, docs/adr/APP-0001): AGP 9.x mengaktifkan *built-in Kotlin* secara
// default dan plugin `org.jetbrains.kotlin.android` TIDAK kompatibel dengan DSL baru
// (developer.android.com — AGP 9.0 release notes). Karena itu plugin Kotlin Android TIDAK di-declare;
// plugin compiler Compose & serialization (KGP) tetap diterapkan dan otomatis menyelaraskan KGP.
plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.android.library) apply false
    alias(libs.plugins.kotlin.compose) apply false
    alias(libs.plugins.kotlin.serialization) apply false
}
