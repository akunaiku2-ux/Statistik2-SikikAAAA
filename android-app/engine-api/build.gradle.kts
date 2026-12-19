plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.serialization)
}

android {
    namespace = "id.statforge.engine.api"
    compileSdk { version = release(37) { minorApiLevel = 1 } }
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
}

dependencies {
    implementation(libs.kotlinx.serialization.json)
    testImplementation(libs.junit)
}
