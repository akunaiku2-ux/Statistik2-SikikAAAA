plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "id.statforge.feature.datastudio"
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
    implementation(project(":engine-api"))
    implementation(project(":core-designsystem"))
    implementation(project(":core-common"))

    implementation(platform(libs.compose.bom))
    implementation(libs.compose.material3)
    implementation(libs.compose.ui)
    implementation(libs.lifecycle.viewmodel.compose)
    implementation(libs.lifecycle.runtime.compose)

    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)
}
