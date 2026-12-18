plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.serialization)
}

android {
    namespace = "id.statforge.engine.api"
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
    // Antarmuka Bridge Contract v1 (Charter A.7) — JSON bertipe via kotlinx.serialization.
    api(libs.kotlinx.serialization.json)
    testImplementation(libs.junit)
}
