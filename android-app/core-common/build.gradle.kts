plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "id.statforge.common"
    compileSdk { version = release(37) { minorApiLevel = 1 } }
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
    buildFeatures { compose = true }
}

dependencies {
    implementation(project(":engine-api"))
    implementation(libs.kotlinx.serialization.json)
    implementation(libs.kotlinx.coroutines.android)
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.material3)
    testImplementation(libs.junit)
}
