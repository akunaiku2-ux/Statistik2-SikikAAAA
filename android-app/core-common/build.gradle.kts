plugins {
    alias(libs.plugins.android.library)
}

android {
    namespace = "id.statforge.core.common"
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
    api(libs.kotlinx.coroutines.core)
    implementation(project(":engine-api"))
    implementation(libs.kotlinx.serialization.json)
    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)
}
