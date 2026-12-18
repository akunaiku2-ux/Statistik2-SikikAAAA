plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "id.statforge.core.designsystem"
    compileSdk = Integer.parseInt(project.property("statforge.compileSdk") as String)
    compileSdkMinor = Integer.parseInt((project.findProperty("statforge.compileSdkMinor") ?: "0") as String)
    defaultConfig {
        minSdk = Integer.parseInt(project.property("statforge.minSdk") as String)
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    api(platform(libs.compose.bom))
    api(libs.compose.material3)
    api(libs.compose.ui)
    api(libs.compose.ui.graphics)
    api(libs.compose.ui.tooling.preview)
    // Ikon workspace = ImageVector digambar sendiri (StatForgeIcons.kt) — tanpa material-icons
    // (resolusi variabel KMP icons-core 1.7.8 tidak memuat biner pada classpath AGP built-in Kotlin;
    // keputusan dicatat di ADR APP-0001: ikon custom lebih ramping untuk APK).
    implementation(project(":core-common"))
}
